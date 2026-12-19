//! The icon in the menu bar or tray, and its menu.

use std::error::Error;
use std::sync::Arc;

use phonepaste::{AboutUpdates, Fingerprint, PairedDevice, Shortcut};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{BadIcon, Icon, TrayIcon, TrayIconBuilder};

pub(crate) use super::view::{Choice, View};
use super::{hotkey, login};

const ADD: &str = "add";
const USE_WIFI: &str = "wifi";
const HOTKEY_TO: &str = "hotkey:";
const REMOVE: &str = "remove:";
const LAUNCH_AT_LOGIN: &str = "launch-at-login";
const UPDATE: &str = "update";
const UPDATES_BY_ITSELF: &str = "updates-by-itself";
const FEEDBACK: &str = "feedback";
const QUIT: &str = "quit";

pub(crate) struct Tray {
    icon: TrayIcon,
    shown: Option<View>,
}

impl Tray {
    pub(crate) fn new(
        chosen: impl Fn(Choice) + Send + Sync + 'static,
    ) -> Result<Self, Box<dyn Error>> {
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(choice) = choice(event.id.as_ref()) {
                chosen(choice);
            }
        })));
        let icon = TrayIconBuilder::new().build()?;
        draw(&icon, None)?;
        Ok(Self { icon, shown: None })
    }

    pub(crate) fn show(&mut self, view: View) {
        // A new menu closes the open one, so only when there is something new.
        if self.shown.as_ref() == Some(&view) {
            return;
        }
        let beside_icon = view.updates.as_ref().and_then(|about| about.beside_icon);
        self.icon.set_title(Some(beside_icon.unwrap_or_default()));
        if let Err(reason) = draw(&self.icon, waiting(&view)) {
            eprintln!("phonepaste: could not change the icon: {reason}");
        }
        match menu(&view) {
            Ok(menu) => self.icon.set_menu(Some(Box::new(menu))),
            Err(reason) => eprintln!("phonepaste: could not show the menu: {reason}"),
        }
        self.shown = Some(view);
    }

    pub(crate) fn launches_at_login() -> bool {
        login::is_on()
    }

    pub(crate) fn switch_launch_at_login() {
        if let Err(reason) = login::set(!login::is_on()) {
            eprintln!("phonepaste: could not change launch at login: {reason}");
        }
    }
}

fn choice(id: &str) -> Option<Choice> {
    if let Some(device) = id.strip_prefix(HOTKEY_TO) {
        return Fingerprint::from_hex(device).map(Choice::HotkeyTo);
    }
    if let Some(device) = id.strip_prefix(REMOVE) {
        return Fingerprint::from_hex(device).map(Choice::Remove);
    }
    match id {
        ADD => Some(Choice::AddDevice),
        USE_WIFI => Some(Choice::UseWifi),
        LAUNCH_AT_LOGIN => Some(Choice::LaunchAtLogin),
        UPDATE => Some(Choice::Update),
        UPDATES_BY_ITSELF => Some(Choice::UpdatesByItself),
        FEEDBACK => Some(Choice::SendFeedback),
        QUIT => Some(Choice::Quit),
        _ => None,
    }
}

