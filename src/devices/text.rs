//! The devices as the text they are kept in.

use std::net::Ipv4Addr;

use super::{Known, PairedDevice};
use crate::Fingerprint;
use crate::tailnet::told_address;

const WIFI_OFF: &str = "wifi off";
const TAILSCALE: &str = "tailscale ";
const COLLECTS: &str = "collects ";
const NUMBER: &str = "number ";

/// One device a line: fingerprint, whether the hotkey sends to it, identifier,
/// name. The name comes last because it may hold spaces. A Tailscale address,
/// collecting and the number have lines of their own, after the device, which older versions
/// skip.
impl Known {
    pub(super) fn place(&mut self, device: &Fingerprint, address: Ipv4Addr) {
        for known in &mut self.devices {
            if known.fingerprint == *device {
                known.tailscale = Some(address);
            }
        }
    }

    pub(super) fn from_text(text: &str) -> Self {
        let mut known = Self::default();
        for line in text.lines() {
            if line == WIFI_OFF {
                known.wifi_off = true;
                continue;
            }
            if let Some((device, address)) = line
                .strip_prefix(TAILSCALE)
                .and_then(|rest| rest.split_once(' '))
                .and_then(|(d, a)| Fingerprint::from_hex(d).zip(told_address(a)))
            {
                known.place(&device, address);
                continue;
            }
            if let Some(device) = line.strip_prefix(COLLECTS).and_then(Fingerprint::from_hex) {
                for known in &mut known.devices {
                    known.collects |= known.fingerprint == device;
                }
                continue;
            }
            if let Some((device, number)) = line
                .strip_prefix(NUMBER)
                .and_then(|rest| rest.split_once(' '))
                .and_then(|(d, n)| Fingerprint::from_hex(d).zip(n.parse().ok()))
            {
                for known in &mut known.devices {
                    if known.fingerprint == device {
                        known.number = Some(number);
                    }
                }
                continue;
            }
            let mut parts = line.splitn(4, ' ');
            let (Some(fingerprint), Some(hotkey), Some(identifier), Some(name)) = (
                parts.next().and_then(Fingerprint::from_hex),
                parts.next(),
                parts.next(),
                parts.next(),
            ) else {
                continue;
            };
            if hotkey == "hotkey" {
                known.hotkey_goes_to = Some(fingerprint);
            }
            known.devices.push(PairedDevice {
                fingerprint,
                name: name.to_owned(),
                identifier: (identifier != "-").then(|| identifier.to_owned()),
                tailscale: None,
                collects: false,
                number: None,
            });
        }
        // Kept by a version that had no numbers yet.
        known.number_devices();
        known
    }

    pub(super) fn to_text(&self) -> String {
        let wifi = if self.wifi_off {
            format!("{WIFI_OFF}\n")
        } else {
            String::new()
        };
        self.devices
            .iter()
            .map(|device| {
                let hotkey = if self.hotkey_goes_to == Some(device.fingerprint) {
                    "hotkey"
                } else {
                    "-"
                };
                let identifier = device.identifier.as_deref().unwrap_or("-");
                let tailscale = device.tailscale.map_or_else(String::new, |address| {
                    format!("{TAILSCALE}{} {address}\n", device.fingerprint)
                });
                let collects = if device.collects {
                    format!("{COLLECTS}{}\n", device.fingerprint)
                } else {
                    String::new()
                };
                let number = device.number.map_or_else(String::new, |number| {
                    format!("{NUMBER}{} {number}\n", device.fingerprint)
                });
                format!(
                    "{} {hotkey} {identifier} {}\n{tailscale}{collects}{number}",
                    device.fingerprint, device.name
                )
            })
            .chain([wifi])
            .collect::<Vec<_>>()
            .concat()
    }
}
