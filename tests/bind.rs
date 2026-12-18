//! Choosing the address the agent listens on.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::net::{IpAddr, Ipv4Addr};

use pasteport::tailscale_address;

fn addresses(list: &[&str]) -> Vec<IpAddr> {
    list.iter().map(|a| a.parse().unwrap()).collect()
}

#[test]
fn the_agent_listens_on_the_tailscale_address_only() {
    let machine = addresses(&[
        "127.0.0.1",
        "192.168.1.42",
        "fe80::1",
        "100.64.0.10",
        "10.0.0.5",
    ]);

    assert_eq!(
        tailscale_address(machine),
        Some(Ipv4Addr::new(100, 64, 0, 10))
    );
}

#[test]
fn without_tailscale_there_is_nowhere_to_listen() {
    let machine = addresses(&["127.0.0.1", "192.168.1.42", "fe80::1"]);

    assert_eq!(tailscale_address(machine), None);
}

#[test]
fn addresses_just_outside_the_tailscale_range_are_not_mistaken_for_it() {
    // Tailscale hands out 100.64.0.0 – 100.127.255.255.
    let machine = addresses(&["100.63.255.255", "100.128.0.0", "101.64.0.1"]);

    assert_eq!(tailscale_address(machine), None);
}
