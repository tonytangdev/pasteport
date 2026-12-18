//! Taking content to a paired device, over the network it was found on.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use phonepaste::{Courier, Parcel, Receipt, Route, TAILSCALE_HEADER, Undelivered};
use rustls::pki_types::ServerName;
use rustls::{CertificateError, ClientConnection, StreamOwned};

use super::bonjour::Nearby;
use super::encryption;
use super::storage::Identity;

const PATIENCE_FOR_REPLY: Duration = Duration::from_secs(4);
/// A reply is a word or two.
const LARGEST_REPLY_BYTES: u64 = 8192;

type Connection = StreamOwned<ClientConnection, TcpStream>;

pub(crate) struct ToDevices {
    pub(crate) identity: Arc<Identity>,
    pub(crate) nearby: Nearby,
}

impl Courier for ToDevices {
    fn deliver(&self, parcel: &Parcel<'_>, route: Route) -> Result<Receipt, Undelivered> {
        let (address, patience) = match route {
            Route::Nearby { patience } => {
                let identifier = parcel.device.identifier.as_deref();
                let address = identifier.and_then(|i| self.nearby.address_of(i));
                (address.ok_or(Undelivered::OutOfReach)?, patience)
            }
            Route::Tailscale { address, patience } => (address, patience),
        };
        let connection = self.connect(address, parcel, patience).map_err(|error| {
            let refused = error
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<rustls::Error>())
                .is_some_and(|tls| *tls == CertificateError::ApplicationVerificationFailure.into());
            if refused {
                Undelivered::SomeoneElse
            } else {
                Undelivered::OutOfReach
            }
        })?;
        post(connection, parcel).map_err(|_| Undelivered::CutOff)
    }
}

impl ToDevices {
    /// Returns once the other side has proved who it is; no content has left.
    fn connect(
        &self,
        to: SocketAddr,
        parcel: &Parcel<'_>,
        patience: Duration,
    ) -> io::Result<Connection> {
        let encryption = encryption::sending_to(parcel.device.fingerprint, &self.identity)
            .map_err(io::Error::other)?;
        let name = ServerName::IpAddress(to.ip().into());
        let mut tls =
            ClientConnection::new(Arc::new(encryption), name).map_err(io::Error::other)?;
        let mut socket = TcpStream::connect_timeout(&to, patience)?;
        socket.set_read_timeout(Some(patience))?;
        socket.set_write_timeout(Some(PATIENCE_FOR_REPLY))?;
        while tls.is_handshaking() {
            tls.complete_io(&mut socket)?;
        }
        socket.set_read_timeout(Some(PATIENCE_FOR_REPLY))?;
        Ok(StreamOwned::new(tls, socket))
    }
}

fn post(mut to: Connection, parcel: &Parcel<'_>) -> io::Result<Receipt> {
    let content = parcel.content;
    let my_address = parcel.my_tailscale.map_or_else(String::new, |address| {
        format!("{TAILSCALE_HEADER}: {address}\r\n")
    });
    write!(
        to,
        "POST /send HTTP/1.1\r\nHost: phonepaste\r\nContent-Type: text/plain; charset=utf-8\r\n\
         {my_address}Content-Length: {}\r\nConnection: close\r\n\r\n{content}",
        content.len()
    )?;
    to.flush()?;
    let mut reply = Vec::new();
    // A device that hangs up without a goodbye has still replied.
    let ended = to.take(LARGEST_REPLY_BYTES).read_to_end(&mut reply);
    receipt(&String::from_utf8_lossy(&reply)).ok_or_else(|| {
        ended
            .err()
            .unwrap_or_else(|| io::ErrorKind::InvalidData.into())
    })
}

fn receipt(reply: &str) -> Option<Receipt> {
    let mut head = reply.lines().take_while(|line| !line.is_empty());
    let status = head.next()?.split(' ').nth(1)?.parse().ok()?;
    let tailscale = head
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case(TAILSCALE_HEADER))
        .map(|(_, value)| value.trim().to_owned());
    Some(Receipt { status, tailscale })
}
