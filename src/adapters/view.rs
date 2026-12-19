//! What the menu shows, and what can be picked in it.

use phonepaste::{AboutUpdates, Fingerprint, PairedDevice, Shortcut};

#[derive(PartialEq, Eq)]
pub(crate) struct View {
    pub(crate) status: String,
    pub(crate) about_scripts: Option<String>,
    pub(crate) devices: Vec<PairedDevice>,
    pub(crate) shortcuts: Vec<(Shortcut, Fingerprint)>,
    pub(crate) use_wifi: bool,
    pub(crate) at_login: bool,
    /// None when it was not made from a release, and has nothing to update to.
    pub(crate) updates: Option<AboutUpdates>,
}

#[cfg_attr(
    not(any(target_os = "macos", windows)),
    expect(dead_code, reason = "without a menu there is nothing to pick")
)]
pub(crate) enum Choice {
    AddDevice,
    UseWifi,
    HotkeyTo(Fingerprint),
    Remove(Fingerprint),
    LaunchAtLogin,
    Update,
    UpdatesByItself,
    SendFeedback,
    Quit,
}

/// What the person did in the window that adds a device.
#[cfg_attr(
    not(target_os = "macos"),
    expect(dead_code, reason = "without a window there is nothing to press")
)]
pub(crate) enum Pressed {
    /// Not a press: the page has loaded.
    Ready,
    /// With the code they were looking at.
    Same(String),
    Different(String),
    Again,
    LaunchAtLogin,
    Close,
}

#[cfg(target_os = "macos")]
impl Pressed {
    pub(crate) fn from_page(said: &str) -> Option<Self> {
        let (what, code) = said.split_once(' ').unwrap_or((said, ""));
        match what {
            "ready" => Some(Self::Ready),
            "same" => Some(Self::Same(code.to_owned())),
            "different" => Some(Self::Different(code.to_owned())),
            "again" => Some(Self::Again),
            "login" => Some(Self::LaunchAtLogin),
            "close" => Some(Self::Close),
            _ => None,
        }
    }
}
