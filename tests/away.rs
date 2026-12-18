//! Learning where paired devices are on the tailnet: the HTTP API, with
//! stand-ins for the computer, its person and its memory.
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

use phonepaste::Fingerprint;

const AWAY: &str = "100.64.0.20";

fn address_of_the_phone(computer: &Computer) -> Option<String> {
    let phones = computer.devices.all();
    phones.first()?.tailscale.map(|address| address.to_string())
}

#[tokio::test]
async fn a_phone_paired_long_ago_swaps_addresses_with_its_next_send() {
    let computer = Computer::new();
    let phone = device("my-phone");
    computer.devices.remember(phone.clone());

    let (status, _, told) = computer
        .hears_from(phone.fingerprint, Some(AWAY), "/send", "hello")
        .await;

    assert_eq!((status, told.as_deref()), (200, Some("100.64.0.10")));
    assert_eq!(address_of_the_phone(&computer).as_deref(), Some(AWAY));
}

#[tokio::test]
async fn addresses_are_swapped_once_both_people_have_confirmed() {
    let computer = Computer::new();
    let phone = device("my-phone").fingerprint;
    computer.pairing.open();
    let half = "ab".repeat(32);
    computer.hears(phone, "/pair", "my-phone\n\n").await;
    computer.hears(phone, "/pair/reveal", &half).await;

    let confirm = async || {
        computer
            .hears_from(phone, Some(AWAY), "/pair/confirm", "")
            .await
    };
    let (_, _, too_early) = confirm().await;
    computer.person_answers(true);
    let (_, _, told) = confirm().await;

    assert_eq!(too_early, None);
    assert_eq!(told.as_deref(), Some("100.64.0.10"));
    assert_eq!(address_of_the_phone(&computer).as_deref(), Some(AWAY));
}

#[tokio::test]
async fn a_stranger_learns_no_address_and_leaves_none() {
    let computer = Computer::new();
    computer.devices.remember(device("my-phone"));
    let stranger = Fingerprint::of_certificate(b"stranger");

    let (status, _, told) = computer
        .hears_from(stranger, Some(AWAY), "/send", "hello")
        .await;

    assert_eq!((status, told), (403, None));
    assert_eq!(address_of_the_phone(&computer), None);
}

#[tokio::test]
async fn the_last_address_stays_until_there_is_another_one_on_the_tailnet() {
    let computer = Computer::new();
    let phone = device("my-phone");
    computer.devices.remember(phone.clone());

    for (told, kept) in [
        (Some(AWAY), AWAY),
        (None, AWAY),
        (Some("192.168.1.20"), AWAY),
        (Some("not an address"), AWAY),
        (Some("100.64.0.21"), "100.64.0.21"),
    ] {
        computer
            .hears_from(phone.fingerprint, told, "/send", "hello")
            .await;
        assert_eq!(address_of_the_phone(&computer).as_deref(), Some(kept));
    }
}
