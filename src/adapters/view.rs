//! What the menu shows, and what can be picked in it.

use pasteport::{Fingerprint, PairedDevice};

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

pub(crate) enum Choice {
    AddDevice,
    StopAdding,
    UseWifi,
    HotkeyTo(Fingerprint),
    Remove(Fingerprint),
    LaunchAtLogin,
    Quit,
}
