//! Getting from what the person asked for to an agent that can work.

use std::io;
use std::net::{IpAddr, SocketAddr};

use crate::Options;
use crate::tailnet::{addresses_of, tailscale_address};

/// What `--allow` needs to work, found on the tailnet.
#[derive(Clone, Debug)]
pub struct Ready {
    pub allowed_senders: Vec<IpAddr>,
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
        let listen_on =
            (!allowed_senders.is_empty()).then(|| SocketAddr::new(address.into(), options.port));
        Ok(Self {
            allowed_senders,
            listen_on,
        })
    }
}
