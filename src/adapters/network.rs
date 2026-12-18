//! This computer's network: its names, its addresses and the port it listens on.

use std::io;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;

use super::this_computer::ThisComputer;

/// The addresses the system's DNS, and so the tailnet's, has for a name.
pub(crate) fn look_up(name: &str) -> io::Result<Vec<IpAddr>> {
    Ok((name, 0).to_socket_addrs()?.map(|a| a.ip()).collect())
}

/// Receives what allowed devices send, until the server stops.
pub(crate) async fn receive(allowed_senders: Vec<IpAddr>, port: u16) -> Result<(), String> {
    let machine_addresses = if_addrs::get_if_addrs()
        .map_err(|e| format!("could not list network addresses: {e}"))?
        .into_iter()
        .map(|interface| interface.ip());
    let address = pasteport::tailscale_address(machine_addresses)
        .ok_or("this computer has no Tailscale address; is Tailscale connected?")?;

    let listen_on = SocketAddr::new(address.into(), port);
    let listener = tokio::net::TcpListener::bind(listen_on)
        .await
        .map_err(|e| format!("could not listen on {listen_on}: {e}"))?;

    println!("pasteport is listening on http://{listen_on}/send");
    for sender in &allowed_senders {
        println!("  allowed sender: {sender}");
    }

    pasteport::serve(listener, Arc::new(ThisComputer), allowed_senders)
        .await
        .map_err(|e| format!("the server stopped: {e}"))
}
