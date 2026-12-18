//! A stand-in for the computer the agent runs on.
#![allow(dead_code)]

use std::sync::Mutex;

use pasteport::Desktop;

#[derive(Debug, PartialEq, Clone)]
pub enum Call {
    Opened(String),
    Copied(String),
    Notified(String),
}

#[derive(Default)]
pub struct FakeDesktop {
    pub calls: Mutex<Vec<Call>>,
    pub broken: bool,
    /// What is on this computer's clipboard.
    pub clipboard: String,
}

impl FakeDesktop {
    /// What the desktop did, ignoring notifications.
    pub fn actions(&self) -> Vec<Call> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| !matches!(c, Call::Notified(_)))
            .cloned()
            .collect()
    }
}

impl FakeDesktop {
    pub fn notifications(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter_map(|c| match c {
                Call::Notified(message) => Some(message.clone()),
                _ => None,
            })
            .collect()
    }

    pub fn nothing_happened(&self) -> bool {
        self.calls.lock().unwrap().is_empty()
    }
}

impl Desktop for FakeDesktop {
    fn open_url(&self, url: &str) -> Result<(), String> {
        if self.broken {
            return Err("no browser".into());
        }
        self.calls.lock().unwrap().push(Call::Opened(url.into()));
        Ok(())
    }
    fn copy_text(&self, text: &str) -> Result<(), String> {
        if self.broken {
            return Err("no clipboard".into());
        }
        self.calls.lock().unwrap().push(Call::Copied(text.into()));
        Ok(())
    }
    fn read_text(&self) -> Result<String, String> {
        if self.broken {
            return Err("no clipboard".into());
        }
        Ok(self.clipboard.clone())
    }
    fn notify(&self, message: &str) {
        self.calls
            .lock()
            .unwrap()
            .push(Call::Notified(message.into()));
    }
}
