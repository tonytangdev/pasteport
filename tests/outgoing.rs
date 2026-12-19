//! Sending this computer's clipboard to a paired device, with a stand-in for the way there.
#![expect(
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    reason = "a stand-in that cannot do its part should fail the test on the spot"
)]

use std::collections::VecDeque;
use std::sync::Mutex;

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::computer::Computer;
use common::{FakeDesktop, device};

use phonepaste::{
    Courier, Outbox, PairedDevice, Parcel, Receipt, Route, Sound, Undelivered, send_clipboard_to,
};

/// A way to the device where each try ends as the test says.
struct StandInCourier {
    endings: Mutex<VecDeque<Result<u16, Undelivered>>>,
    carried: Mutex<Vec<(String, String)>>,
    routes: Mutex<Vec<Route>>,
}

impl Courier for StandInCourier {
    fn deliver(&self, parcel: &Parcel<'_>, route: Route) -> Result<Receipt, Undelivered> {
        self.routes.lock().unwrap().push(route);
        let parcel = (parcel.device.name.clone(), parcel.content.to_owned());
        self.carried.lock().unwrap().push(parcel);
        let status = self.endings.lock().unwrap().pop_front().unwrap()?;
        Ok(Receipt {
            status,
            tailscale: Some("100.64.0.20".into()),
        })
    }
}

fn courier(endings: &[Result<u16, Undelivered>]) -> StandInCourier {
    StandInCourier {
        endings: Mutex::new(endings.iter().copied().collect()),
        carried: Mutex::default(),
        routes: Mutex::default(),
    }
}

/// What was carried to the device, and what the person was told.
fn send(clipboard: &str, ending: Result<u16, Undelivered>) -> (Vec<(String, String)>, String) {
    let desktop = FakeDesktop {
        clipboard: clipboard.into(),
        ..Default::default()
    };
    let courier = courier(&[ending]);
    let devices = Computer::new().devices;
    send_clipboard_to(
        &desktop,
        &courier,
        &Outbox::default(),
        &devices,
        &device("my-phone"),
    );
    let carried = courier.carried.into_inner().unwrap();
    (carried, desktop.notifications().concat())
}

/// How often a phone with a Tailscale address was tried on the Wi-Fi and
/// there, and what the person was told.
fn send_away(endings: &[Result<u16, Undelivered>]) -> (usize, usize, String) {
    let desktop = FakeDesktop {
        clipboard: "hunter2".into(),
        ..Default::default()
    };
    let courier = courier(endings);
    let phone = PairedDevice {
        tailscale: Some("100.64.0.20".parse().unwrap()),
        ..device("my-phone")
    };
    send_clipboard_to(
        &desktop,
        &courier,
        &Outbox::default(),
        &Computer::new().devices,
        &phone,
    );
    let routes = courier.routes.into_inner().unwrap();
    let nearby = routes
        .iter()
        .take_while(|route| matches!(route, Route::Nearby { .. }))
        .count();
    let away = routes
        .iter()
        .filter(|route| {
            matches!(route, Route::Tailscale { address, .. }
                if address.to_string() == "100.64.0.20:7778")
        })
        .count();
    (nearby, away, desktop.notifications().concat())
}

#[test]
fn a_phone_that_is_not_nearby_is_reached_over_tailscale() {
    let (nearby, away, told) = send_away(&[Err(Undelivered::OutOfReach), Ok(200)]);

    assert_eq!((nearby, away), (1, 1));
    assert_eq!(told, "Sent to my-phone");
}

#[test]
fn a_phone_that_is_nearby_is_not_sent_to_over_tailscale() {
    for (ending, says) in [
        (Ok(200), "Sent to"),
        (Ok(403), "Pair them again"),
        (Err(Undelivered::CutOff), "Check there"),
    ] {
        let (nearby, away, told) = send_away(&[ending]);

        assert_eq!((nearby, away), (1, 0));
        assert!(told.contains(says), "{told}");
    }
}

#[test]
fn someone_else_nearby_does_not_keep_the_phone_from_being_reached() {
    let someone_else = Err(Undelivered::SomeoneElse);

    let (_, _, told) = send_away(&[someone_else, Ok(200)]);
    assert_eq!(told, "Sent to my-phone");

    let (_, _, told) = send_away(&[someone_else, Err(Undelivered::OutOfReach)]);
    assert!(told.starts_with("Nothing was sent"), "{told}");
}

#[test]
fn a_phone_that_replies_says_where_it_is_when_away() {
    let desktop = FakeDesktop {
        clipboard: "hello".into(),
        ..Default::default()
    };
    let devices = Computer::new().devices;
    devices.remember(device("my-phone"));

    send_clipboard_to(
        &desktop,
        &courier(&[Ok(200)]),
        &Outbox::default(),
        &devices,
        &device("my-phone"),
    );

    let address = devices.all().first().unwrap().tailscale.unwrap();
    assert_eq!(address.to_string(), "100.64.0.20");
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
    let courier = courier(&[Ok(200)]);
    let devices = Computer::new().devices;

    send_clipboard_to(
        &desktop,
        &courier,
        &Outbox::default(),
        &devices,
        &device("my-phone"),
    );

    assert!(courier.carried.lock().unwrap().is_empty());
    assert_eq!(desktop.notifications(), ["Could not read the clipboard"]);
}

#[test]
fn sending_from_this_computer_makes_no_sound_however_it_ends() {
    for ending in [Ok(200), Err(Undelivered::OutOfReach)] {
        let desktop = FakeDesktop {
            clipboard: "hello".into(),
            ..Default::default()
        };
        let devices = Computer::new().devices;

        send_clipboard_to(
            &desktop,
            &courier(&[ending]),
            &Outbox::default(),
            &devices,
            &device("my-phone"),
        );

        assert_eq!(desktop.sounds(), [Sound::Silent], "{ending:?}");
    }
}
