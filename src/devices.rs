//! The devices this computer is paired with, and what it remembers of them.

use std::net::Ipv4Addr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::tailnet::told_address;
use crate::{Failure, Fingerprint, log_problem};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedDevice {
    pub fingerprint: Fingerprint,
    /// What it calls itself. For showing only.
    pub name: String,
    /// What it answers to on the Wi-Fi; none if it can only send.
    pub identifier: Option<String>,
    /// Where it is when it is not on the Wi-Fi, once it has said so.
    pub tailscale: Option<Ipv4Addr>,
    /// Whether it comes to ask for what was sent to it, as an iPhone does,
    /// which cannot listen.
    pub collects: bool,
}

impl PairedDevice {
    #[must_use]
    pub const fn can_receive(&self) -> bool {
        self.identifier.is_some() || self.collects
    }
}

/// Where the devices are kept between two runs.
pub trait Memory: Send + Sync {
    /// Empty when nothing was kept yet.
    fn read(&self) -> String;
    /// Whether it is now kept.
    fn write(&self, text: &str) -> bool;
}

#[derive(Clone, Default)]
struct Known {
    devices: Vec<PairedDevice>,
    hotkey_goes_to: Option<Fingerprint>,
    wifi_off: bool,
}

#[expect(
    missing_debug_implementations,
    reason = "holds whatever keeps the devices, which need not be printable"
)]
pub struct Devices {
    known: Mutex<Known>,
    memory: Box<dyn Memory>,
}

impl Devices {
    #[must_use]
    pub fn recall(memory: Box<dyn Memory>) -> Self {
        Self {
            known: Mutex::new(Known::from_text(&memory.read())),
            memory,
        }
    }

    #[must_use]
    pub fn all(&self) -> Vec<PairedDevice> {
        self.known().devices.clone()
    }

    #[must_use]
    pub fn is_paired(&self, fingerprint: &Fingerprint) -> bool {
        self.known()
            .devices
            .iter()
            .any(|d| d.fingerprint == *fingerprint)
    }

    /// The one device the hotkey sends to: never several, since the clipboard
    /// may hold a password.
    #[must_use]
    pub fn hotkey_goes_to(&self) -> Option<PairedDevice> {
        let known = self.known();
        let chosen = known.hotkey_goes_to?;
        known
            .devices
            .iter()
            .find(|d| d.fingerprint == chosen)
            .cloned()
    }

    pub fn remember(&self, device: PairedDevice) {
        self.change(|known| {
            if known.hotkey_goes_to.is_none() && device.can_receive() {
                known.hotkey_goes_to = Some(device.fingerprint);
            }
            known
                .devices
                .retain(|d| d.fingerprint != device.fingerprint);
            known.devices.push(device);
        });
    }

    /// Keeps the Tailscale address that `device` says it has. Nothing else is
    /// taken, and the last one stays when it says nothing.
    pub(crate) fn hear_address(&self, device: &Fingerprint, told: Option<&str>) {
        let Some(address) = told.and_then(told_address) else {
            return;
        };
        let is_news = self
            .all()
            .iter()
            .any(|d| d.fingerprint == *device && d.tailscale != Some(address));
        // It comes with every send, which should not write the file every time.
        if is_news {
            self.change(|known| known.place(device, address));
        }
    }

    /// `device` has asked for what was sent to it. Pairing does not say that it
    /// will, so the first time counts as pairing with a device that can receive.
    pub(crate) fn hear_collecting(&self, device: &Fingerprint) {
        let news = self.all().into_iter().find(|d| d.fingerprint == *device);
        if let Some(device) = news.filter(|d| !d.collects) {
            self.remember(PairedDevice {
                collects: true,
                ..device
            });
        }
    }

    pub fn forget(&self, fingerprint: &Fingerprint) {
        self.change(|known| {
            known.devices.retain(|d| d.fingerprint != *fingerprint);
            // Not handed to another device: that would send the next clipboard
            // somewhere the person did not choose.
            known.hotkey_goes_to = known.hotkey_goes_to.filter(|f| f != fingerprint);
        });
    }

    pub fn send_hotkey_to(&self, fingerprint: &Fingerprint) {
        self.change(|known| {
            if known
                .devices
                .iter()
                .any(|d| d.fingerprint == *fingerprint && d.can_receive())
            {
                known.hotkey_goes_to = Some(*fingerprint);
            }
        });
    }

    /// Whether sending may use the local network, and not only the tailnet.
    #[must_use]
    pub fn use_wifi(&self) -> bool {
        !self.known().wifi_off
    }

    pub fn set_wifi(&self, on: bool) {
        self.change(|known| known.wifi_off = !on);
    }

    fn change(&self, how: impl FnOnce(&mut Known)) {
        let mut known = self.known();
        how(&mut known);
        if !self.memory.write(&known.to_text()) {
            log_problem(Failure::DevicesNotKept);
        }
    }

    fn known(&self) -> MutexGuard<'_, Known> {
        // Every change is complete before the lock is let go.
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

const WIFI_OFF: &str = "wifi off";
const TAILSCALE: &str = "tailscale ";
const COLLECTS: &str = "collects ";

/// One device a line: fingerprint, whether the hotkey sends to it, identifier,
/// name. The name comes last because it may hold spaces. A Tailscale address and
/// collecting have lines of their own, after the device, which older versions
/// skip.
impl Known {
    fn place(&mut self, device: &Fingerprint, address: Ipv4Addr) {
        for known in &mut self.devices {
            if known.fingerprint == *device {
                known.tailscale = Some(address);
            }
        }
    }

    fn from_text(text: &str) -> Self {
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
            });
        }
        known
    }

    fn to_text(&self) -> String {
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
                format!(
                    "{} {hotkey} {identifier} {}\n{tailscale}{collects}",
                    device.fingerprint, device.name
                )
            })
            .chain([wifi])
            .collect::<Vec<_>>()
            .concat()
    }
}
