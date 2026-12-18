//! pasteport: send a link or a piece of text to this computer over the tailnet.

use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, State};
use axum::http::header::ORIGIN;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use url::Url;

mod outgoing;
pub use outgoing::{Device, send_clipboard_to};

/// What the agent can do to the computer it runs on.
pub trait Desktop: Send + Sync {
    /// Opens a web link in the default browser.
    ///
    /// # Errors
    ///
    /// The reason the link could not be opened, for the log.
    fn open_url(&self, url: &str) -> Result<(), String>;

    /// Puts text on the clipboard, replacing what was there.
    ///
    /// # Errors
    ///
    /// The reason the text could not be copied, for the log.
    fn copy_text(&self, text: &str) -> Result<(), String>;

    /// The text on the clipboard; empty when it holds none.
    ///
    /// # Errors
    ///
    /// The reason the clipboard could not be read, for the log.
    fn read_text(&self) -> Result<String, String>;

    /// Tells the person at this computer what just happened, in one line.
    fn notify(&self, message: &str);
}

/// Writes a problem to the agent's log. The only place the library prints, so
/// that what was sent (often a password) has one door it must never go through.
#[expect(
    clippy::print_stderr,
    reason = "standard error is the agent's log until it has a real one"
)]
pub(crate) fn log_problem(reason: &str) {
    eprintln!("pasteport: {reason}");
}

#[derive(Clone)]
struct Agent {
    desktop: Arc<dyn Desktop>,
    allowed_senders: Arc<HashSet<IpAddr>>,
}

/// The agent's HTTP API. Only `allowed_senders` may make the desktop do anything.
pub fn app(desktop: Arc<dyn Desktop>, allowed_senders: impl IntoIterator<Item = IpAddr>) -> Router {
    let agent = Agent {
        desktop,
        allowed_senders: Arc::new(allowed_senders.into_iter().collect()),
    };
    Router::new().route("/send", post(send)).with_state(agent)
}

type Reply = (StatusCode, &'static str);

async fn send(
    State(agent): State<Agent>,
    ConnectInfo(sender): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: String,
) -> Reply {
    if !agent.allowed_senders.contains(&sender.ip()) {
        return (
            StatusCode::FORBIDDEN,
            "this device is not allowed to send here",
        );
    }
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
                agent.desktop.open_url(link.as_str()),
                "opened",
                format!("Opened {site}"),
            )
        }
        // The text itself is never announced: it is often a password or a code.
        None => (
            agent.desktop.copy_text(content),
            "copied",
            "Copied to clipboard".to_owned(),
        ),
    };
    match outcome {
        Ok(()) => {
            agent.desktop.notify(&announcement);
            (StatusCode::OK, reply)
        }
        Err(reason) => {
            log_problem(&reason);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the computer could not do that",
            )
        }
    }
}

/// The content as a link to open, if the whole of it is a single web link.
///
/// The parsed link is what gets opened, never the raw text, so nothing the
/// parser discards (control characters) reaches the operating system.
fn web_link(content: &str) -> Option<Url> {
    if content.contains(char::is_whitespace) {
        return None;
    }
    let link = Url::parse(content).ok()?;
    let is_web = matches!(link.scheme(), "http" | "https") && link.has_host();
    is_web.then_some(link)
}

/// The address to listen on: this machine's Tailscale address, if it has one.
///
/// Listening nowhere else keeps the agent unreachable from the local network.
pub fn tailscale_address(machine_addresses: impl IntoIterator<Item = IpAddr>) -> Option<Ipv4Addr> {
    machine_addresses
        .into_iter()
        .find_map(|address| match address {
            IpAddr::V4(v4) if in_tailscale_range(v4) => Some(v4),
            _ => None,
        })
}

/// Whether an address is one Tailscale could have assigned (100.64.0.0/10).
///
/// That range is shared with some carrier networks, so this is necessary, not
/// sufficient: it does not prove the address belongs to the tailnet.
#[must_use]
pub fn in_tailscale_range(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();
    first == 100 && second & 0b1100_0000 == 64
}
