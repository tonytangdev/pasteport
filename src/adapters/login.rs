//! Starting the agent when the person logs in. macOS only so far: it starts
//! whatever the property lists in `~/Library/LaunchAgents` describe.

use std::path::PathBuf;
use std::{env, fs, io};

pub(crate) const IS_POSSIBLE: bool = cfg!(target_os = "macos");

const LABEL: &str = "io.github.tonytangdev.phonepaste.desktop";

pub(crate) fn is_on() -> bool {
    IS_POSSIBLE && description().is_ok_and(|file| file.exists())
}

pub(crate) fn set(on: bool) -> io::Result<()> {
    let file = description()?;
    if !on {
        return fs::remove_file(file);
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // The arguments it runs with now name the devices, and there is nowhere
    // else to find them after a login.
    let program = env::current_exe()?.display().to_string();
    let command = std::iter::once(program)
        .chain(env::args().skip(1))
        .map(|part| escaped(&part))
        .collect::<Vec<_>>()
        .join("</string><string>");
    fs::write(
        file,
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{LABEL}</string>
<key>AssociatedBundleIdentifiers</key><string>{LABEL}</string>
<key>ProgramArguments</key><array><string>{command}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#
        ),
    )
}

fn description() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or(io::ErrorKind::NotFound)?;
    Ok(home.join(format!("Library/LaunchAgents/{LABEL}.plist")))
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