fn menu(view: &View) -> Result<Menu, tray_icon::menu::Error> {
    let menu = Menu::new();
    menu.append(&MenuItem::new(&view.status, false, None))?;
    if let Some(text) = &view.about_scripts {
        menu.append(&MenuItem::new(text, false, None))?;
    }
    menu.append(&PredefinedMenuItem::separator())?;
    if let Some(about) = waiting(view) {
        append_updates(&menu, about)?;
        menu.append(&PredefinedMenuItem::separator())?;
    }
    for device in &view.devices {
        let shortcuts: Vec<_> = view
            .shortcuts
            .iter()
            .filter(|(_, to)| *to == device.fingerprint)
            .map(|(shortcut, _)| *shortcut)
            .collect();
        menu.append(&about(device, &shortcuts)?)?;
    }
    menu.append(&MenuItem::with_id(ADD, "Add a device…", true, None))?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&CheckMenuItem::with_id(
        USE_WIFI,
        "Use the local network",
        true,
        view.use_wifi,
        None,
    ))?;
    menu.append(&CheckMenuItem::with_id(
        LAUNCH_AT_LOGIN,
        "Launch at login",
        login::is_possible(),
        view.at_login,
        None,
    ))?;
    if let Some(about) = &view.updates {
        menu.append(&CheckMenuItem::with_id(
            UPDATES_BY_ITSELF,
            "Check for updates every day",
            true,
            about.by_itself,
            None,
        ))?;
    }
    menu.append(&PredefinedMenuItem::separator())?;
    if let Some(about) = view.updates.as_ref().filter(|about| !about.is_waiting) {
        append_updates(&menu, about)?;
    }
    menu.append(&MenuItem::with_id(FEEDBACK, "Send feedback…", true, None))?;
    menu.append(&MenuItem::with_id(QUIT, "Quit PhonePaste", true, None))?;
    Ok(menu)
}

fn waiting(view: &View) -> Option<&AboutUpdates> {
    view.updates.as_ref().filter(|about| about.is_waiting)
}

fn append_updates(menu: &Menu, about: &AboutUpdates) -> Result<(), tray_icon::menu::Error> {
    menu.append(&MenuItem::new(&about.version, false, None))?;
    if let Some(action) = &about.action {
        menu.append(&MenuItem::with_id(UPDATE, action, true, None))?;
    }
    Ok(())
}

fn about(device: &PairedDevice, shortcuts: &[Shortcut]) -> Result<Submenu, tray_icon::menu::Error> {
    let keys: Vec<_> = shortcuts.iter().copied().map(hotkey::name).collect();
    let note = if device.can_receive() {
        keys.join("  ")
    } else {
        "(only sends so far)".to_owned()
    };
    let entry = Submenu::new(format!("{}  {note}", device.name).trim(), true);
    if device.can_receive() {
        entry.append(&CheckMenuItem::with_id(
            format!("{HOTKEY_TO}{}", device.fingerprint),
            format!("{} sends the clipboard here", hotkey::name(Shortcut::Usual)),
            true,
            shortcuts.contains(&Shortcut::Usual),
            None,
        ))?;
    } else {
        entry.append(&MenuItem::new(
            "To send to it, open the newest PhonePaste there",
            false,
            None,
        ))?;
    }
    entry.append(&MenuItem::with_id(
        format!("{REMOVE}{}", device.fingerprint),
        "Remove this device",
        true,
        None,
    ))?;
    Ok(entry)
}

/// How solid each dot of the 36 by 36 picture is. Kept raw so that the agent
/// needs no image decoder.
const DOTS: &[u8] = include_bytes!("../../assets/tray-icon.alpha");
const DOTS_ACROSS: u32 = 36;

/// The same picture with a badge, for when a newer version waits.
const DOTS_WITH_BADGE: &[u8] = include_bytes!("../../assets/tray-icon-update.alpha");

fn draw(icon: &TrayIcon, waiting: Option<&AboutUpdates>) -> Result<(), Box<dyn Error>> {
    let dots = if waiting.is_some() {
        DOTS_WITH_BADGE
    } else {
        DOTS
    };
    // macOS colours a template to suit its menu bar.
    #[cfg(target_os = "macos")]
    icon.set_icon_templated(Some(picture(dots)?))?;
    #[cfg(not(target_os = "macos"))]
    icon.set_icon(Some(picture(dots)?))?;
    // VoiceOver and a resting pointer get words for what the badge says.
    let words = waiting.and_then(|about| about.action.as_deref());
    icon.set_tooltip(Some(words.unwrap_or("PhonePaste")))?;
    Ok(())
}

fn picture(dots: &[u8]) -> Result<Icon, BadIcon> {
    // A blue that shows on the light and the dark taskbars of Windows.
    let pixels = dots.iter().flat_map(|solid| [0x3B, 0x82, 0xF6, *solid]);
    Icon::from_rgba(pixels.collect(), DOTS_ACROSS, DOTS_ACROSS)
}
