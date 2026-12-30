//! ==========================================================================
//! KELORIN / Host waiting
//!
//! File     : compiler/rust/host_wait.rs
//! Purpose  : Wait for several descriptors at once and connect without
//!            blocking, which the host library does not offer.
//! Contract : The only file with unsafe code. Every pointer comes from a live
//!            slice or array and is not kept after the call.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================
#![allow(unsafe_code)]

#[cfg(not(unix))]
pub(crate) use other::*;
#[cfg(unix)]
pub(crate) use unix::*;

#[cfg(unix)]
mod unix {
    use std::{
        io::{Error, Result},
        net::{SocketAddr, TcpListener, TcpStream},
        os::{
            fd::{AsRawFd, FromRawFd, OwnedFd, RawFd},
            raw::{c_int, c_short},
        },
    };

    #[cfg(any(target_os = "linux", target_os = "android"))]
    mod host {
        pub type Count = std::os::raw::c_ulong;
        pub const INET6: u8 = 10;
        pub const IN_PROGRESS: i32 = 115;
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    mod host {
        pub type Count = std::os::raw::c_uint;
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        pub const INET6: u8 = 30;
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        pub const INET6: u8 = 28;
        pub const IN_PROGRESS: i32 = 36;
    }

    const INET: u8 = 2;
    const STREAM: c_int = 1;
    const INTERRUPTED: i32 = 4;
    const READABLE: c_short = 1;
    const WRITABLE: c_short = 4;

    /// One descriptor to watch, in the layout that the host expects.
    #[repr(C)]
    pub(crate) struct Watch {
        descriptor: RawFd,
        events: c_short,
        returned: c_short,
    }

    impl Watch {
        fn new(descriptor: RawFd, events: c_short) -> Self {
            Self {
                descriptor,
                events,
                returned: 0,
            }
        }
        pub(crate) fn input() -> Self {
            Self::new(0, READABLE)
        }
        pub(crate) fn listener(listener: &TcpListener) -> Self {
            Self::new(listener.as_raw_fd(), READABLE)
        }
        pub(crate) fn stream(stream: &TcpStream, write: bool) -> Self {
            Self::new(stream.as_raw_fd(), if write { WRITABLE } else { READABLE })
        }
        pub(crate) fn also(&mut self, write: bool) {
            self.events |= if write { WRITABLE } else { READABLE };
        }
        /// Failures count as ready, so the operation itself reports them.
        pub(crate) fn ready(&self, write: bool) -> bool {
            let other = if write { READABLE } else { WRITABLE };
            self.returned & !other != 0
        }
    }

    extern "C" {
        fn poll(watches: *mut Watch, count: host::Count, timeout: c_int) -> c_int;
        fn socket(domain: c_int, kind: c_int, protocol: c_int) -> c_int;
        fn connect(socket: c_int, address: *const u8, length: u32) -> c_int;
    }

    /// Wait until a descriptor is ready or the time in milliseconds is over.
    /// A negative time has no end. A signal ends the wait early.
    pub(crate) fn wait(watches: &mut [Watch], milliseconds: i32) -> Result<()> {
        let count = watches.len() as host::Count;
        // SAFETY: the pointer and count describe one exclusively borrowed slice.
        let ready = unsafe { poll(watches.as_mut_ptr(), count, milliseconds) };
        if ready >= 0 {
            return Ok(());
        }
        let error = Error::last_os_error();
        if error.raw_os_error() != Some(INTERRUPTED) {
            return Err(error);
        }
        watches.iter_mut().for_each(|watch| watch.returned = 0);
        Ok(())
    }

    /// Start to connect. The stream is usable once it becomes writable, and
    /// then `take_error` tells whether the connection was made.
    pub(crate) fn start_connect(address: &SocketAddr) -> Result<TcpStream> {
        let (bytes, length) = encode(address);
        // SAFETY: the call takes no pointer, and only this function owns the
        // descriptor it returns.
        let stream = unsafe {
            let descriptor = socket(c_int::from(family(address)), STREAM, 0);
            if descriptor < 0 {
                return Err(Error::last_os_error());
            }
            TcpStream::from(OwnedFd::from_raw_fd(descriptor))
        };
        stream.set_nonblocking(true)?;
        // SAFETY: `length` never exceeds the size of the encoded address.
        let status = unsafe { connect(stream.as_raw_fd(), bytes.as_ptr(), length) };
        if status == 0 {
            return Ok(stream);
        }
        let error = Error::last_os_error();
        match error.raw_os_error() {
            Some(host::IN_PROGRESS | INTERRUPTED) => Ok(stream),
            _ => Err(error),
        }
    }

