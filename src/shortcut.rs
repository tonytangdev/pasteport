//! Which keys send the clipboard to which device.

use std::fmt;
use std::ops::RangeInclusive;

use crate::{Devices, Fingerprint, PairedDevice};

/// One key each, so a tenth device has none.
pub(crate) const NUMBERS: RangeInclusive<u8> = 1..=9;

/// The last key of a combination; the ones held down with it are always the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    /// To the device picked in the menu.
    Usual,
    /// Always to the device with this number.
    Number(u8),
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usual => f.write_str("V"),
            Self::Number(number) => number.fmt(f),
        }
    }
}

impl Devices {
    /// The shortcuts that lead to a device, so that other apps can have the rest.
    #[must_use]
    pub fn shortcuts(&self) -> Vec<(Shortcut, PairedDevice)> {
        let usual = self.hotkey_goes_to();
        let numbered = self
            .all()
            .into_iter()
            .filter_map(|device| Some((Shortcut::Number(device.number?), device)));
        usual
            .into_iter()
            .map(|device| (Shortcut::Usual, device))
            .chain(numbered)
            .collect()
    }

    #[must_use]
    pub fn device_for(&self, shortcut: Shortcut) -> Option<PairedDevice> {
        let mut all = self.shortcuts().into_iter();
        all.find(|(s, _)| *s == shortcut).map(|(_, device)| device)
    }

    /// The one to tell the person about, once `device` can receive; the usual
    /// one, if it leads there.
    pub(crate) fn shortcut_to(&self, device: &Fingerprint) -> Option<Shortcut> {
        let mut all = self.shortcuts().into_iter();
        all.find(|(_, d)| d.fingerprint == *device && d.can_receive())
            .map(|(s, _)| s)
    }
}
