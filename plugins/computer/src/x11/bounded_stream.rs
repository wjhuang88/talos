//! Check incoming X11 lengths before x11rb can grow its packet buffer.
use std::{cell::Cell, io};
use x11rb::{
    rust_connection::{DefaultStream, PollMode, Stream},
    utils::RawFdContainer,
};

pub(super) struct BoundedStream {
    inner: DefaultStream,
    // Setup has its own 16-bit length; RustConnection consumes it before enabling framing.
    limit: Cell<Option<usize>>,
    header: Cell<[u8; 8]>,
    offset: Cell<usize>,
    remaining: Cell<usize>,
}

impl BoundedStream {
    pub(super) fn new(inner: DefaultStream) -> Self {
        Self {
            inner,
            limit: Cell::new(None),
            header: Cell::default(),
            offset: Cell::default(),
            remaining: Cell::default(),
        }
    }

    pub(super) fn limit_payload(&self, bytes: usize) {
        self.limit.set(Some(bytes));
    }
}

impl Stream for BoundedStream {
    fn poll(&self, mode: PollMode) -> io::Result<()> {
        self.inner.poll(mode)
    }

    fn write(&self, buf: &[u8], fds: &mut Vec<RawFdContainer>) -> io::Result<usize> {
        self.inner.write(buf, fds)
    }

    fn read(&self, buf: &mut [u8], fds: &mut Vec<RawFdContainer>) -> io::Result<usize> {
        let Some(limit) = self.limit.get() else {
            return self.inner.read(buf, fds);
        };
        let remaining = self.remaining.get();
        if remaining > 0 {
            let len = remaining.min(buf.len());
            let count = self.inner.read(&mut buf[..len], fds)?;
            self.remaining.set(remaining - count);
            return Ok(count);
        }

        // Do not deliver a complete 32-byte header to the dependency until its
        // variable-length field has been validated, including across short reads.
        let offset = self.offset.get();
        if offset == 8 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let len = (8 - offset).min(buf.len());
        let count = self.inner.read(&mut buf[..len], fds)?;
        let mut header = self.header.get();
        header[offset..offset + count].copy_from_slice(&buf[..count]);
        self.header.set(header);
        self.offset.set(offset + count);
        if offset + count == 8 {
            let variable =
                header[0] == 1 || header[0] & 0x7f == x11rb::protocol::xproto::GE_GENERIC_EVENT;
            let units = u32::from_ne_bytes([header[4], header[5], header[6], header[7]]);
            let extra = if variable { u64::from(units) * 4 } else { 0 };
            if extra > limit as u64 || extra > (usize::MAX - 32) as u64 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "X11 packet exceeds receive budget",
                ));
            }
            self.offset.set(0);
            self.remaining.set(24 + extra as usize);
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};

    #[test]
    fn rejects_split_length_before_returning_a_complete_header() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let stream = BoundedStream::new(DefaultStream::from_unix_stream(client).unwrap().0);
        stream.limit_payload(4);
        let mut data = [0; 32];
        let mut fds = Vec::new();
        server.write_all(&[1, 0, 0, 0]).unwrap();
        assert_eq!(stream.read(&mut data, &mut fds).unwrap(), 4);
        server.write_all(&2u32.to_ne_bytes()).unwrap();
        assert_eq!(
            stream.read(&mut data, &mut fds).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
