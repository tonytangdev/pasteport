//! pasteport: send a link or a piece of text to this computer over the tailnet.

mod options;
mod outgoing;
mod receiving;
mod starting;
mod tailnet;

pub use options::Options;
pub use outgoing::{Device, send_clipboard_to};
pub use receiving::serve;
pub use starting::Ready;

/// What the agent can do to the computer it runs on.
pub trait Desktop: Send + Sync {
    fn open_url(&self, url: &str) -> Result<(), Failure>;
    fn copy_text(&self, text: &str) -> Result<(), Failure>;
    /// The text on the clipboard; empty when it holds none.
    fn read_text(&self) -> Result<String, Failure>;
    fn notify(&self, message: &str);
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
    };
    eprintln!("pasteport: {reason}");
}