    fn family(address: &SocketAddr) -> u8 {
        if address.is_ipv4() {
            INET
        } else {
            host::INET6
        }
    }

    /// Lay out a host socket address. Port and address use network order.
    fn encode(address: &SocketAddr) -> ([u8; 28], u32) {
        let mut bytes = [0; 28];
        bytes[2..4].copy_from_slice(&address.port().to_be_bytes());
        let length = match address {
            SocketAddr::V4(v4) => {
                bytes[4..8].copy_from_slice(&v4.ip().octets());
                16
            }
            SocketAddr::V6(v6) => {
                bytes[4..8].copy_from_slice(&v6.flowinfo().to_be_bytes());
                bytes[8..24].copy_from_slice(&v6.ip().octets());
                bytes[24..28].copy_from_slice(&v6.scope_id().to_ne_bytes());
                28
            }
        };
        if cfg!(any(target_os = "linux", target_os = "android")) {
            bytes[..2].copy_from_slice(&u16::from(family(address)).to_ne_bytes());
        } else {
            bytes[0] = length as u8;
            bytes[1] = family(address);
        }
        (bytes, length)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{io::Read, io::Write, time::Instant};

        fn exchange(address: &str) {
            let Ok(listener) = TcpListener::bind(address) else {
                return; // The host has no such address family.
            };
            let mut client = start_connect(&listener.local_addr().unwrap()).unwrap();
            let mut watches = [Watch::stream(&client, true), Watch::listener(&listener)];
            while !(watches[0].ready(true) && watches[1].ready(false)) {
                wait(&mut watches, 1000).unwrap();
            }
            assert!(client.take_error().unwrap().is_none());
            let (mut peer, _) = listener.accept().unwrap();
            client.write_all(b"ok").unwrap();
            let mut data = [0; 2];
            peer.read_exact(&mut data).unwrap();
            assert_eq!(&data, b"ok");
        }

        #[test]
        fn connects_without_blocking() {
            exchange("127.0.0.1:0");
            exchange("[::1]:0");
        }

        #[test]
        fn waits_for_the_requested_time() {
            let start = Instant::now();
            wait(&mut [], 20).unwrap();
            assert!(start.elapsed().as_millis() >= 19);
        }
    }
}

/// Other hosts have no readiness call here. Every operation that waits is tried
/// again after a short pause, and connecting stops the whole program.
#[cfg(not(unix))]
mod other {
    use std::{
        io::Result,
        net::{SocketAddr, TcpListener, TcpStream},
        thread,
        time::Duration,
    };

    const PAUSE: u64 = 2;

    pub(crate) struct Watch;

    impl Watch {
        pub(crate) fn input() -> Self {
            Self
        }
        pub(crate) fn listener(_: &TcpListener) -> Self {
            Self
        }
        pub(crate) fn stream(_: &TcpStream, _: bool) -> Self {
            Self
        }
        pub(crate) fn also(&mut self, _: bool) {}
        pub(crate) fn ready(&self, _: bool) -> bool {
            true
        }
    }

    pub(crate) fn wait(watches: &mut [Watch], milliseconds: i32) -> Result<()> {
        let requested = u64::try_from(milliseconds).unwrap_or(u64::MAX);
        let time = if watches.is_empty() {
            requested
        } else {
            requested.min(PAUSE)
        };
        thread::sleep(Duration::from_millis(time));
        Ok(())
    }

    pub(crate) fn start_connect(address: &SocketAddr) -> Result<TcpStream> {
        let stream = TcpStream::connect(address)?;
        stream.set_nonblocking(true)?;
        Ok(stream)
    }
}
