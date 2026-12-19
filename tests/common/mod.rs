//! A stand-in for the computer the agent runs on.

pub(crate) mod computer;

use std::net::IpAddr;
use std::sync::Mutex;

use phonepaste::{Desktop, Failure, Fingerprint, PairedDevice, Sound};

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum Call {
    Opened(String),
    Copied(String),
    Notified(String, Sound),
}

#[derive(Default)]
pub(crate) struct FakeDesktop {
    pub(crate) calls: Mutex<Vec<Call>>,
    pub(crate) broken: bool,
    /// What is on this computer's clipboard.
    pub(crate) clipboard: String,
    pub(crate) addresses: Vec<IpAddr>,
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
            .filter(|c| !matches!(c, Call::Notified(..)))
            .collect()
    }

    pub(crate) fn notifications(&self) -> Vec<String> {
        self.recorded()
            .into_iter()
            .filter_map(|c| match c {
                Call::Notified(message, _) => Some(message),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn sounds(&self) -> Vec<Sound> {
        self.recorded()
            .into_iter()
            .filter_map(|c| match c {
                Call::Notified(_, sound) => Some(sound),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn nothing_happened(&self) -> bool {
        self.recorded().is_empty()
    }
}

impl Desktop for FakeDesktop {
    fn open_url(&self, url: &str) -> Result<(), Failure> {
        if self.broken {
            return Err(Failure::LinkNotOpened);
        }
        self.record(Call::Opened(url.into()));
        Ok(())
    }
    fn copy_text(&self, text: &str) -> Result<(), Failure> {
        if self.broken {
            return Err(Failure::ClipboardOutOfReach);
        }
        self.record(Call::Copied(text.into()));
        Ok(())
    }
    fn read_text(&self) -> Result<String, Failure> {
        if self.broken {
            return Err(Failure::ClipboardNotRead);
        }
        Ok(self.clipboard.clone())
    }
    fn notify(&self, message: &str, sound: Sound) {
        self.record(Call::Notified(message.into(), sound));
    }
    fn addresses(&self) -> Vec<IpAddr> {
        self.addresses.clone()
    }
}

/// A paired device that can receive; its name decides its certificate.
pub(crate) fn device(name: &str) -> PairedDevice {
    PairedDevice {
        fingerprint: Fingerprint::of_certificate(name.as_bytes()),
        name: name.into(),
        identifier: Some("id1234".into()),
        tailscale: None,
        collects: false,
        number: None,
    }
}
