//! The HTTP API, with a fake desktop behind it.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::serve::Listener;
use tokio::net::{TcpListener, TcpStream};

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::{Call, FakeDesktop};
use phonepaste::Sound;

const PHONE: &str = "100.64.0.20";

/// A real socket on localhost whose callers all seem to come from `sender`.
struct ListenerCalledBy {
    sender: SocketAddr,
    socket: TcpListener,
}

impl Listener for ListenerCalledBy {
    type Io = TcpStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (TcpStream, SocketAddr) {
        let (connection, _) = Listener::accept(&mut self.socket).await;
        (connection, self.sender)
    }

    fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

/// Starts the agent, which allows only the phone; returns where it listens.
async fn agent_called_by(sender: &str, desktop: &Arc<FakeDesktop>) -> SocketAddr {
    let desktop: Arc<FakeDesktop> = Arc::clone(desktop);
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = socket.local_addr().unwrap();
    let listener = ListenerCalledBy {
        sender: SocketAddr::new(sender.parse().unwrap(), 50000),
        socket,
    };
    tokio::spawn(phonepaste::serve(
        listener,
        desktop,
        [PHONE.parse().unwrap()],
    ));
    address
}

async fn send_from(desktop: &Arc<FakeDesktop>, from: &str, body: &str) -> (u16, String) {
    send_with_headers(desktop, from, body, &[]).await
}

async fn send_with_headers(
    desktop: &Arc<FakeDesktop>,
    from: &str,
    body: &str,
    headers: &[(&'static str, &'static str)],
) -> (u16, String) {
    let address = agent_called_by(from, desktop).await;
    let (body, headers) = (body.to_owned(), headers.to_vec());
    tokio::task::spawn_blocking(move || {
        let client: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .into();
        let mut request = client.post(format!("http://{address}/send"));
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let mut response = request.send(body).unwrap();
        let reply = response.body_mut().read_to_string().unwrap();
        (response.status().as_u16(), reply)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn a_link_is_opened_and_not_copied() {
    let desktop = Arc::new(FakeDesktop::default());

    let (status, body) = send_from(&desktop, PHONE, "https://example.com/article?id=7").await;

    assert_eq!(status, 200);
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

    assert_eq!(status, 200);
    assert_eq!(body, "copied");
    assert_eq!(desktop.actions(), vec![Call::Copied("482913".into())]);
}

#[tokio::test]
async fn every_shared_example_is_opened_or_copied_as_agreed_with_the_phone() {
    let examples = include_str!("../protocol/sends.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    for example in examples {
        let mut parts = example.splitn(3, ' ');
        let [outcome, site, content] = [(); 3].map(|()| parts.next().unwrap());
        let desktop = Arc::new(FakeDesktop::default());

        let (_, reply) = send_from(&desktop, PHONE, content).await;

        if outcome == "link" {
            assert_eq!(reply, "opened", "{example}");
            assert_eq!(
                desktop.notifications(),
                [format!("Opened {site}")],
                "{example}"
            );
        } else {
            assert_eq!(reply, "copied", "{example}");
            assert_eq!(desktop.actions(), [Call::Copied(content.into())]);
        }
    }
}

#[tokio::test]
async fn a_message_over_one_mebibyte_is_refused_and_nothing_happens() {
    let desktop = Arc::new(FakeDesktop::default());
    let too_much = "a".repeat(1024 * 1024 + 1);

    let (status, _) = send_from(&desktop, PHONE, &too_much).await;

    assert_eq!(status, 413);
    assert!(desktop.nothing_happened());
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

        assert_eq!(status, 400);
        assert!(desktop.nothing_happened());
    }
}

#[tokio::test]
async fn a_device_that_is_not_allowed_is_refused_and_nothing_happens() {
    let desktop = Arc::new(FakeDesktop::default());
    let living_room_tv = "100.64.0.30";

    let (status, _) = send_from(&desktop, living_room_tv, "https://example.com").await;

    assert_eq!(status, 403);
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
async fn what_arrives_is_heard() {
    for message in ["https://example.com", "482913"] {
        let desktop = Arc::new(FakeDesktop::default());

        send_from(&desktop, PHONE, message).await;

        assert_eq!(desktop.sounds(), [Sound::Arrival], "{message}");
    }
}

#[tokio::test]
async fn the_sender_is_told_when_the_computer_could_not_do_it() {
    for message in ["https://example.com", "482913"] {
        let desktop = Arc::new(FakeDesktop {
            broken: true,
            ..Default::default()
        });

        let (status, _) = send_from(&desktop, PHONE, message).await;

        assert_eq!(status, 500, "{message}");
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

    assert_eq!(status, 403);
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
