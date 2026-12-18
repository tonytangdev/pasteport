//! This computer's network: its names, its addresses and the port it listens on.

use std::io;
use std::net::{IpAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use phonepaste::{Options, Ready};

use super::this_computer::ThisComputer;

const BETWEEN_TRIES: Duration = Duration::from_secs(5);

/// The addresses the system's DNS, and so the tailnet's, has for a name.
fn look_up(name: &str) -> io::Result<Vec<IpAddr>> {
    Ok((name, 0).to_socket_addrs()?.map(|a| a.ip()).collect())
}

pub(crate) fn machine_addresses() -> Vec<IpAddr> {
    // Having no list is having no Tailscale address: the next try may do better.
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .map(|interface| interface.ip())
        .collect()
}

/// Waits until every device is found; `waiting` hears what is missing, once.
pub(crate) async fn get_ready(options: &Options, waiting: impl Fn(String)) -> Ready {
    let mut told = String::new();
    loop {
        match Ready::find(options, machine_addresses(), look_up) {
            Ok(ready) => return ready,
            Err(missing) if missing != told => {
                told.clone_from(&missing);
                waiting(missing);
            }
            Err(_) => {}
        }
        tokio::time::sleep(BETWEEN_TRIES).await;
    }
}

/// Receives what allowed devices send, until the server stops.
pub(crate) async fn receive(ready: Ready) -> Result<(), String> {
    let Some(listen_on) = ready.listen_on else {
        return Ok(());
    };
    let listener = tokio::net::TcpListener::bind(listen_on)
        .await
        .map_err(|e| format!("could not listen on {listen_on}: {e}"))?;
    phonepaste::serve(listener, Arc::new(ThisComputer), ready.allowed_senders)
        .await
        .map_err(|e| format!("the server stopped: {e}"))
}
