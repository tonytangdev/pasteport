//! The hotkeys that send the clipboard.

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use phonepaste::Shortcut;

const HELD: &str = if cfg!(target_os = "macos") {
    "⌃⌥⌘"
} else {
    "Ctrl+Alt+Win+"
};

pub(crate) fn name(shortcut: Shortcut) -> String {
    format!("{HELD}{shortcut}")
}

/// The hotkeys that are ours until this is dropped.
pub(crate) struct Claimed {
    wanted: Vec<Shortcut>,
    /// The ones another app has.
    pub(crate) taken: Vec<Shortcut>,
    _ours: GlobalHotKeyManager,
}

impl Claimed {
    /// Whether there is nothing to gain from claiming again.
    pub(crate) fn covers(&self, wanted: &[Shortcut]) -> bool {
        self.wanted == wanted && self.taken.is_empty()
    }
}

/// The operating system wants this done on the thread that runs the event loop.
pub(crate) fn claim(wanted: Vec<Shortcut>) -> Result<Claimed, global_hotkey::Error> {
    let ours = GlobalHotKeyManager::new()?;
    // One that is taken leaves the others working.
    let taken = wanted
        .iter()
        .copied()
        .filter(|shortcut| keys(*shortcut).is_none_or(|keys| ours.register(keys).is_err()))
        .collect();
    Ok(Claimed {
        wanted,
        taken,
        _ours: ours,
    })
}

/// Which one the operating system means by `id`.
pub(crate) fn pressed(id: u32) -> Option<Shortcut> {
    [Shortcut::Usual]
        .into_iter()
        .chain((1..=9).map(Shortcut::Number))
        .find(|shortcut| keys(*shortcut).is_some_and(|keys| keys.id() == id))
}

fn keys(shortcut: Shortcut) -> Option<HotKey> {
    let key = match shortcut {
        Shortcut::Usual => Code::KeyV,
        Shortcut::Number(1) => Code::Digit1,
        Shortcut::Number(2) => Code::Digit2,
        Shortcut::Number(3) => Code::Digit3,
        Shortcut::Number(4) => Code::Digit4,
        Shortcut::Number(5) => Code::Digit5,
        Shortcut::Number(6) => Code::Digit6,
        Shortcut::Number(7) => Code::Digit7,
        Shortcut::Number(8) => Code::Digit8,
        Shortcut::Number(9) => Code::Digit9,
        Shortcut::Number(_) => return None,
    };
    let held = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
    Some(HotKey::new(Some(held), key))
}
