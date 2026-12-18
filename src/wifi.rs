//! What the local network gets to see of this computer.

use std::net::IpAddr;

use crate::tailnet::{in_tailscale_range, tailscale_address};
use crate::{Devices, Pairing};

/// What this computer says on the local network so that phones find it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub name: String,
    pub pairing: bool,
}

/// None when there is no phone to find this computer.
#[must_use]
pub fn announcement(devices: &Devices, pairing: &Pairing) -> Option<Announcement> {
    let me = pairing.me();
    if pairing.is_open() {
        Some(Announcement {
            name: me.name.clone(),
            pairing: true,
        })
    } else if devices.use_wifi() && !devices.all().is_empty() {
        // Not the name: it says whose computer this is in every café.
        Some(Announcement {
            name: me.identifier.clone(),
            pairing: false,
        })
    } else {
        None
    }
}

/// Whether to talk at all to whoever calls from `address`.
#[must_use]
pub fn admits(devices: &Devices, pairing: &Pairing, address: IpAddr) -> bool {
    let IpAddr::V4(address) = address else {
        return false;
    };
    let nearby = address.is_private() || address.is_link_local();
    address.is_loopback()
        || in_tailscale_range(address)
        || (nearby && (devices.use_wifi() || pairing.is_open()))
}

/// What the menu says first.
#[must_use]
pub fn status(
    devices: &Devices,
    pairing: &Pairing,
    my_addresses: impl IntoIterator<Item = IpAddr>,
) -> String {
    if pairing.is_open() {
        // Some networks hide devices from each other: then it has to be typed.
        let or_type = tailscale_address(my_addresses)
            .map(|address| format!(", or type {address} there"))
            .unwrap_or_default();
        return format!("Open PhonePaste on your other device, on the same Wi-Fi{or_type}");
    }
    if devices.all().is_empty() {
        "Not paired with any device yet"
    } else if devices.use_wifi() {
        "Ready to send and receive"
    } else {
        "Ready, over Tailscale only"
    }
    .to_owned()
}
