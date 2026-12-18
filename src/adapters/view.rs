//! What the menu shows, and what can be picked in it.

use phonepaste::{Fingerprint, PairedDevice};

#[derive(PartialEq, Eq)]
pub(crate) struct View {
    pub(crate) status: String,
    pub(crate) about_scripts: Option<String>,
    pub(crate) devices: Vec<PairedDevice>,
    pub(crate) hotkey_goes_to: Option<Fingerprint>,
    pub(crate) adding: bool,
    pub(crate) use_wifi: bool,
    pub(crate) at_login: bool,
}

#[cfg_attr(
    not(any(target_os = "macos", windows)),
    expect(dead_code, reason = "without a menu there is nothing to pick")
)]
pub(crate) enum Choice {
    AddDevice,
    StopAdding,
    UseWifi,
    HotkeyTo(Fingerprint),
    Remove(Fingerprint),
    LaunchAtLogin,
    Quit,
}
