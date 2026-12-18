//! Stands in for the tray where there is none (Linux): the terminal says what
//! the menu would.

use std::convert::Infallible;

/// Nothing can be picked without a menu.
#[expect(dead_code, reason = "the event loop handles the choices a tray offers")]
pub(crate) enum Choice {
    LaunchAtLogin,
    Quit,
}

pub(crate) struct Tray;

#[expect(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    reason = "has the shape of the tray that other systems show"
)]
impl Tray {
    pub(crate) fn new(
        _chosen: impl Fn(Choice) + Send + Sync + 'static,
    ) -> Result<Self, Infallible> {
        Ok(Self)
    }

    pub(crate) fn show_status(&self, status: &str) {
        eprintln!("pasteport: {status}");
    }

    pub(crate) fn show_hotkey(&self, what_it_does: &str) {
        eprintln!("pasteport: {what_it_does}");
    }

    pub(crate) fn switch_launch_at_login(&self) {}
}
