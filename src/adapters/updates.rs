//! Looking for updates and installing them without holding the event loop up.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use phonepaste::{AboutUpdates, Next, Updates};
use tao::event_loop::EventLoopProxy;

use super::event_loop::News;
use super::releases::{self, OnGitHub};
use super::this_computer::ThisComputer;
use super::{notifications, storage};

/// How often to ask whether it is time to look. Shorter than a day, because
/// this does not count the time a laptop sleeps.
const BETWEEN_QUESTIONS: Duration = Duration::from_hours(1);

pub(crate) struct Updating {
    updates: Arc<Updates>,
    tell: EventLoopProxy<News>,
}

impl Updating {
    /// None when there is nothing to update: this was not made from a release.
    pub(crate) fn start(tell: &EventLoopProxy<News>) -> Option<Self> {
        let running = releases::running()?;
        let memory = storage::updates()
            .map_err(|reason| eprintln!("phonepaste: could not look for updates: {reason}"))
            .ok()?;
        let told = tell.clone();
        let updates = Arc::new(Updates::recall(running, Box::new(memory), move || {
            told.send_event(News::UpdatesChanged).ok();
        }));
        let (looking, told) = (Arc::clone(&updates), tell.clone());
        std::thread::spawn(move || {
            looking.start(&ThisComputer);
            // Until the event loop has stopped, and the agent with it.
            while told.send_event(News::UpdatesChanged).is_ok() {
                let next = looking.look_if_due(SystemTime::now(), &OnGitHub);
                // An offer waits for its answer, and looking goes on meanwhile.
                let (updates, tell) = (Arc::clone(&looking), told.clone());
                std::thread::spawn(move || follow(next, &updates, &tell));
                std::thread::sleep(BETWEEN_QUESTIONS);
            }
        });
        Some(Self {
            updates,
            tell: tell.clone(),
        })
    }

    pub(crate) fn about(&self) -> AboutUpdates {
        self.updates.about()
    }

    pub(crate) fn choose(&self) {
        let (updates, tell) = (Arc::clone(&self.updates), self.tell.clone());
        std::thread::spawn(move || {
            follow(updates.choose(&OnGitHub, &ThisComputer), &updates, &tell);
        });
    }

    pub(crate) fn switch_by_itself(&self) {
        self.updates.set_by_itself(!self.updates.about().by_itself);
    }
}

fn follow(next: Next, updates: &Updates, tell: &EventLoopProxy<News>) {
    match next {
        Next::Nothing => {}
        Next::Offer(message) => match notifications::offer(&message, "Update") {
            Ok(true) => follow(updates.choose(&OnGitHub, &ThisComputer), updates, tell),
            Ok(false) => {}
            Err(reason) => eprintln!("phonepaste: could not offer the update: {reason}"),
        },
        Next::Restart => {
            tell.send_event(News::Restart).ok();
        }
    }
}
