//! Finding each other on the local network.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use mdns_sd::{IfKind, Receiver, ServiceDaemon, ServiceEvent, ServiceInfo};
use phonepaste::Announcement;

use super::doorway;

const SERVICE: &str = "_phonepaste._tcp.local.";
const BETWEEN_LOOKS: Duration = Duration::from_secs(1);
/// What a name on the network may take, in bytes.
const LONGEST_NAME: usize = 63;

/// The devices in sight, by their identifier.
#[derive(Clone, Default)]
pub(crate) struct Nearby(Arc<Mutex<HashMap<String, SocketAddr>>>);

impl Nearby {
    pub(crate) fn address_of(&self, identifier: &str) -> Option<SocketAddr> {
        self.seen().get(identifier).copied()
    }

    fn seen(&self) -> std::sync::MutexGuard<'_, HashMap<String, SocketAddr>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hear(&self, event: ServiceEvent) {
        match event {
            ServiceEvent::ServiceResolved(device) => {
                let address = device.get_addresses_v4().into_iter().next();
                if let (Some(name), Some(address)) = (instance(device.get_fullname()), address) {
                    let address = SocketAddr::new(address.into(), device.get_port());
                    self.seen().insert(name, address);
                }
            }
            ServiceEvent::ServiceRemoved(_, name) => {
                if let Some(name) = instance(&name) {
                    self.seen().remove(&name);
                }
            }
            _ => {}
        }
    }
}

fn instance(full_name: &str) -> Option<String> {
    Some(
        full_name
            .strip_suffix(SERVICE)?
            .trim_end_matches('.')
            .to_owned(),
    )
}

/// Follows `wanted` and the network as both change, for as long as the agent
/// runs.
pub(crate) fn keep_up(nearby: Nearby, wanted: impl Fn() -> Option<Announcement> + Send + 'static) {
    std::thread::spawn(move || {
        follow(&nearby, wanted);
    });
}

fn follow(nearby: &Nearby, wanted: impl Fn() -> Option<Announcement>) -> ! {
    let mut now: Option<(Announcement, Ipv4Addr)> = None;
    let mut presence: Option<Presence> = None;
    loop {
        let next = wanted().zip(local_address());
        if next != now {
            // A fresh start each time: the old one is bound to the old network.
            drop(presence.take());
            nearby.seen().clear();
            if let Some((announcement, address)) = &next {
                match Presence::new(announcement, *address) {
                    Ok(new) => presence = Some(new),
                    Err(reason) => {
                        eprintln!("phonepaste: not visible on the Wi-Fi: {reason}");
                    }
                }
            }
            now = next;
        }
        if let Some(presence) = &presence {
            presence
                .heard
                .try_iter()
                .for_each(|event| nearby.hear(event));
        }
        std::thread::sleep(BETWEEN_LOOKS);
    }
}

struct Presence {
    daemon: ServiceDaemon,
    heard: Receiver<ServiceEvent>,
}

impl Presence {
    fn new(announcement: &Announcement, address: Ipv4Addr) -> mdns_sd::Result<Self> {
        let daemon = ServiceDaemon::new()?;
        // Also announced over a cable or a virtual machine's network, a
        // computer is found there, and then cannot be reached over the Wi-Fi.
        daemon.disable_interface(IfKind::All)?;
        daemon.enable_interface(IfKind::Addr(address.into()))?;
        let pairing: &[(&str, &str)] = if announcement.pairing {
            &[("pair", "1")]
        } else {
            &[]
        };
        daemon.register(ServiceInfo::new(
            SERVICE,
            &shortened(&announcement.name),
            &format!(
                "phonepaste-{}.local.",
                address.to_string().replace('.', "-")
            ),
            IpAddr::V4(address),
            doorway::PORT,
            pairing,
        )?)?;
        let heard = daemon.browse(SERVICE)?;
        Ok(Self { daemon, heard })
    }
}

impl Drop for Presence {
    fn drop(&mut self) {
        // It takes its announcement back on the way out.
        self.daemon.shutdown().ok();
    }
}

fn shortened(name: &str) -> String {
    let mut name = name.to_owned();
    while name.len() > LONGEST_NAME {
        name.pop();
    }
    name
}

/// This computer's address on the network it reaches the internet through,
/// if that is a local one.
fn local_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // Sends nothing: connecting only makes the system pick a way out. The
    // address is one kept for documentation.
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) if address.is_private() => Some(address),
        _ => None,
    }
}
