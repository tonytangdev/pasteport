//! The hotkey that sends the clipboard.

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};

pub(crate) const NAME: &str = if cfg!(target_os = "macos") {
    "Ctrl+Option+Cmd+V"
} else {
    "Ctrl+Alt+Win+V"
};

/// Claims the hotkey until the manager it returns is dropped. The operating
/// system wants this done on the thread that runs the event loop.
pub(crate) fn claim() -> Result<GlobalHotKeyManager, global_hotkey::Error> {
    let hotkeys = GlobalHotKeyManager::new()?;
    hotkeys.register(HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META),
        Code::KeyV,
    ))?;
    Ok(hotkeys)
}
