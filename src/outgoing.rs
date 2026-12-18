//! Sending this computer's clipboard to another device.

use std::net::SocketAddr;
use std::time::Duration;

use crate::{Desktop, log_problem};

/// Another device running pasteport, as this computer knows it.
#[derive(Clone, Debug)]
pub struct Device {
    /// What the person calls it, for messages.
    pub name: String,
    pub address: SocketAddr,
}

/// Sends what is on this computer's clipboard to `device`, and tells the
/// person how it went. The content itself is never shown.
pub fn send_clipboard_to(desktop: &dyn Desktop, device: &Device) {
    let outcome = desktop
        .read_text()
        .map_err(|failure| {
            log_problem(failure);
            "Could not read the clipboard".to_owned()
        })
        .and_then(|content| send(device, &content));
    match outcome {
        Ok(()) => desktop.notify(&format!("Sent to {}", device.name)),
        Err(problem) => desktop.notify(&problem),
    }
}

fn send(device: &Device, content: &str) -> Result<(), String> {
    let name = &device.name;
    if content.trim().is_empty() {
        return Err("Nothing to send: the clipboard is empty".to_owned());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        // A proxy set for the web must not see what is sent: it goes device to device.
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(4)))
        .build()
        .into();
    let sent = agent
        .post(format!("http://{}/send", device.address))
        .header("Content-Type", "text/plain; charset=utf-8")
        .send(content);
    match sent {
        Ok(_) => Ok(()),
        Err(ureq::Error::StatusCode(403)) => {
            Err(format!("{name} does not allow this computer to send to it"))
        }
        Err(ureq::Error::StatusCode(_)) => Err(format!("{name} received it but could not use it")),
        Err(_) => Err(format!(
            "Could not reach {name}. Is Tailscale on, and pasteport running there?"
        )),
    }
}
