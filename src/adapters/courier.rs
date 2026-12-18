//! Taking content to a paired device on the local network.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use pasteport::{Courier, PairedDevice, Undelivered};
use rustls::pki_types::ServerName;
use rustls::{CertificateError, ClientConnection, StreamOwned};

use super::bonjour::Nearby;
use super::encryption;
use super::storage::Identity;

const PATIENCE: Duration = Duration::from_secs(4);
/// A reply is a word or two.
const LARGEST_REPLY_BYTES: u64 = 8192;

pub(crate) struct OverWifi {
    pub(crate) identity: Arc<Identity>,
    pub(crate) nearby: Nearby,
}

impl Courier for OverWifi {
    fn deliver(&self, device: &PairedDevice, content: &str) -> Result<u16, Undelivered> {
        let address = device
            .identifier
            .as_deref()
            .and_then(|identifier| self.nearby.address_of(identifier))
            .ok_or(Undelivered::OutOfReach)?;
        self.post(address, device, content).map_err(|error| {
            let refused = error
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<rustls::Error>())
                .is_some_and(|tls| *tls == CertificateError::ApplicationVerificationFailure.into());
            if refused {
                Undelivered::SomeoneElse
            } else {
                Undelivered::OutOfReach
            }
        })
    }
}

impl OverWifi {
    fn post(&self, to: SocketAddr, device: &PairedDevice, content: &str) -> io::Result<u16> {
        let encryption =
            encryption::sending_to(device.fingerprint, &self.identity).map_err(io::Error::other)?;
        let name = ServerName::IpAddress(to.ip().into());
        let connection =
            ClientConnection::new(Arc::new(encryption), name).map_err(io::Error::other)?;
        let socket = TcpStream::connect_timeout(&to, PATIENCE)?;
        socket.set_read_timeout(Some(PATIENCE))?;
        socket.set_write_timeout(Some(PATIENCE))?;
        let mut stream = StreamOwned::new(connection, socket);
        // Nothing is written before the handshake has checked the certificate.
        write!(
            stream,
            "POST /send HTTP/1.1\r\nHost: pasteport\r\nContent-Type: text/plain; charset=utf-8\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{content}",
            content.len()
        )?;
        stream.flush()?;
        let mut reply = Vec::new();
        // A device that hangs up without a goodbye has still replied.
        let ended = stream.take(LARGEST_REPLY_BYTES).read_to_end(&mut reply);
        let reply = String::from_utf8_lossy(&reply);
        match reply
            .split(' ')
            .nth(1)
            .and_then(|status| status.parse().ok())
        {
            Some(status) => Ok(status),
            None => Err(ended
                .err()
                .unwrap_or_else(|| io::ErrorKind::InvalidData.into())),
        }
    }
}
