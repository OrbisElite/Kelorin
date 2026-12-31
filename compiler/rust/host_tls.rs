//! ==========================================================================
//! KELORIN / Host TLS libraries
//!
//! File     : compiler/rust/host_tls.rs
//! Purpose  : Load the TLS library of the host and wrap its sessions, keys,
//!            and trust decisions in values that release themselves.
//! Contract : All unsafe code for TLS is here. The library is loaded on first
//!            use. Any failure to check a certificate rejects it.
//! Maintain : Decisions, order, and outcomes match native_tls.kn; docs/tls.md
//!            explains them.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================
// Foreign functions need raw pointers. Three rules make each call sound:
// functions are called only through a table that resolved every name with its
// documented signature; each pointer comes from a live local value or from an
// owner in this file that releases it once; and all of it stays on one thread,
// because no type here is Send.
#![allow(unsafe_code)]

/// Why a session or its material was refused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fault {
    Untrusted,
    Expired,
    WrongHost,
    Certificate,
    Protocol,
    Truncated,
    Network,
    Unavailable,
    Identity,
    Trust,
}

/// What one attempt of an operation achieved.
pub(crate) enum Step {
    Done(usize),
    End,
    Wait { write: bool },
    Failed(Fault),
}

#[cfg(not(unix))]
pub(crate) use other::*;
#[cfg(unix)]
pub(crate) use unix::*;

#[cfg(unix)]
mod unix {
    use super::{Fault, Step};
    use std::{
        cell::Cell,
        env,
        ffi::{c_void, CStr, CString},
        net::{IpAddr, TcpStream},
        os::{
            fd::AsRawFd,
            raw::{c_char, c_int, c_long, c_uint, c_ulong},
        },
        path::Path,
        ptr,
        rc::Rc,
        sync::OnceLock,
    };

