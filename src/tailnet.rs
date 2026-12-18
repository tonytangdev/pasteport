//! Telling tailnet addresses from all others.

use std::net::{IpAddr, Ipv4Addr};

/// Paired devices tell each other their Tailscale address in this header: see
/// `protocol/pairing.md`.
pub const TAILSCALE_HEADER: &str = "phonepaste-tailscale";

/// The address another device says it has, if Tailscale could have assigned it.
pub(crate) fn told_address(text: &str) -> Option<Ipv4Addr> {
    let address = text.trim().parse().ok()?;
    in_tailscale_range(address).then_some(address)
}

/// This machine's Tailscale address, if it has one.
pub(crate) fn tailscale_address(
    machine_addresses: impl IntoIterator<Item = IpAddr>,
) -> Option<Ipv4Addr> {
    machine_addresses
        .into_iter()
        .find_map(|address| match address {
            IpAddr::V4(v4) if in_tailscale_range(v4) => Some(v4),
            _ => None,
        })
}

/// The addresses a device goes by, given as an address or as a name that
/// `look_up` can resolve. Never empty.
pub(crate) fn addresses_of(
    device: &str,
    look_up: impl Fn(&str) -> std::io::Result<Vec<IpAddr>>,
) -> Result<Vec<IpAddr>, String> {
    // An address is taken at its word; only a name can point somewhere unexpected.
    if let Ok(address) = device.parse() {
        return Ok(vec![address]);
    }
    // A name that resolves outside the tailnet is not the device that was meant.
    let addresses: Vec<IpAddr> = look_up(device)
        .map_err(|e| format!("Could not find the device \"{device}\": {e}"))?
        .into_iter()
        .filter(|ip| matches!(ip, IpAddr::V4(v4) if in_tailscale_range(*v4)))
        .collect();
    if addresses.is_empty() {
        return Err(format!("\"{device}\" is not a device on the tailnet"));
    }
    Ok(addresses)
}

/// Whether an address is one Tailscale could have assigned (100.64.0.0/10).
///
/// That range is shared with some carrier networks, so this is necessary, not
/// sufficient: it does not prove the address belongs to the tailnet.
pub(crate) fn in_tailscale_range(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();
    first == 100 && second & 0b1100_0000 == 64
}
