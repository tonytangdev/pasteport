//! The HTTP API, with a fake desktop behind it.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

mod common;
use common::{Call, FakeDesktop};

const PHONE: &str = "100.64.0.20";

async fn send_from(desktop: &Arc<FakeDesktop>, from: &str, body: &str) -> (StatusCode, String) {
    send_with_headers(desktop, from, body, &[]).await
}

async fn send_with_headers(
    desktop: &Arc<FakeDesktop>,
    from: &str,
    body: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, String) {
    let desktop: Arc<FakeDesktop> = Arc::clone(desktop);
    let app = pasteport::app(desktop, [PHONE.parse().unwrap()]);
    let peer: IpAddr = from.parse().unwrap();
    let mut builder = Request::post("/send");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let mut request = builder.body(Body::from(body.to_owned())).unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(peer, 50000)));
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn a_link_is_opened_and_not_copied() {
    let desktop = Arc::new(FakeDesktop::default());

    let (status, body) = send_from(&desktop, PHONE, "https://example.com/article?id=7").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "opened");
    assert_eq!(
        desktop.actions(),
        vec![Call::Opened("https://example.com/article?id=7".into())]
    );
}

#[tokio::test]
async fn plain_text_is_copied_and_not_opened() {
    let desktop = Arc::new(FakeDesktop::default());

    let (status, body) = send_from(&desktop, PHONE, "482913").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "copied");
    assert_eq!(desktop.actions(), vec![Call::Copied("482913".into())]);
}

#[tokio::test]
async fn text_that_merely_contains_a_link_is_copied_whole() {
    let desktop = Arc::new(FakeDesktop::default());
    let message = "https://example.com is the site, the code is 482913";

    let (_, body) = send_from(&desktop, PHONE, message).await;

    assert_eq!(body, "copied");
    assert_eq!(desktop.actions(), vec![Call::Copied(message.into())]);
}

#[tokio::test]
async fn only_web_links_are_opened() {
    // Anything the OS would hand to another app (files, custom schemes) is
    // treated as text, so a sender can never launch something other than a web page.
    for not_a_web_link in ["file:///etc/passwd", "httpfoo", "ssh://host", "http://"] {
        let desktop = Arc::new(FakeDesktop::default());

        let (_, body) = send_from(&desktop, PHONE, not_a_web_link).await;

        assert_eq!(body, "copied", "{not_a_web_link}");
        assert_eq!(desktop.actions(), vec![Call::Copied(not_a_web_link.into())]);
    }
}

#[tokio::test]
async fn a_link_with_stray_whitespace_around_it_is_still_opened() {
    let desktop = Arc::new(FakeDesktop::default());

    let (_, body) = send_from(&desktop, PHONE, "  http://example.com/a\n").await;

    assert_eq!(body, "opened");
    assert_eq!(
        desktop.actions(),
        vec![Call::Opened("http://example.com/a".into())]
    );
}

#[tokio::test]
async fn an_empty_message_is_rejected_and_nothing_happens() {
    for empty in ["", "  \n"] {
        let desktop = Arc::new(FakeDesktop::default());

        let (status, _) = send_from(&desktop, PHONE, empty).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(desktop.nothing_happened());
    }
}

#[tokio::test]
async fn a_device_that_is_not_allowed_is_refused_and_nothing_happens() {
    let desktop = Arc::new(FakeDesktop::default());
    let living_room_tv = "100.64.0.30";

    let (status, _) = send_from(&desktop, living_room_tv, "https://example.com").await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(desktop.nothing_happened());
}

#[tokio::test]
async fn copied_text_is_announced_without_revealing_it() {
    // What is sent is often a password or a one-time code; it must not
    // end up readable in a notification banner or the notification history.
    let desktop = Arc::new(FakeDesktop::default());

    send_from(&desktop, PHONE, "hunter2-s3cret").await;

    let notifications = desktop.notifications();
    assert_eq!(notifications.len(), 1);
    assert!(
        !notifications[0].contains("hunter2-s3cret"),
        "{}",
        notifications[0]
    );
}

#[tokio::test]
async fn an_opened_link_is_announced_by_its_site_only() {
    // The rest of a link can carry a sign-in token.
    let desktop = Arc::new(FakeDesktop::default());

    send_from(&desktop, PHONE, "https://example.com/login?token=s3cret").await;

    assert_eq!(
        desktop.notifications(),
        vec!["Opened example.com".to_owned()]
    );
}

#[tokio::test]
async fn the_sender_is_told_when_the_computer_could_not_do_it() {
    for message in ["https://example.com", "482913"] {
        let desktop = Arc::new(FakeDesktop {
            broken: true,
            ..Default::default()
        });

        let (status, _) = send_from(&desktop, PHONE, message).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{message}");
        assert!(desktop.nothing_happened(), "{message}");
    }
}

#[tokio::test]
async fn a_web_page_open_on_an_allowed_device_cannot_send() {
    // A page in the phone's browser can post here from the phone's address.
    // Browsers always say where such a request comes from; real senders never do.
    let desktop = Arc::new(FakeDesktop::default());
    let from_a_web_page = [("origin", "https://evil.example")];

    let (status, _) =
        send_with_headers(&desktop, PHONE, "https://evil.example/x", &from_a_web_page).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(desktop.nothing_happened());
}

#[tokio::test]
async fn copied_text_loses_the_stray_whitespace_around_it() {
    // A password pasted with a trailing newline is a wrong password.
    let desktop = Arc::new(FakeDesktop::default());

    send_from(&desktop, PHONE, " hunter2 s3cret\n").await;

    assert_eq!(
        desktop.actions(),
        vec![Call::Copied("hunter2 s3cret".into())]
    );
}

#[tokio::test]
async fn a_link_hidden_behind_control_characters_is_opened_clean() {
    let desktop = Arc::new(FakeDesktop::default());

    send_from(&desktop, PHONE, "\u{1}https://example.com/a").await;

    assert_eq!(
        desktop.actions(),
        vec![Call::Opened("https://example.com/a".into())]
    );
}
