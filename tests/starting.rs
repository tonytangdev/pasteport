//! Starting the agent, with stand-ins for this computer's addresses and the
//! tailnet's names.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::io;
use std::net::IpAddr;

use pasteport::{Options, Ready};

const ON_THE_TAILNET: &[&str] = &["127.0.0.1", "192.168.1.42", "fe80::1", "100.64.0.10"];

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

fn options(arguments: &str) -> Options {
    Options::parse(arguments.split_whitespace().map(str::to_owned)).unwrap()
}

fn start_with(arguments: &str) -> Result<Ready, String> {
    Ready::find(&options(arguments), ips(ON_THE_TAILNET), look_up)
}

fn start_on(machine_addresses: &[&str]) -> Result<Ready, String> {
    Ready::find(
        &options("--allow my-phone"),
        ips(machine_addresses),
        look_up,
    )
}

#[test]
fn a_device_allowed_by_name_is_known_by_its_tailnet_addresses_only() {
    let ready = start_with("--allow my-phone").unwrap();

    assert_eq!(ready.allowed_senders, ips(&["100.64.0.20", "100.64.0.21"]));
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
    let ready = start_with("--allow 192.168.1.20").unwrap();

    assert_eq!(ready.allowed_senders, ips(&["192.168.1.20"]));
}

#[test]
fn a_name_nobody_knows_is_reported_by_name() {
    let problem = start_with("--allow old-phone").unwrap_err();

    assert!(problem.contains("\"old-phone\""), "{problem}");
}

#[test]
fn the_clipboard_goes_to_the_port_devices_listen_on_whatever_this_computer_uses() {
    let ready = start_with("--allow 100.64.0.30 --send-to my-phone --port 8123").unwrap();

    let phone = ready.send_to.unwrap();
    assert_eq!(phone.name, "my-phone");
    assert_eq!(phone.address.to_string(), "100.64.0.20:7777");
    assert_eq!(ready.listen_on.unwrap().port(), 8123);
}

#[test]
fn an_app_opened_without_any_option_starts_and_allows_nobody() {
    let ready = start_with("").unwrap();

    assert_eq!(ready.listen_on, None);
}

#[test]
fn the_agent_listens_on_the_tailscale_address_only() {
    let ready = start_on(ON_THE_TAILNET).unwrap();

    assert_eq!(ready.listen_on.unwrap().to_string(), "100.64.0.10:7777");
}

#[test]
fn until_tailscale_is_on_the_agent_waits_for_it_and_blames_no_device() {
    let missing = start_on(&["127.0.0.1", "192.168.1.42", "fe80::1"]).unwrap_err();

    assert!(missing.contains("Tailscale"), "{missing}");
    assert!(!missing.contains("my-phone"), "{missing}");
}

#[test]
fn addresses_just_outside_the_tailscale_range_are_not_mistaken_for_it() {
    // Tailscale hands out 100.64.0.0 – 100.127.255.255.
    assert!(start_on(&["100.63.255.255", "100.128.0.0", "101.64.0.1"]).is_err());
}
