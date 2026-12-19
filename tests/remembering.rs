//! What the computer remembers of its devices, and what it lets the network see.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::computer::Computer;
use common::device;

use phonepaste::{Announcement, Devices, PairedDevice};

#[test]
fn devices_and_choices_survive_a_restart() {
    let computer = Computer::new();
    let mut tablet = device("Grandma's tablet");
    tablet.identifier = None;
    tablet.tailscale = Some("100.64.0.20".parse().unwrap());
    computer.devices.remember(tablet.clone());
    computer.devices.remember(device("my-phone"));
    computer.devices.set_wifi(false);

    let restarted = Devices::recall(Box::new(computer.memory));

    tablet.number = Some(1);
    let phone = PairedDevice {
        number: Some(2),
        ..device("my-phone")
    };
    assert_eq!(restarted.all(), [tablet, phone.clone()]);
    assert_eq!(restarted.hotkey_goes_to(), Some(phone));
    assert!(!restarted.use_wifi());
}

#[test]
fn removing_the_phone_the_hotkey_sends_to_does_not_pick_another() {
    let computer = Computer::new();
    computer.devices.remember(device("my-phone"));
    computer.devices.remember(device("other-phone"));

    computer.devices.forget(&device("my-phone").fingerprint);

    assert_eq!(computer.devices.hotkey_goes_to(), None);
}

#[test]
fn the_local_network_sees_the_name_only_while_a_device_is_being_added() {
    let computer = Computer::new();
    let seen = || phonepaste::announcement(&computer.devices, &computer.pairing);
    let says = |name: &str, pairing| {
        Some(Announcement {
            name: name.into(),
            pairing,
        })
    };

    assert_eq!(seen(), None);
    computer.pairing.open();
    assert_eq!(seen(), says("macbook-pro", true));
    computer.pairing.close();
    computer.devices.remember(device("my-phone"));
    assert_eq!(seen(), says("c0ffee", false));
    computer.devices.set_wifi(false);
    assert_eq!(seen(), None);
}

#[test]
fn with_wifi_off_only_the_tailnet_can_reach_this_computer() {
    let computer = Computer::new();
    let admits = |address: &str| {
        let address = address.parse().unwrap();
        phonepaste::admits(&computer.devices, &computer.pairing, address)
    };
    assert!(admits("192.168.1.20") && admits("100.64.0.20"));

    computer.devices.set_wifi(false);

    assert!(!admits("192.168.1.20"));
    assert!(admits("100.64.0.20"));
    assert!(!admits("203.0.113.5"));
}

#[test]
fn the_menu_says_which_address_to_type_while_a_device_is_being_added() {
    let computer = Computer::new();
    let status = |addresses: &[&str]| {
        let addresses = addresses.iter().map(|a| a.parse().unwrap());
        phonepaste::status(&computer.devices, &computer.pairing, addresses)
    };
    computer.pairing.open();

    assert!(status(&["192.168.1.10", "100.64.0.10"]).contains("type 100.64.0.10"));
    assert!(!status(&["192.168.1.10"]).contains("type"));
}
