//! The icon in the menu bar or tray, and its menu.

use std::error::Error;
use std::sync::Arc;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{BadIcon, Icon, TrayIcon, TrayIconBuilder};

use super::login;

/// What the person picked in the menu.
pub(crate) enum Choice {
    LaunchAtLogin,
    Quit,
}

const LAUNCH_AT_LOGIN: &str = "launch-at-login";
const QUIT: &str = "quit";

pub(crate) struct Tray {
    /// Kept because dropping it would take the icon away.
    _icon: TrayIcon,
    status: MenuItem,
    hotkey: MenuItem,
    at_login: CheckMenuItem,
}

impl Tray {
    pub(crate) fn new(
        chosen: impl Fn(Choice) + Send + Sync + 'static,
    ) -> Result<Self, Box<dyn Error>> {
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            match event.id.as_ref() {
                LAUNCH_AT_LOGIN => chosen(Choice::LaunchAtLogin),
                QUIT => chosen(Choice::Quit),
                _ => {}
            }
        })));
        let status = MenuItem::new("Starting…", false, None);
        let hotkey = MenuItem::new("The hotkey sends nowhere", false, None);
        let at_login = CheckMenuItem::with_id(
            LAUNCH_AT_LOGIN,
            "Launch at login",
            login::IS_POSSIBLE,
            login::is_on(),
            None,
        );
        let menu = Menu::with_items(&[
            &status,
            &hotkey,
            &PredefinedMenuItem::separator(),
            &at_login,
            &MenuItem::with_id(QUIT, "Quit Pasteport", true, None),
        ])?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Pasteport");
        // macOS colours a template to suit its menu bar.
        #[cfg(target_os = "macos")]
        let icon = icon.with_icon_templated(picture()?);
        #[cfg(not(target_os = "macos"))]
        let icon = icon.with_icon(picture()?);
        Ok(Self {
            _icon: icon.build()?,
            status,
            hotkey,
            at_login,
        })
    }

    pub(crate) fn show_status(&self, status: &str) {
        self.status.set_text(status);
    }

    pub(crate) fn show_hotkey(&self, what_it_does: &str) {
        self.hotkey.set_text(what_it_does);
    }

    /// The click has already moved the tick; afterwards it shows what really
    /// happened.
    pub(crate) fn switch_launch_at_login(&self) {
        if let Err(reason) = login::set(self.at_login.is_checked()) {
            eprintln!("pasteport: could not change launch at login: {reason}");
        }
        self.at_login.set_checked(login::is_on());
    }
}

/// How solid each dot of the 36 by 36 picture is. Kept raw so that the agent
/// needs no image decoder.
const DOTS: &[u8] = include_bytes!("../../assets/tray-icon.alpha");
const DOTS_ACROSS: u32 = 36;

fn picture() -> Result<Icon, BadIcon> {
    // A blue that shows on the light and the dark taskbars of Windows.
    let pixels = DOTS.iter().flat_map(|solid| [0x3B, 0x82, 0xF6, *solid]);
    Icon::from_rgba(pixels.collect(), DOTS_ACROSS, DOTS_ACROSS)
}