    type Pointer = *mut c_void;
    type Verify = extern "C" fn(Pointer, Pointer) -> c_int;

    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> Pointer;
        fn dlsym(library: Pointer, name: *const c_char) -> Pointer;
        #[cfg_attr(target_vendor = "apple", link_name = "__error")]
        #[cfg_attr(
            all(unix, not(target_vendor = "apple")),
            link_name = "__errno_location"
        )]
        fn error_number() -> *mut c_int;
    }

    // Resolve a table of functions completely, or not at all.
    macro_rules! table {
        ($name:ident { $($function:ident($($argument:ty),*) $(-> $result:ty)?;)* }) => {
            // Only the framework needs some of them to decide about trust.
            #[allow(non_snake_case)]
            #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
            struct $name { $($function: unsafe extern "C" fn($($argument),*) $(-> $result)?,)* }
            impl $name {
                fn find(library: Pointer) -> Option<Self> {
                    Some(Self { $($function: {
                        let name = concat!(stringify!($function), "\0");
                        // SAFETY: the name ends with NUL, and the library stays loaded.
                        let address = unsafe { dlsym(library, name.as_ptr().cast()) };
                        if address.is_null() {
                            return None;
                        }
                        // SAFETY: the host documents this signature for the name.
                        unsafe {
                            std::mem::transmute::<
                                Pointer,
                                unsafe extern "C" fn($($argument),*) $(-> $result)?,
                            >(address)
                        }
                    },)* })
                }
            }
        };
    }

    table! { Library {
        TLS_client_method() -> Pointer;
        TLS_server_method() -> Pointer;
        SSL_CTX_new(Pointer) -> Pointer;
        SSL_CTX_free(Pointer);
        SSL_CTX_ctrl(Pointer, c_int, c_long, Pointer) -> c_long;
        SSL_CTX_set_options(Pointer, c_ulong) -> c_ulong;
        SSL_CTX_get_security_level(Pointer) -> c_int;
        SSL_CTX_set_security_level(Pointer, c_int);
        SSL_CTX_set_num_tickets(Pointer, usize) -> c_int;
        SSL_CTX_set_verify(Pointer, c_int, Pointer);
        SSL_CTX_set_cert_verify_callback(Pointer, Verify, Pointer);
        SSL_CTX_set_default_verify_paths(Pointer) -> c_int;
        SSL_CTX_get_cert_store(Pointer) -> Pointer;
        SSL_CTX_use_certificate(Pointer, Pointer) -> c_int;
        SSL_CTX_use_PrivateKey(Pointer, Pointer) -> c_int;
        SSL_CTX_check_private_key(Pointer) -> c_int;
        SSL_new(Pointer) -> Pointer;
        SSL_free(Pointer);
        SSL_ctrl(Pointer, c_int, c_long, Pointer) -> c_long;
        SSL_set_fd(Pointer, c_int) -> c_int;
        SSL_set_connect_state(Pointer);
        SSL_set_accept_state(Pointer);
        SSL_set_ex_data(Pointer, c_int, Pointer) -> c_int;
        SSL_get_ex_data(Pointer, c_int) -> Pointer;
        SSL_get_ex_data_X509_STORE_CTX_idx() -> c_int;
        SSL_get0_param(Pointer) -> Pointer;
        SSL_do_handshake(Pointer) -> c_int;
        SSL_read(Pointer, Pointer, c_int) -> c_int;
        SSL_write(Pointer, *const c_void, c_int) -> c_int;
        SSL_shutdown(Pointer) -> c_int;
        SSL_get_error(Pointer, c_int) -> c_int;
        SSL_get_version(Pointer) -> *const c_char;
        SSL_get_verify_result(Pointer) -> c_long;
        SSL_get_peer_cert_chain(Pointer) -> Pointer;
        ERR_clear_error();
        ERR_peek_error() -> c_ulong;
        ERR_peek_last_error() -> c_ulong;
        BIO_new_mem_buf(*const c_void, c_int) -> Pointer;
        BIO_free(Pointer) -> c_int;
        PEM_read_bio_X509(Pointer, Pointer, Pointer, Pointer) -> Pointer;
        PEM_read_bio_PrivateKey(Pointer, Pointer, Pointer, Pointer) -> Pointer;
        EVP_PKEY_free(Pointer);
        X509_free(Pointer);
        X509_STORE_add_cert(Pointer, Pointer) -> c_int;
        X509_STORE_set_flags(Pointer, c_ulong) -> c_int;
        X509_STORE_CTX_get_ex_data(Pointer, c_int) -> Pointer;
        X509_STORE_CTX_get0_cert(Pointer) -> Pointer;
        X509_STORE_CTX_get0_untrusted(Pointer) -> Pointer;
        X509_STORE_CTX_set_error(Pointer, c_int);
        X509_VERIFY_PARAM_set1_host(Pointer, *const c_char, usize) -> c_int;
        X509_VERIFY_PARAM_set1_ip_asc(Pointer, *const c_char) -> c_int;
        X509_VERIFY_PARAM_set_hostflags(Pointer, c_uint);
        OPENSSL_sk_num(Pointer) -> c_int;
        OPENSSL_sk_value(Pointer, c_int) -> Pointer;
        i2d_X509(Pointer, *mut *mut u8) -> c_int;
    } }

    const SET_MODE: c_int = 33;
    const SET_SESSION_CACHE: c_int = 44;
    const SET_SERVER_NAME: c_int = 55;
    const ADD_CHAIN_CERTIFICATE: c_int = 89;
    const SET_MINIMUM_VERSION: c_int = 123;
    const TLS_1_2: c_long = 0x0303;
    // Partial writes, buffers that move, retries, and buffers released when idle.
    const MODES: c_long = 1 | 2 | 4 | 16;
    // No tickets, no compression, no renegotiation.
    const OPTIONS: c_ulong = 1 << 14 | 1 << 17 | 1 << 30;
    const PREFER_SERVER_ORDER: c_ulong = 1 << 22;
    const VERIFY_PEER: c_int = 1;
    const SECURITY_LEVEL: c_int = 2;
    const PARTIAL_CHAIN: c_ulong = 0x80000;
    // Ignore common names, and wildcards that cover only a part of a label.
    const HOST_FLAGS: c_uint = 0x20 | 0x4;
    #[cfg(target_os = "macos")]
    const VERIFICATION_FAILED: c_int = 50;
    const NO_START_LINE: c_ulong = 108;
    const UNEXPECTED_END: c_ulong = 294;

    struct Host {
        library: Option<Library>,
        #[cfg(target_os = "macos")]
        framework: framework::Table,
    }

    // On macOS the system decides about trust. A build with this setting checks
    // chains as on Linux, so that tests can cover that path here as well.
    #[allow(unexpected_cfgs)]
    const SYSTEM_TRUST: bool = cfg!(target_os = "macos") && !cfg!(kelorin_library_trust);

    fn host() -> Option<&'static Host> {
        static HOST: OnceLock<Option<Host>> = OnceLock::new();
        HOST.get_or_init(|| {
            let choice = env::var_os("KELORIN_TLS_LIBRARY").unwrap_or_default();
            let library = match choice.to_str()? {
                "none" => return None,
                "" => automatic(),
                "system" if cfg!(target_os = "macos") => None,
                "system" => automatic(),
                directory if directory.starts_with('/') => Some(in_directory(directory)?),
                _ => return None,
            };
            #[cfg(target_os = "macos")]
            return Some(Host {
                library,
                framework: framework::Table::load()?,
            });
            #[cfg(not(target_os = "macos"))]
            Some(Host {
                library: Some(library?),
            })
        })
        .as_ref()
    }

    fn open(path: &str) -> Option<Pointer> {
        let path = CString::new(path).ok()?;
        // SAFETY: the path ends with NUL. Mode 2 resolves every symbol now.
        let library = unsafe { dlopen(path.as_ptr(), 2) };
        (!library.is_null()).then_some(library)
    }

    // A bare name would search the current directory on macOS, so every path
    // there is absolute. Elsewhere the loader searches only its own directories.
    fn automatic() -> Option<Library> {
        if cfg!(target_os = "macos") {
            let directories = [
                "/usr/local/opt/openssl@3/lib",
                "/opt/homebrew/opt/openssl@3/lib",
                "/opt/local/libexec/openssl3/lib",
                "/usr/local/opt/openssl@1.1/lib",
                "/opt/homebrew/opt/openssl@1.1/lib",
                "/opt/local/libexec/openssl11/lib",
            ];
            return directories.iter().find_map(|path| in_directory(path));
        }
        let names = ["libssl.so.3", "libssl.so.1.1"];
        names
            .iter()
            .find_map(|name| open(name).and_then(Library::find))
    }

    fn in_directory(directory: &str) -> Option<Library> {
        let names = if cfg!(target_os = "macos") {
            ["libssl.3.dylib", "libssl.1.1.dylib"]
        } else {
            ["libssl.so.3", "libssl.so.1.1"]
        };
        names.iter().find_map(|name| {
            let path = format!("{directory}/{name}");
            if !Path::new(&path).exists() {
                return None;
            }
            open(&path).and_then(Library::find)
        })
    }

    /// Settings shared by sessions: a server identity or a set of authorities.
    pub(crate) struct Context {
        host: &'static Host,
        // Null when the system framework speaks the protocol.
        settings: Pointer,
        #[cfg(target_os = "macos")]
        anchors: Option<framework::Owned>,
    }

    impl Drop for Context {
        fn drop(&mut self) {
            if let (Some(library), false) = (&self.host.library, self.settings.is_null()) {
                // SAFETY: this value owns one reference; sessions own theirs.
                unsafe { (library.SSL_CTX_free)(self.settings) };
            }
        }
    }

    impl Context {
        fn new(host: &'static Host, server: bool) -> Result<Self, Fault> {
            let mut context = Self {
                host,
                settings: ptr::null_mut(),
                #[cfg(target_os = "macos")]
                anchors: None,
            };
            let Some(library) = &host.library else {
                return if server {
                    Err(Fault::Unavailable)
                } else {
                    Ok(context)
                };
            };
            // SAFETY: the new settings belong to this value, and are only used
            // when they exist. The other arguments are plain numbers.
            unsafe {
                let method = if server {
                    (library.TLS_server_method)()
                } else {
                    (library.TLS_client_method)()
                };
                context.settings = (library.SSL_CTX_new)(method);
                let settings = context.settings;
                if settings.is_null()
                    || (library.SSL_CTX_ctrl)(
                        settings,
                        SET_MINIMUM_VERSION,
                        TLS_1_2,
                        ptr::null_mut(),
                    ) != 1
                {
                    return Err(Fault::Unavailable);
                }
                (library.SSL_CTX_ctrl)(settings, SET_MODE, MODES, ptr::null_mut());
                (library.SSL_CTX_ctrl)(settings, SET_SESSION_CACHE, 0, ptr::null_mut());
                (library.SSL_CTX_set_options)(settings, OPTIONS);
                if (library.SSL_CTX_get_security_level)(settings) < SECURITY_LEVEL {
                    (library.SSL_CTX_set_security_level)(settings, SECURITY_LEVEL);
                }
                if server {
                    (library.SSL_CTX_set_options)(settings, PREFER_SERVER_ORDER);
                    (library.SSL_CTX_set_num_tickets)(settings, 0);
                } else {
                    (library.SSL_CTX_set_verify)(settings, VERIFY_PEER, ptr::null_mut());
                }
            }
            Ok(context)
        }

        /// Trust the authorities of the host and those in this PEM text.
        pub(crate) fn client(trust: &str) -> Result<Self, Fault> {
            let host = host().ok_or(Fault::Unavailable)?;
            #[allow(unused_mut)]
            let mut context = Self::new(host, false)?;
            #[cfg(target_os = "macos")]
            if SYSTEM_TRUST {
                if !trust.is_empty() {
                    context.anchors = Some(host.framework.certificates(trust)?);
                }
                if let Some(library) = &host.library {
                    let verify = framework::verify;
                    // SAFETY: the function has the documented form and lives forever.
                    unsafe {
                        (library.SSL_CTX_set_cert_verify_callback)(
                            context.settings,
                            verify,
                            ptr::null_mut(),
                        );
                    }
                }
                return Ok(context);
            }
            context.trust_library_store(trust)?;
            Ok(context)
        }

        fn trust_library_store(&self, trust: &str) -> Result<(), Fault> {
            let library = self.host.library.as_ref().ok_or(Fault::Unavailable)?;
            // SAFETY: the store belongs to the settings, which exist here. It takes
            // its own reference to every certificate.
            unsafe {
                if (library.SSL_CTX_set_default_verify_paths)(self.settings) != 1 {
                    return Err(Fault::Unavailable);
                }
                if trust.is_empty() {
                    return Ok(());
                }
                let store = (library.SSL_CTX_get_cert_store)(self.settings);
                // An intermediate authority given on purpose is trusted as it is.
                (library.X509_STORE_set_flags)(store, PARTIAL_CHAIN);
                let certificates = library.certificates(trust).ok_or(Fault::Trust)?;
                for certificate in &certificates.items {
                    if (library.X509_STORE_add_cert)(store, *certificate) != 1 {
                        return Err(Fault::Trust);
                    }
                }
            }
            Ok(())
        }

        /// Use this PEM certificate chain and unencrypted PEM key as a server.
        pub(crate) fn server(chain: &str, key: &str) -> Result<Self, Fault> {
            let context = Self::new(host().ok_or(Fault::Unavailable)?, true)?;
            let library = context.host.library.as_ref().ok_or(Fault::Unavailable)?;
            let mut chain = library.certificates(chain).ok_or(Fault::Identity)?;
            let key = Memory::new(library, key).ok_or(Fault::Identity)?;
            // SAFETY: every pointer is owned here. The settings take their own
            // reference to the first certificate and to the key; each further
            // certificate moves into them and therefore leaves `chain`.
            unsafe {
                let settings = context.settings;
                let mut accepted = (library.SSL_CTX_use_certificate)(settings, chain.items[0]) == 1;
                while accepted && chain.items.len() > 1 {
                    let next = chain.items.remove(1);
                    accepted =
                        (library.SSL_CTX_ctrl)(settings, ADD_CHAIN_CERTIFICATE, 0, next) == 1;
                    if !accepted {
                        (library.X509_free)(next);
                    }
                }
                // An empty password makes an encrypted key fail instead of asking.
                let password: *const c_char = b"\0".as_ptr().cast();
                let key = (library.PEM_read_bio_PrivateKey)(
                    key.source,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    password as Pointer,
                );
                if !key.is_null() {
                    accepted = accepted && (library.SSL_CTX_use_PrivateKey)(settings, key) == 1;
                    (library.EVP_PKEY_free)(key);
                }
                if key.is_null() || !accepted || (library.SSL_CTX_check_private_key)(settings) != 1
                {
                    (library.ERR_clear_error)();
                    return Err(Fault::Identity);
                }
            }
            Ok(context)
        }
    }

    // Text that the library reads. It must not outlive the borrowed text.
    struct Memory<'a> {
        library: &'a Library,
        source: Pointer,
    }

    impl<'a> Memory<'a> {
        fn new(library: &'a Library, text: &'a str) -> Option<Self> {
            let length = c_int::try_from(text.len()).ok().filter(|size| *size > 0)?;
            // SAFETY: the text lives as long as this value and is only read.
            let source = unsafe { (library.BIO_new_mem_buf)(text.as_ptr().cast(), length) };
            (!source.is_null()).then(|| Self { library, source })
        }
    }

    impl Drop for Memory<'_> {
        fn drop(&mut self) {
            // SAFETY: this value is the only owner.
            unsafe { (self.library.BIO_free)(self.source) };
        }
    }

    struct Certificates<'a> {
        library: &'a Library,
        items: Vec<Pointer>,
    }

    impl Drop for Certificates<'_> {
        fn drop(&mut self) {
            for certificate in &self.items {
                // SAFETY: each entry holds one reference that belongs to the list.
                unsafe { (self.library.X509_free)(*certificate) };
            }
        }
    }

    impl Library {
        // Read at least one certificate. A damaged one makes the whole text fail.
        fn certificates(&self, text: &str) -> Option<Certificates<'_>> {
            let source = Memory::new(self, text)?;
            let mut found = Certificates {
                library: self,
                items: Vec::new(),
            };
            let none = ptr::null_mut();
            // SAFETY: the source is live, and null selects the documented defaults.
            unsafe {
                (self.ERR_clear_error)();
                loop {
                    let next = (self.PEM_read_bio_X509)(source.source, none, none, none);
                    if next.is_null() {
                        break;
                    }
                    found.items.push(next);
                }
                let reason = (self.ERR_peek_last_error)() & 0xfff;
                (self.ERR_clear_error)();
                (reason == NO_START_LINE && !found.items.is_empty()).then_some(found)
            }
        }
    }

    // What the callbacks of a session need. The library calls back while a session
    // method runs, so all access is shared and what changes is in cells.
    struct State {
        name: CString,
        context: Rc<Context>,
        // The trust decision was made, and what it found.
        verified: Cell<bool>,
        fault: Cell<Option<Fault>>,
        #[cfg(target_os = "macos")]
        descriptor: c_int,
        #[cfg(target_os = "macos")]
        waits_to_write: Cell<bool>,
        // The stream ended, which the framework reports like a network error.
        #[cfg(target_os = "macos")]
        cut: Cell<bool>,
        // Bytes the framework accepted but could not send yet.
        #[cfg(target_os = "macos")]
        queued: Cell<usize>,
    }

    /// One encrypted connection. The caller keeps its stream open for longer.
    pub(crate) struct Session {
        session: Pointer,
        state: *mut State,
        client: bool,
    }

    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: this value owns both. The library calls no callback here.
            unsafe {
                let state = Box::from_raw(self.state);
                if !self.session.is_null() {
                    match &state.context.host.library {
                        Some(library) => (library.SSL_free)(self.session),
                        #[cfg(target_os = "macos")]
                        None => state.context.host.framework.release(self.session),
                        #[cfg(not(target_os = "macos"))]
                        None => {}
                    }
                }
            }
        }
    }

    impl Session {
        /// Prepare a handshake. A name makes it that of a client.
        pub(crate) fn new(
            context: &Rc<Context>,
            stream: &TcpStream,
            name: Option<&str>,
        ) -> Result<Self, Fault> {
            let state = State {
                name: CString::new(name.unwrap_or_default()).map_err(|_| Fault::WrongHost)?,
                context: context.clone(),
                verified: Cell::new(false),
                fault: Cell::new(None),
                #[cfg(target_os = "macos")]
                descriptor: stream.as_raw_fd(),
                #[cfg(target_os = "macos")]
                waits_to_write: Cell::new(false),
                #[cfg(target_os = "macos")]
                cut: Cell::new(false),
                #[cfg(target_os = "macos")]
                queued: Cell::new(0),
            };
            let mut created = Self {
                session: ptr::null_mut(),
                state: Box::into_raw(Box::new(state)),
                client: name.is_some(),
            };
            let address = name.is_some_and(|name| name.parse::<IpAddr>().is_ok());
            let Some(library) = &context.host.library else {
                #[cfg(target_os = "macos")]
                {
                    let framework = &context.host.framework;
                    created.session = framework.session(created.state, address)?;
                    return Ok(created);
                }
                #[cfg(not(target_os = "macos"))]
                return Err(Fault::Unavailable);
            };
            // SAFETY: the settings are live, and the session takes a reference. The
            // state and its name live until the session has been released.
            unsafe {
                let session = (library.SSL_new)(context.settings);
                if session.is_null() {
                    return Err(Fault::Unavailable);
                }
                created.session = session;
                let mut ready = (library.SSL_set_fd)(session, stream.as_raw_fd()) == 1
                    && (library.SSL_set_ex_data)(session, 0, created.state.cast()) == 1;
                if !created.client {
                    (library.SSL_set_accept_state)(session);
                    return ready.then_some(created).ok_or(Fault::Unavailable);
                }
                (library.SSL_set_connect_state)(session);
                let name = created.state().name.as_ptr();
                let rules = (library.SSL_get0_param)(session);
                (library.X509_VERIFY_PARAM_set_hostflags)(rules, HOST_FLAGS);
                if address {
                    ready &= (library.X509_VERIFY_PARAM_set1_ip_asc)(rules, name) == 1;
                } else {
                    ready &= (library.SSL_ctrl)(session, SET_SERVER_NAME, 0, name as Pointer) == 1;
                    ready &= (library.X509_VERIFY_PARAM_set1_host)(rules, name, 0) == 1;
                }
                ready.then_some(created).ok_or(Fault::Unavailable)
            }
        }

        fn state(&self) -> &State {
            // SAFETY: the state lives as long as this value, and is only shared.
            unsafe { &*self.state }
        }

        pub(crate) fn handshake(&mut self) -> Step {
            let state = self.state();
            // SAFETY: the session is live, and belongs to this library.
            unsafe {
                let host = state.context.host;
                let Some(library) = &host.library else {
                    #[cfg(target_os = "macos")]
                    return host.framework.handshake(self.session, state);
                    #[cfg(not(target_os = "macos"))]
                    return Step::Failed(Fault::Unavailable);
                };
                library.prepare();
                let result = (library.SSL_do_handshake)(self.session);
                if result != 1 {
                    let step = library.explain(self.session, result);
                    return match (step, state.fault.get()) {
                        (Step::Failed(Fault::Protocol), Some(fault)) => Step::Failed(fault),
                        (Step::Failed(Fault::Protocol), None) if self.client => {
                            let code = (library.SSL_get_verify_result)(self.session);
                            Step::Failed(chain_fault(code).unwrap_or(Fault::Protocol))
                        }
                        (Step::End, _) => Step::Failed(Fault::Protocol),
                        (step, _) => step,
                    };
                }
                // The library has verified the peer. Do not rely on that alone.
                let checked = if SYSTEM_TRUST {
                    state.verified.get()
                } else {
                    (library.SSL_get_verify_result)(self.session) == 0
                };
                let chain = (library.SSL_get_peer_cert_chain)(self.session);
                if self.client && (!checked || chain.is_null()) {
                    return Step::Failed(Fault::Untrusted);
                }
                Step::Done(0)
            }
        }

        pub(crate) fn read(&mut self, buffer: &mut [u8]) -> Step {
            // SAFETY: as in `handshake`; the buffer is borrowed for the call.
            unsafe {
                let state = self.state();
                let host = state.context.host;
                let Some(library) = &host.library else {
                    #[cfg(target_os = "macos")]
                    return host.framework.read(self.session, state, buffer);
                    #[cfg(not(target_os = "macos"))]
                    return Step::Failed(Fault::Unavailable);
                };
                let length = c_int::try_from(buffer.len()).unwrap_or(c_int::MAX);
                library.prepare();
                let result = (library.SSL_read)(self.session, buffer.as_mut_ptr().cast(), length);
                if result > 0 {
                    return Step::Done(result as usize);
                }
                library.explain(self.session, result)
            }
        }

        /// Send a first part of the data. After `Wait`, pass the same data again.
        pub(crate) fn write(&mut self, data: &[u8]) -> Step {
            // SAFETY: as in `handshake`; the data is borrowed for the call.
            unsafe {
                let state = self.state();
                let host = state.context.host;
                let Some(library) = &host.library else {
                    #[cfg(target_os = "macos")]
                    return host.framework.write(self.session, state, data);
                    #[cfg(not(target_os = "macos"))]
                    return Step::Failed(Fault::Unavailable);
                };
                let length = c_int::try_from(data.len()).unwrap_or(c_int::MAX);
                library.prepare();
                let result = (library.SSL_write)(self.session, data.as_ptr().cast(), length);
                if result > 0 {
                    return Step::Done(result as usize);
                }
                library.explain(self.session, result)
            }
        }

        /// Announce the end without waiting for the peer to do the same.
        pub(crate) fn finish(&mut self) -> Step {
            // SAFETY: as in `handshake`.
            unsafe {
                let state = self.state();
                let host = state.context.host;
                let Some(library) = &host.library else {
                    #[cfg(target_os = "macos")]
                    return host.framework.finish(self.session, state);
                    #[cfg(not(target_os = "macos"))]
                    return Step::Failed(Fault::Unavailable);
                };
                library.prepare();
                let result = (library.SSL_shutdown)(self.session);
                if result >= 0 {
                    return Step::Done(0);
                }
                library.explain(self.session, result)
            }
        }

        /// The negotiated version. The framework supports only one.
        pub(crate) fn version(&self) -> String {
            // SAFETY: the session is live, and the library returns constant text.
            unsafe {
                match &self.state().context.host.library {
                    Some(library) => CStr::from_ptr((library.SSL_get_version)(self.session))
                        .to_string_lossy()
                        .into_owned(),
                    None => "TLSv1.2".into(),
                }
            }
        }
    }

    impl Library {
        // Errors of earlier calls would otherwise explain the next failure.
        unsafe fn prepare(&self) {
            (self.ERR_clear_error)();
            *error_number() = 0;
        }

        unsafe fn explain(&self, session: Pointer, result: c_int) -> Step {
            let number = *error_number();
            let reason = (self.ERR_peek_error)();
            match (self.SSL_get_error)(session, result) {
                2 => Step::Wait { write: false },
                3 => Step::Wait { write: true },
                6 => Step::End,
                5 if number == 0 => Step::Failed(Fault::Truncated),
                5 => Step::Failed(Fault::Network),
                1 if reason & 0xfff == UNEXPECTED_END => Step::Failed(Fault::Truncated),
                _ => Step::Failed(Fault::Protocol),
            }
        }
    }

    // Verification results of the library, by their documented numbers.
    fn chain_fault(code: c_long) -> Option<Fault> {
        Some(match code {
            0 => return None,
            9 | 10 => Fault::Expired,
            62 | 64 => Fault::WrongHost,
            2 | 18..=21 | 27 => Fault::Untrusted,
            _ => Fault::Certificate,
        })
    }

    #[cfg(target_os = "macos")]
    mod framework {
        use super::*;

        type Transfer = extern "C" fn(*mut c_void, *mut u8, *mut usize) -> i32;
        // The width of a cipher number differs between processors.
        #[cfg(target_arch = "aarch64")]
        type Cipher = u16;
        #[cfg(not(target_arch = "aarch64"))]
        type Cipher = u32;

        table! { Foundation {
            CFRelease(Pointer);
            CFGetTypeID(Pointer) -> usize;
            CFDataCreate(Pointer, *const u8, isize) -> Pointer;
            CFStringCreateWithBytes(Pointer, *const u8, isize, u32, u8) -> Pointer;
            CFArrayCreateMutable(Pointer, isize, Pointer) -> Pointer;
            CFArrayAppendValue(Pointer, Pointer);
            CFArrayGetCount(Pointer) -> isize;
            CFArrayGetValueAtIndex(Pointer, isize) -> Pointer;
            CFErrorGetCode(Pointer) -> isize;
        } }
        table! { Security {
            SecCertificateGetTypeID() -> usize;
            SecCertificateCreateWithData(Pointer, Pointer) -> Pointer;
            SecItemImport(Pointer, Pointer, *mut u32, *mut u32, u32, Pointer, Pointer, *mut Pointer) -> i32;
            SecPolicyCreateSSL(u8, Pointer) -> Pointer;
            SecTrustCreateWithCertificates(Pointer, Pointer, *mut Pointer) -> i32;
            SecTrustSetPolicies(Pointer, Pointer) -> i32;
            SecTrustSetNetworkFetchAllowed(Pointer, u8) -> i32;
            SecTrustSetAnchorCertificates(Pointer, Pointer) -> i32;
            SecTrustSetAnchorCertificatesOnly(Pointer, u8) -> i32;
            SecTrustEvaluateWithError(Pointer, *mut Pointer) -> bool;
            SSLCreateContext(Pointer, i32, i32) -> Pointer;
            SSLSetProtocolVersionMin(Pointer, i32) -> i32;
            SSLSetEnabledCiphers(Pointer, *const Cipher, usize) -> i32;
            SSLSetIOFuncs(Pointer, Transfer, Transfer) -> i32;
            SSLSetConnection(Pointer, Pointer) -> i32;
            SSLSetPeerDomainName(Pointer, *const c_char, usize) -> i32;
            SSLSetSessionOption(Pointer, i32, u8) -> i32;
            SSLHandshake(Pointer) -> i32;
            SSLCopyPeerTrust(Pointer, *mut Pointer) -> i32;
            SSLGetNegotiatedProtocolVersion(Pointer, *mut i32) -> i32;
            SSLRead(Pointer, *mut u8, usize, *mut usize) -> i32;
            SSLWrite(Pointer, *const u8, usize, *mut usize) -> i32;
            SSLClose(Pointer) -> i32;
        } }

        extern "C" {
            fn read(descriptor: c_int, data: *mut c_void, size: usize) -> isize;
            fn write(descriptor: c_int, data: *const c_void, size: usize) -> isize;
        }

        const PEM_SEQUENCE: u32 = 10;
        const CERTIFICATES: u32 = 4;
        const UTF8: u32 = 0x0800_0100;
        const BREAK_FOR_TRUST: i32 = 0;
        const PROTOCOL_1_2: i32 = 8;
        const WOULD_BLOCK: i32 = -9803;
        const CLOSED: i32 = -9805;
        const CLOSED_ABORT: i32 = -9806;
        const CLOSED_SILENTLY: i32 = -9816;
        const TRUST_NEEDED: i32 = -9841;
        const RECORD: usize = 16384;
        // The defaults of the framework without triple DES.
        const CIPHERS: [Cipher; 18] = [
            0xc02c, 0xc02b, 0xc030, 0xc02f, 0xc024, 0xc023, 0xc028, 0xc027, 0xc00a, 0xc009, 0xc014,
            0xc013, 0x009d, 0x009c, 0x003d, 0x003c, 0x0035, 0x002f,
        ];

        pub(super) struct Table {
            foundation: Foundation,
            security: Security,
            // The callbacks that let arrays keep and release their entries. It is
            // an address, so that the table may be shared.
            retain_entries: usize,
        }

        /// One reference to a framework object.
        pub(super) struct Owned {
            table: &'static Foundation,
            object: Pointer,
        }

        impl Drop for Owned {
            fn drop(&mut self) {
                // SAFETY: this value owns the reference.
                unsafe { (self.table.CFRelease)(self.object) };
            }
        }

        impl Table {
            pub(super) fn load() -> Option<Self> {
                let foundation =
                    open("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")?;
                let security = open("/System/Library/Frameworks/Security.framework/Security")?;
                let name = b"kCFTypeArrayCallBacks\0".as_ptr().cast();
                // SAFETY: the name ends with NUL, and the library stays loaded.
                let callbacks = unsafe { dlsym(foundation, name) };
                Some(Self {
                    foundation: Foundation::find(foundation)?,
                    security: Security::find(security)?,
                    retain_entries: (!callbacks.is_null()).then_some(callbacks as usize)?,
                })
            }

            fn own(&'static self, object: Pointer) -> Option<Owned> {
                let table = &self.foundation;
                (!object.is_null()).then(|| Owned { table, object })
            }

            fn data(&'static self, bytes: &[u8]) -> Option<Owned> {
                let length = bytes.len() as isize;
                // SAFETY: the call copies the borrowed bytes.
                self.own(unsafe {
                    (self.foundation.CFDataCreate)(ptr::null_mut(), bytes.as_ptr(), length)
                })
            }

            /// Read PEM certificates. Without a keychain, nothing is stored.
            pub(super) fn certificates(&'static self, text: &str) -> Result<Owned, Fault> {
                let data = self.data(text.as_bytes()).ok_or(Fault::Trust)?;
                let (mut format, mut kind) = (PEM_SEQUENCE, CERTIFICATES);
                let mut items = ptr::null_mut();
                let none = ptr::null_mut();
                // SAFETY: the data is live, and the results are local variables.
                let status = unsafe {
                    (self.security.SecItemImport)(
                        data.object,
                        none,
                        &mut format,
                        &mut kind,
                        0,
                        none,
                        none,
                        &mut items,
                    )
                };
                let items = self
                    .own(items)
                    .filter(|_| status == 0)
                    .ok_or(Fault::Trust)?;
                // SAFETY: the array is live, and the index stays below its count.
                unsafe {
                    let count = (self.foundation.CFArrayGetCount)(items.object);
                    let kind = (self.security.SecCertificateGetTypeID)();
                    let valid = (0..count).all(|index| {
                        let item = (self.foundation.CFArrayGetValueAtIndex)(items.object, index);
                        (self.foundation.CFGetTypeID)(item) == kind
                    });
                    (count > 0 && valid).then_some(items).ok_or(Fault::Trust)
                }
            }

            fn policy(&'static self, name: &CStr) -> Option<Owned> {
                let name = name.to_bytes();
                // SAFETY: the calls copy or keep what they need of live values.
                unsafe {
                    let name = self.own((self.foundation.CFStringCreateWithBytes)(
                        ptr::null_mut(),
                        name.as_ptr(),
                        name.len() as isize,
                        UTF8,
                        0,
                    ))?;
                    self.own((self.security.SecPolicyCreateSSL)(1, name.object))
                }
            }

            // Every step must succeed. A failure counts as a rejected certificate.
            fn decide(&'static self, trust: &Owned, anchors: Option<&Owned>) -> Option<Fault> {
                let security = &self.security;
                // SAFETY: all objects are live; the error belongs to this function.
                unsafe {
                    let mut ready = (security.SecTrustSetNetworkFetchAllowed)(trust.object, 0) == 0;
                    if let Some(anchors) = anchors {
                        ready &=
                            (security.SecTrustSetAnchorCertificates)(trust.object, anchors.object)
                                == 0;
                        ready &= (security.SecTrustSetAnchorCertificatesOnly)(trust.object, 0) == 0;
                    }
                    if !ready {
                        return Some(Fault::Certificate);
                    }
                    let mut error = ptr::null_mut();
                    let trusted = (security.SecTrustEvaluateWithError)(trust.object, &mut error);
                    let error = self.own(error);
                    if trusted {
                        return None;
                    }
                    let code = error.map_or(0, |e| (self.foundation.CFErrorGetCode)(e.object));
                    Some(match code {
                        -67818 | -67819 => Fault::Expired,
                        -67602 => Fault::WrongHost,
                        -67843 | -25318 => Fault::Untrusted,
                        _ => Fault::Certificate,
                    })
                }
            }

            pub(super) fn release(&self, session: Pointer) {
                // SAFETY: the caller owns the session and gives it up.
                unsafe { (self.foundation.CFRelease)(session) };
            }

            pub(super) fn session(
                &self,
                state: *mut State,
                address: bool,
            ) -> Result<Pointer, Fault> {
                let security = &self.security;
                // SAFETY: the new session is used only when it exists. The state
                // outlives it, and its callbacks have the documented form.
                unsafe {
                    let session = (security.SSLCreateContext)(ptr::null_mut(), 1, 0);
                    if session.is_null() {
                        return Err(Fault::Unavailable);
                    }
                    let mut ready = (security.SSLSetProtocolVersionMin)(session, PROTOCOL_1_2) == 0
                        && (security.SSLSetEnabledCiphers)(
                            session,
                            CIPHERS.as_ptr(),
                            CIPHERS.len(),
                        ) == 0
                        && (security.SSLSetIOFuncs)(session, receive, send) == 0
                        && (security.SSLSetConnection)(session, state.cast()) == 0
                        && (security.SSLSetSessionOption)(session, BREAK_FOR_TRUST, 1) == 0;
                    if !address {
                        let name = &(*state).name;
                        let length = name.as_bytes().len();
                        ready &=
                            (security.SSLSetPeerDomainName)(session, name.as_ptr(), length) == 0;
                    }
                    if !ready {
                        self.release(session);
                        return Err(Fault::Unavailable);
                    }
                    Ok(session)
                }
            }

            // The handshake stops for the trust decision, which happens exactly here.
            pub(super) unsafe fn handshake(&'static self, session: Pointer, state: &State) -> Step {
                loop {
                    match (self.security.SSLHandshake)(session) {
                        0 => break,
                        TRUST_NEEDED => {
                            let mut trust = ptr::null_mut();
                            let status = (self.security.SSLCopyPeerTrust)(session, &mut trust);
                            let trust = self.own(trust).filter(|_| status == 0);
                            let policy = self.policy(&state.name);
                            let (Some(trust), Some(policy)) = (trust, policy) else {
                                return Step::Failed(Fault::Certificate);
                            };
                            let set = self.security.SecTrustSetPolicies;
                            if set(trust.object, policy.object) != 0 {
                                return Step::Failed(Fault::Certificate);
                            }
                            let anchors = state.context.anchors.as_ref();
                            if let Some(fault) = self.decide(&trust, anchors) {
                                return Step::Failed(fault);
                            }
                            state.verified.set(true);
                        }
                        CLOSED => return Step::Failed(Fault::Protocol),
                        status => return explain(status, state),
                    }
                }
                let mut version = 0;
                (self.security.SSLGetNegotiatedProtocolVersion)(session, &mut version);
                if version != PROTOCOL_1_2 {
                    return Step::Failed(Fault::Protocol);
                }
                if !state.verified.get() {
                    return Step::Failed(Fault::Untrusted);
                }
                Step::Done(0)
            }

            pub(super) unsafe fn read(
                &self,
                session: Pointer,
                state: &State,
                buffer: &mut [u8],
            ) -> Step {
                let mut count = 0;
                let status =
                    (self.security.SSLRead)(session, buffer.as_mut_ptr(), buffer.len(), &mut count);
                // A failure after some data appears again in the next call.
                match status {
                    _ if count > 0 => Step::Done(count),
                    _ => explain(status, state),
                }
            }

            // A record that could not be sent stays in the session. Empty writes
            // send the rest of it, and only then does it count as written.
            pub(super) unsafe fn write(
                &self,
                session: Pointer,
                state: &State,
                data: &[u8],
            ) -> Step {
                let mut count = 0;
                let part = if state.queued.get() > 0 {
                    0
                } else {
                    data.len().min(RECORD)
                };
                let status = (self.security.SSLWrite)(session, data.as_ptr(), part, &mut count);
                if part > 0 {
                    state.queued.set(count);
                }
                if status == 0 {
                    return Step::Done(state.queued.take());
                }
                explain(status, state)
            }

            pub(super) unsafe fn finish(&self, session: Pointer, state: &State) -> Step {
                match (self.security.SSLClose)(session) {
                    0 => Step::Done(0),
                    status => explain(status, state),
                }
            }
        }

        fn explain(status: i32, state: &State) -> Step {
            match status {
                WOULD_BLOCK => Step::Wait {
                    write: state.waits_to_write.get(),
                },
                CLOSED => Step::End,
                CLOSED_SILENTLY => Step::Failed(Fault::Truncated),
                CLOSED_ABORT if state.cut.get() => Step::Failed(Fault::Truncated),
                CLOSED_ABORT => Step::Failed(Fault::Network),
                _ => Step::Failed(Fault::Protocol),
            }
        }

        // Move bytes until the request is complete, as the framework requires.
        unsafe fn transfer(
            state: *mut c_void,
            size: *mut usize,
            write: bool,
            mut attempt: impl FnMut(c_int, usize, usize) -> isize,
        ) -> i32 {
            let state = &*state.cast::<State>();
            let wanted = *size;
            let mut done = 0;
            let mut status = 0;
            while done < wanted && status == 0 {
                match attempt(state.descriptor, done, wanted - done) {
                    0 => {
                        state.cut.set(true);
                        status = CLOSED_SILENTLY;
                    }
                    count if count > 0 => done += count as usize,
                    _ => match std::io::Error::last_os_error().kind() {
                        std::io::ErrorKind::Interrupted => {}
                        std::io::ErrorKind::WouldBlock => {
                            state.waits_to_write.set(write);
                            status = WOULD_BLOCK;
                        }
                        _ => status = CLOSED_ABORT,
                    },
                }
            }
            *size = done;
            status
        }

        extern "C" fn receive(state: *mut c_void, data: *mut u8, size: *mut usize) -> i32 {
            // SAFETY: the framework passes the state of the session and a buffer of
            // the given size, and offsets stay below that size.
            unsafe {
                transfer(state, size, false, |descriptor, at, left| {
                    read(descriptor, data.add(at).cast(), left)
                })
            }
        }

        extern "C" fn send(state: *mut c_void, data: *mut u8, size: *mut usize) -> i32 {
            // SAFETY: as in `receive`; the data is only read.
            unsafe {
                transfer(state, size, true, |descriptor, at, left| {
                    write(descriptor, data.add(at).cast(), left)
                })
            }
        }

        /// Let the system decide about a chain that the library received.
        pub(super) extern "C" fn verify(store: Pointer, _: Pointer) -> c_int {
            // SAFETY: the library passes its live verification context, whose
            // session carries the state that `Session::new` attached to it.
            unsafe {
                let Some(host) = host() else { return 0 };
                let Some(library) = &host.library else {
                    return 0;
                };
                let index = (library.SSL_get_ex_data_X509_STORE_CTX_idx)();
                let session = (library.X509_STORE_CTX_get_ex_data)(store, index);
                if session.is_null() {
                    return 0;
                }
                let state = (library.SSL_get_ex_data)(session, 0).cast::<State>();
                let Some(state) = state.as_ref() else {
                    return 0;
                };
                let anchors = state.context.anchors.as_ref();
                let fault = match received(host, library, store, &state.name) {
                    Some(trust) => host.framework.decide(&trust, anchors),
                    None => Some(Fault::Certificate),
                };
                state.verified.set(fault.is_none());
                state.fault.set(fault);
                if fault.is_some() {
                    (library.X509_STORE_CTX_set_error)(store, VERIFICATION_FAILED);
                    return 0;
                }
                1
            }
        }

        // Copy the received certificates into a trust object, the server's first.
        unsafe fn received(
            host: &'static Host,
            library: &Library,
            store: Pointer,
            name: &CStr,
        ) -> Option<Owned> {
            let table = &host.framework;
            let chain = table.own((table.foundation.CFArrayCreateMutable)(
                ptr::null_mut(),
                0,
                table.retain_entries as Pointer,
            ))?;
            let others = (library.X509_STORE_CTX_get0_untrusted)(store);
            let count = (library.OPENSSL_sk_num)(others).max(0);
            let first = (library.X509_STORE_CTX_get0_cert)(store);
            let others = (0..count).map(|index| (library.OPENSSL_sk_value)(others, index));
            for certificate in std::iter::once(first).chain(others) {
                let length = (library.i2d_X509)(certificate, ptr::null_mut());
                let mut bytes = vec![0u8; usize::try_from(length).ok()?];
                let mut end = bytes.as_mut_ptr();
                (library.i2d_X509)(certificate, &mut end);
                let data = table.data(&bytes)?;
                let item = table.own((table.security.SecCertificateCreateWithData)(
                    ptr::null_mut(),
                    data.object,
                ))?;
                (table.foundation.CFArrayAppendValue)(chain.object, item.object);
            }
            let policy = table.policy(name)?;
            let mut trust = ptr::null_mut();
            let create = table.security.SecTrustCreateWithCertificates;
            let status = create(chain.object, policy.object, &mut trust);
            table.own(trust).filter(|_| status == 0)
        }
    }
}

/// Other hosts have no supported library, so nothing here is ever created.
#[cfg(not(unix))]
mod other {
    use super::{Fault, Step};
    use std::{net::TcpStream, rc::Rc};

    pub(crate) enum Context {}
    pub(crate) enum Session {}

    impl Context {
        pub(crate) fn client(_: &str) -> Result<Self, Fault> {
            Err(Fault::Unavailable)
        }
        pub(crate) fn server(_: &str, _: &str) -> Result<Self, Fault> {
            Err(Fault::Unavailable)
        }
    }
    impl Session {
        pub(crate) fn new(
            context: &Rc<Context>,
            _: &TcpStream,
            _: Option<&str>,
        ) -> Result<Self, Fault> {
            match **context {}
        }
        pub(crate) fn handshake(&mut self) -> Step {
            match *self {}
        }
        pub(crate) fn read(&mut self, _: &mut [u8]) -> Step {
            match *self {}
        }
        pub(crate) fn write(&mut self, _: &[u8]) -> Step {
            match *self {}
        }
        pub(crate) fn finish(&mut self) -> Step {
            match *self {}
        }
        pub(crate) fn version(&self) -> String {
            match *self {}
        }
    }
}
