//! A computer to pair with: the HTTP API, with stand-ins for its person and memory.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::serve::Listener;
use tokio::net::{TcpListener, TcpStream};

use phonepaste::{Devices, Fingerprint, Me, Memory, Outbox, Pairing, Person, TAILSCALE_HEADER};

use super::FakeDesktop;

/// A real socket on localhost whose callers all hold the same certificate.
struct ListenerCalledBy {
    phone: Fingerprint,
    socket: TcpListener,
}

impl Listener for ListenerCalledBy {
    type Io = TcpStream;
    type Addr = Fingerprint;

    async fn accept(&mut self) -> (TcpStream, Fingerprint) {
        let (connection, _) = Listener::accept(&mut self.socket).await;
        (connection, self.phone)
    }

    fn local_addr(&self) -> std::io::Result<Fingerprint> {
        Ok(self.phone)
    }
}

type Answer = Box<dyn FnOnce(bool) + Send>;

/// Keeps every question until the test answers it.
pub(crate) struct StandInPerson {
    pub(crate) random: [u8; 32],
    pub(crate) asked: Mutex<Vec<(String, String, Answer)>>,
}

impl Person for StandInPerson {
    fn compare_codes(&self, phone: &str, code: &str, answer: Answer) {
        let question = (phone.to_owned(), code.to_owned(), answer);
        self.asked.lock().unwrap().push(question);
    }

    fn random(&self) -> Option<[u8; 32]> {
        Some(self.random)
    }
}

#[derive(Clone, Default)]
pub(crate) struct StandInMemory(Arc<Mutex<String>>);

impl Memory for StandInMemory {
    fn read(&self) -> String {
        self.0.lock().unwrap().clone()
    }

    fn write(&self, text: &str) -> bool {
        text.clone_into(&mut self.0.lock().unwrap());
        true
    }
}

pub(crate) struct Computer {
    pub(crate) desktop: Arc<FakeDesktop>,
    pub(crate) person: Arc<StandInPerson>,
    pub(crate) memory: StandInMemory,
    pub(crate) devices: Arc<Devices>,
    pub(crate) pairing: Pairing,
    pub(crate) outbox: Arc<Outbox>,
}

impl Computer {
    pub(crate) fn new() -> Self {
        Self::with(Fingerprint::of_certificate(b"computer"), [7; 32])
    }

    pub(crate) fn with(fingerprint: Fingerprint, random: [u8; 32]) -> Self {
        let person = Arc::new(StandInPerson {
            random,
            asked: Mutex::default(),
        });
        let memory = StandInMemory::default();
        let devices = Arc::new(Devices::recall(Box::new(memory.clone())));
        let me = Me {
            fingerprint,
            name: "macbook-pro".into(),
            identifier: "c0ffee".into(),
        };
        let pairing = Pairing::new(
            me,
            Arc::<StandInPerson>::clone(&person),
            Arc::clone(&devices),
        );
        Self {
            desktop: Arc::new(FakeDesktop {
                addresses: ["192.168.1.10", "100.64.0.10"]
                    .map(|address| address.parse().unwrap())
                    .into(),
                ..Default::default()
            }),
            person,
            memory,
            devices,
            pairing,
            outbox: Arc::default(),
        }
    }

    pub(crate) async fn hears(&self, phone: Fingerprint, path: &str, body: &str) -> (u16, String) {
        let (status, body, _) = self.hears_from(phone, None, path, body).await;
        (status, body)
    }

    /// A request in which the phone says that its Tailscale address is `at`,
    /// and what the computer says of its own in return.
    pub(crate) async fn hears_from(
        &self,
        phone: Fingerprint,
        at: Option<&str>,
        path: &str,
        body: &str,
    ) -> (u16, String, Option<String>) {
        let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address: SocketAddr = socket.local_addr().unwrap();
        tokio::spawn(phonepaste::serve_devices(
            ListenerCalledBy { phone, socket },
            Arc::<FakeDesktop>::clone(&self.desktop),
            Arc::clone(&self.devices),
            self.pairing.clone(),
            Arc::clone(&self.outbox),
        ));
        let (url, body) = (format!("http://{address}{path}"), body.to_owned());
        let at = at.map(str::to_owned);
        tokio::task::spawn_blocking(move || {
            let client: ureq::Agent = ureq::Agent::config_builder()
                .proxy(None)
                .http_status_as_error(false)
                .timeout_global(Some(Duration::from_secs(5)))
                .build()
                .into();
            let mut request = client.post(url);
            if let Some(at) = at {
                request = request.header(TAILSCALE_HEADER, at);
            }
            let mut reply = request.send(body).unwrap();
            let status = reply.status().as_u16();
            let told = reply.headers().get(TAILSCALE_HEADER);
            let told = told.map(|address| address.to_str().unwrap().to_owned());
            (status, reply.body_mut().read_to_string().unwrap(), told)
        })
        .await
        .unwrap()
    }

    pub(crate) fn person_answers(&self, same: bool) {
        let (_, _, answer) = self.person.asked.lock().unwrap().pop().unwrap();
        answer(same);
    }
}
