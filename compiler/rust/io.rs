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
    program::*,
    runtime::{HostSocket, Machine, Value},
};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Error, ErrorKind, Read, Write},
    net::{TcpListener, TcpStream},
    rc::Rc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
impl Machine<'_> {
    fn bytes_value(&mut self, data: Vec<u8>) -> Outcome<Value> {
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
        let limit = if text { TEXT_LIMIT } else { 1024 * 1024 };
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
        self.charge(64)?;
        let id = self.sockets.len() as i64;
        self.sockets.push(Some(socket));
        Ok(Value::Int(id))
    }

    fn socket_error(&mut self, e: Error) -> Outcome<Value> {
        let (code, message) = match e.kind() {
            ErrorKind::ConnectionRefused => (
                "connection_refused",
                "The TCP connection was refused.",
            ),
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
                        if value.len() > TEXT_LIMIT {
                            return self.operation_error(
                                "too_large",
                                "The environment value exceeds the text size limit.",
                            );
                        }
                        let text = self.text(value)?;
                        self.result(text, None)
                    }
                    Err(env::VarError::NotPresent) => self.operation_error(
                        "not_found",
                        "The environment variable does not exist.",
                    ),
                    Err(env::VarError::NotUnicode(_)) => self.operation_error(
                        "invalid_utf8",
                        "The environment value is not valid Unicode text.",
                    ),
                }
            }
            36 => {
                let max = self.require_integer(&args[0], "stdin read size must be an integer")?;
                if max < 0 || max > 65536 {
                    return Err(self.error("stdin read size must be from 0 through 65536"));
                }
                let mut buffer = vec![0u8; max as usize];
                let read = match io::stdin().lock().read(&mut buffer) {
                    Ok(n) => n,
                    Err(_) => {
                        return self.operation_error("io_error", "stdin could not be read.");
                    }
                };
                buffer.truncate(read);
                let value = self.bytes_value(buffer)?;
                self.result(value, None)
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
                let address = format!("{host}:{port}");
                match TcpStream::connect(&address) {
                    Ok(stream) => {
                        let handle = self.allocate_socket(HostSocket::Stream(stream))?;
                        self.result(handle, None)
                    }
                    Err(e) => self.socket_error(e),
                }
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
                if handle < 0 || handle as usize >= self.sockets.len() {
                    return self.operation_error("invalid_handle", "The TCP handle is not valid.");
                }
                let accepted = match self.sockets.get_mut(handle as usize).and_then(|s| s.as_mut()) {
                    Some(HostSocket::Listener(listener)) => listener.accept().map(|(s, _)| s),
                    Some(HostSocket::Stream(_)) => {
                        return self.operation_error(
                            "invalid_handle",
                            "tcp_accept requires a listener handle.",
                        );
                    }
                    None => {
                        return self.operation_error("invalid_handle", "The TCP handle is closed.");
                    }
                };
                match accepted {
                    Ok(stream) => {
                        let child = self.allocate_socket(HostSocket::Stream(stream))?;
                        self.result(child, None)
                    }
                    Err(e) => self.socket_error(e),
                }
            }
            44 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                let max = self.require_integer(&args[1], "tcp read size must be an integer")?;
                if max < 0 || max > 65536 {
                    return Err(self.error("tcp read size must be from 0 through 65536"));
                }
                if handle < 0 || handle as usize >= self.sockets.len() {
                    return self.operation_error("invalid_handle", "The TCP handle is not valid.");
                }
                let mut buffer = vec![0u8; max as usize];
                let read = match self.sockets.get_mut(handle as usize).and_then(|s| s.as_mut()) {
                    Some(HostSocket::Stream(stream)) => stream.read(&mut buffer),
                    Some(HostSocket::Listener(_)) => {
                        return self.operation_error(
                            "invalid_handle",
                            "tcp_read requires a connected stream handle.",
                        );
                    }
                    None => {
                        return self.operation_error("invalid_handle", "The TCP handle is closed.");
                    }
                };
                match read {
                    Ok(n) => {
                        buffer.truncate(n);
                        let value = self.bytes_value(buffer)?;
                        self.result(value, None)
                    }
                    Err(e) => self.socket_error(e),
                }
            }
            45 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                let bytes = if let Value::Bytes(b) = &args[1] {
                    b.clone()
                } else {
                    return Err(self.error("tcp_write requires bytes"));
                };
                if handle < 0 || handle as usize >= self.sockets.len() {
                    return self.operation_error("invalid_handle", "The TCP handle is not valid.");
                }
                let written = match self.sockets.get_mut(handle as usize).and_then(|s| s.as_mut()) {
                    Some(HostSocket::Stream(stream)) => {
                        stream.write_all(&bytes).and_then(|_| stream.flush())
                    }
                    Some(HostSocket::Listener(_)) => {
                        return self.operation_error(
                            "invalid_handle",
                            "tcp_write requires a connected stream handle.",
                        );
                    }
                    None => {
                        return self.operation_error("invalid_handle", "The TCP handle is closed.");
                    }
                };
                match written {
                    Ok(()) => self.result(Value::Unit, None),
                    Err(e) => self.socket_error(e),
                }
            }
            46 => {
                let handle = self.require_integer(&args[0], "tcp handle must be an integer")?;
                if handle < 0 || handle as usize >= self.sockets.len() {
                    return self.operation_error("invalid_handle", "The TCP handle is not valid.");
                }
                if self.sockets[handle as usize].take().is_none() {
                    return self.operation_error("invalid_handle", "The TCP handle is closed.");
                }
                self.result(Value::Unit, None)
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
                    .filter(|n| *n <= 8_388_608)
                    .ok_or_else(|| self.error("file parts exceed 8388608 bytes"))?;
            }
            self.charge(total)?;
            let mut content = Vec::with_capacity(total);
            for part in &parts {
                if let Value::Text(text) = part {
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
                        Ok(Value::Text(if id == 21 {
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
                if bytes.len() > TEXT_LIMIT {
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
