// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app replaces itself by its own newer release (4rtofl/Gasho.Epic#998, docs/self-update.md):
//!
//! 1. [`look`] reads which release is the newest ([`feed`]), Gasho's or Gasho Canary's, and whether this app can be
//!    replaced where it is ([`place`]).
//! 2. Once a person says to, [`prepare`] downloads its archive into a folder beside the app, checks it ([`check`]) and
//!    unpacks it ([`unpack`]). The app goes on as it is.
//! 3. [`Ready::hand_over`] starts this same program as the process that replaces it ([`replace`]), and the app ends.
//!    That process puts the new version in, and the one before back again when the new one does not open. An app that
//!    Windows Installer keeps is replaced by the release's MSI instead ([`msi`]).
//!
//! Two locks on files in [`Place::work`] let one update run at a time, whatever windows and processes ask for one:
//! [`HELD`] is the app's, from the download to its end, and [`APPLYING`] the process', from before the app ends.
//!
//! None of it knows gpui: what is told and pressed is src/ui/app_update.rs.

pub mod check;
pub mod feed;
pub mod msi;
pub mod place;
pub mod replace;
pub mod run;
pub mod unpack;

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::hub::Releases;
use crate::{edition, i18n, not_shown};
use feed::{Archive, Feed, Malformed, Release, Version};
use place::{ByHand, Package, Place};
use replace::{Limits, Plan};

/// The arguments one version of the app starts another with, which every version has to keep taking: the one before
/// starts the next (docs/self-update.md).
///
/// Say which app this is ([`Identity`], in JSON on stdout), and end.
pub const IDENTIFY: &str = "--self-update-identify";
/// Replace the app as the plan in the file says.
pub const REPLACE: &str = "--self-update-replace";
/// Open, and write the [`Identity`] in the file once the window is open.
pub const STARTED: &str = "--self-update-started";
/// Open, after the update to the version did not go through, and say why ([`replace::NOT_PUT`],
/// [`replace::NOT_STARTED`]).
pub const BACK: &str = "--self-update-back";

/// The files the locks are on.
const HELD: &str = "lock";
const APPLYING: &str = "applying";

/// Which app a program is, and of which version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    /// [`edition::APP_ID`].
    pub app: String,
    pub version: String,
}

