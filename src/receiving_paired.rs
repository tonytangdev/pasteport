//! Receiving from paired devices, and pairing with new ones.

use std::io;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::header::ORIGIN;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::serve::{Listener, ListenerExt};

use crate::pairing::{Progress, Refusal};
use crate::receiving::{LARGEST_MESSAGE_BYTES, NOT_ALLOWED, Reply, receive};
use crate::{Desktop, Devices, Fingerprint, Pairing};

/// Anyone on the network can ask to pair, so there is little to read.
const LARGEST_PAIRING_BYTES: usize = 1024;

#[derive(Clone)]
struct Agent {
    desktop: Arc<dyn Desktop>,
    devices: Arc<Devices>,
    pairing: Pairing,
}

/// Answers devices on `listener` until it stops. The listener says who calls
/// by the certificate they proved to hold.
pub async fn serve_devices(
    listener: impl Listener<Addr = Fingerprint>,
    desktop: Arc<dyn Desktop>,
    devices: Arc<Devices>,
    pairing: Pairing,
) -> io::Result<()> {
    let agent = Agent {
        desktop,
        devices,
        pairing,
    };
    let api = Router::new()
        .route("/pair", post(begin))
        .route("/pair/reveal", post(reveal))
        .route("/pair/confirm", post(confirm))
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

async fn send(
    State(agent): State<Agent>,
    ConnectInfo(sender): ConnectInfo<Fingerprint>,
    headers: HeaderMap,
    body: String,
) -> Reply {
    if !agent.devices.is_paired(&sender) {
        return NOT_ALLOWED;
    }
    receive(agent.desktop.as_ref(), &headers, &body)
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
) -> PairingReply {
    match agent.pairing.confirm(phone) {
        Ok(Progress::Waiting) => (StatusCode::ACCEPTED, String::new()),
        Ok(Progress::Paired) => {
            let identifier = &agent.pairing.me().identifier;
            (StatusCode::OK, format!("{identifier}\n"))
        }
        Err(refusal) => refused(&refusal),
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
