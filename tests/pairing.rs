//! Pairing and sending between paired devices: the HTTP API, with stand-ins for
//! the computer, its person and its memory.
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
use common::{Call, device};

use phonepaste::Fingerprint;

const NP: &str = "abababababababababababababababababababababababababababababababab";

fn phone() -> Fingerprint {
    Fingerprint::of_certificate(b"my-phone")
}

/// Everything up to the moment both screens show the code.
async fn compare_codes(computer: &Computer) {
    computer.pairing.open();
    assert_eq!(
        computer.hears(phone(), "/pair", "my-phone\n\n").await.0,
        200
    );
    assert_eq!(computer.hears(phone(), "/pair/reveal", NP).await.0, 200);
}

#[tokio::test]
async fn a_phone_confirmed_on_both_screens_can_send() {
    let computer = Computer::new();
    compare_codes(&computer).await;

    assert_eq!(computer.hears(phone(), "/pair/confirm", "").await.0, 202);
    assert_eq!(computer.hears(phone(), "/send", "too early").await.0, 403);
    computer.person_answers(true);
    let (status, body) = computer.hears(phone(), "/pair/confirm", "").await;

    assert_eq!((status, body.trim()), (200, "c0ffee"));
    assert_eq!(computer.hears(phone(), "/send", "hello").await.0, 200);
    assert_eq!(computer.desktop.actions(), [Call::Copied("hello".into())]);
}

#[tokio::test]
async fn a_phone_that_never_confirms_is_not_paired() {
    let computer = Computer::new();
    compare_codes(&computer).await;

    computer.person_answers(true);

    assert_eq!(computer.hears(phone(), "/send", "hello").await.0, 403);
    assert!(computer.desktop.nothing_happened());
}

#[tokio::test]
async fn codes_that_differ_end_pairing_for_everyone() {
    let computer = Computer::new();
    compare_codes(&computer).await;

    computer.person_answers(false);

    assert_eq!(computer.hears(phone(), "/pair/confirm", "").await.0, 403);
    assert_eq!(
        computer.hears(phone(), "/pair", "my-phone\n\n").await.0,
        403
    );
    assert!(computer.devices.all().is_empty());
}

#[tokio::test]
async fn nobody_can_pair_while_no_device_is_being_added() {
    let computer = Computer::new();

    assert_eq!(
        computer.hears(phone(), "/pair", "my-phone\n\n").await.0,
        403
    );
}

#[tokio::test]
async fn a_second_phone_waits_until_the_first_is_done() {
    let computer = Computer::new();
    compare_codes(&computer).await;
    let other = Fingerprint::of_certificate(b"other-phone");

    assert_eq!(computer.hears(other, "/pair", "other\n\n").await.0, 409);
    assert_eq!(computer.hears(other, "/pair/confirm", "").await.0, 403);
}

#[tokio::test]
async fn the_computer_gives_its_secret_away_only_once() {
    let computer = Computer::new();
    compare_codes(&computer).await;

    assert_eq!(computer.hears(phone(), "/pair/reveal", NP).await.0, 403);
    assert_eq!(computer.person.asked.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn every_shared_example_gives_the_agreed_commitment_and_code() {
    let examples = include_str!("../protocol/pairing.txt");
    let mut checked = 0;
    for line in examples
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let parts: Vec<&str> = line.split(' ').collect();
        let [computer, phone, ours, theirs, commitment, code] = parts[..] else {
            panic!("not an example: {line}")
        };
        let random = std::array::from_fn(|i| {
            u8::from_str_radix(ours.get(i * 2..i * 2 + 2).unwrap(), 16).unwrap()
        });
        let computer = Computer::with(Fingerprint::from_hex(computer).unwrap(), random);
        let phone = Fingerprint::from_hex(phone).unwrap();
        computer.pairing.open();

        let (_, begun) = computer.hears(phone, "/pair", "my-phone\n\n").await;
        let (_, revealed) = computer.hears(phone, "/pair/reveal", theirs).await;

        assert_eq!(begun, format!("{commitment}\nmacbook-pro\n"));
        assert_eq!(revealed.trim(), ours);
        assert_eq!(computer.person.asked.lock().unwrap()[0].1, code);
        checked += 1;
    }
    assert!(checked > 0);
}

#[tokio::test]
async fn a_removed_device_is_refused_from_its_next_send() {
    let computer = Computer::new();
    let phone = device("my-phone");
    computer.devices.remember(phone.clone());
    assert_eq!(computer.hears(phone.fingerprint, "/send", "a").await.0, 200);

    computer.devices.forget(&phone.fingerprint);

    assert_eq!(computer.hears(phone.fingerprint, "/send", "b").await.0, 403);
}
