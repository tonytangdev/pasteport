//! Asking the person at this computer.

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use phonepaste::Person;

pub(crate) struct AtThisComputer;

impl Person for AtThisComputer {
    fn compare_codes(&self, phone: &str, code: &str, answer: Box<dyn FnOnce(bool) + Send>) {
        let (first, last) = code.split_at_checked(3).unwrap_or((code, ""));
        let question = format!(
            "{phone} wants to pair with this computer.\n\n{first} {last}\n\n\
             Does {phone} show the same code?"
        );
        // Waits for a person, which the connection must not.
        std::thread::spawn(move || answer(ask(&question)));
    }

    fn random(&self) -> Option<[u8; 32]> {
        let mut bytes = [0; 32];
        SystemRandom::new().fill(&mut bytes).ok()?;
        Some(bytes)
    }
}

/// The question is passed as an argument, never spliced into the script: it
/// holds a name that a stranger can choose.
#[cfg(target_os = "macos")]
fn ask(question: &str) -> bool {
    const YES: &str = "Same code";
    std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv"])
        .args(["-e", "activate"])
        .args([
            "-e",
            "display dialog (item 1 of argv) with title \"PhonePaste\" \
             buttons {\"Cancel\", (item 2 of argv)} cancel button 1 giving up after 120",
        ])
        .args(["-e", "end run", "--", question, YES])
        .output()
        .is_ok_and(|said| {
            // Giving up names no button.
            String::from_utf8_lossy(&said.stdout).contains(&format!("button returned:{YES}"))
        })
}

#[cfg(not(target_os = "macos"))]
fn ask(_question: &str) -> bool {
    eprintln!("phonepaste: pairing is only possible on a Mac so far");
    false
}

/// What phones show while they look for this computer.
pub(crate) fn computer_name() -> String {
    let name = if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/sbin/scutil")
            .args(["--get", "ComputerName"])
            .output()
            .ok()
            .and_then(|said| String::from_utf8(said.stdout).ok())
    } else {
        std::env::var("COMPUTERNAME").ok()
    };
    let name = name.unwrap_or_default().trim().to_owned();
    if name.is_empty() {
        "Computer".to_owned()
    } else {
        name
    }
}
