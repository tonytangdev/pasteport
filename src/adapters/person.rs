//! Asking the person at this computer.

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use phonepaste::Person;

/// A code that the person has to compare, and what to call with their answer.
pub(crate) struct Question {
    pub(crate) code: String,
    pub(crate) answer: Box<dyn FnOnce(bool) + Send>,
}

pub(crate) struct AtThisComputer<Ask> {
    /// Must not wait for the answer: the phone's connection waits for it.
    pub(crate) ask: Ask,
}

impl<Ask: Fn(Question) + Send + Sync> Person for AtThisComputer<Ask> {
    fn compare_codes(&self, _phone: &str, code: &str, answer: Box<dyn FnOnce(bool) + Send>) {
        let code = code.to_owned();
        (self.ask)(Question { code, answer });
    }

    fn random(&self) -> Option<[u8; 32]> {
        let mut bytes = [0; 32];
        SystemRandom::new().fill(&mut bytes).ok()?;
        Some(bytes)
    }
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
