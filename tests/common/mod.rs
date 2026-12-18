//! A stand-in for the computer the agent runs on.

use std::sync::Mutex;

use pasteport::Desktop;

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum Call {
    Opened(String),
    Copied(String),
    Notified(String),
}

#[derive(Default)]
pub(crate) struct FakeDesktop {
    pub(crate) calls: Mutex<Vec<Call>>,
    pub(crate) broken: bool,
    /// What is on this computer's clipboard.
    pub(crate) clipboard: String,
}

impl FakeDesktop {
    fn record(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }

    fn recorded(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// What the desktop did, ignoring notifications.
    pub(crate) fn actions(&self) -> Vec<Call> {
        self.recorded()
            .into_iter()
            .filter(|c| !matches!(c, Call::Notified(_)))
            .collect()
    }

    pub(crate) fn notifications(&self) -> Vec<String> {
        self.recorded()
            .into_iter()
            .filter_map(|c| match c {
                Call::Notified(message) => Some(message),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn nothing_happened(&self) -> bool {
        self.recorded().is_empty()
    }
}

impl Desktop for FakeDesktop {
    fn open_url(&self, url: &str) -> Result<(), String> {
        if self.broken {
            return Err("no browser".into());
        }
        self.record(Call::Opened(url.into()));
        Ok(())
    }
    fn copy_text(&self, text: &str) -> Result<(), String> {
        if self.broken {
            return Err("no clipboard".into());
        }
        self.record(Call::Copied(text.into()));
        Ok(())
    }
    fn read_text(&self) -> Result<String, String> {
        if self.broken {
            return Err("no clipboard".into());
        }
        Ok(self.clipboard.clone())
    }
    fn notify(&self, message: &str) {
        self.record(Call::Notified(message.into()));
    }
}
