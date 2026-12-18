//! What the person asked for on the command line.

use std::io;
use std::net::{IpAddr, SocketAddr};

use crate::Device;
use crate::tailnet::addresses_of;

const DEFAULT_PORT: u16 = 7777;
const USAGE: &str =
    "usage: pasteport --allow <device> [--allow ...] [--send-to <device>] [--port 7777]
  --allow    a tailnet device (name or address) that may send to this computer
  --send-to  the device that Ctrl+Alt+Cmd+V (Ctrl+Alt+Win+V) sends the clipboard to";

#[derive(Debug)]
pub struct Options {
    pub allowed_senders: Vec<IpAddr>,
    pub send_to: Option<Device>,
    pub port: u16,
}

impl Options {
    /// Reads the arguments; `look_up` gives the addresses a device name has.
    pub fn parse(
        mut args: impl Iterator<Item = String>,
        look_up: impl Fn(&str) -> io::Result<Vec<IpAddr>>,
    ) -> Result<Self, String> {
        let mut options = Self {
            allowed_senders: Vec::new(),
            send_to: None,
            port: DEFAULT_PORT,
        };
        while let Some(flag) = args.next() {
            if !matches!(flag.as_str(), "--allow" | "--send-to" | "--port") {
                return Err(format!("unknown option: {flag}\n{USAGE}"));
            }
            let value = args
                .next()
                .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
            match flag.as_str() {
                "--allow" => options
                    .allowed_senders
                    .extend(addresses_of(&value, &look_up)?),
                "--send-to" => {
                    // Devices listen on the default port; `--port` is this computer's own.
                    options.send_to = addresses_of(&value, &look_up)?.first().map(|ip| Device {
                        name: value,
                        address: SocketAddr::new(*ip, DEFAULT_PORT),
                    });
                }
                _ => options.port = value.parse().map_err(|_| format!("bad port: {value}"))?,
            }
        }
        if options.allowed_senders.is_empty() {
            return Err(format!(
                "no device is allowed to send, so nothing could arrive\n{USAGE}"
            ));
        }
        Ok(options)
    }
}
