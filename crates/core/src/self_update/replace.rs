// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The process that puts the new version in the app's place, once the app that made it ready has ended: this same
//! program, started with [`REPLACE`]. It keeps the version before beside it, starts the new one, and waits for it to say
//! that its window is open. One that does not say so in time, or ends, is taken away again, and the one before is opened.
//! Where Windows Installer keeps the app, it is given the new MSI, and keeps none of the version before once it is done:
//! the new one is opened, and goes on however it does.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::place::{Package, Place};
use super::{APPLYING, BACK, HELD, Identity, REPLACE, STARTED, lock, msi, run};
use crate::not_shown;

/// How long each step may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    /// For the new version to say which app it is, before it is put in.
    pub identify: Duration,
    /// For the app to end, once it has handed over.
    pub leave: Duration,
    /// For the new version to open its window.
    pub start: Duration,
    /// How long it has to go on after that.
    pub settle: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            identify: Duration::from_secs(60),
            leave: Duration::from_secs(60),
            start: Duration::from_secs(60),
            settle: Duration::from_secs(5),
        }
    }
}

/// What to put where. The app writes it, and this process, of the same version, reads it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub target: PathBuf,
    pub inner: Option<PathBuf>,
    pub package: Option<Package>,
    /// The new version, unpacked and checked, or the MSI that has it.
    pub new: PathBuf,
    /// Where the version before is kept.
    pub old: PathBuf,
    /// Where the new version says that it opened its window.
    pub started: PathBuf,
    /// Which app, of which version, the new one is.
    pub to: Identity,
    pub limits: Limits,
}

/// What this process tells the app that started it, on its stdout.
pub const READY: &str = "ready";
pub const BUSY: &str = "busy";

/// Why the version before is there again, said to it as it starts ([`BACK`]).
pub const NOT_PUT: &str = "not-put";
pub const NOT_STARTED: &str = "not-started";

/// Does what the plan in the file `plan` says, telling it on stdout. The error is for the log alone: the app that was
/// before is opened again with what it has to say.
pub fn replace(plan: &Path) -> Result<(), String> {
    let plan: Plan = fs::read(plan)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_slice(&text).map_err(|e| e.to_string()))?;
    let place = Place {
        target: plan.target.clone(),
        inner: plan.inner.clone(),
        package: plan.package,
    };
    let work = place.work();
    // Held from before the app lets go of its own lock, so that no other update comes between.
    let hold = |path: &Path| match lock(path) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => {
            say(BUSY);
            Err(not_shown!(format!("{} はほかが持っています", path.display())))
        }
        // The app shows what is said before [`READY`]: no words here, since this process does not know its language.
        Err(e) => Err(format!("{}: {e}", path.display())),
    };
    let _applying = hold(&work.join(APPLYING))?;
    let _installer = place.installer_lock().map(|path| hold(&path)).transpose()?;
    say(READY);

    let from = Instant::now();
    let _held = loop {
        if let Ok(Some(held)) = lock(&work.join(HELD)) {
            break held;
        }
        if from.elapsed() >= plan.limits.leave {
            return Err(not_shown!("アプリが終わらないので、置き換えませんでした").into());
        }
        thread::sleep(run::EVERY);
    };

    let by_msi = place.package == Some(Package::Msi);
    let put = if by_msi { msi::install(&plan.new) } else { put(&plan) };
    if let Err(e) = put {
        open_before(&place, &plan, NOT_PUT);
        return Err(not_shown!(format!("置き換えられませんでした: {e}")));
    }
    say("replaced");
    if by_msi {
        let opened = run::on_its_own(&place.program(), [""; 0]).spawn();
        opened.map_err(|e| not_shown!(format!("起動できません: {e}")))?;
        say("done");
        return Ok(());
    }
    let started = run::on_its_own(&place.program(), [OsStr::new(STARTED), plan.started.as_os_str()])
        .spawn()
        .map_err(|e| not_shown!(format!("起動できません: {e}")))
        .and_then(|mut child| watch(&mut child, &plan).inspect_err(|_| run::end(&mut child)));
    if let Err(why) = started {
        let back = take_back(&plan);
        open_before(&place, &plan, NOT_STARTED);
        back.map_err(|e| not_shown!(format!("{why}。前の版も戻せませんでした: {e}")))?;
        return Err(not_shown!(format!("{why}。前の版に戻しました")));
    }
    settle(&place, &plan);
    say("done");
    Ok(())
}

