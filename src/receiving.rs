//! Receiving what other devices send.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::header::ORIGIN;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::serve::{Listener, ListenerExt};
use url::Url;

use crate::{Desktop, Sound, log_problem};

/// The phone stops at the same size: see `protocol/sends.txt`.
pub(crate) const LARGEST_MESSAGE_BYTES: usize = 1024 * 1024;

#[derive(Clone)]
struct Agent {
    desktop: Arc<dyn Desktop>,
    allowed_senders: Arc<HashSet<IpAddr>>,
}

/// Answers senders on `listener` until it stops. Only `allowed_senders` may
/// make the desktop do anything.
pub async fn serve(
    listener: impl Listener<Addr = SocketAddr>,
    desktop: Arc<dyn Desktop>,
    allowed_senders: impl IntoIterator<Item = IpAddr>,
) -> io::Result<()> {
    let agent = Agent {
        desktop,
        allowed_senders: Arc::new(allowed_senders.into_iter().collect()),
    };
    let api = Router::new()
        .route("/send", post(send))
        .layer(DefaultBodyLimit::max(LARGEST_MESSAGE_BYTES))
        .with_state(agent);
    // axum says who is calling for its own listener and for any tapped one; the
    // tap itself has nothing to do.
    axum::serve(
        listener.tap_io(|_| {}),
        api.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
}

pub(crate) type Reply = (StatusCode, &'static str);

async fn send(
    State(agent): State<Agent>,
    ConnectInfo(sender): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: String,
) -> Reply {
    if !agent.allowed_senders.contains(&sender.ip()) {
        return NOT_ALLOWED;
    }
    receive(agent.desktop.as_ref(), &headers, &body)
}

pub(crate) const NOT_ALLOWED: Reply = (
    StatusCode::FORBIDDEN,
    "this device is not allowed to send here",
);

/// What a send from an allowed device does.
pub(crate) fn receive(desktop: &dyn Desktop, headers: &HeaderMap, body: &str) -> Reply {
    // Browsers name the page a cross-site request comes from; apps and scripts
    // do not. Without this, any page open on an allowed device could send.
    if headers.contains_key(ORIGIN) {
        return (
            StatusCode::FORBIDDEN,
            "web pages are not allowed to send here",
        );
    }
    let content = body.trim();
    if content.is_empty() {
        return (StatusCode::BAD_REQUEST, "nothing to send");
    }

    let (outcome, reply, announcement) = match web_link(content) {
        Some(link) => {
            // Only the site is announced: the rest of a link can carry a token.
            let site = link.host_str().unwrap_or("a link");
            (
                desktop.open_url(link.as_str()),
                "opened",
                format!("Opened {site}"),
            )
        }
        // The text itself is never announced: it is often a password or a code.
        None => (
            desktop.copy_text(content),
            "copied",
            "Copied to clipboard".to_owned(),
        ),
    };
    match outcome {
        Ok(()) => {
            desktop.notify(&announcement, Sound::Arrival);
            (StatusCode::OK, reply)
        }
        Err(failure) => {
            log_problem(failure);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the computer could not do that",
            )
        }
    }
}

/// What a device gets that came to ask. It is told what this is, so that it
/// needs no rule of its own for what counts as a link.
pub(crate) fn handed_over(content: &str) -> String {
    let content = content.trim();
    match web_link(content) {
        Some(link) => format!("link {}\n{link}", link.host_str().unwrap_or("a link")),
        None => format!("text\n{content}"),
    }
}

/// The content as a link to open, if the whole of it is a single web link.
///
/// The parsed link is what gets opened, never the raw text, so nothing the
/// parser discards (control characters) reaches the operating system. The
/// phone has its own version of this rule: `protocol/sends.txt` holds both to
/// the same answers.
fn web_link(content: &str) -> Option<Url> {
    let candidate = content.trim_matches(char::is_control);
    if candidate.contains(|c: char| c.is_whitespace() || c.is_control()) {
        return None;
    }
    // The parser forgives missing and extra slashes, so it would read the
    // password "http:hunter2" as a link and hand it to the browser.
    let (scheme, rest) = candidate.split_once("://")?;
    let is_web = ["http", "https"]
        .iter()
        .any(|web| scheme.eq_ignore_ascii_case(web));
    if !is_web || rest.starts_with(['/', '\\']) {
        return None;
    }
    Url::parse(candidate).ok()
}
