//! Sending this computer's clipboard to a paired device, with a stand-in for the way there.
#![expect(
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    reason = "a stand-in that cannot do its part should fail the test on the spot"
)]

use std::sync::Mutex;

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::{FakeDesktop, device};

use pasteport::{Courier, PairedDevice, Undelivered, send_clipboard_to};

/// A way to the device that always ends the same.
struct StandInCourier {
    ending: Result<u16, Undelivered>,
    carried: Mutex<Vec<(String, String)>>,
}

impl Courier for StandInCourier {
    fn deliver(&self, device: &PairedDevice, content: &str) -> Result<u16, Undelivered> {
        self.carried
            .lock()
            .unwrap()
            .push((device.name.clone(), content.to_owned()));
        self.ending
    }
}

/// What was carried to the device, and what the person was told.
fn send(clipboard: &str, ending: Result<u16, Undelivered>) -> (Vec<(String, String)>, String) {
    let desktop = FakeDesktop {
        clipboard: clipboard.into(),
        ..Default::default()
    };
    let courier = StandInCourier {
        ending,
        carried: Mutex::default(),
    };
    send_clipboard_to(&desktop, &courier, &device("my-phone"));
    let carried = courier.carried.into_inner().unwrap();
    (carried, desktop.notifications().concat())
}

#[test]
fn the_clipboard_arrives_on_the_device_and_the_sender_is_told() {
    let (carried, told) = send("pässwörd ☕", Ok(200));

    assert_eq!(carried, [("my-phone".into(), "pässwörd ☕".into())]);
    assert_eq!(told, "Sent to my-phone");
}

#[test]
fn an_empty_clipboard_sends_nothing() {
    let (carried, told) = send(" \n", Ok(200));

    assert!(carried.is_empty());
    assert!(told.contains("empty"), "{told}");
}

#[test]
fn a_device_that_forgot_this_computer_is_to_be_paired_again() {
    for ending in [Ok(403), Err(Undelivered::SomeoneElse)] {
        let (_, told) = send("hunter2", ending);

        assert!(told.contains("Pair them again"), "{told}");
        assert!(!told.contains("hunter2"), "{told}");
    }
}

#[test]
fn a_device_that_is_out_of_reach_is_reported() {
    let (_, told) = send("hunter2", Err(Undelivered::OutOfReach));

    assert!(told.starts_with("Could not reach my-phone"), "{told}");
}

#[test]
fn a_clipboard_that_cannot_be_read_is_reported() {
    let desktop = FakeDesktop {
        broken: true,
        ..Default::default()
    };
    let courier = StandInCourier {
        ending: Ok(200),
        carried: Mutex::default(),
    };

    send_clipboard_to(&desktop, &courier, &device("my-phone"));

    assert!(courier.carried.lock().unwrap().is_empty());
    assert_eq!(desktop.notifications(), ["Could not read the clipboard"]);
}
