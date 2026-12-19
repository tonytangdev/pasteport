//! The releases on GitHub, and putting one in the place of this app. Only for
//! the Mac app, and with the tools every Mac has, so that nothing is linked in
//! for it.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, io};

use phonepaste::{NotInstalled, RELEASES, Releases, Version};

const APP: &str = "PhonePaste.app";

pub(crate) struct OnGitHub;

impl Releases for OnGitHub {
    fn newest(&self) -> Option<String> {
        // Where it leads is enough, and says nothing about this computer.
        let latest = format!("{RELEASES}/latest");
        let quick = ["--silent", "--fail", "--head", "--max-time", "20"];
        let only_where = ["--output", "/dev/null", "--write-out", "%{redirect_url}"];
        said(
            Command::new("/usr/bin/curl")
                .args(quick)
                .args(only_where)
                .arg(latest),
        )
    }

    fn install(&self, version: Version) -> Result<(), NotInstalled> {
        replace(&this_app().ok_or(NotInstalled::NotAllowed)?, version)
    }
}

/// None unless scripts/build-mac-app.sh made it for a release.
pub(crate) fn running() -> Option<Version> {
    option_env!("PHONEPASTE_VERSION").and_then(Version::parse)
}

/// Two agents cannot listen at once, so the new one waits for this one to end.
pub(crate) fn start_once_this_has_quit() -> io::Result<()> {
    let app = this_app().ok_or(io::ErrorKind::NotFound)?;
    let wait = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; exec /usr/bin/open -n "$@""#;
    let mut waiting = Command::new("/bin/sh");
    waiting
        .args(["-c", wait, &std::process::id().to_string()])
        .arg(app)
        .arg("--args")
        .args(env::args_os().skip(1));
    // When it was launched at login, macOS ends its whole group along with it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut waiting, 0);
    waiting.spawn().map(|_| ())
}

fn this_app() -> Option<PathBuf> {
    let program = env::current_exe().ok()?;
    let app = program
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))?;
    Some(app.to_owned())
}

fn replace(app: &Path, version: Version) -> Result<(), NotInstalled> {
    // Next to the app, because only a move within one disk is done at once.
    // It also finds out, before downloading, whether the app may be replaced.
    let beside = app.with_file_name(".PhonePaste.update");
    fs::remove_dir_all(&beside).ok();
    fs::create_dir(&beside).map_err(|_| NotInstalled::NotAllowed)?;
    let new = beside.join(APP);
    let done = download(version, &new)
        .ok_or(NotInstalled::NotDownloaded)
        .and_then(|()| check(app, &new, version).ok_or(NotInstalled::NotGenuine))
        .and_then(|()| swap(app, &new, &beside.join("old.app")));
    // Otherwise the only copy left is the one in there.
    if app.exists() {
        fs::remove_dir_all(&beside).ok();
    }
    done
}

fn download(version: Version, to: &Path) -> Option<()> {
    let folder = env::temp_dir().join(format!("phonepaste-update-{}", std::process::id()));
    fs::create_dir_all(&folder).ok()?;
    let (image, disk) = (folder.join("PhonePaste.dmg"), folder.join("disk"));
    let from = format!("{RELEASES}/download/v{version}/PhonePaste.dmg");
    // Gives up on a connection that has stalled, not on one that is slow.
    let patience = [
        "--connect-timeout",
        "20",
        "--speed-limit",
        "1000",
        "--speed-time",
        "30",
    ];
    let safe = ["--silent", "--fail", "--location", "--proto", "=https"];
    let copied = said(
        Command::new("/usr/bin/curl")
            .args(safe)
            .args(patience)
            .arg("--output")
            .arg(&image)
            .arg(from),
    )
    .and_then(|_| {
        said(
            Command::new("/usr/bin/hdiutil")
                .args(["attach", "-quiet", "-nobrowse", "-readonly", "-mountpoint"])
                .args([&disk, &image]),
        )
    })
    .and_then(|_| {
        let copied = said(Command::new("/usr/bin/ditto").arg(disk.join(APP)).arg(to));
        let detach = ["detach", "-quiet", "-force"];
        said(Command::new("/usr/bin/hdiutil").args(detach).arg(&disk));
        copied
    });
    fs::remove_dir_all(&folder).ok();
    copied.map(|_| ())
}

/// The app that runs says who may sign the next one. The version is checked too:
/// an older one is signed just as well, with whatever was wrong with it.
fn check(app: &Path, new: &Path, version: Version) -> Option<()> {
    let says = said(
        Command::new("/usr/bin/codesign")
            .args(["-d", "-r-"])
            .arg(app),
    )?;
    let signer = says
        .lines()
        .find_map(|line| line.strip_prefix("designated => "))?;
    said(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", &format!("-R={signer}")])
            .arg(new),
    )?;
    let found = said(
        Command::new("/usr/bin/plutil")
            .args(["-extract", "CFBundleShortVersionString", "raw"])
            .arg(new.join("Contents/Info.plist")),
    )?;
    (Version::parse(found.trim()) == Some(version)).then_some(())
}

fn swap(app: &Path, new: &Path, old: &Path) -> Result<(), NotInstalled> {
    fs::rename(app, old).map_err(|_| NotInstalled::NotAllowed)?;
    fs::rename(new, app).map_err(|_| {
        fs::rename(old, app).ok();
        NotInstalled::NotAllowed
    })
}

/// None when it failed.
fn said(command: &mut Command) -> Option<String> {
    let done = command.stdin(Stdio::null()).output().ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}
