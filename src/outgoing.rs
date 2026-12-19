//! Sending this computer's clipboard to a paired device.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use crate::receiving::LARGEST_MESSAGE_BYTES;
use crate::tailnet::tailscale_address;
use crate::{Desktop, Devices, Outbox, PairedDevice, Sound, log_problem};

/// The port paired devices listen on, as `protocol/pairing.md` agrees it.
const DEVICE_PORT: u16 = 7778;
const PATIENCE: Duration = Duration::from_secs(4);
/// A device that left a moment ago still seems to be nearby. Enough for one
/// lost packet, and no more while there is another way to try.
const PATIENCE_BEFORE_TAILSCALE: Duration = Duration::from_secs(2);

/// Takes content to a device, encrypted for it alone.
pub trait Courier: Send + Sync {
    /// What the device replied. Nothing may leave this computer before the
    /// device has proved that it holds the certificate it paired with.
    fn deliver(&self, parcel: &Parcel<'_>, route: Route) -> Result<Receipt, Undelivered>;
}

#[expect(
    missing_debug_implementations,
    reason = "holds content, which must not be printed"
)]
pub struct Parcel<'a> {
    pub device: &'a PairedDevice,
    pub content: &'a str,
    /// Where this computer is when away, for the device to know.
    pub my_tailscale: Option<Ipv4Addr>,
}

/// One way to a device. Each says how long to wait for the device to prove
/// itself there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Wherever it is in sight on the local network.
    Nearby { patience: Duration },
    Tailscale {
        address: SocketAddr,
        patience: Duration,
    },
}

#[derive(Clone, Debug)]
pub struct Receipt {
    pub status: u16,
    /// What the device said of its Tailscale address, as it came.
    pub tailscale: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undelivered {
    OutOfReach,
    /// Something answered with another certificate.
    SomeoneElse,
    /// The content left, and nothing came back: it may have arrived.
    CutOff,
}

/// Sends what is on this computer's clipboard to `device`, or leaves it in the
/// `outbox` for one that cannot listen, and tells the person how it went. The content itself is never shown.
pub fn send_clipboard_to(
    desktop: &dyn Desktop,
    courier: &dyn Courier,
    outbox: &Outbox,
    devices: &Devices,
    device: &PairedDevice,
) {
    let outcome = desktop
        .read_text()
        .map_err(|failure| {
            log_problem(failure);
            "Could not read the clipboard".to_owned()
        })
        .and_then(|content| {
            if content.trim().is_empty() {
                return Err("Nothing to send: the clipboard is empty".to_owned());
            }
            if device.identifier.is_none() {
                return leave(outbox, device, &content);
            }
            let parcel = Parcel {
                device,
                content: &content,
                my_tailscale: tailscale_address(desktop.addresses()),
            };
            send(courier, devices, &parcel)
        });
    let (Ok(message) | Err(message)) = outcome;
    desktop.notify(&message, Sound::Silent);
}

fn leave(outbox: &Outbox, device: &PairedDevice, content: &str) -> Result<String, String> {
    let name = &device.name;
    // Short, or the notification cuts it off.
    if !device.collects {
        return Err(format!("Update PhonePaste on {name} first"));
    }
    if content.len() > LARGEST_MESSAGE_BYTES {
        return Err("Nothing was sent: the clipboard holds more than 1 MiB".to_owned());
    }
    outbox.leave(device.fingerprint, content);
    Ok(if outbox.is_taken_soon(&device.fingerprint) {
        format!("Sent to {name}")
    } else {
        format!("Open PhonePaste on {name} to get it")
    })
}

fn send(courier: &dyn Courier, devices: &Devices, parcel: &Parcel<'_>) -> Result<String, String> {
    let name = &parcel.device.name;
    let receipt = by_any_route(courier, parcel);
    match receipt.as_ref().map(|receipt| receipt.status) {
        Ok(200) => {
            let told = receipt.ok().and_then(|receipt| receipt.tailscale);
            devices.hear_address(&parcel.device.fingerprint, told.as_deref());
            Ok(format!("Sent to {name}"))
        }
        Ok(403) => Err(format!(
            "{name} no longer knows this computer. Pair them again"
        )),
        Ok(_) => Err(format!("{name} received it but could not use it")),
        Err(Undelivered::SomeoneElse) => Err(format!(
            "Nothing was sent: what answered is not the {name} you paired with. Pair them again"
        )),
        Err(Undelivered::OutOfReach) => Err(format!(
            "Could not reach {name}. Is PhonePaste running there, on the same Wi-Fi or with \
             Tailscale on both?"
        )),
        Err(Undelivered::CutOff) => Err(format!(
            "The connection to {name} broke. Check there whether it arrived"
        )),
    }
}

fn by_any_route(courier: &dyn Courier, parcel: &Parcel<'_>) -> Result<Receipt, Undelivered> {
    let away = parcel.device.tailscale.map(|address| Route::Tailscale {
        address: SocketAddr::new(address.into(), DEVICE_PORT),
        patience: PATIENCE,
    });
    let nearby = Route::Nearby {
        patience: away.map_or(PATIENCE, |_| PATIENCE_BEFORE_TAILSCALE),
    };
    let mut problem = Undelivered::OutOfReach;
    for route in [Some(nearby), away].into_iter().flatten() {
        match courier.deliver(parcel, route) {
            Err(Undelivered::OutOfReach) => {}
            Err(Undelivered::SomeoneElse) => problem = Undelivered::SomeoneElse,
            // Once it may have arrived it is never sent again: a link would
            // arrive twice.
            ended => return ended,
        }
    }
    Err(problem)
}