fn say(what: &str) {
    println!("{what}");
    io::stdout().flush().ok();
}

/// The new version in the app's place, and the one before in [`Plan::old`]. When it cannot be done, the one before is in
/// its place again.
fn put(plan: &Plan) -> io::Result<()> {
    run::patiently(|| fs::rename(&plan.target, &plan.old))?;
    run::patiently(|| fs::rename(&plan.new, &plan.target)).inspect_err(|_| {
        if let Err(e) = run::patiently(|| fs::rename(&plan.old, &plan.target)) {
            say(&not_shown!(format!(
                "前の版は {} に残っています: {e}",
                plan.old.display()
            )));
        }
    })
}

/// The version before in its place again, and the new one back where it was.
fn take_back(plan: &Plan) -> io::Result<()> {
    run::patiently(|| fs::rename(&plan.target, &plan.new))?;
    run::patiently(|| fs::rename(&plan.old, &plan.target))
}

fn open_before(place: &Place, plan: &Plan, why: &str) {
    if let Err(e) = run::on_its_own(&place.program(), [BACK, &plan.to.version, why]).spawn() {
        say(&not_shown!(format!("前の版を開けません: {e}")));
    }
}

/// Waits for the new version to open its window and to go on a while. The person may close it meanwhile.
fn watch(child: &mut Child, plan: &Plan) -> Result<(), String> {
    let from = Instant::now();
    let mut opened: Option<Instant> = None;
    loop {
        // Read first, so that what it said before it ended counts.
        if opened.is_none()
            && let Some(said) = fs::read(&plan.started)
                .ok()
                .and_then(|said| serde_json::from_slice::<Identity>(&said).ok())
        {
            if said != plan.to {
                return Err(not_shown!(format!("{} {} が起動しました", said.app, said.version)));
            }
            opened = Some(Instant::now());
        }
        match child.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) if opened.is_some() && status.success() => return Ok(()),
            Ok(Some(status)) => return Err(not_shown!(format!("新しい版が終わりました（{status}）"))),
            Err(e) => return Err(not_shown!(format!("新しい版を見られません: {e}"))),
        }
        match opened {
            Some(at) if at.elapsed() >= plan.limits.settle => return Ok(()),
            None if from.elapsed() >= plan.limits.start => {
                return Err(not_shown!("新しい版が起動を知らせません").into());
            }
            _ => thread::sleep(run::EVERY),
        }
    }
}

/// What goes with the program where there is some: the version Gasho.Installer wrote beside it, and the licenses.
fn settle(place: &Place, plan: &Plan) {
    // An AppImage has all of it in its file, and what is beside that is the person's.
    if place.inner.is_some() || place.package.is_some() {
        return;
    }
    let version = place.installed_version();
    if version.is_file()
        && let Err(e) = fs::write(&version, format!("{}\n", plan.to.version))
    {
        say(&not_shown!(format!("{} を書けません: {e}", version.display())));
    }
    let (new, there) = (plan.new.with_file_name("licenses"), place.folder().join("licenses"));
    if there.is_dir()
        && let Ok(licenses) = fs::read_dir(new)
    {
        for license in licenses.flatten() {
            fs::copy(license.path(), there.join(license.file_name())).ok();
        }
    }
}

/// The arguments that have this program do `plan`.
pub fn args(plan: &Path) -> [&OsStr; 2] {
    [OsStr::new(REPLACE), plan.as_os_str()]
}
