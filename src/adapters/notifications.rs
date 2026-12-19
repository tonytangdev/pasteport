//! Showing a notification on this computer.

use phonepaste::Sound;

/// Blocks until the system has taken it, which on a Mac includes the person
/// answering whether `PhonePaste` may notify them at all.
#[cfg(target_os = "macos")]
pub(super) fn show(message: &str, sound: Sound) -> Result<(), String> {
    use mac_usernotifications::{Notification, blocking, check_bundle};

    // Apple's notification centre stops a program that is not in an app.
    if check_bundle().is_err() {
        return show_without_an_app(message);
    }
    // Asks the person once; macOS remembers the answer. A no is theirs to give,
    // so nothing is shown another way.
    if !blocking::request_auth().map_err(|e| e.to_string())? {
        return Ok(());
    }
    // scripts/build-mac-app.sh puts the sound in the app.
    let sound = match sound {
        Sound::Arrival => Some("arrival.wav"),
        Sound::Silent => None,
    };
    Notification::new()
        .title("PhonePaste")
        .message(message)
        .maybe_sound(sound)
        .send_blocking()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Blocks until the person answers, which can be never. Whether it was a yes.
#[cfg(target_os = "macos")]
pub(super) fn offer(message: &str, button: &str) -> Result<bool, String> {
    use mac_usernotifications::{Action, Notification, block_on, blocking, check_bundle};

    if check_bundle().is_err() || !blocking::request_auth().map_err(|e| e.to_string())? {
        return Ok(false);
    }
    let shown = Notification::new()
        .title("PhonePaste")
        .message(message)
        .action(Action::button(button, button))
        .send_blocking()
        .map_err(|e| e.to_string())?;
    let answer = block_on(shown.response()).map_err(|e| e.to_string())?;
    Ok(answer.is_default_action() || answer.action_identifier == button)
}

/// Only said, since nothing is ever offered yet where there is no release.
#[cfg(not(target_os = "macos"))]
pub(super) fn offer(message: &str, _button: &str) -> Result<bool, String> {
    show(message, Sound::Silent).map(|()| false)
}

/// For `cargo run`: the system's own script runner shows it, under its own icon
/// and without our sound. The message is passed as an argument, never spliced
/// into the script.
#[cfg(target_os = "macos")]
fn show_without_an_app(message: &str) -> Result<(), String> {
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

/// The sound is only on a Mac so far: the agent has not been run elsewhere.
#[cfg(not(target_os = "macos"))]
pub(super) fn show(message: &str, _sound: Sound) -> Result<(), String> {
    notify_rust::Notification::new()
        .summary("PhonePaste")
        .body(message)
        .show()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
