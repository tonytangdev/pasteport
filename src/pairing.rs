//! Pairing with a phone, as `protocol/pairing.md` agrees it.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::identity::{from_hex, to_hex};
use crate::{Devices, Fingerprint, PairedDevice};

/// Agreed with the phone, which gives up at the same time.
const ATTEMPT_LASTS: Duration = Duration::from_secs(120);
/// Long enough to find the phone and install the app on it.
const OPEN_LASTS: Duration = Duration::from_secs(600);
const LONGEST_NAME: usize = 64;

/// What pairing needs from the computer.
pub trait Person: Send + Sync {
    /// Asks whether `phone` shows the same `code`, without waiting: `answer`
    /// is called once the person has decided.
    fn compare_codes(&self, phone: &str, code: &str, answer: Box<dyn FnOnce(bool) + Send>);
    /// Bytes that nobody can guess; none if the system has none to give.
    fn random(&self) -> Option<[u8; 32]>;
}

/// This computer, as the phone gets to know it.
#[derive(Clone, Debug)]
pub struct Me {
    pub fingerprint: Fingerprint,
    pub name: String,
    pub identifier: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Pairing is not open, or somebody said no.
    Closed,
    Busy,
    Malformed,
    NoRandomness,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Progress {
    Waiting,
    Paired,
}

enum Step {
    Committed { secret: [u8; 32] },
    Comparing,
    Agreed,
    Paired,
}

struct Attempt {
    device: PairedDevice,
    began: Instant,
    step: Step,
}

#[derive(Default)]
struct State {
    open_until: Option<Instant>,
    attempt: Option<Attempt>,
}

#[derive(Clone)]
#[expect(
    missing_debug_implementations,
    reason = "holds the secret half of a commitment, which must not be printed"
)]
pub struct Pairing {
    me: Arc<Me>,
    person: Arc<dyn Person>,
    devices: Arc<Devices>,
    state: Arc<Mutex<State>>,
}

impl Pairing {
    #[must_use]
    pub fn new(me: Me, person: Arc<dyn Person>, devices: Arc<Devices>) -> Self {
        Self {
            me: Arc::new(me),
            person,
            devices,
            state: Arc::default(),
        }
    }

    pub fn open(&self) {
        *self.state() = State {
            open_until: Instant::now().checked_add(OPEN_LASTS),
            attempt: None,
        };
    }

    pub fn close(&self) {
        *self.state() = State::default();
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state().is_open()
    }

    #[must_use]
    pub fn me(&self) -> &Me {
        &self.me
    }

    /// The commitment to this computer's half of the code.
    pub(crate) fn begin(&self, phone: Fingerprint, body: &str) -> Result<String, Refusal> {
        let mut state = self.state();
        if !state.is_open() {
            return Err(Refusal::Closed);
        }
        let busy = state
            .current()
            .is_some_and(|a| a.device.fingerprint != phone);
        if busy {
            return Err(Refusal::Busy);
        }
        let mut lines = body.lines();
        let device = PairedDevice {
            fingerprint: phone,
            name: presentable(lines.next().unwrap_or_default()).ok_or(Refusal::Malformed)?,
            identifier: identifier(lines.next().unwrap_or_default())?,
            tailscale: None,
        };
        let secret = self.person.random().ok_or(Refusal::NoRandomness)?;
        state.attempt = Some(Attempt {
            device,
            began: Instant::now(),
            step: Step::Committed { secret },
        });
        Ok(to_hex(&commitment(&self.me.fingerprint, &phone, &secret)))
    }

    /// Gives this computer's half away, once, and asks the person.
    pub(crate) fn reveal(&self, phone: Fingerprint, body: &str) -> Result<String, Refusal> {
        let theirs = from_hex(body.trim()).ok_or(Refusal::Malformed)?;
        let (name, began, secret) = {
            let mut state = self.state();
            let attempt = state.attempt_of(phone)?;
            let Step::Committed { secret } = attempt.step else {
                return Err(Refusal::Closed);
            };
            attempt.step = Step::Comparing;
            (attempt.device.name.clone(), attempt.began, secret)
        };
        let code = code(&self.me.fingerprint, &phone, &secret, &theirs);
        let pairing = self.clone();
        self.person.compare_codes(
            &name,
            &code,
            Box::new(move |same| pairing.answer(phone, began, same)),
        );
        Ok(to_hex(&secret))
    }

    /// The phone's person has confirmed; remembers it once this one has too.
    pub(crate) fn confirm(&self, phone: Fingerprint) -> Result<Progress, Refusal> {
        let mut state = self.state();
        let attempt = state.attempt_of(phone)?;
        match attempt.step {
            Step::Comparing => Ok(Progress::Waiting),
            // Asked again because the first reply got lost.
            Step::Paired => Ok(Progress::Paired),
            Step::Committed { .. } => Err(Refusal::Closed),
            Step::Agreed => {
                attempt.step = Step::Paired;
                self.devices.remember(attempt.device.clone());
                state.open_until = None;
                Ok(Progress::Paired)
            }
        }
    }

    fn answer(&self, phone: Fingerprint, began: Instant, same: bool) {
        let mut state = self.state();
        // The question may have outlived its attempt.
        let Some(attempt) = state
            .attempt
            .as_mut()
            .filter(|a| a.device.fingerprint == phone && a.began == began)
        else {
            return;
        };
        if same {
            attempt.step = Step::Agreed;
        } else {
            // Closed for everyone: codes that differ mean that someone is in between.
            *state = State::default();
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn is_open(&self) -> bool {
        self.open_until.is_some_and(|until| Instant::now() < until)
    }

    fn current(&mut self) -> Option<&mut Attempt> {
        self.attempt
            .as_mut()
            .filter(|a| a.began.elapsed() < ATTEMPT_LASTS)
    }

    fn attempt_of(&mut self, phone: Fingerprint) -> Result<&mut Attempt, Refusal> {
        self.current()
            .filter(|a| a.device.fingerprint == phone)
            .ok_or(Refusal::Closed)
    }
}

fn commitment(computer: &Fingerprint, phone: &Fingerprint, secret: &[u8; 32]) -> [u8; 32] {
    Sha256::new()
        .chain_update(b"phonepaste commitment 1")
        .chain_update(computer.bytes())
        .chain_update(phone.bytes())
        .chain_update(secret)
        .finalize()
        .into()
}

fn code(computer: &Fingerprint, phone: &Fingerprint, ours: &[u8; 32], theirs: &[u8; 32]) -> String {
    let hash = Sha256::new()
        .chain_update(b"phonepaste code 1")
        .chain_update(computer.bytes())
        .chain_update(phone.bytes())
        .chain_update(ours)
        .chain_update(theirs)
        .finalize();
    let number = hash
        .iter()
        .take(8)
        .fold(0_u64, |n, byte| (n << 8) | u64::from(*byte));
    format!("{:06}", number % 1_000_000)
}

fn presentable(name: &str) -> Option<String> {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(LONGEST_NAME)
        .collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// It ends up in a file and a search, so only plain characters are taken.
fn identifier(text: &str) -> Result<Option<String>, Refusal> {
    let text = text.trim();
    if text.is_empty() {
        Ok(None)
    } else if text.len() <= LONGEST_NAME && text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        Ok(Some(text.to_owned()))
    } else {
        Err(Refusal::Malformed)
    }
}