impl Identity {
    /// This build's.
    pub fn of_this_build() -> Self {
        Self {
            app: edition::APP_ID.into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

/// What the program was started for.
#[derive(Debug)]
pub enum Command {
    /// To open the app.
    Open(Opening),
    /// Done already, with the program's exit code.
    Done(u8),
}

/// How the app was opened.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// Where the process that replaced the app waits to be told that the window is open.
    started: Option<PathBuf>,
    /// This version is there again, after another did not go through.
    pub back: Option<Back>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Back {
    /// The version that did not go through.
    pub version: String,
    /// It was put in, and did not open.
    pub was_put: bool,
}

/// Reads the arguments `args` (without the program's name) and does what is asked of a program that opens no window.
pub fn command(args: impl IntoIterator<Item = OsString>, me: &Identity) -> Command {
    let mut args = args.into_iter();
    let first = args.next().unwrap_or_default();
    let mut opening = Opening::default();
    match first.to_str() {
        Some(IDENTIFY) => {
            let said = serde_json::to_string(me).unwrap_or_default();
            return Command::Done(writeln!(io::stdout(), "{said}").is_err().into());
        }
        Some(REPLACE) => {
            let done = args
                .next()
                .ok_or_else(|| not_shown!("計画のファイルがありません").to_owned())
                .and_then(|plan| replace::replace(Path::new(&plan)));
            return Command::Done(match done {
                Ok(()) => 0,
                Err(why) => {
                    writeln!(io::stdout(), "{why}").ok();
                    1
                }
            });
        }
        Some(STARTED) => opening.started = args.next().map(PathBuf::from),
        Some(BACK) => {
            opening.back = args.next().and_then(|v| v.into_string().ok()).map(|version| Back {
                version,
                was_put: args.next().is_none_or(|why| why != replace::NOT_PUT),
            });
        }
        // Whatever else it was opened with is not for the app, as before.
        _ => {}
    }
    Command::Open(opening)
}

impl Opening {
    /// The window is open: says so to the process that put this version in, if one did.
    pub fn opened(&self, me: &Identity) {
        let Some(path) = &self.started else {
            return;
        };
        let written = path.with_extension("tmp");
        let told = serde_json::to_vec(me)
            .map_err(io::Error::from)
            .and_then(|said| fs::write(&written, said))
            .and_then(|()| fs::rename(&written, path));
        if let Err(e) = told {
            eprintln!("起動したことを知らせられませんでした: {e}");
        }
    }
}

/// Why an update did not go on. This version is as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Another update of the same app runs.
    Busy,
    /// The release could not be read or downloaded.
    Download(String),
    /// What was downloaded is not what it should be.
    Refused(String),
    /// Something on this machine did not go.
    Here(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str(&i18n::text("app-update-busy")),
            Self::Download(why) | Self::Refused(why) | Self::Here(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

/// The text `id`, which says its `$error`.
fn here(id: &str) -> impl FnOnce(io::Error) -> Error + '_ {
    move |e| Error::Here(i18n::text_with(id, [("error", e.to_string().into())]))
}

/// A newer version, and how it is got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub version: Version,
    pub how: How,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// The app replaces itself by this archive.
    Replace(Archive),
    /// A person gets it, as before this app could.
    ByHand(ByHand),
}

/// The newer release than the version `current`, if there is one: for an app a package manager keeps, the one its command
/// gets. A release that is not newer, or has not its form, or
/// whose archive for this app has not, is none; one that cannot be read (there is none yet, the machine is offline) is
/// an error, to look again later.
pub fn look(feed: &Feed, place: Option<&Place>, current: &str) -> Result<Option<Offer>, Error> {
    let told = match place.and_then(Place::by_hand) {
        Some(ByHand::Package(_)) => feed.packaged(),
        _ => feed.latest(),
    };
    let text = Releases::new(feed.https_only())
        .text(&told)
        .map_err(|e| Error::Download(e.to_string()))?;
    let newer = Version::parse(current)
        .zip(Release::read(&text))
        .filter(|(current, release)| release.version > *current);
    Ok(newer.and_then(|(_, release)| {
        Some(Offer {
            version: release.version,
            how: how(&release, place).ok()?,
        })
    }))
}

fn how(release: &Release, place: Option<&Place>) -> Result<How, Malformed> {
    let archive = match place.and_then(Place::platform) {
        Some(platform) => release.archive(&platform)?,
        None => None,
    };
    Ok(match (place.and_then(Place::by_hand), archive) {
        (Some(why), _) => How::ByHand(why),
        (None, Some(archive)) => How::Replace(archive),
        (None, None) => How::ByHand(ByHand::Elsewhere),
    })
}

/// How far [`prepare`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Downloading { done: u64, total: u64 },
    Checking,
}

/// A new version, checked, beside the app. While it is there, no other update starts; dropped, it is given up.
#[derive(Debug)]
pub struct Ready {
    place: Place,
    plan: Plan,
    run: PathBuf,
    held: Option<File>,
}

impl Drop for Ready {
    fn drop(&mut self) {
        if self.held.is_some() {
            fs::remove_dir_all(&self.run).ok();
        }
    }
}

/// The app has handed over: it has to end while this is kept, which lets the process that replaces it go on.
#[derive(Debug)]
#[must_use = "the app has to end while this is kept"]
pub struct Leaving {
    held: File,
}

impl Leaving {
    /// Keeps the lock until the program has ended, whatever is dropped as it does.
    pub fn until_the_end(self) {
        std::mem::forget(self.held);
    }
}

/// Takes the lock on the file `path`, held while what it returns is open; `None` when another has it.
fn lock(path: &Path) -> io::Result<Option<File>> {
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

/// Takes the app's lock, when no update runs.
fn hold(work: &Path) -> io::Result<Option<File>> {
    let Some(held) = lock(&work.join(HELD))? else {
        return Ok(None);
    };
    Ok(lock(&work.join(APPLYING))?.map(|_| held))
}

/// Takes away what updates left in `work`, whose lock is held: the version before, once the new one goes on. What is
/// still in use (on Windows, the version before while a process of it runs) stays for the next time. Without an app in
/// its place, what is there may be the only one left, and stays.
fn sweep(place: &Place) {
    if !place.program().is_file() {
        return;
    }
    for entry in fs::read_dir(place.work()).into_iter().flatten().flatten() {
        if entry.file_name() != HELD && entry.file_name() != APPLYING {
            fs::remove_dir_all(entry.path()).ok();
        }
    }
}

/// Takes away what the last update left, once the process that did it has ended: waits for it, for `limit` at most.
pub fn clean_up(place: &Place, limit: Duration) {
    let work = place.work();
    let from = Instant::now();
    while work.is_dir() {
        match hold(&work) {
            Ok(Some(_held)) => return sweep(place),
            Ok(None) if from.elapsed() < limit => std::thread::sleep(Duration::from_millis(500)),
            _ => return,
        }
    }
}

/// Downloads `version`, whose archive is `archive`, and has it ready beside the app: this version of the app, `me`, goes
/// on as it is until [`Ready::hand_over`]. `on` is told how far it is.
pub fn prepare(
    feed: &Feed,
    place: &Place,
    version: Version,
    archive: &Archive,
    me: &Identity,
    limits: Limits,
    on: &mut dyn FnMut(Step),
) -> Result<Ready, Error> {
    let work = place.work();
    fs::create_dir_all(&work).map_err(here("app-update-no-folder"))?;
    let held = hold(&work).map_err(here("app-update-no-lock"))?.ok_or(Error::Busy)?;
    sweep(place);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let run = work.join(format!("{}-{}", now.as_millis(), std::process::id()));
    let name = |target: &Path| target.file_name().map(PathBuf::from).unwrap_or_default();
    let mut ready = Ready {
        plan: Plan {
            target: place.target.clone(),
            inner: place.inner.clone(),
            package: place.package,
            new: PathBuf::new(),
            old: run.join("old").join(name(&place.target)),
            started: run.join("started.json"),
            to: Identity {
                app: me.app.clone(),
                version: version.to_string(),
            },
            limits,
        },
        place: place.clone(),
        run: run.clone(),
        held: Some(held),
    };
    for folder in ["new", "old"] {
        fs::create_dir_all(run.join(folder)).map_err(here("app-update-no-folder"))?;
    }

    let file = run.join(&archive.file);
    let (size, sha256) = download(feed, version, archive, &file, on)?;
    on(Step::Checking);
    let got = check::Downloaded {
        path: &file,
        told: archive,
        size,
        sha256,
    };
    check::OF_THE_ARCHIVE
        .iter()
        .try_for_each(|check| check(&got))
        .map_err(Error::Refused)?;
    let new = run.join("new");
    let not_unpacked = |e: io::Error| {
        Error::Refused(i18n::text_with(
            "app-update-not-unpacked",
            [("file", archive.file.as_str().into()), ("error", e.to_string().into())],
        ))
    };
    let program = match place.package {
        // The app itself, with nothing to unpack.
        Some(Package::AppImage) => {
            ready.plan.new = new.join(name(&place.target));
            fs::rename(&file, &ready.plan.new)
                .and_then(|()| runnable(&ready.plan.new))
                .map_err(here("app-update-not-written"))?;
            ready.plan.new.clone()
        }
        // Windows Installer unpacks it once more as it installs it: this is to see what it has.
        Some(Package::Msi) => {
            let program = msi::take_out(&file, &new).map_err(not_unpacked)?;
            ready.plan.new = file;
            program
        }
        _ => {
            unpack::unpack(&file, &new).map_err(not_unpacked)?;
            fs::remove_file(&file).ok();
            ready.plan.new = unpacked(place, &new).ok_or_else(|| {
                Error::Refused(i18n::text_with(
                    "app-update-without-app",
                    [("file", archive.file.as_str().into())],
                ))
            })?;
            place.program_in(&ready.plan.new)
        }
    };
    let app = check::Unpacked {
        program: &program,
        told: &ready.plan.to,
        scratch: &run,
        limit: limits.identify,
    };
    check::OF_THE_APP
        .iter()
        .try_for_each(|check| check(&app))
        .map_err(Error::Refused)?;
    if place.package == Some(Package::Msi) {
        fs::remove_dir_all(&new).ok();
    }
    Ok(ready)
}

/// Lets the file `program` be run, by whom it can be read.
fn runnable(program: &Path) -> io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(program, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    #[cfg(not(unix))]
    let _ = program;
    Ok(())
}

/// The app in the folder `new` an archive was unpacked into: the one `.app` at its top, or the program there.
fn unpacked(place: &Place, new: &Path) -> Option<PathBuf> {
    if place.inner.is_none() {
        let program = if cfg!(windows) { "gasho-gpui.exe" } else { "gasho-gpui" };
        return Some(new.join(program)).filter(|p| p.is_file());
    }
    let mut apps = fs::read_dir(new)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "app"));
    apps.next().filter(|_| apps.next().is_none())
}

/// Downloads the archive to `file`: how many bytes came, and their SHA-256 in hex. It stops once more came than it has.
fn download(
    feed: &Feed,
    version: Version,
    archive: &Archive,
    file: &Path,
    on: &mut dyn FnMut(Step),
) -> Result<(u64, String), Error> {
    let total = archive.size;
    on(Step::Downloading { done: 0, total });
    let mut out = File::create(file).map_err(here("app-update-not-written"))?;
    let (mut done, mut told, mut sha256) = (0_u64, 0_u64, Sha256::new());
    let mut wrote = Ok(());
    Releases::new(feed.https_only())
        .read(&feed.archive(version, archive), &mut |bytes| {
            wrote = out.write_all(bytes);
            sha256.update(bytes);
            done += bytes.len() as u64;
            // Some hundred times in all: each is drawn.
            if done - told >= total / 100 {
                told = done;
                on(Step::Downloading { done, total });
            }
            wrote.is_ok() && done <= total
        })
        .map_err(|e| Error::Download(e.to_string()))?;
    wrote
        .and_then(|()| out.sync_all())
        .map_err(here("app-update-not-written"))?;
    let hex = sha256.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    Ok((done, hex))
}

impl Ready {
    /// Starts the process that replaces the app, and waits until it has the lock that keeps other updates off. The app
    /// has to end next.
    pub fn hand_over(mut self) -> Result<Leaving, Error> {
        const WHAT: &str = "app-update-not-started";
        let (plan, log) = (self.run.join("plan.json"), self.run.join("replace.log"));
        serde_json::to_vec(&self.plan)
            .map_err(io::Error::from)
            .and_then(|json| fs::write(&plan, json))
            .map_err(here(WHAT))?;
        let out = File::create(&log).map_err(here(WHAT))?;
        let mut program = self.place.program();
        if self.place.package == Some(Package::Msi) {
            // Windows Installer cannot replace a program that runs.
            let copy = self.run.join("gasho-gpui.exe");
            fs::copy(&program, &copy).map_err(here(WHAT))?;
            program = copy;
        }
        let mut child = run::on_its_own(&program, replace::args(&plan))
            .stdout(out)
            .spawn()
            .map_err(here(WHAT))?;
        let from = Instant::now();
        loop {
            let said = fs::read_to_string(&log).unwrap_or_default();
            if said.lines().any(|line| line == replace::READY) {
                break;
            }
            if said.lines().any(|line| line == replace::BUSY) {
                run::end(&mut child);
                return Err(Error::Busy);
            }
            let ended = child.try_wait().ok().flatten();
            if ended.is_some() || from.elapsed() > Duration::from_secs(20) {
                run::end(&mut child);
                return Err(Error::Here(i18n::text_with(WHAT, [("error", said.trim().into())])));
            }
            std::thread::sleep(run::EVERY);
        }
        match self.held.take() {
            Some(held) => Ok(Leaving { held }),
            None => Err(Error::Busy),
        }
    }
}
