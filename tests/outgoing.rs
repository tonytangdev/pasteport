//! Sending this computer's clipboard to another device, with a stand-in device on the other end.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::StatusCode;
use axum::routing::post;

#[expect(
    dead_code,
    reason = "shared with tests/send.rs, which uses the rest of it"
)]
mod common;
use common::FakeDesktop;

use pasteport::{Device, send_clipboard_to};

/// A device that answers every send the same way and remembers what it was sent.
struct StandInDevice {
    device: Device,
    received: Arc<Mutex<Vec<String>>>,
}

async fn device_that_replies(status: StatusCode, reply: &'static str) -> StandInDevice {
    let received = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&received);
    let app = Router::new().route(
        "/send",
        post(move |body: String| async move {
            log.lock().unwrap().push(body);
            (status, reply)
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    StandInDevice {
        device: Device {
            name: "my-phone".into(),
            address,
        },
        received,
    }
}

async fn send(desktop: &Arc<FakeDesktop>, device: &Device) {
    let (desktop, device) = (Arc::clone(desktop), device.clone());
    tokio::task::spawn_blocking(move || send_clipboard_to(desktop.as_ref(), &device))
        .await
        .unwrap();
}

fn desktop_with_clipboard(clipboard: &str) -> Arc<FakeDesktop> {
    Arc::new(FakeDesktop {
        clipboard: clipboard.into(),
        ..Default::default()
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn the_clipboard_arrives_on_the_device_and_the_sender_is_told() {
    let phone = device_that_replies(StatusCode::OK, "copied").await;
    let desktop = desktop_with_clipboard("pässwörd ☕");

    send(&desktop, &phone.device).await;

    assert_eq!(phone.received.lock().unwrap().as_slice(), ["pässwörd ☕"]);
    assert_eq!(desktop.notifications(), ["Sent to my-phone"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_clipboard_sends_nothing() {
    let phone = device_that_replies(StatusCode::OK, "copied").await;
    let desktop = desktop_with_clipboard(" \n");

    send(&desktop, &phone.device).await;

    assert!(phone.received.lock().unwrap().is_empty());
    assert_eq!(
        desktop.notifications(),
        ["Nothing to send: the clipboard is empty"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_that_does_not_allow_this_computer_is_reported() {
    let phone = device_that_replies(StatusCode::FORBIDDEN, "no").await;
    let desktop = desktop_with_clipboard("482913");

    send(&desktop, &phone.device).await;

    assert_eq!(
        desktop.notifications(),
        ["my-phone does not allow this computer to send to it"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_that_is_out_of_reach_is_reported() {
    let nobody_listening = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    };
    let phone = Device {
        name: "my-phone".into(),
        address: nobody_listening,
    };
    let desktop = desktop_with_clipboard("482913");

    send(&desktop, &phone).await;

    assert_eq!(
        desktop.notifications(),
        ["Could not reach my-phone. Is Tailscale on, and pasteport running there?"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clipboard_that_cannot_be_read_is_reported() {
    let phone = device_that_replies(StatusCode::OK, "copied").await;
    let desktop = Arc::new(FakeDesktop {
        broken: true,
        ..Default::default()
    });

    send(&desktop, &phone.device).await;

    assert!(phone.received.lock().unwrap().is_empty());
    assert_eq!(desktop.notifications(), ["Could not read the clipboard"]);
}
