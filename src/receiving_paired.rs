//! Receiving from paired devices, and pairing with new ones.

use std::io;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::header::ORIGIN;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse};
use axum::routing::post;
use axum::serve::{Listener, ListenerExt};

use crate::pairing::{Progress, Refusal};
use crate::receiving::{LARGEST_MESSAGE_BYTES, NOT_ALLOWED, handed_over, receive};
use crate::tailnet::{TAILSCALE_HEADER, tailscale_address};
use crate::{Desktop, Devices, Fingerprint, Outbox, Pairing};

/// Anyone on the network can ask to pair, so there is little to read.
const LARGEST_PAIRING_BYTES: usize = 1024;

#[derive(Clone)]
struct Agent {
    desktop: Arc<dyn Desktop>,
    devices: Arc<Devices>,
    pairing: Pairing,
    outbox: Arc<Outbox>,
}

/// Answers devices on `listener` until it stops. The listener says who calls
/// by the certificate they proved to hold.
pub async fn serve_devices(
    listener: impl Listener<Addr = Fingerprint>,
    desktop: Arc<dyn Desktop>,
    devices: Arc<Devices>,
    pairing: Pairing,
    outbox: Arc<Outbox>,
) -> io::Result<()> {
    let agent = Agent {
        desktop,
        devices,
        pairing,
        outbox,
    };
    let api = Router::new()
        .route("/pair", post(begin))
        .route("/pair/reveal", post(reveal))
        .route("/pair/confirm", post(confirm))
        .route("/collect", post(collect))
        .layer(DefaultBodyLimit::max(LARGEST_PAIRING_BYTES))
        .route(
            "/send",
            post(send).layer(DefaultBodyLimit::max(LARGEST_MESSAGE_BYTES)),
        )
        .with_state(agent);
    axum::serve(
        listener.tap_io(|_| {}),
        api.into_make_service_with_connect_info::<Fingerprint>(),
    )
    .await
}

impl Agent {
    /// Hears where `device` is when away, which it may say in any request.
    fn hear_address(&self, device: &Fingerprint, headers: &HeaderMap) {
        let told = headers.get(TAILSCALE_HEADER).and_then(|v| v.to_str().ok());
        self.devices.hear_address(device, told);
    }

    /// Says in return where this computer is. Only for paired devices.
    fn my_address(&self) -> AppendHeaders<Option<(&'static str, String)>> {
        let address = tailscale_address(self.desktop.addresses());
        AppendHeaders(address.map(|address| (TAILSCALE_HEADER, address.to_string())))
    }
}

async fn send(
    State(agent): State<Agent>,
    ConnectInfo(sender): ConnectInfo<Fingerprint>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if !agent.devices.is_paired(&sender) {
        return NOT_ALLOWED.into_response();
    }
    agent.hear_address(&sender, &headers);
    let (status, reply) = receive(agent.desktop.as_ref(), &headers, &body);
    if status == StatusCode::OK {
        (status, agent.my_address(), reply).into_response()
    } else {
        (status, reply).into_response()
    }
}

/// Hands over what was sent to a device that cannot listen.
async fn collect(
    State(agent): State<Agent>,
    ConnectInfo(device): ConnectInfo<Fingerprint>,
) -> impl IntoResponse {
    if !agent.devices.is_paired(&device) {
        return NOT_ALLOWED.into_response();
    }
    agent.devices.hear_collecting(&device);
    let reply = agent.outbox.take(&device).map_or_else(
        || {
            let shortcut = agent.devices.shortcut_to(&device);
            shortcut.map_or_else(|| "nothing\n".to_owned(), |key| format!("nothing {key}\n"))
        },
        |content| handed_over(&content),
    );
    (agent.my_address(), reply).into_response()
}

type PairingReply = (StatusCode, String);

async fn begin(
    State(agent): State<Agent>,
    ConnectInfo(phone): ConnectInfo<Fingerprint>,
    headers: HeaderMap,
    body: String,
) -> PairingReply {
    if headers.contains_key(ORIGIN) {
        return refused(&Refusal::Closed);
    }
    match agent.pairing.begin(phone, &body) {
        Ok(commitment) => {
            let name = &agent.pairing.me().name;
            (StatusCode::OK, format!("{commitment}\n{name}\n"))
        }
        Err(refusal) => refused(&refusal),
    }
}

async fn reveal(
    State(agent): State<Agent>,
    ConnectInfo(phone): ConnectInfo<Fingerprint>,
    body: String,
) -> PairingReply {
    match agent.pairing.reveal(phone, &body) {
        Ok(secret) => (StatusCode::OK, format!("{secret}\n")),
        Err(refusal) => refused(&refusal),
    }
}

async fn confirm(
    State(agent): State<Agent>,
    ConnectInfo(phone): ConnectInfo<Fingerprint>,
    headers: HeaderMap,
) -> impl IntoResponse {
    match agent.pairing.confirm(phone) {
        Ok(Progress::Waiting) => StatusCode::ACCEPTED.into_response(),
        Ok(Progress::Paired) => {
            agent.hear_address(&phone, &headers);
            let identifier = &agent.pairing.me().identifier;
            (agent.my_address(), format!("{identifier}\n")).into_response()
        }
        Err(refusal) => refused(&refusal).into_response(),
    }
}

fn refused(why: &Refusal) -> PairingReply {
    let (status, reason) = match why {
        Refusal::Closed => (StatusCode::FORBIDDEN, "pairing is not open"),
        Refusal::Busy => (StatusCode::CONFLICT, "another phone is pairing"),
        Refusal::Malformed => (StatusCode::BAD_REQUEST, "not a pairing request"),
        Refusal::NoRandomness => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the computer could not do that",
        ),
    };
    (status, reason.to_owned())
}
