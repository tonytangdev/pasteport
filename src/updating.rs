//! Keeping `PhonePaste` itself up to date: when to look for a newer version,
//! and what the person is told and asked about it.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use crate::releases::{NotInstalled, RELEASES, Releases, newest};
use crate::{Desktop, Failure, Memory, Sound, Version, log_problem};

const BETWEEN_LOOKS: Duration = Duration::from_hours(24);

/// What is left to do after something about updates happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    Nothing,
    /// Say this, and take a yes as [`Updates::choose`].
    Offer(String),
    /// The new version is in place: quit and start it.
    Restart,
}

/// What the menu shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AboutUpdates {
    pub version: String,
    /// What can be chosen; none while something is already going on.
    pub action: Option<String>,
    /// Whether that installs a newer version, and so deserves to be seen.
    pub is_waiting: bool,
    /// Shown next to the icon, because the menu closes when something is chosen.
    pub beside_icon: Option<&'static str>,
    pub by_itself: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Busy {
    Looking,
    Installing(Version),
}

#[derive(Default)]
struct State {
    looks_not_by_itself: bool,
    /// The version that ran last time.
    ran: Option<Version>,
    /// The last one the person was told about, so that they are told once.
    offered: Option<Version>,
    newer: Option<Version>,
    looked: Option<SystemTime>,
    busy: Option<Busy>,
    /// How it went last time, for who does not allow notifications.
    outcome: &'static str,
}

#[expect(
    missing_debug_implementations,
    reason = "holds whatever keeps the choices, which need not be printable"
)]
pub struct Updates {
    running: Version,
    state: Mutex<State>,
    memory: Box<dyn Memory>,
    changed: Box<dyn Fn() + Send + Sync>,
}

impl Updates {
    /// `changed` is called whenever [`Updates::about`] may say something else.
    #[must_use]
    pub fn recall(
        running: Version,
        memory: Box<dyn Memory>,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self {
            running,
            state: Mutex::new(State::from_text(&memory.read())),
            memory,
            changed: Box::new(changed),
        }
    }

    /// Says so when this is the first run of a newer version: after a restart
    /// nothing else shows that the update worked.
    pub fn start(&self, desktop: &dyn Desktop) {
        let ran = self.state().ran;
        if ran == Some(self.running) {
            return;
        }
        self.keep(|state| state.ran = Some(self.running));
        if ran.is_some_and(|before| before < self.running) {
            say(desktop, &format!("Updated to version {}.", self.running));
        }
    }

    /// To be called now and then; looks once a day, and again soon when nobody
    /// answered. Never says anything but an offer, and that once a version.
    pub fn look_if_due(&self, now: SystemTime, releases: &dyn Releases) -> Next {
        {
            let state = self.state();
            let is_recent = state
                .looked
                .and_then(|then| now.duration_since(then).ok())
                .is_some_and(|since| since < BETWEEN_LOOKS);
            if state.looks_not_by_itself || state.busy.is_some() || is_recent {
                return Next::Nothing;
            }
        }
        let Some(newest) = newest(releases) else {
            return Next::Nothing;
        };
        self.change(|state| state.looked = Some(now));
        if newest <= self.running || self.state().offered == Some(newest) {
            self.found(newest);
            return Next::Nothing;
        }
        self.offer(newest)
    }

    /// The person chose the action in the menu, or took an offer. Waits for the
    /// network.
    pub fn choose(&self, releases: &dyn Releases, desktop: &dyn Desktop) -> Next {
        let task = {
            let mut state = self.state();
            if state.busy.is_some() {
                return Next::Nothing;
            }
            let task = state.newer.map_or(Busy::Looking, Busy::Installing);
            state.busy = Some(task);
            task
        };
        (self.changed)();
        match task {
            Busy::Looking => self.look(releases, desktop),
            Busy::Installing(version) => self.install(version, releases, desktop),
        }
    }

    pub fn set_by_itself(&self, on: bool) {
        self.keep(|state| state.looks_not_by_itself = !on);
    }

