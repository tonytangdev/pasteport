//! The computer the agent runs on: its browser, clipboard and notifications.

use std::net::IpAddr;

use phonepaste::{Desktop, Failure};

use super::network;

pub(crate) struct ThisComputer;

impl Desktop for ThisComputer {
    fn open_url(&self, url: &str) -> Result<(), Failure> {
        // The crate's own error quotes the whole link.
        open::that(url).map_err(|_| Failure::LinkNotOpened)
    }

    fn copy_text(&self, text: &str) -> Result<(), Failure> {
        let mut clipboard = arboard::Clipboard::new().map_err(|_| Failure::ClipboardOutOfReach)?;
        let set = clipboard.set();
        // Ask clipboard managers and history not to keep it: it may be a password.
        #[cfg(target_os = "macos")]
        let set = arboard::SetExtApple::exclude_from_history(set);
        #[cfg(windows)]
        let set = arboard::SetExtWindows::exclude_from_history(set);
        set.text(text).map_err(|_| Failure::TextNotCopied)
    }

    fn read_text(&self) -> Result<String, Failure> {
        let mut clipboard = arboard::Clipboard::new().map_err(|_| Failure::ClipboardOutOfReach)?;
        match clipboard.get_text() {
            Ok(text) => Ok(text),
            // An image or a file is on the clipboard, or nothing at all.
            Err(arboard::Error::ContentNotAvailable) => Ok(String::new()),
            Err(_) => Err(Failure::ClipboardNotRead),
        }
    }

    fn notify(&self, message: &str) {
        let message = message.to_owned();
        // Showing a notification can block; never hold up the reply for it.
        std::thread::spawn(move || {
            if let Err(reason) = show_notification(&message) {
                eprintln!("phonepaste: could not show a notification: {reason}");
            }
        });
    }

    fn addresses(&self) -> Vec<IpAddr> {
        network::machine_addresses()
    }
}

/// macOS only shows notifications from a signed app bundle, which a bare
/// binary is not, so the system's own script runner shows it instead. The
/// message is passed as an argument, never spliced into the script.
#[cfg(target_os = "macos")]
fn show_notification(message: &str) -> Result<(), String> {
    let status = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv"])
        .args([
            "-e",
            "display notification (item 1 of argv) with title \"PhonePaste\"",
        ])
        .args(["-e", "end run", "--", message])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("osascript: {status}"))
    }
}

#[cfg(not(target_os = "macos"))]
fn show_notification(message: &str) -> Result<(), String> {
    notify_rust::Notification::new()
        .summary("PhonePaste")
        .body(message)
        .show()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
