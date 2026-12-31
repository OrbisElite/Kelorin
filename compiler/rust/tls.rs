//! ==========================================================================
//! KELORIN / Encrypted connections
//!
//! File     : compiler/rust/tls.rs
//! Purpose  : Turn TCP connections into TLS connections, drive handshakes and
//!            transfers as waiting operations, and name every failure.
//! Contract : Once a handshake is due, a connection never carries plain text.
//!            Order, codes, and messages match native_tls.kn; see docs/tls.md.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    host_tls::{Context, Fault, Session, Step},
    program::*,
    runtime::{HostSocket, Machine, Value},
    tasks::Operation,
};
use std::{io::ErrorKind, rc::Rc};

const HOST_LIMIT: usize = 253;

/// What lies between a socket and its reads and writes.
#[derive(Default)]
pub(crate) enum Layer {
    #[default]
    Plain,
    /// A listener whose connections must start with a handshake.
    Identity(Rc<Context>),
    /// A connection from such a listener.
    Expected(Rc<Context>),
    Handshake(Session),
    /// The flag marks a write that has to be continued with the same data.
    Open(Session, bool),
    Finishing(Session),
    /// The session has failed or finished.
    Unusable,
}

impl Layer {
    /// The layer of a connection that a listener with this layer accepted.
    pub(crate) fn accepted(&self) -> Self {
        match self {
            Self::Identity(context) => Self::Expected(context.clone()),
            _ => Self::Plain,
        }
    }
    pub(crate) fn is_plain(&self) -> bool {
        matches!(self, Self::Plain)
    }
}

/// Authorities that were read before: those of the host, and the last others.
#[derive(Default)]
pub(crate) struct Trust {
    host: Option<Rc<Context>>,
    custom: Option<(Rc<str>, Rc<Context>)>,
}

impl Trust {
    fn context(&mut self, text: &Rc<str>) -> Result<Rc<Context>, Fault> {
        if text.is_empty() {
            if let Some(context) = &self.host {
                return Ok(context.clone());
            }
        }
        if let Some((known, context)) = &self.custom {
            if known == text {
                return Ok(context.clone());
            }
        }
        let context = Rc::new(Context::client(text)?);
        if text.is_empty() {
            self.host = Some(context.clone());
        } else {
            self.custom = Some((text.clone(), context.clone()));
        }
        Ok(context)
    }
}

