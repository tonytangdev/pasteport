//! What this computer tells its person while a device is being added.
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

use phonepaste::{Adding, Fingerprint, Shortcut};

const NP: &str = "abababababababababababababababababababababababababababababababab";
const CAN_RECEIVE: &str = "my-phone\nbeef\n";
const ONLY_SENDS: &str = "my-phone\n\n";

fn phone() -> Fingerprint {
    Fingerprint::of_certificate(b"my-phone")
}

fn told(computer: &Computer) -> Adding {
    computer.pairing.adding(computer.desktop.addresses.clone())
}

async fn a_phone_calls(computer: &Computer, body: &str) {
    computer.pairing.open();
    assert_eq!(computer.hears(phone(), "/pair", body).await.0, 200);
    assert_eq!(computer.hears(phone(), "/pair/reveal", NP).await.0, 200);
}

async fn a_phone_pairs(computer: &Computer, body: &str) {
    a_phone_calls(computer, body).await;
    computer.person_answers(true);
    assert_eq!(computer.hears(phone(), "/pair/confirm", "").await.0, 200);
}

#[tokio::test]
async fn until_a_phone_calls_the_person_learns_what_they_can_type_on_it() {
    let computer = Computer::new();

    computer.pairing.open();

    let or_type = Some("100.64.0.10".parse().unwrap());
    assert_eq!(told(&computer), Adding::Looking { or_type });
}

#[tokio::test]
async fn the_person_sees_the_code_they_are_asked_about() {
    let computer = Computer::new();

    a_phone_calls(&computer, ONLY_SENDS).await;

    let code = computer.person.asked.lock().unwrap()[0].1.clone();
    let phone = "my-phone".into();
    assert_eq!(told(&computer), Adding::Comparing { phone, code });
}

#[tokio::test]
async fn after_the_code_is_confirmed_here_it_is_the_phones_turn() {
    let computer = Computer::new();
    a_phone_calls(&computer, ONLY_SENDS).await;

    computer.person_answers(true);

    let phone = "my-phone".into();
    assert_eq!(told(&computer), Adding::WaitingForPhone { phone });
}

#[tokio::test]
async fn only_a_phone_that_can_receive_is_offered_the_hotkey() {
    for (body, shortcut) in [(CAN_RECEIVE, Some(Shortcut::Usual)), (ONLY_SENDS, None)] {
        let computer = Computer::new();

        a_phone_pairs(&computer, body).await;

        let phone = "my-phone".into();
        assert_eq!(told(&computer), Adding::Paired { phone, shortcut });
    }
}

#[tokio::test]
async fn codes_that_differ_are_reported_until_the_person_tries_again() {
    let computer = Computer::new();
    a_phone_calls(&computer, ONLY_SENDS).await;

    computer.person_answers(false);

    assert_eq!(told(&computer), Adding::CodesDiffered);
    computer.pairing.open();
    assert!(matches!(told(&computer), Adding::Looking { .. }));
}

#[tokio::test]
async fn a_phone_cannot_pair_once_the_person_has_stopped_adding() {
    let computer = Computer::new();
    a_phone_calls(&computer, ONLY_SENDS).await;

    computer.pairing.close();
    computer.person_answers(true);

    assert_eq!(computer.hears(phone(), "/pair/confirm", "").await.0, 403);
    assert!(computer.devices.all().is_empty());
}

#[tokio::test]
async fn a_paired_phone_that_missed_the_reply_gets_it_after_the_window_is_closed() {
    let computer = Computer::new();
    a_phone_pairs(&computer, ONLY_SENDS).await;

    computer.pairing.close();

    assert_eq!(computer.hears(phone(), "/pair/confirm", "").await.0, 200);
}
