//! Sending this computer's clipboard to a device that cannot listen and comes
//! to ask for it: the HTTP API, with stand-ins for the computer and its memory.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::sync::Arc;

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::computer::Computer;
use common::{FakeDesktop, device};

use phonepaste::{
    Courier, Devices, Fingerprint, PairedDevice, Parcel, Receipt, Route, Undelivered,
    send_clipboard_to,
};

/// Every way to the device leads nowhere: it has to come by itself.
struct NoWayThere;

impl Courier for NoWayThere {
    fn deliver(&self, _: &Parcel<'_>, _: Route) -> Result<Receipt, Undelivered> {
        Err(Undelivered::OutOfReach)
    }
}

fn iphone() -> PairedDevice {
    PairedDevice {
        collects: true,
        ..iphone_with_the_old_app()
    }
}

/// Or with one that has not been opened since it was paired.
fn iphone_with_the_old_app() -> PairedDevice {
    PairedDevice {
        identifier: None,
        ..device("my-iphone")
    }
}

fn computer_paired_with(phones: &[PairedDevice]) -> Computer {
    let computer = Computer::new();
    for phone in phones {
        computer.devices.remember(phone.clone());
    }
    computer
}

/// The person presses the hotkey; gives what they are told.
async fn send(computer: &Computer, clipboard: &str) -> String {
    send_to(iphone(), computer, clipboard).await
}

async fn send_to(phone: PairedDevice, computer: &Computer, clipboard: &str) -> String {
    let desktop = FakeDesktop {
        clipboard: clipboard.into(),
        ..Default::default()
    };
    let (outbox, devices) = (Arc::clone(&computer.outbox), Arc::clone(&computer.devices));
    tokio::task::spawn_blocking(move || {
        send_clipboard_to(&desktop, &NoWayThere, &outbox, &devices, &phone);
        desktop.notifications().concat()
    })
    .await
    .unwrap()
}

async fn collect(computer: &Computer, phone: &PairedDevice) -> (u16, String) {
    computer.hears(phone.fingerprint, "/collect", "").await
}

/// The reply when nothing was sent, with the key that would send to the phone.
fn nothing(key: &str) -> (u16, String) {
    (200, format!("nothing {key}\n"))
}

#[tokio::test]
async fn the_clipboard_waits_for_the_phone_and_is_handed_over_once() {
    let computer = computer_paired_with(&[iphone()]);

    let told = send(&computer, "pässwörd ☕\n密码").await;

    assert!(told.contains("Open PhonePaste on my-iphone"), "{told}");
    let arrived = collect(&computer, &iphone()).await;
    assert_eq!(arrived, (200, "text\npässwörd ☕\n密码".into()));
    assert_eq!(collect(&computer, &iphone()).await, nothing("V"));
}

#[tokio::test]
async fn a_phone_that_is_already_asking_gets_it_and_the_sender_is_told() {
    let computer = computer_paired_with(&[iphone()]);

    let (told, ()) = tokio::join!(send(&computer, "hello"), async {
        while collect(&computer, &iphone()).await == nothing("V") {}
    });

    assert_eq!(told, "Sent to my-iphone");
}

#[tokio::test]
async fn only_the_last_thing_sent_is_handed_over() {
    let computer = computer_paired_with(&[iphone()]);

    send(&computer, "first").await;
    send(&computer, "second").await;

    let arrived = collect(&computer, &iphone()).await;
    assert_eq!(arrived, (200, "text\nsecond".into()));
    assert_eq!(collect(&computer, &iphone()).await, nothing("V"));
}

#[tokio::test]
async fn nobody_but_the_chosen_phone_is_handed_anything() {
    let other = device("other-phone");
    let computer = computer_paired_with(&[iphone(), other.clone()]);
    let stranger = device("stranger");

    send(&computer, "hunter2").await;

    assert_eq!(collect(&computer, &other).await, nothing("2"));
    let (status, reply) = collect(&computer, &stranger).await;
    assert_eq!(status, 403);
    assert!(!reply.contains("hunter2"));
    assert_eq!(collect(&computer, &iphone()).await.1, "text\nhunter2");
}

#[tokio::test]
async fn every_shared_example_is_handed_over_as_the_link_or_text_it_is() {
    let computer = computer_paired_with(&[iphone()]);
    let examples = include_str!("../protocol/sends.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    for example in examples {
        let mut parts = example.splitn(3, ' ');
        let [outcome, site, content] = [(); 3].map(|()| parts.next().unwrap());

        let (_, (_, arrived)) = tokio::join!(send(&computer, content), async {
            loop {
                let reply = collect(&computer, &iphone()).await;
                if reply != nothing("V") {
                    break reply;
                }
            }
        });

        if outcome == "link" {
            let link = format!("link {site}\nhttp");
            assert!(arrived.starts_with(&link), "{example}: {arrived}");
        } else {
            assert_eq!(arrived, format!("text\n{content}"), "{example}");
        }
    }
}

#[tokio::test]
async fn more_than_the_phone_would_take_is_not_left_for_it() {
    let computer = computer_paired_with(&[iphone()]);

    let told = send(&computer, &"a".repeat(1024 * 1024 + 1)).await;

    assert!(told.starts_with("Nothing was sent"), "{told}");
    assert_eq!(collect(&computer, &iphone()).await, nothing("V"));
}

#[tokio::test]
async fn a_phone_that_comes_to_ask_is_offered_the_hotkey_also_after_a_restart() {
    let computer = computer_paired_with(&[iphone_with_the_old_app()]);
    assert_eq!(computer.devices.hotkey_goes_to(), None);

    collect(&computer, &iphone()).await;

    let restarted = Devices::recall(Box::new(computer.memory.clone()));
    for devices in [computer.devices.as_ref(), &restarted] {
        let chosen = devices.hotkey_goes_to().unwrap();
        assert_eq!(chosen.fingerprint, iphone().fingerprint);
        assert!(chosen.can_receive());
    }
}

#[tokio::test]
async fn asking_does_not_take_the_hotkey_from_another_phone() {
    let computer = computer_paired_with(&[device("my-phone"), iphone()]);

    assert_eq!(collect(&computer, &iphone()).await, nothing("2"));

    let chosen: Option<Fingerprint> = computer.devices.hotkey_goes_to().map(|d| d.fingerprint);
    assert_eq!(chosen, Some(device("my-phone").fingerprint));
    computer.devices.send_hotkey_to(&iphone().fingerprint);
    let chosen = computer.devices.hotkey_goes_to().map(|d| d.fingerprint);
    assert_eq!(chosen, Some(iphone().fingerprint));
    assert_eq!(collect(&computer, &iphone()).await, nothing("V"));
}

#[tokio::test]
async fn sending_to_a_phone_that_never_asked_says_what_to_do_and_keeps_nothing() {
    let old = iphone_with_the_old_app();
    let computer = computer_paired_with(std::slice::from_ref(&old));

    let told = send_to(old.clone(), &computer, "hunter2").await;

    assert!(told.contains("Update PhonePaste on my-iphone"), "{told}");
    assert!(!told.contains("hunter2"));
    assert_eq!(collect(&computer, &old).await, nothing("V"));
}
