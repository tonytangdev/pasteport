//! Starting the agent from the command line, with a stand-in for the tailnet's names.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::io;
use std::net::IpAddr;

use pasteport::Options;

/// Knows `my-phone` by its tailnet and local addresses, and `printer` only locally.
fn look_up(name: &str) -> io::Result<Vec<IpAddr>> {
    let addresses: &[&str] = match name {
        "my-phone" => &["192.168.1.20", "fe80::1", "100.64.0.20", "100.64.0.21"],
        "printer" => &["192.168.1.30"],
        _ => return Err(io::Error::other("no such name")),
    };
    Ok(ips(addresses))
}

fn ips(list: &[&str]) -> Vec<IpAddr> {
    list.iter().map(|a| a.parse().unwrap()).collect()
}

fn start_with(arguments: &str) -> Result<Options, String> {
    Options::parse(arguments.split_whitespace().map(str::to_owned), look_up)
}

#[test]
fn a_device_allowed_by_name_is_known_by_its_tailnet_addresses_only() {
    let options = start_with("--allow my-phone").unwrap();

    assert_eq!(
        options.allowed_senders,
        ips(&["100.64.0.20", "100.64.0.21"])
    );
}

#[test]
fn a_name_that_leads_outside_the_tailnet_is_refused() {
    for arguments in ["--allow printer", "--allow my-phone --send-to printer"] {
        assert_eq!(
            start_with(arguments).unwrap_err(),
            "\"printer\" is not a device on the tailnet"
        );
    }
}

#[test]
fn an_address_typed_by_hand_is_accepted_even_outside_the_tailnet() {
    let options = start_with("--allow 192.168.1.20").unwrap();

    assert_eq!(options.allowed_senders, ips(&["192.168.1.20"]));
}

#[test]
fn a_name_nobody_knows_is_reported_by_name() {
    let problem = start_with("--allow old-phone").unwrap_err();

    assert!(problem.contains("\"old-phone\""), "{problem}");
}

#[test]
fn the_clipboard_goes_to_the_port_devices_listen_on_whatever_this_computer_uses() {
    let options = start_with("--allow 100.64.0.30 --send-to my-phone --port 8123").unwrap();

    let phone = options.send_to.unwrap();
    assert_eq!(phone.name, "my-phone");
    assert_eq!(phone.address.to_string(), "100.64.0.20:7777");
    assert_eq!(options.port, 8123);
}

#[test]
fn an_agent_that_allows_nobody_does_not_start() {
    assert!(start_with("--send-to my-phone").is_err());
}