impl Machine<'_> {
    #[inline(never)]
    pub(crate) fn tls_call(&mut self, id: usize, args: &[Value]) -> Outcome<Value> {
        let handle = self.require_integer(&args[0], "tls handle must be an integer")?;
        match id {
            63 => {
                let host = self.require_text(&args[1], "tls host must be text")?;
                let trust = self.require_text(&args[2], "tls trust must be text")?;
                self.tls_connect(handle, &host, &trust)
            }
            64 => {
                let chain = self.require_text(&args[1], "tls certificates must be text")?;
                let key = self.require_text(&args[2], "tls key must be text")?;
                self.tls_identity(handle, &chain, &key)
            }
            65 => self.tls_accept(handle),
            _ => self.tls_finish(handle),
        }
    }

    fn tls_connect(&mut self, handle: i64, host: &str, trust: &Rc<str>) -> Outcome<Value> {
        // The library would read a leading dot as permission for every subdomain.
        let visible = host.bytes().all(|byte| byte.is_ascii_graphic());
        if host.is_empty() || host.len() > HOST_LIMIT || !visible || host.starts_with('.') {
            return self.operation_error("invalid_address", "The TLS host name is not valid.");
        }
        let slot = match self.socket_slot(handle) {
            Ok(slot) => slot,
            Err(message) => return self.operation_error("invalid_handle", message),
        };
        let entry = &self.sockets[slot];
        if !matches!(entry.socket, Some(HostSocket::Stream(_))) || !entry.layer.is_plain() {
            return self.operation_error(
                "invalid_handle",
                "The handle is not a TCP stream without TLS.",
            );
        }
        match self.trust.context(trust) {
            Ok(context) => self.start_handshake(handle, slot, &context, Some(host)),
            Err(fault) => {
                // A connection that asked for TLS must not continue in plain text.
                if fault == Fault::Unavailable {
                    self.sockets[slot].layer = Layer::Unusable;
                }
                self.tls_error(fault)
            }
        }
    }

    fn tls_identity(&mut self, handle: i64, chain: &str, key: &str) -> Outcome<Value> {
        let slot = match self.socket_slot(handle) {
            Ok(slot) => slot,
            Err(message) => return self.operation_error("invalid_handle", message),
        };
        if !matches!(self.sockets[slot].socket, Some(HostSocket::Listener(_))) {
            return self.operation_error("invalid_handle", "The handle is not a TCP listener.");
        }
        match Context::server(chain, key) {
            Ok(context) => {
                self.sockets[slot].layer = Layer::Identity(Rc::new(context));
                self.result(Value::Unit, None)
            }
            Err(fault) => self.tls_error(fault),
        }
    }

    fn tls_accept(&mut self, handle: i64) -> Outcome<Value> {
        let slot = match self.socket_slot(handle) {
            Ok(slot) => slot,
            Err(message) => return self.operation_error("invalid_handle", message),
        };
        match &self.sockets[slot].layer {
            Layer::Expected(context) => {
                let context = context.clone();
                self.start_handshake(handle, slot, &context, None)
            }
            Layer::Identity(_) | Layer::Plain => {
                if let Some(HostSocket::Listener(_)) = self.sockets[slot].socket {
                    return self.operation_error(
                        "invalid_handle",
                        "tls_accept requires a connected stream handle.",
                    );
                }
                self.operation_error("tls_no_identity", "The connection has no TLS identity.")
            }
            _ => self.tls_unusable(),
        }
    }

    fn tls_finish(&mut self, handle: i64) -> Outcome<Value> {
        let slot = match self.socket_slot(handle) {
            Ok(slot) => slot,
            Err(message) => return self.operation_error("invalid_handle", message),
        };
        let layer = &mut self.sockets[slot].layer;
        match std::mem::replace(layer, Layer::Unusable) {
            Layer::Open(session, false) => {
                *layer = Layer::Finishing(session);
                self.operate(Operation::Finish { handle })
            }
            other @ (Layer::Plain | Layer::Identity(_)) => {
                *layer = other;
                self.operation_error("invalid_handle", "The handle is not a TLS connection.")
            }
            other => {
                *layer = other;
                self.tls_unusable()
            }
        }
    }

    // Sessions always wait through the scheduler, so that every deadline and
    // cancellation applies. The first handshake therefore puts tasks in use.

    fn start_handshake(
        &mut self,
        handle: i64,
        slot: usize,
        context: &Rc<Context>,
        host: Option<&str>,
    ) -> Outcome<Value> {
        self.tasks.activate();
        let entry = &mut self.sockets[slot];
        entry.layer = Layer::Unusable;
        let Some(HostSocket::Stream(stream)) = &entry.socket else {
            return self.tls_unusable();
        };
        match Session::new(context, stream, host) {
            Ok(session) => entry.layer = Layer::Handshake(session),
            Err(fault) => return self.tls_error(fault),
        }
        self.operate(Operation::Handshake { handle })
    }

    /// Try an operation on a connection that is not plain. The caller has
    /// prepared the socket. Nothing is returned when it has to wait.
    pub(crate) fn perform_tls(
        &mut self,
        slot: usize,
        operation: &mut Operation,
    ) -> Outcome<Option<Value>> {
        let layer = &mut self.sockets[slot].layer;
        let mut data = Vec::new();
        let step = match (&mut *operation, &mut *layer) {
            (Operation::Handshake { .. }, Layer::Handshake(session)) => session.handshake(),
            (Operation::Finish { .. }, Layer::Finishing(session)) => session.finish(),
            (Operation::Read { max: 0, .. }, Layer::Open(..)) => Step::End,
            (Operation::Read { max, .. }, Layer::Open(session, _)) => {
                data.resize(*max, 0);
                session.read(&mut data)
            }
            (
                Operation::Write {
                    data,
                    sent,
                    pending,
                    ..
                },
                Layer::Open(session, unfinished),
            ) if *pending == *unfinished => loop {
                if *sent == data.len() {
                    break Step::Done(0);
                }
                let step = session.write(&data[*sent..]);
                *pending = matches!(step, Step::Wait { .. });
                *unfinished = *pending;
                match step {
                    Step::Done(count) => *sent += count,
                    // The peer has ended the session in both directions.
                    Step::End => break Step::Failed(Fault::Network),
                    step => break step,
                }
            },
            _ => return self.tls_unusable().map(Some),
        };
        let count = match step {
            Step::Wait { write } => {
                self.tasks.write = write;
                return Ok(None);
            }
            Step::Failed(fault) => {
                *layer = Layer::Unusable;
                return self.tls_error(fault).map(Some);
            }
            Step::Done(count) => count,
            Step::End => 0,
        };
        let value = match operation {
            Operation::Handshake { .. } => match std::mem::take(layer) {
                Layer::Handshake(session) => {
                    let version = session.version();
                    *layer = Layer::Open(session, false);
                    self.text(version)?
                }
                _ => return self.tls_unusable().map(Some),
            },
            Operation::Finish { .. } => {
                *layer = Layer::Unusable;
                Value::Unit
            }
            Operation::Read { .. } => {
                data.truncate(count);
                self.bytes_value(data)?
            }
            _ => Value::Unit,
        };
        self.result(value, None).map(Some)
    }

    fn tls_unusable(&mut self) -> Outcome<Value> {
        self.operation_error(
            "tls_unusable",
            "The TLS session is not ready, has failed, or has an unfinished write.",
        )
    }

    fn tls_error(&mut self, fault: Fault) -> Outcome<Value> {
        let (code, message) = match fault {
            Fault::Network => return self.socket_error(ErrorKind::Other.into()),
            Fault::Untrusted => (
                "tls_untrusted",
                "The certificate does not lead to a trusted authority.",
            ),
            Fault::Expired => (
                "tls_expired",
                "The certificate has expired or is not valid yet.",
            ),
            Fault::WrongHost => (
                "tls_wrong_host",
                "The certificate is not valid for this host name.",
            ),
            Fault::Certificate => ("tls_invalid_certificate", "The certificate was rejected."),
            Fault::Protocol => (
                "tls_protocol",
                "The peer did not complete the TLS protocol.",
            ),
            Fault::Truncated => (
                "tls_truncated",
                "The connection ended without a TLS close message.",
            ),
            Fault::Unavailable => (
                "tls_unavailable",
                "No usable TLS library was found on this host.",
            ),
            Fault::Identity => (
                "tls_invalid_identity",
                "The certificate chain or private key cannot be used.",
            ),
            Fault::Trust => (
                "tls_invalid_trust",
                "The trust text contains no usable certificate.",
            ),
        };
        self.operation_error(code, message)
    }
}
