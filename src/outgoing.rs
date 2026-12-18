//! Sending this computer's clipboard to a paired device.

use crate::{Desktop, PairedDevice, log_problem};

/// Takes content to a device, encrypted for it alone.
pub trait Courier: Send + Sync {
    /// The status the device replied with. Nothing may leave this computer
    /// before the device has proved that it holds the certificate it paired with.
    fn deliver(&self, device: &PairedDevice, content: &str) -> Result<u16, Undelivered>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undelivered {
    OutOfReach,
    /// Something answered with another certificate.
    SomeoneElse,
}

/// Sends what is on this computer's clipboard to `device`, and tells the
/// person how it went. The content itself is never shown.
pub fn send_clipboard_to(desktop: &dyn Desktop, courier: &dyn Courier, device: &PairedDevice) {
    let outcome = desktop
        .read_text()
        .map_err(|failure| {
            log_problem(failure);
            "Could not read the clipboard".to_owned()
        })
        .and_then(|content| send(courier, device, &content));
    match outcome {
        Ok(()) => desktop.notify(&format!("Sent to {}", device.name)),
        Err(problem) => desktop.notify(&problem),
    }
}

fn send(courier: &dyn Courier, device: &PairedDevice, content: &str) -> Result<(), String> {
    let name = &device.name;
    if content.trim().is_empty() {
        return Err("Nothing to send: the clipboard is empty".to_owned());
    }
    match courier.deliver(device, content) {
        Ok(200) => Ok(()),
        Ok(403) => Err(format!(
            "{name} no longer knows this computer. Pair them again"
        )),
        Ok(_) => Err(format!("{name} received it but could not use it")),
        Err(Undelivered::SomeoneElse) => Err(format!(
            "Nothing was sent: what answered is not the {name} you paired with. Pair them again"
        )),
        Err(Undelivered::OutOfReach) => Err(format!(
            "Could not reach {name}. Is it on the same Wi-Fi, with pasteport running?"
        )),
    }
}