    #[must_use]
    pub fn about(&self) -> AboutUpdates {
        let state = self.state();
        let (version, action, beside_icon) = match (state.busy, state.newer) {
            (Some(Busy::Looking), _) => {
                let version = format!("PhonePaste {}", self.running);
                (version, None, Some("Checking…"))
            }
            (Some(Busy::Installing(newer)), _) => {
                let version = format!("Updating to PhonePaste {newer}…");
                (version, None, Some("Updating…"))
            }
            (None, newer) => {
                let version = format!("PhonePaste {}{}", self.running, state.outcome);
                let action = newer.map_or_else(
                    || "Check for updates".to_owned(),
                    |newer| format!("Update to PhonePaste {newer}"),
                );
                (version, Some(action), None)
            }
        };
        AboutUpdates {
            version,
            is_waiting: action.is_some() && state.newer.is_some(),
            action,
            beside_icon,
            by_itself: !state.looks_not_by_itself,
        }
    }

    fn look(&self, releases: &dyn Releases, desktop: &dyn Desktop) -> Next {
        let newest = newest(releases);
        self.change(|state| state.busy = None);
        match newest {
            None => {
                self.change(|state| state.outcome = ", could not check for updates");
                say(
                    desktop,
                    "Could not check for updates. Try again once you are online.",
                );
                Next::Nothing
            }
            Some(newest) if newest > self.running => self.offer(newest),
            Some(newest) => {
                self.found(newest);
                say(
                    desktop,
                    &format!("You have the newest version, {}.", self.running),
                );
                Next::Nothing
            }
        }
    }

    fn install(&self, version: Version, releases: &dyn Releases, desktop: &dyn Desktop) -> Next {
        // Still busy when it worked, so that nothing is chosen before the restart.
        let Err(reason) = releases.install(version) else {
            return Next::Restart;
        };
        self.change(|state| {
            state.busy = None;
            state.outcome = ", could not be updated";
        });
        let why = match reason {
            NotInstalled::NotDownloaded => {
                format!("Version {version} could not be downloaded. Try again from the menu.")
            }
            NotInstalled::NotGenuine => format!(
                "Version {version} was not installed: the download is damaged or not from us."
            ),
            NotInstalled::NotAllowed => {
                // The page is where the person can do by hand what the app may not.
                if let Err(failure) = desktop.open_url(&format!("{RELEASES}/latest")) {
                    log_problem(failure);
                }
                "PhonePaste cannot replace itself where it is. Download the new one and drag it \
                 to Applications."
                    .to_owned()
            }
        };
        say(desktop, &why);
        Next::Nothing
    }

    fn offer(&self, newer: Version) -> Next {
        self.found(newer);
        self.keep(|state| state.offered = Some(newer));
        Next::Offer(format!(
            "Version {newer} is out. Click to update: PhonePaste restarts and stays paired."
        ))
    }

    fn found(&self, newest: Version) {
        self.change(|state| {
            state.newer = (newest > self.running).then_some(newest);
            state.outcome = if state.newer.is_none() {
                ", up to date"
            } else {
                ""
            };
        });
    }

    fn change(&self, how: impl FnOnce(&mut State)) {
        how(&mut self.state());
        (self.changed)();
    }

    fn keep(&self, how: impl FnOnce(&mut State)) {
        self.change(how);
        if !self.memory.write(&self.state().to_text()) {
            log_problem(Failure::UpdatesNotKept);
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // Every change is complete before the lock is let go.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn say(desktop: &dyn Desktop, message: &str) {
    desktop.notify(message, Sound::Silent);
}

const NOT_BY_ITSELF: &str = "look off";
const RAN: &str = "ran ";
const OFFERED: &str = "offered ";

impl State {
    fn from_text(text: &str) -> Self {
        let version = |name| {
            text.lines()
                .find_map(|line| line.strip_prefix(name).and_then(Version::parse))
        };
        Self {
            looks_not_by_itself: text.lines().any(|line| line == NOT_BY_ITSELF),
            ran: version(RAN),
            offered: version(OFFERED),
            ..Self::default()
        }
    }

    fn to_text(&self) -> String {
        [
            self.looks_not_by_itself.then(|| NOT_BY_ITSELF.to_owned()),
            self.ran.map(|version| format!("{RAN}{version}")),
            self.offered.map(|version| format!("{OFFERED}{version}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
    }
}
