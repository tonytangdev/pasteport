//! Stands in for the tray where there is none (Linux): the terminal says what
//! the menu would.

use std::convert::Infallible;

pub(crate) use super::view::{Choice, View};

#[derive(Default)]
pub(crate) struct Tray {
    said: String,
}

impl Tray {
    #[expect(
        clippy::unnecessary_wraps,
        reason = "has the shape of the tray that other systems show"
    )]
    pub(crate) fn new(
        _chosen: impl Fn(Choice) + Send + Sync + 'static,
    ) -> Result<Self, Infallible> {
        Ok(Self::default())
    }

    pub(crate) fn show(&mut self, view: View) {
        let status = view.about_scripts.unwrap_or(view.status);
        if status != self.said {
            eprintln!("phonepaste: {status}");
            self.said = status;
        }
    }

    pub(crate) const fn launches_at_login() -> bool {
        false
    }

    pub(crate) const fn switch_launch_at_login() {}
}
