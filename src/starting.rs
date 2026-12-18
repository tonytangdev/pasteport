//! Getting from what the person asked for to an agent that can work.

use std::io;
use std::net::{IpAddr, SocketAddr};

use crate::tailnet::{addresses_of, tailscale_address};
use crate::{Device, Options};

/// Devices listen here; `--port` is this computer's own.
const DEVICE_PORT: u16 = 7777;

/// Everything the agent needs to work, found on the tailnet.
#[derive(Clone, Debug)]
pub struct Ready {
    pub allowed_senders: Vec<IpAddr>,
    pub send_to: Option<Device>,
    /// None when nobody may send, so that nothing is open for no reason.
    pub listen_on: Option<SocketAddr>,
}

impl Ready {
    /// Finds the devices in `options`. An error says what is missing, and is
    /// worth another try: the agent starts at login, often before Tailscale.
    pub fn find(
        options: &Options,
        machine_addresses: impl IntoIterator<Item = IpAddr>,
        look_up: impl Fn(&str) -> io::Result<Vec<IpAddr>>,
    ) -> Result<Self, String> {
        // First, because without it no name can be found either, and blaming
        // the name would send the person looking in the wrong place.
        let address = tailscale_address(machine_addresses)
            .ok_or("Waiting for Tailscale to connect on this computer")?;

        let mut allowed_senders = Vec::new();
        for device in &options.allowed_senders {
            allowed_senders.extend(addresses_of(device, &look_up)?);
        }
        let mut send_to = None;
        if let Some(name) = &options.send_to {
            send_to = addresses_of(name, &look_up)?.first().map(|ip| Device {
                name: name.clone(),
                address: SocketAddr::new(*ip, DEVICE_PORT),
            });
        }
        let listen_on =
            (!allowed_senders.is_empty()).then(|| SocketAddr::new(address.into(), options.port));
        Ok(Self {
            allowed_senders,
            send_to,
            listen_on,
        })
    }

    /// What the menu says once the agent works.
    #[must_use]
    pub fn status(&self) -> String {
        self.listen_on.map_or_else(
            || "No device may send to this computer yet".to_owned(),
            |address| format!("Listening on {address}"),
        )
    }
}
