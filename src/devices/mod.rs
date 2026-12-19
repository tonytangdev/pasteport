//! The devices this computer is paired with, and what it remembers of them.

mod text;

use std::net::Ipv4Addr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::shortcut::NUMBERS;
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
    /// The key that always sends to it. Given when it is remembered.
    pub number: Option<u8>,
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

impl Known {
    /// Gives every device a number of its own, also one that cannot receive yet:
    /// keys that do nothing would not say why. One that has a number keeps it whatever happens to the others: the keys are pressed by
    /// habit, and must not send a password elsewhere one day.
    fn number_devices(&mut self) {
        let mut free: Vec<u8> = NUMBERS
            .filter(|n| self.devices.iter().all(|d| d.number != Some(*n)))
            .rev()
            .collect();
        // The low ones are for devices that can be sent to now.
        for can_receive in [true, false] {
            for device in &mut self.devices {
                if device.number.is_none() && device.can_receive() == can_receive {
                    device.number = free.pop();
                }
            }
        }
    }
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

    /// The one device the usual hotkey sends to: never several, since the clipboard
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
            let before = known
                .devices
                .iter_mut()
                .find(|d| d.fingerprint == device.fingerprint);
            if let Some(before) = before {
                let number = before.number;
                *before = PairedDevice { number, ..device };
            } else {
                known.devices.push(device);
            }
            known.number_devices();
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
