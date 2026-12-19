//! The agent, put together from the core and the adapters.

use std::io;
use std::sync::Arc;

use phonepaste::{Devices, Fingerprint, Me, Options, Outbox, Pairing, Ready, Shortcut};

use super::bonjour::{self, Nearby};
use super::courier::ToDevices;
use super::doorway::Doorway;
use super::person::{AtThisComputer, Question, computer_name};
use super::storage::{self, Identity};
use super::this_computer::ThisComputer;
use super::{encryption, network};

pub(crate) struct Agent {
    pub(crate) devices: Arc<Devices>,
    pub(crate) pairing: Pairing,
    identity: Arc<Identity>,
    nearby: Nearby,
    outbox: Arc<Outbox>,
}

impl Agent {
    /// `changed` is called whenever something else is known of the devices.
    pub(crate) fn new(
        ask: impl Fn(Question) + Send + Sync + 'static,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let identity = storage::identity()?;
        let devices = Arc::new(Devices::recall(Box::new(storage::devices(changed)?)));
        let fingerprint = Fingerprint::of_certificate(&identity.certificate);
        let me = Me {
            fingerprint,
            name: computer_name(),
            // Random, since the certificate is, and nothing more to keep.
            identifier: fingerprint.to_string().chars().take(16).collect(),
        };
        let pairing = Pairing::new(me, Arc::new(AtThisComputer { ask }), Arc::clone(&devices));
        Ok(Self {
            devices,
            pairing,
            identity: Arc::new(identity),
            nearby: Nearby::default(),
            outbox: Arc::default(),
        })
    }

    pub(crate) fn appear_on_the_wifi(&self) {
        let (devices, pairing) = (Arc::clone(&self.devices), self.pairing.clone());
        bonjour::keep_up(self.nearby.clone(), move || {
            phonepaste::announcement(&devices, &pairing)
        });
    }

    /// Receives from paired devices until something goes wrong.
    pub(crate) fn receive(&self) -> impl Future<Output = Result<(), String>> + Send + use<> {
        let (devices, pairing) = (Arc::clone(&self.devices), self.pairing.clone());
        let outbox = Arc::clone(&self.outbox);
        let encryption = encryption::receiving(&self.identity);
        async move {
            let encryption = encryption.map_err(|e| format!("could not set encryption up: {e}"))?;
            let gate = (Arc::clone(&devices), pairing.clone());
            let doorway = Doorway::open(pairing.me().fingerprint, encryption, move |address| {
                phonepaste::admits(&gate.0, &gate.1, address)
            })
            .await
            .map_err(|e| format!("could not listen for devices: {e}"))?;
            phonepaste::serve_devices(doorway, Arc::new(ThisComputer), devices, pairing, outbox)
                .await
                .map_err(|e| format!("the server stopped: {e}"))
        }
    }

    pub(crate) fn send_clipboard(&self, shortcut: Shortcut) {
        let Some(device) = self.devices.device_for(shortcut) else {
            return;
        };
        let courier = ToDevices {
            identity: Arc::clone(&self.identity),
            nearby: self.nearby.clone(),
        };
        // Sending waits on the network; the event loop must not.
        let (devices, outbox) = (Arc::clone(&self.devices), Arc::clone(&self.outbox));
        std::thread::spawn(move || {
            phonepaste::send_clipboard_to(&ThisComputer, &courier, &outbox, &devices, &device);
        });
    }
}

/// Receives from the devices named with `--allow`, which need no pairing.
pub(crate) async fn receive_from_scripts(
    options: Options,
    tell: impl Fn(String),
) -> Result<(), String> {
    if options.allowed_senders.is_empty() {
        return Ok(());
    }
    let ready: Ready = network::get_ready(&options, &tell).await;
    if let Some(address) = ready.listen_on {
        tell(format!("Scripts can send to {address}"));
    }
    network::receive(ready).await
}
