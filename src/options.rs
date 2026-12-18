//! What the person asked for on the command line.

const DEFAULT_PORT: u16 = 7777;
const USAGE: &str =
    "usage: pasteport [--allow <device>] [--allow ...] [--send-to <device>] [--port 7777]
  --allow    a tailnet device (name or address) that may send to this computer
  --send-to  the device that Ctrl+Alt+Cmd+V (Ctrl+Alt+Win+V) sends the clipboard to";

/// Devices are kept as the person named them: finding them has to wait until
/// Tailscale is on, which after a login can take a while.
#[derive(Clone, Debug)]
pub struct Options {
    pub allowed_senders: Vec<String>,
    pub send_to: Option<String>,
    pub port: u16,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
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
                "--allow" => options.allowed_senders.push(value),
                "--send-to" => options.send_to = Some(value),
                _ => options.port = value.parse().map_err(|_| format!("bad port: {value}"))?,
            }
        }
        Ok(options)
    }
}
