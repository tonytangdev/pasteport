//! Updating the app itself, with stand-ins for the releases and this computer.
#![expect(
    clippy::unwrap_used,
    reason = "a helper that cannot set the test up should fail it on the spot"
)]

#[expect(
    dead_code,
    reason = "shared with the other tests, which use the rest of it"
)]
mod common;
use common::computer::StandInMemory;
use common::{Call, FakeDesktop};

use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use phonepaste::{Next, NotInstalled, RELEASES, Releases, Updates, Version};

const HOUR: Duration = Duration::from_hours(1);

struct StandInReleases {
    newest: Option<String>,
    refuses: Option<NotInstalled>,
    installed: Mutex<Vec<Version>>,
}

impl StandInReleases {
    fn record(&self, version: Version) {
        self.installed.lock().unwrap().push(version);
    }
}

impl Releases for StandInReleases {
    fn newest(&self) -> Option<String> {
        self.newest.clone()
    }
    fn install(&self, version: Version) -> Result<(), NotInstalled> {
        self.record(version);
        self.refuses.map_or(Ok(()), Err)
    }
}

fn newest_is(version: &str) -> StandInReleases {
    StandInReleases {
        newest: Some(format!("{RELEASES}/tag/v{version}")),
        refuses: None,
        installed: Mutex::default(),
    }
}

fn offline() -> StandInReleases {
    StandInReleases {
        newest: None,
        ..newest_is("0.0.0")
    }
}

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn running(text: &str, memory: &StandInMemory) -> Updates {
    Updates::recall(version(text), Box::new(memory.clone()), || {})
}

fn is_offered(next: &Next, version: &str) -> bool {
    matches!(next, Next::Offer(message) if message.contains(version))
}

#[test]
fn a_newer_version_is_offered_once_and_then_waits_in_the_menu() {
    let memory = StandInMemory::default();
    let now = SystemTime::now();
    let releases = newest_is("0.10.0");

    let first = running("0.9.0", &memory).look_if_due(now, &releases);
    let restarted = running("0.9.0", &memory);
    let second = restarted.look_if_due(now, &releases);

    assert!(is_offered(&first, "0.10.0"), "{first:?}");
    assert_eq!(second, Next::Nothing);
    assert!(restarted.about().is_waiting);
    let action = restarted.about().action.unwrap();
    assert!(action.contains("0.10.0"), "{action}");
}

#[test]
fn an_older_or_unreadable_release_is_never_offered() {
    for newest in ["0.8.9", "0.9.0", "1.0", "1.0.0/../evil", "1.0.0-beta"] {
        let updates = running("0.9.0", &StandInMemory::default());

        let next = updates.look_if_due(SystemTime::now(), &newest_is(newest));

        assert_eq!(next, Next::Nothing, "{newest}");
        assert!(!updates.about().is_waiting, "{newest}");
    }
}

#[test]
fn it_looks_once_a_day_and_sooner_when_nobody_answered() {
    let updates = running("0.9.0", &StandInMemory::default());
    let now = SystemTime::now();
    let newer = newest_is("0.10.0");

    updates.look_if_due(now, &offline());
    updates.look_if_due(now + HOUR, &newest_is("0.9.0"));

    let too_soon = updates.look_if_due(now + 24 * HOUR, &newer);
    assert_eq!(too_soon, Next::Nothing);
    let next_day = updates.look_if_due(now + 25 * HOUR, &newer);
    assert!(is_offered(&next_day, "0.10.0"), "{next_day:?}");
}

#[test]
fn who_turned_daily_checks_off_can_still_check_by_hand() {
    let memory = StandInMemory::default();
    running("0.9.0", &memory).set_by_itself(false);
    let updates = running("0.9.0", &memory);
    let releases = newest_is("0.10.0");

    let by_itself = updates.look_if_due(SystemTime::now(), &releases);
    let by_hand = updates.choose(&releases, &FakeDesktop::default());

    assert_eq!(by_itself, Next::Nothing);
    assert!(is_offered(&by_hand, "0.10.0"), "{by_hand:?}");
}

#[test]
fn checking_by_hand_always_gets_an_answer() {
    for (releases, answer) in [(newest_is("0.9.0"), "newest"), (offline(), "online")] {
        let desktop = FakeDesktop::default();

        running("0.9.0", &StandInMemory::default()).choose(&releases, &desktop);

        let said = desktop.notifications().concat();
        assert!(said.contains(answer), "{said}");
    }
}

#[test]
fn choosing_the_update_installs_that_version_and_restarts() {
    let updates = running("0.9.0", &StandInMemory::default());
    let (releases, desktop) = (newest_is("0.10.0"), FakeDesktop::default());
    updates.choose(&releases, &desktop);

    let next = updates.choose(&releases, &desktop);

    assert_eq!(next, Next::Restart);
    assert_eq!(*releases.installed.lock().unwrap(), [version("0.10.0")]);
    assert_eq!(updates.about().action, None, "nothing to choose any more");
}

#[test]
fn an_update_that_failed_is_explained_and_can_be_tried_again() {
    let by_hand = [Call::Opened(format!("{RELEASES}/latest"))];
    for (reason, said, done) in [
        (NotInstalled::NotDownloaded, "downloaded", &[][..]),
        (NotInstalled::NotGenuine, "not installed", &[][..]),
        (NotInstalled::NotAllowed, "Applications", &by_hand[..]),
    ] {
        let updates = running("0.9.0", &StandInMemory::default());
        let desktop = FakeDesktop::default();
        let releases = StandInReleases {
            refuses: Some(reason),
            ..newest_is("0.10.0")
        };
        updates.choose(&releases, &desktop);

        let next = updates.choose(&releases, &desktop);

        assert_eq!(next, Next::Nothing);
        assert!(
            desktop.notifications().concat().contains(said),
            "{reason:?}"
        );
        assert_eq!(desktop.actions(), done, "{reason:?}");
        assert!(updates.about().is_waiting, "{reason:?}");
    }
}

#[test]
fn only_the_first_start_after_an_update_says_that_it_worked() {
    let memory = StandInMemory::default();
    let says_on_start = |text| {
        let desktop = FakeDesktop::default();
        running(text, &memory).start(&desktop);
        desktop.notifications().concat()
    };

    assert_eq!(says_on_start("0.9.0"), "", "a first install is no update");
    assert!(says_on_start("0.10.0").contains("0.10.0"));
    assert_eq!(says_on_start("0.10.0"), "");
}
