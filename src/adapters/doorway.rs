//! The port paired devices connect to.

use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use axum::serve::Listener;
use phonepaste::Fingerprint;
use rustls::ServerConfig;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

pub(crate) const PORT: u16 = 7778;
const HANDSHAKE_PATIENCE: Duration = Duration::from_secs(5);
/// Strangers may hold this many connections before others have to wait.
const HANDSHAKES_AT_ONCE: usize = 16;

pub(crate) struct Doorway {
    me: Fingerprint,
    arrivals: mpsc::Receiver<(TlsStream<TcpStream>, Fingerprint)>,
}

impl Doorway {
    /// `admits` says whether to talk to an address at all.
    pub(crate) async fn open(
        me: Fingerprint,
        encryption: ServerConfig,
        admits: impl Fn(IpAddr) -> bool + Send + 'static,
    ) -> io::Result<Self> {
        let socket = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).await?;
        let (arrived, arrivals) = mpsc::channel(HANDSHAKES_AT_ONCE);
        let acceptor = TlsAcceptor::from(Arc::new(encryption));
        let room = Arc::new(Semaphore::new(HANDSHAKES_AT_ONCE));
        tokio::spawn(async move {
            while let Ok(place) = Arc::clone(&room).acquire_owned().await {
                let Ok((connection, from)) = socket.accept().await else {
                    // Out of sockets, most likely: give some time to come back.
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                if !admits(from.ip()) {
                    continue;
                }
                let (acceptor, arrived) = (acceptor.clone(), arrived.clone());
                // Apart, so that one slow caller does not hold up the others.
                tokio::spawn(async move {
                    let _place = place;
                    let shaken = timeout(HANDSHAKE_PATIENCE, acceptor.accept(connection)).await;
                    if let Ok(Ok(stream)) = shaken
                        && let Some(caller) = holder(&stream)
                    {
                        arrived.send((stream, caller)).await.ok();
                    }
                });
            }
        });
        Ok(Self { me, arrivals })
    }
}

fn holder(stream: &TlsStream<TcpStream>) -> Option<Fingerprint> {
    let certificate = stream.get_ref().1.peer_certificates()?.first()?;
    Some(Fingerprint::of_certificate(certificate))
}

impl Listener for Doorway {
    type Io = TlsStream<TcpStream>;
    type Addr = Fingerprint;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.arrivals.recv().await {
            Some(arrival) => arrival,
            // The task that accepts never ends while the agent runs.
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<Fingerprint> {
        Ok(self.me)
    }
}
