//! `PhonePaste`: send a link or a piece of text to this computer from a paired device.

mod adding;
mod devices;
mod identity;
mod options;
mod outbox;
mod outgoing;
mod pairing;
mod receiving;
mod receiving_paired;
mod releases;
mod shortcut;
mod starting;
mod tailnet;
mod transcript;
mod updating;
mod wifi;

pub use adding::Adding;
pub use devices::{Devices, Memory, PairedDevice};
pub use identity::Fingerprint;
pub use options::Options;
pub use outbox::Outbox;
pub use outgoing::{Courier, Parcel, Receipt, Route, Undelivered, send_clipboard_to};
pub use pairing::{Me, Pairing, Person};
pub use receiving::serve;
pub use receiving_paired::serve_devices;
pub use releases::{NotInstalled, RELEASES, Releases, Version};
pub use shortcut::Shortcut;
pub use starting::Ready;
pub use tailnet::TAILSCALE_HEADER;
pub use updating::{AboutUpdates, Next, Updates};
pub use wifi::{Announcement, admits, announcement, status};

use std::net::IpAddr;

/// What the agent can do to the computer it runs on.
pub trait Desktop: Send + Sync {
    fn open_url(&self, url: &str) -> Result<(), Failure>;
    fn copy_text(&self, text: &str) -> Result<(), Failure>;
    /// The text on the clipboard; empty when it holds none.
    fn read_text(&self) -> Result<String, Failure>;
    fn notify(&self, message: &str, sound: Sound);
    /// Every address this computer has, on any network.
    fn addresses(&self) -> Vec<IpAddr>;
}

/// What is heard with a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// Something came in, while the person may be looking at their phone.
    Arrival,
    /// The person just pressed the hotkey here, and is looking already.
    Silent,
}

/// What the computer could not do.
///
/// Failures are logged, and an error from the system can quote what was sent
/// (often a password), so this has no room for text.
#[derive(Clone, Copy, Debug)]
pub enum Failure {
    LinkNotOpened,
    ClipboardOutOfReach,
    TextNotCopied,
    ClipboardNotRead,
    DevicesNotKept,
    UpdatesNotKept,
}

/// The only place the library prints, so that what was sent has one door it
/// must never go through.
#[expect(
    clippy::print_stderr,
    reason = "standard error is the agent's log until it has a real one"
)]
pub(crate) fn log_problem(failure: Failure) {
    let reason = match failure {
        Failure::LinkNotOpened => "could not open the link",
        Failure::ClipboardOutOfReach => "could not reach the clipboard",
        Failure::TextNotCopied => "could not copy",
        Failure::ClipboardNotRead => "could not read the clipboard",
        Failure::DevicesNotKept => "could not save the paired devices",
        Failure::UpdatesNotKept => "could not save what is known about updates",
    };
    eprintln!("phonepaste: {reason}");
}
