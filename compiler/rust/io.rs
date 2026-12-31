//! ==========================================================================
//! KELORIN / Io
//!
//! File     : compiler/rust/io.rs
//! Purpose  : Return recoverable operation errors and protect existing
//!            destinations.
//! Scope    : Independent, general-purpose Kelorin development.
//! Maintain : standard-library handles close on every return path.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    host_wait::{self, Watch},
    program::*,
    runtime::{HostSocket, Machine, SocketSlot, Value},
    tasks::{Connect, Operation},
    tls::Layer,
};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, BufRead, Error, ErrorKind, Read, Write},
    net::{TcpListener, TcpStream, ToSocketAddrs},
    rc::Rc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
pub(crate) const SOCKET_CHARGE: usize = 64;
// Capacity of the standard input buffer in the host library.
const INPUT_BUFFER: usize = 8192;

fn write_remaining(stream: &mut TcpStream, data: &[u8], sent: &mut usize) -> io::Result<()> {
    while *sent < data.len() {
        match stream.write(&data[*sent..]) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(count) => *sent += count,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    stream.flush()
}

impl Machine<'_> {
    pub(crate) fn bytes_value(&mut self, data: Vec<u8>) -> Outcome<Value> {
        self.charge(data.len() + 32)?;
        Ok(Value::Bytes(Rc::from(data)))
    }
    fn file_error(&mut self, e: Error) -> Outcome<Value> {
        let (code, message) = match e.kind() {
            ErrorKind::NotFound => (
                "not_found",
                "The file or a parent directory does not exist.",
            ),
            ErrorKind::AlreadyExists => (
                "already_exists",
                "The destination already exists and was preserved.",
            ),
            ErrorKind::PermissionDenied => ("permission_denied", "The operation is not permitted."),
            _ => {
                // ENOTDIR is not a stable ErrorKind on the minimum supported toolchain.
                #[cfg(unix)]
                let not_directory = e.raw_os_error() == Some(20);
                #[cfg(windows)]
                let not_directory = e.raw_os_error() == Some(267);
                #[cfg(not(any(unix, windows)))]
                let not_directory = false;
                if not_directory {
                    (
                        "invalid_path",
                        "A parent path component is not a directory.",
                    )
                } else {
                    ("io_error", "The file operation could not be completed.")
                }
            }
        };
        self.operation_error(code, message)
    }
    fn read_file(&mut self, path: &str, text: bool) -> Outcome<Value> {
        if path.is_empty() {
            return self.operation_error("invalid_path", "The file path must not be empty.");
        }
        let limit = self.text_limit;
        let meta = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => return self.file_error(e),
        };
        if !meta.is_file() {
            return self.operation_error("not_regular", "Only regular files can be read.");
        }
        if meta.len() > limit as u64 {
            return self.operation_error("too_large", "The file exceeds the operation size limit.");
        }
        let size = meta.len() as usize;
        self.charge(size + 1)?;
        let file = match open_read_nonblocking(std::path::Path::new(path)) {
            Ok(f) => f,
            Err(e) => return self.file_error(e),
        };
        let after = match file.metadata() {
            Ok(m) => m,
            Err(e) => return self.file_error(e),
        };
        if !after.is_file() {
            return self.operation_error("not_regular", "Only regular files can be read.");
        }
        if after.len() != size as u64 {
            return self.operation_error(
                "io_error",
                "The file size changed during the read operation.",
            );
        }
        let mut buffer = Vec::with_capacity(size + 1);
        if file.take(size as u64 + 1).read_to_end(&mut buffer).is_err() {
            return self.operation_error("io_error", "The file could not be read completely.");
        }
        if buffer.len() != size {
            return self.operation_error(
                "io_error",
                "The file size changed during the read operation.",
            );
        }
        let value = if text {
            if !valid_text(&buffer) {
                return self.operation_error(
                    "invalid_utf8",
                    "Text must be valid UTF-8 without NUL bytes.",
                );
            }
            let s = String::from_utf8(buffer).map_err(|_| self.error("invalid text"))?;
            self.text(s)?
        } else {
            self.bytes_value(buffer)?
        };
        self.result(value, None)
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> Outcome<Value> {
        if path.is_empty() {
            return self.operation_error("invalid_path", "The file path must not be empty.");
        }
        let mut file = match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(f) => f,
            Err(e) => return self.file_error(e),
        };
        if file.write_all(data).and_then(|_| file.flush()).is_err() {
            return self.operation_error(
                "io_error",
                "The write failed; a partial new file may remain.",
            );
        }
        // No atomic replacement or durable-storage guarantee is implied.
        drop(file);
        self.result(Value::Unit, None)
    }
    fn write_parts(&mut self, path: &str, content: &[u8]) -> Outcome<Value> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        if path.is_empty() || path.len() > 4096 {
            return self
                .operation_error("invalid_path", "The path is empty or exceeds 4096 bytes.");
        }
        let mut staged = None;
        for _ in 0..128 {
            let temporary = format!(
                "{path}.kelorin.{}.{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(&temporary) {
                Ok(file) => {
                    staged = Some((temporary, file));
                    break;
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return self.file_error(e),
            }
        }
        let (temporary, mut file) = match staged {
            Some(value) => value,
            None => return self.operation_error("io_error", "Cannot reserve temporary output."),
        };
        let result = file.write_all(content).and_then(|_| file.sync_all());
        drop(file);
        let result = result.and_then(|_| fs::hard_link(&temporary, path));
        let cleanup = fs::remove_file(&temporary);
        if let Err(error) = result {
            return self.file_error(error);
        }
        if cleanup.is_err() {
            return self.operation_error(
                "cleanup_failed",
                "The destination was published, but its temporary link could not be removed.",
            );
        }
        self.result(Value::Unit, None)
    }

    fn allocate_socket(&mut self, socket: HostSocket) -> Outcome<Value> {
        self.charge(SOCKET_CHARGE)?;
        let slot = self.free_sockets.pop().unwrap_or(self.sockets.len());
        if slot == self.sockets.len() {
            self.sockets.push(SocketSlot::default());
        }
        let entry = &mut self.sockets[slot];
        entry.socket = Some(socket);
        entry.nonblocking = false;
        Ok(Value::Int(i64::from(entry.generation) << 32 | slot as i64))
    }

    // Find the slot of an open socket, or explain why there is none.

    pub(crate) fn socket_slot(&self, handle: i64) -> Result<usize, &'static str> {
        const INVALID: &str = "The TCP handle is not valid.";
        let slot = (handle & i64::from(u32::MAX)) as usize;
        let entry = self.sockets.get(slot).ok_or(INVALID)?;
        let generation = i64::from(entry.generation);
        if handle < 0 || handle >> 32 > generation {
            return Err(INVALID);
        }
        if handle >> 32 < generation || entry.socket.is_none() {
            return Err("The TCP handle is closed.");
        }
        Ok(slot)
    }

    pub(crate) fn socket(&self, handle: i64) -> Result<&HostSocket, &'static str> {
        let slot = self.socket_slot(handle)?;
        let socket = self.sockets[slot].socket.as_ref();
        socket.ok_or("The TCP handle is closed.")
    }

    // Once tasks are in use, an operation that would block suspends its task.

    fn prepare_socket(&mut self, handle: i64) -> Result<&mut HostSocket, &'static str> {
        let slot = self.socket_slot(handle)?;
        let tasks = self.tasks.active();
        let entry = &mut self.sockets[slot];
        let socket = entry.socket.as_mut().ok_or("The TCP handle is closed.")?;
        if tasks && !entry.nonblocking {
            // A failure here appears in the operation that follows.
            entry.nonblocking = match socket {
                HostSocket::Stream(stream) => stream.set_nonblocking(true),
                HostSocket::Listener(listener) => listener.set_nonblocking(true),
            }
            .is_ok();
        }
        Ok(socket)
    }

    // Find the slot of a connection whose data must pass through TLS.

    fn encrypted(&mut self, operation: &Operation) -> Option<usize> {
        if let Operation::Accept { .. } = operation {
            return None;
        }
        let handle = operation.handle()?;
        let slot = self.socket_slot(handle).ok()?;
        if matches!(self.sockets[slot].layer, Layer::Plain | Layer::Identity(_)) {
            return None;
        }
        self.prepare_socket(handle).ok()?;
        Some(slot)
    }

    fn accepted_socket(&mut self, listener: i64, stream: TcpStream) -> Outcome<Value> {
        let slot = self.socket_slot(listener).map_err(|m| self.error(m))?;
        let layer = self.sockets[slot].layer.accepted();
        let value = self.allocate_socket(HostSocket::Stream(stream))?;
        if let Value::Int(handle) = value {
            self.sockets[(handle & i64::from(u32::MAX)) as usize].layer = layer;
        }
        Ok(value)
    }

    fn close_socket(&mut self, handle: i64) -> Outcome<Value> {
        let slot = match self.socket_slot(handle) {
            Ok(slot) => slot,
            Err(message) => return self.operation_error("invalid_handle", message),
        };
        self.tasks.socket_closed(handle);
        let entry = &mut self.sockets[slot];
        entry.layer = Layer::Plain;
        entry.socket = None;
        entry.generation += 1;
        // Handles must stay positive, so an exhausted slot is not used again.
        if entry.generation < i32::MAX as u32 {
            self.free_sockets.push(slot);
        }
        self.budget.release(SOCKET_CHARGE);
        self.result(Value::Unit, None)
    }

    /// Try an operation on standard input or a socket. Nothing is returned when
    /// it would have to wait, which happens only once tasks are in use.
    pub(crate) fn perform(&mut self, operation: &mut Operation) -> Outcome<Option<Value>> {
        self.tasks.write = matches!(operation, Operation::Write { .. } | Operation::Connect(_));
        if let Some(slot) = self.encrypted(operation) {
            return self.perform_tls(slot, operation);
        }
        let finished = match operation {
            Operation::Input { max } => return self.read_input(*max),
            Operation::Connect(connect) if self.tasks.active() => {
                return self.advance_connect(connect);
            }
            Operation::Connect(connect) => match TcpStream::connect(&connect.address) {
                Ok(stream) => Ok(self.allocate_socket(HostSocket::Stream(stream))?),
                Err(error) => Err(error),
            },
            Operation::Accept { handle } => {
                let accepted = match self.prepare_socket(*handle) {
                    Ok(HostSocket::Listener(listener)) => listener.accept(),
                    Ok(HostSocket::Stream(_)) => {
                        return self.invalid_handle("tcp_accept requires a listener handle.");
                    }
                    Err(message) => return self.invalid_handle(message),
                };
                match accepted {
                    Ok((stream, _)) => Ok(self.accepted_socket(*handle, stream)?),
                    Err(error) => Err(error),
                }
            }
            Operation::Read { handle, max } => {
                let mut buffer = vec![0u8; *max];
                let read = match self.prepare_socket(*handle) {
                    Ok(HostSocket::Stream(stream)) => stream.read(&mut buffer),
                    Ok(HostSocket::Listener(_)) => {
                        return self.invalid_handle("tcp_read requires a connected stream handle.");
                    }
                    Err(message) => return self.invalid_handle(message),
                };
                match read {
                    Ok(count) => {
                        buffer.truncate(count);
                        Ok(self.bytes_value(buffer)?)
                    }
                    Err(error) => Err(error),
                }
            }
            Operation::Write {
                handle, data, sent, ..
            } => match self.prepare_socket(*handle) {
                Ok(HostSocket::Stream(stream)) => {
                    write_remaining(stream, data, sent).map(|()| Value::Unit)
                }
                Ok(HostSocket::Listener(_)) => {
                    return self.invalid_handle("tcp_write requires a connected stream handle.");
                }
                Err(message) => return self.invalid_handle(message),
            },
            Operation::Handshake { handle } | Operation::Finish { handle } => {
                return match self.socket_slot(*handle) {
                    Err(message) => self.invalid_handle(message),
                    Ok(_) => Err(self.error("a TLS operation lost its connection")),
                };
            }
            _ => return Err(self.error("this operation does not use the host")),
        };
        match finished {
            Ok(value) => self.result(value, None).map(Some),
            Err(error) if error.kind() == ErrorKind::WouldBlock && self.tasks.active() => Ok(None),
            Err(error) => self.socket_error(error).map(Some),
        }
    }

    fn invalid_handle(&mut self, message: &str) -> Outcome<Option<Value>> {
        self.operation_error("invalid_handle", message).map(Some)
    }

    // Try each address in turn and report the failure of the last one.

    fn advance_connect(&mut self, connect: &mut Connect) -> Outcome<Option<Value>> {
        let mut failure = Error::from(ErrorKind::InvalidInput);
        if let Some(stream) = connect.stream.take() {
            match stream.take_error() {
                Ok(None) => {
                    let handle = self.allocate_socket(HostSocket::Stream(stream))?;
                    return self.result(handle, None).map(Some);
                }
                Ok(Some(error)) | Err(error) => failure = error,
            }
        }
        if connect.remaining.is_none() {
            match connect.address.to_socket_addrs() {
                Ok(addresses) => connect.remaining = Some(addresses),
                Err(error) => return self.socket_error(error).map(Some),
            }
        }
        for address in connect.remaining.iter_mut().flatten() {
            match host_wait::start_connect(&address) {
                Ok(stream) => {
                    connect.stream = Some(stream);
                    return Ok(None);
                }
                Err(error) => failure = error,
            }
        }
        self.socket_error(failure).map(Some)
    }

    fn read_input(&mut self, max: usize) -> Outcome<Option<Value>> {
        if self.tasks.active() && self.input_ahead == 0 {
            let mut watch = [Watch::input()];
            if host_wait::wait(&mut watch, 0).is_ok() && !watch[0].ready(false) {
                return Ok(None);
            }
        }
        let mut input = io::stdin().lock();
        // Large reads bypass the buffer of the host library.
        let read = if self.input_ahead == 0 && max >= INPUT_BUFFER {
            let mut buffer = vec![0u8; max];
            input.read(&mut buffer).map(|count| {
                buffer.truncate(count);
                buffer
            })
        } else {
            let read = input.fill_buf().map(|data| {
                let count = data.len().min(max);
                self.input_ahead = data.len() - count;
                data[..count].to_vec()
            });
            if let Ok(data) = &read {
                input.consume(data.len());
            }
            read
        };
        drop(input);
        let Ok(buffer) = read else {
            return self
                .operation_error("io_error", "stdin could not be read.")
                .map(Some);
        };
        let value = self.bytes_value(buffer)?;
        self.result(value, None).map(Some)
    }

    pub(crate) fn socket_error(&mut self, e: Error) -> Outcome<Value> {
        let (code, message) = match e.kind() {
            ErrorKind::ConnectionRefused => {
                ("connection_refused", "The TCP connection was refused.")
            }
            ErrorKind::TimedOut => ("timed_out", "The TCP operation timed out."),
            ErrorKind::AddrInUse => ("address_in_use", "The TCP address is already in use."),
            ErrorKind::PermissionDenied => ("permission_denied", "The operation is not permitted."),
            ErrorKind::WouldBlock => ("would_block", "The TCP operation would block."),
            _ => ("io_error", "The network operation could not be completed."),
        };
        self.operation_error(code, message)
    }

    fn host_call(&mut self, id: usize, args: &[Value]) -> Outcome<Value> {
        match id {
            35 => {
                let name = self.require_text(&args[0], "environment name must be text")?;
                if name.is_empty() || name.len() > 4096 || name.contains('\0') {
                    return self.operation_error(
                        "invalid_name",
                        "The environment name is empty, contains NUL, or exceeds 4096 bytes.",
                    );
                }
                match env::var(&*name) {
                    Ok(value) => {
                        if value.len() > self.text_limit {
                            return self.operation_error(
                                "too_large",
                                "The environment value exceeds the text size limit.",
                            );
                        }
                        let text = self.text(value)?;
                        self.result(text, None)
                    }
                    Err(env::VarError::NotPresent) => self
                        .operation_error("not_found", "The environment variable does not exist."),
                    Err(env::VarError::NotUnicode(_)) => self.operation_error(
                        "invalid_utf8",
                        "The environment value is not valid Unicode text.",
                    ),
                }
            }
            36 => {
                let max = self.require_integer(&args[0], "stdin read size must be an integer")?;
                if max < 0 || max > HOST_READ_LIMIT as i64 {
                    return Err(self.error(format!(
                        "stdin read size must be from 0 through {HOST_READ_LIMIT}"
                    )));
                }
                self.operate(Operation::Input { max: max as usize })
            }
            37 | 38 => {
                let bytes = if let Value::Bytes(b) = &args[0] {
                    b.clone()
                } else {
                    return Err(self.error("stdio write requires bytes"));
                };
                let failed = if id == 37 {
                    let mut out = io::stdout().lock();
                    out.write_all(&bytes).and_then(|_| out.flush()).is_err()
                } else {
                    let mut err = io::stderr().lock();
                    err.write_all(&bytes).and_then(|_| err.flush()).is_err()
                };
                if failed {
                    return self.operation_error("io_error", "stdio write could not be completed.");
                }
                self.result(Value::Unit, None)
            }
            39 => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or(Duration::from_secs(0));
                Ok(Value::Int(now.as_millis() as i64))
            }
            40 => {
                let ms = self.require_integer(&args[0], "sleep duration must be an integer")?;
                if ms < 0 {
                    return self.operation_error(
                        "invalid_duration",
                        "Sleep duration must not be negative.",
                    );
                }
                if ms > 86_400_000 {
                    return self.operation_error(
                        "invalid_duration",
                        "Sleep duration exceeds 86400000 milliseconds.",
                    );
                }
                if self.tasks.active() {
                    return self.sleep_task(ms);
                }
                thread::sleep(Duration::from_millis(ms as u64));
                self.result(Value::Unit, None)
            }
            41 => {
                let host = self.require_text(&args[0], "tcp host must be text")?;
                let port = self.require_integer(&args[1], "tcp port must be an integer")?;
                if host.is_empty() || host.len() > 4096 || host.contains('\0') {
                    return self.operation_error(
                        "invalid_address",
                        "The TCP host is empty, contains NUL, or exceeds 4096 bytes.",
                    );
                }
                if !(0..=65535).contains(&port) {
                    return self.operation_error(
                        "invalid_address",
                        "The TCP port must be from 0 through 65535.",
                    );
                }
                self.operate(Operation::Connect(Connect {
                    address: format!("{host}:{port}"),
                    remaining: None,
                    stream: None,
                }))
            }
            42 => {
                let port = self.require_integer(&args[0], "tcp listen port must be an integer")?;
                if !(0..=65535).contains(&port) {
                    return self.operation_error(
                        "invalid_address",
                        "The TCP port must be from 0 through 65535.",
                    );
                }
                match TcpListener::bind(("0.0.0.0", port as u16)) {
                    Ok(listener) => {
                        let handle = self.allocate_socket(HostSocket::Listener(listener))?;
                        self.result(handle, None)
                    }
                    Err(e) => self.socket_error(e),
                }
            }
            43 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                self.operate(Operation::Accept { handle })
            }
            44 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                let max = self.require_integer(&args[1], "tcp read size must be an integer")?;
                if max < 0 || max > HOST_READ_LIMIT as i64 {
                    return Err(self.error(format!(
                        "tcp read size must be from 0 through {HOST_READ_LIMIT}"
                    )));
                }
                let max = max as usize;
                self.operate(Operation::Read { handle, max })
            }
            45 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                let Value::Bytes(data) = &args[1] else {
                    return Err(self.error("tcp_write requires bytes"));
                };
                let data = data.clone();
                self.operate(Operation::Write {
                    handle,
                    data,
                    sent: 0,
                    pending: false,
                })
            }
            46 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                self.close_socket(handle)
            }
            _ => Err(self.error("unknown host builtin")),
        }
    }

    pub fn system_call(&mut self, id: usize, args: &[Value]) -> Outcome<Value> {
        if id >= 35 {
            return self.host_call(id, args);
        }
        if id == 34 {
            let path = self.require_text(&args[0], "path must be text")?;
            if path.is_empty() || path.len() > 4096 {
                return self
                    .operation_error("invalid_path", "The path is empty or exceeds 4096 bytes.");
            }
            return match fs::canonicalize(&*path) {
                Ok(path) => match path.to_str() {
                    Some(text) if text.len() <= 4096 => {
                        let value = self.text(text)?;
                        self.result(value, None)
                    }
                    _ => self.operation_error(
                        "invalid_path",
                        "The resolved path exceeds its encoding or size limit.",
                    ),
                },
                Err(e) => self.file_error(e),
            };
        }
        if id == 33 {
            let path = self.require_text(&args[0], "file path must be text")?;
            let parts = if let Value::List(id) = args[1] {
                self.lists[id].clone()
            } else {
                return Err(self.error("file_write_parts requires a list"));
            };
            let mut total = 0usize;
            for part in &parts {
                let text = self.require_text(part, "file parts must be text")?;
                total = total
                    .checked_add(text.len())
                    .filter(|n| *n <= APPLICATION_TEXT_LIMIT)
                    .ok_or_else(|| {
                        self.error(format!("file parts exceed {APPLICATION_TEXT_LIMIT} bytes"))
                    })?;
            }
            self.charge(total)?;
            let mut content = Vec::with_capacity(total);
            for part in &parts {
                if let Value::Text(text, _) = part {
                    content.extend_from_slice(text.as_bytes());
                }
            }
            return self.write_parts(&path, &content);
        }
        if id == 32 {
            let arguments = self.arguments.clone();
            let mut values = Vec::new();
            for argument in arguments {
                values.push(self.text(argument)?);
            }
            return self.list(values);
        }
        if id == 17 {
            return self.result(args[0].clone(), None);
        }
        if id == 18 {
            let code = self.require_text(&args[0], "error code must be text")?;
            let message = self.require_text(&args[1], "error message must be text")?;
            if code.is_empty() {
                return Err(self.error("error code must not be empty"));
            }
            return self.result(Value::Unit, Some((code, message)));
        }
        if id <= 22 {
            let r = if let Value::Result(i) = args[0] {
                &self.results[i]
            } else {
                return Err(self.error("result operation requires a result"));
            };
            return match id {
                19 => Ok(Value::Bool(r.error.is_none())),
                20 => {
                    if r.error.is_none() {
                        Ok(r.value.clone())
                    } else {
                        Err(self.error("cannot read a success value from an error result"))
                    }
                }
                _ => {
                    if let Some((code, message)) = &r.error {
                        Ok(Value::text(if id == 21 {
                            code.clone()
                        } else {
                            message.clone()
                        }))
                    } else {
                        Err(self.error("cannot read error details from a success result"))
                    }
                }
            };
        }
        if id == 23 {
            let list = if let Value::List(i) = args[0] {
                i
            } else {
                return Err(self.error("bytes requires a list of integers"));
            };
            let mut data = Vec::with_capacity(self.lists[list].len());
            for v in &self.lists[list] {
                if let Value::Int(n) = v {
                    if (0..=255).contains(n) {
                        data.push(*n as u8);
                        continue;
                    }
                }
                return Err(self.error("byte values must be integers from 0 through 255"));
            }
            return self.bytes_value(data);
        }
        if id == 24 {
            let text = self.require_text(&args[0], "bytes_from_text requires text")?;
            return self.bytes_value(text.as_bytes().to_vec());
        }
        if id <= 27 {
            let bytes = if let Value::Bytes(b) = &args[0] {
                b.clone()
            } else {
                return Err(self.error("byte operation requires bytes"));
            };
            if id == 25 {
                if bytes.len() > self.text_limit {
                    return self
                        .operation_error("too_large", "Decoded text exceeds the text size limit.");
                }
                if !valid_text(&bytes) {
                    return self.operation_error(
                        "invalid_utf8",
                        "Text must be valid UTF-8 without NUL bytes.",
                    );
                }
                let text = std::str::from_utf8(&bytes).map_err(|_| self.error("invalid text"))?;
                let v = self.text(text)?;
                return self.result(v, None);
            }
            if id == 26 {
                if bytes.len() > self.collection_limit {
                    return Err(self.error("collection size limit exceeded"));
                }
                return self.list(bytes.iter().map(|b| Value::Int(*b as i64)).collect());
            }
            let (start, end) = self.bounds(
                &args[1],
                &args[2],
                bytes.len(),
                "byte slice bounds must be integers",
                "byte slice bounds out of range",
            )?;
            return self.bytes_value(bytes[start..end].to_vec());
        }
        let path = self.require_text(&args[0], "file path must be text")?;
        if id == 28 || id == 29 {
            return self.read_file(&path, id == 29);
        }
        if id == 30 {
            let bytes = if let Value::Bytes(b) = &args[1] {
                b.clone()
            } else {
                return Err(self.error("file_write_bytes requires bytes"));
            };
            return self.write_file(&path, &bytes);
        }
        let text = self.require_text(&args[1], "file_write_text requires text")?;
        self.write_file(&path, text.as_bytes())
    }
}
