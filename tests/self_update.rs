// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app replacing itself (crates/core/src/self_update.rs), done for real on each machine: with an app that opens no window
//! (tests/self_update/app.rs), releases answered from 127.0.0.1, and versions that do not start. The conditions are
//! those of 4rtofl/Gasho.GPUI#778.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Cursor, ErrorKind, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use gasho_gpui::edition::APP_ID;
use gasho_gpui::hub::Releases;
use gasho_gpui::self_update::feed::{Archive, Feed, Release, Version, page};
use gasho_gpui::self_update::place::{ByHand, INSTALLED_BY, Package, Place};
use gasho_gpui::self_update::replace::Limits;
use gasho_gpui::self_update::{self, Error, How, IDENTIFY, Identity, Offer, Ready, run};
use serde_json::json;
use sha2::{Digest, Sha256};

/// The app that is not this one.
const OTHER: &str = if cfg!(feature = "canary") {
    "gasho-gpui"
} else {
    "gasho-gpui-canary"
};
const PROGRAM: &str = if cfg!(windows) { "gasho-gpui.exe" } else { "gasho-gpui" };
const OLD: &str = "1.2.3";
const NEW: &str = "1.2.4";

// --- The app that is updated ---

/// tests/self_update/app.rs as it was built, without what only a debugger reads.
fn built() -> &'static [u8] {
    static BUILT: OnceLock<Vec<u8>> = OnceLock::new();
    BUILT.get_or_init(|| {
        let program = Path::new(env!("CARGO_BIN_EXE_gasho-gpui"))
            .with_file_name("examples")
            .join(format!("self_update_app{}", std::env::consts::EXE_SUFFIX));
        let small = temp_dir("built").join("app");
        let stripped = cfg!(unix)
            && Command::new("strip")
                .arg("-o")
                .args([&small, &program])
                .output()
                .is_ok_and(|out| out.status.success());
        fs::read(if stripped { &small } else { &program }).expect("cargo test builds the example self_update_app")
    })
}

/// The app `app` of `version`, that does as `behavior` says once it runs.
fn app(app: &str, version: &str, behavior: &str) -> Vec<u8> {
    const MARK: &[u8] = b"GASHO-FAKE-APP|";
    let mut bytes = built().to_vec();
    let at: Vec<usize> = bytes
        .windows(MARK.len())
        .enumerate()
        .filter_map(|(at, w)| (w == MARK).then_some(at))
        .collect();
    assert_eq!(at.len(), 1, "the program has its mark once");
    let mark = format!("GASHO-FAKE-APP|{app}|{version}|{behavior}|");
    bytes[at[0]..][..96].copy_from_slice(format!("{mark:96}").as_bytes());
    signed(bytes)
}

/// Apple silicon runs no program that was changed after it was signed.
fn signed(bytes: Vec<u8>) -> Vec<u8> {
    if !cfg!(target_os = "macos") {
        return bytes;
    }
    let file = temp_dir("signed").join(PROGRAM);
    fs::write(&file, bytes).unwrap();
    let out = Command::new("codesign")
        .args(["-f", "-s", "-"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    fs::read(file).unwrap()
}

/// A file that does as an AppImage of `version` does (scripts/packages.ts): started, it has its files in a folder of its
/// own, says in the environment where the two are, and runs the app from there. Its id is near its start.
#[cfg(target_os = "linux")]
fn appimage(version: &str, behavior: &str) -> Vec<u8> {
    let id = format!("{:<16}", format!("id-of-{version}"));
    let said: String = id.bytes().map(|b| format!("{b:02x}")).collect();
    let script = |from: usize| {
        format!(
            "#!/bin/sh\n# {id}\nAPPIMAGE=$(readlink -f \"$0\")\n\
             APPDIR=$(mktemp -d \"$(dirname \"$APPIMAGE\")/.mount_XXXXXX\")\nexport APPIMAGE APPDIR\n\
             tail -c +{from:04} \"$APPIMAGE\" >\"$APPDIR/gasho-gpui\"\nchmod 755 \"$APPDIR/gasho-gpui\"\n\
             echo 'appimage {said}' >\"$APPDIR/{INSTALLED_BY}\"\nexec \"$APPDIR/gasho-gpui\" \"$@\"\n"
        )
    };
    let mut bytes = script(script(0).len() + 1).into_bytes();
    bytes.extend(app(APP_ID, version, behavior));
    bytes
}

fn temp_dir(name: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gasho-self-update-{}-{next}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // As the app finds itself: macOS' temporary folder is behind a link.
    if cfg!(unix) { dir.canonicalize().unwrap() } else { dir }
}

/// The program, or the `.app`, of [`OLD`] in a folder of its own.
struct Installed {
    place: Place,
    before: Vec<u8>,
}

impl Installed {
    fn program(behavior: &str) -> Self {
        Self::at(temp_dir("app").join("gasho-gpui").join(PROGRAM), behavior)
    }

    #[cfg(not(windows))]
    fn dot_app() -> Self {
        let app = temp_dir("app").join("Gasho.app").join("Contents");
        fs::create_dir_all(app.join("Resources")).unwrap();
        fs::write(app.join("Resources").join("only-in-the-old"), "old").unwrap();
        Self::at(app.join("MacOS").join(PROGRAM), "good")
    }

    fn at(program: PathBuf, behavior: &str) -> Self {
        let before = app(APP_ID, OLD, behavior);
        fs::create_dir_all(program.parent().unwrap()).unwrap();
        fs::write(&program, &before).unwrap();
        runnable(&program);
        Self {
            place: Place::of(&program),
            before,
        }
    }

    /// An AppImage ([`appimage`]), in the person's folder of programs.
    #[cfg(target_os = "linux")]
    fn appimage(behavior: &str) -> Self {
        let file = temp_dir("app").join("Applications").join("Gasho.AppImage");
        let before = appimage(OLD, behavior);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, &before).unwrap();
        runnable(&file);
        Self {
            place: Place {
                target: file,
                inner: None,
                package: Some(Package::AppImage),
            },
            before,
        }
    }

    fn me() -> Identity {
        identity(APP_ID, OLD)
    }

    fn folder(&self) -> &Path {
        self.place.folder()
    }

    /// Which app and version the program there says it is.
    fn says(&self) -> Identity {
        let mut identify = Command::new(self.place.program());
        let out = run::patiently(|| identify.arg(IDENTIFY).output()).unwrap();
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// The app is as it was, nothing of the update is left, and another can start.
    fn is_untouched(&self) {
        assert!(fs::read(self.place.program()).unwrap() == self.before);
        let mut left = names(&self.place.work());
        left.retain(|name| name != "lock" && name != "applying");
        assert_eq!(left, [""; 0], "what the update left");
    }

    /// The lines of the apps that opened, once there are `count`.
    fn opened(&self, count: usize) -> Vec<String> {
        let mut lines = Vec::new();
        eventually("the app opens", || {
            lines = fs::read_to_string(self.folder().join("opened.log"))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
            lines.len() >= count
        });
        lines
    }

    fn log(&self) -> String {
        let runs = names(&self.place.work());
        let logs = runs
            .iter()
            .filter_map(|run| fs::read_to_string(self.place.work().join(run).join("replace.log")).ok());
        logs.collect()
    }

    /// Waits until nothing has the lock on `file` any more. A program another test starts has the files of this process
    /// open until it runs, and a lock is held for as long as its file is open anywhere.
    fn let_go(&self, file: &str) {
        eventually("the lock is let go of", || {
            match File::options().write(true).open(self.place.work().join(file)) {
                // Unlocked, not only closed, for the same reason.
                Ok(file) => file.try_lock().is_ok() && file.unlock().is_ok(),
                Err(e) => e.kind() == ErrorKind::NotFound,
            }
        });
    }

    /// The process that replaces the app is done.
    fn settled(&self) {
        eventually("the update ends", || {
            let applying = File::options().write(true).open(self.place.work().join("applying"));
            applying.is_ok_and(|file| file.try_lock().is_ok())
        });
    }
}

impl Drop for Installed {
    /// Closes the app that is open.
    fn drop(&mut self) {
        fs::write(self.folder().join("close"), "").ok();
    }
}

fn runnable(program: &Path) {
    #[cfg(unix)]
    fs::set_permissions(program, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    #[cfg(not(unix))]
    let _ = program;
}

fn identity(app: &str, version: &str) -> Identity {
    Identity {
        app: app.into(),
        version: version.into(),
    }
}

fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|e| e.file_name().into_string().unwrap()).collect()
}

fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    let from = Instant::now();
    while !done() {
        assert!(from.elapsed() < Duration::from_secs(60), "{what}, within a minute");
        thread::sleep(Duration::from_millis(50));
    }
}

// --- The releases ---

/// What is answered for a path: the status, and the bytes, of which the length is told as the number, if one is.
type Answers = Vec<(String, u16, Vec<u8>, Option<usize>)>;

struct Server {
    url: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn start(answers: Answers) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/gpui", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut lines = BufReader::new(&stream).lines().map_while(Result::ok);
                let Some(first) = lines.next() else { continue };
                lines.take_while(|line| !line.is_empty()).for_each(drop);
                let path = first.split(' ').nth(1).unwrap_or_default().to_owned();
                let (status, body, told) = answers
                    .iter()
                    .find(|(at, ..)| format!("/gpui/{at}") == path)
                    .map_or((404, &[][..], None), |(_, status, body, told)| {
                        (*status, &body[..], *told)
                    });
                seen.lock().unwrap().push(path);
                let length = told.unwrap_or(body.len());
                let head = format!("HTTP/1.1 {status} X\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n");
                stream
                    .write_all(head.as_bytes())
                    .and_then(|()| stream.write_all(body))
                    .ok();
            }
        });
        Self { url, asked }
    }

    fn feed(&self) -> Feed {
        Feed::at(&self.url)
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

fn told(file: &str, bytes: &[u8]) -> Archive {
    Archive {
        file: file.into(),
        sha256: Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect(),
        size: bytes.len() as u64,
    }
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o755);
    for (name, bytes) in files {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A `.tar.gz` of files, whose names are put in as they are.
fn tarred(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none()));
    for (name, bytes) in files {
        let mut header = tar::Header::new_gnu();
        header.as_gnu_mut().unwrap().name[..name.len()].copy_from_slice(name.as_bytes());
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append(&header, *bytes).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

/// The archive of a release for this machine, as scripts/pack.ts makes them.
fn packed(program: &[u8]) -> (&'static str, Vec<u8>) {
    let files: &[(&str, &[u8])] = &[(PROGRAM, program), ("licenses/noto-emoji-OFL.txt", b"new license")];
    if cfg!(windows) {
        ("gasho-gpui-windows-x64.zip", zipped(files))
    } else {
        ("gasho-gpui-unix.tar.gz", tarred(files))
    }
}

fn manifest(version: &str, platform: &str, archive: &Archive) -> Vec<u8> {
    let platforms = json!({ platform: { "file": archive.file, "sha256": archive.sha256, "size": archive.size } });
    json!({ "version": version, "platforms": platforms })
        .to_string()
        .into_bytes()
}

/// Releases whose newest is [`NEW`], with `bytes` as the archive `file` for `place`.
fn releasing(place: &Place, file: &str, bytes: Vec<u8>) -> (Server, Archive) {
    let archive = told(file, &bytes);
    let platform = place.platform().expect("CI's machines have releases");
    let server = Server::start(vec![
        (
            gasho_gpui::edition::LATEST.into(),
            200,
            manifest(NEW, &platform, &archive),
            None,
        ),
        (format!("{NEW}/{file}"), 200, bytes, None),
    ]);
    (server, archive)
}

fn limits() -> Limits {
    Limits {
        start: Duration::from_secs(10),
        settle: Duration::from_secs(1),
        ..Limits::default()
    }
}

fn new_version() -> Version {
    Version::parse(NEW).unwrap()
}

/// [`prepare_now`], once the update before has let go of its locks.
fn prepare_with(server: &Server, archive: &Archive, installed: &Installed, limits: Limits) -> Result<Ready, Error> {
    installed.let_go("lock");
    installed.let_go("applying");
    let ready = prepare_now(server, archive, installed, limits)?;
    // Taken for a moment, and the process that replaces the app takes it next.
    installed.let_go("applying");
    Ok(ready)
}

fn prepare_now(server: &Server, archive: &Archive, installed: &Installed, limits: Limits) -> Result<Ready, Error> {
    self_update::prepare(
        &server.feed(),
        &installed.place,
        new_version(),
        archive,
        &Installed::me(),
        limits,
        &mut |_| {},
    )
}

/// [`NEW`] of this app, that does as `behavior` says, ready beside `installed`.
fn ready(installed: &Installed, behavior: &str, limits: Limits) -> Ready {
    let (file, bytes) = packed(&app(APP_ID, NEW, behavior));
    let (server, archive) = releasing(&installed.place, file, bytes);
    prepare_with(&server, &archive, installed, limits).unwrap()
}

/// Hands over as the app does, which has ended then.
fn update(ready: Ready) {
    drop(ready.hand_over().unwrap());
}

fn look(server: &Server, installed: &Installed, current: &str) -> Result<Option<Offer>, Error> {
    self_update::look(&server.feed(), Some(&installed.place), current)
}

// --- 1. A newer version is told of, and nothing is put in before the person says so ---

#[test]
fn a_newer_version_is_told_of_and_one_that_is_the_same_older_or_malformed_is_not() {
    let archive = told("a.zip", b"bytes");
    let newest = |version: &str| {
        Release::read(std::str::from_utf8(&manifest(version, "linux-x64", &archive)).unwrap()).map(|r| r.version)
    };
    let v = |text: &str| Version::parse(text).unwrap();
    assert_eq!(newest("1.122.400"), Some(v("1.122.400")));
    // By numbers, not by letters; the Stable of a Canary is newer than it (4rtofl/Gasho.Epic#1017).
    assert!(v("1.10.0") > v("1.9.9") && v("2.0.0") > v("1.99.99") && v("1.122.400") > v("1.122.4"));
    assert_eq!(v("1.122.400").to_string(), "1.122.400");
    for malformed in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "v1.2.4",
        "1.2.4-beta",
        "1.2.x",
        " 1.2.4",
        "1.2.+4",
        "01.2.4",
        "1..4",
        "1.2.9999999999",
        "１.2.4",
    ] {
        assert_eq!(newest(malformed), None, "{malformed:?}");
    }
}

#[test]
fn looking_downloads_nothing_and_says_nothing_of_what_is_not_newer() {
    let installed = Installed::program("good");
    let (server, archive) = releasing(&installed.place, "gasho-gpui.zip", b"bytes".to_vec());
    let offer = look(&server, &installed, OLD).unwrap().unwrap();
    assert_eq!((offer.version, offer.how), (new_version(), How::Replace(archive)));
    assert_eq!(look(&server, &installed, NEW).unwrap(), None);
    assert_eq!(look(&server, &installed, "1.3.0").unwrap(), None);
    let latest = format!("/gpui/{}", gasho_gpui::edition::LATEST);
    assert_eq!(server.asked(), [latest.as_str(); 3], "the archive is not asked for");
    assert!(!installed.place.work().exists());
    installed.is_untouched();
}

#[test]
fn a_malformed_manifest_is_no_release_and_one_that_is_missing_is_looked_for_again() {
    let installed = Installed::program("good");
    let own = installed.place.platform().expect("CI's machines have releases");
    let archive = |file: &str, sha256: &str, size: i64| {
        json!({ "version": NEW, "platforms": { &own: { "file": file, "sha256": sha256, "size": size } } }).to_string()
    };
    let sha256 = "a".repeat(64);
    for malformed in [
        String::new(),
        "<html>".into(),
        "[]".into(),
        json!({ "version": NEW }).to_string(),
        json!({ "version": NEW, "platforms": [] }).to_string(),
        json!({ "version": 1, "platforms": {} }).to_string(),
        json!({ "version": NEW, "platforms": { &own: null } }).to_string(),
        json!({ "version": NEW, "platforms": { &own: "a.zip" } }).to_string(),
        json!({ "version": NEW, "platforms": { &own: { "file": "a.zip", "size": 1 } } }).to_string(),
        archive("../a.zip", &sha256, 1),
        archive("a/b.zip", &sha256, 1),
        archive("a.exe", &sha256, 1),
        archive("a.zip", "abc", 1),
        archive("a.zip", &"g".repeat(64), 1),
        archive("a.zip", &sha256, 0),
        archive("a.zip", &sha256, -1),
        archive("a.zip", &sha256, 1 << 40),
    ] {
        let latest = gasho_gpui::edition::LATEST.into();
        let server = Server::start(vec![(latest, 200, malformed.clone().into_bytes(), None)]);
        assert_eq!(look(&server, &installed, OLD), Ok(None), "{malformed}");
    }
    // While 4rtofl/Gasho.Epic's stable.json has no gpui, Gasho's is a 404 (infra/install): the card has nothing to say
    // (app_update.rs).
    let none = Server::start(vec![]);
    assert!(matches!(look(&none, &installed, OLD), Err(Error::Download(_))));
}

/// Another entry of `platforms` than this app's, of kinds this version does not know: what a later release may have.
fn unknown_entries() -> Vec<serde_json::Value> {
    let sha256 = "a".repeat(64);
    vec![
        json!({ "file": "gasho-gpui.msi", "sha256": sha256, "size": 1 }),
        json!({ "file": "../a.zip", "sha256": "abc", "size": -1 }),
        json!({ "file": "a.zip", "sha256": sha256, "size": "1" }),
        json!({ "file": "a.zip", "sha256": sha256 }),
        json!({ "url": "https://example.com/a", "kind": "store" }),
        json!([{ "file": "a.zip" }]),
        json!("a.zip"),
        json!(null),
    ]
}

// The versions given out read the releases of every later one: an entry that is not theirs says nothing to them, and
// theirs may have more than they know.
#[test]
fn entries_of_an_unknown_form_for_others_hide_no_release() {
    let installed = Installed::program("good");
    let own = installed.place.platform().expect("CI's machines have releases");
    let archive = told("gasho-gpui.zip", b"bytes");
    for unknown in unknown_entries() {
        let mut platforms = json!({ "other-machine": unknown });
        platforms[&own] = json!({
            "file": archive.file, "sha256": archive.sha256, "size": archive.size, "signature": { "by": "someone" }
        });
        let manifest = json!({ "version": NEW, "platforms": platforms, "notes": ["new"] }).to_string();
        let latest = gasho_gpui::edition::LATEST.into();
        let server = Server::start(vec![(latest, 200, manifest.clone().into_bytes(), None)]);
        let offer = look(&server, &installed, OLD).unwrap().expect(&manifest);
        assert_eq!(
            (offer.version, offer.how),
            (new_version(), How::Replace(archive.clone()))
        );
        assert_eq!(look(&server, &installed, NEW), Ok(None), "not newer: {manifest}");
    }
}

#[test]
fn a_malformed_entry_of_its_own_is_no_release_whatever_the_others_are() {
    let installed = Installed::program("good");
    let own = installed.place.platform().expect("CI's machines have releases");
    let good = told("gasho-gpui.zip", b"bytes");
    let good = json!({ "file": good.file, "sha256": good.sha256, "size": good.size });
    let look_at = |version: &str, mine: &serde_json::Value| {
        let mut platforms = json!({ "other-machine": &good });
        platforms[&own] = mine.clone();
        let manifest = json!({ "version": version, "platforms": platforms }).to_string();
        let latest = gasho_gpui::edition::LATEST.into();
        let server = Server::start(vec![(latest, 200, manifest.into_bytes(), None)]);
        look(&server, &installed, OLD)
    };
    for malformed in unknown_entries() {
        assert_eq!(look_at(NEW, &malformed), Ok(None), "{malformed}");
    }
    assert_eq!(
        look_at("1.2.4-beta", &good),
        Ok(None),
        "nor is one whose version is malformed"
    );
    assert!(look_at(NEW, &good).unwrap().is_some());
}

// --- 2. Each app has its own releases ---

#[test]
fn each_app_reads_its_own_releases_alone() {
    let feed = Feed::named(Some("release")).unwrap();
    let (latest, tag) = if cfg!(feature = "canary") {
        ("https://gasho.4rtofl.org/gpui/latest.json", "gpui-v1.2.4")
    } else {
        ("https://gasho.4rtofl.org/gpui/stable/latest.json", "gpui-stable-v1.2.4")
    };
    assert_eq!(feed.latest(), latest);
    assert!(feed.https_only());
    assert_eq!(
        feed.archive(new_version(), &told("a.zip", b"a")),
        "https://gasho.4rtofl.org/gpui/1.2.4/a.zip"
    );
    assert_eq!(
        page(new_version()),
        format!("https://github.com/4rtofl/Gasho.GPUI/releases/tag/{tag}")
    );
    // A build that is not released does not look, and only a trial's server on this machine goes without HTTPS.
    assert_eq!(Feed::named(None), None);
    assert_eq!(Feed::named(Some("")), None);
    assert!(Feed::at("http://example.com/gpui").https_only());
    assert!(!Feed::at("http://127.0.0.1:1/gpui").https_only());
}

#[test]
fn what_is_not_https_is_not_read() {
    let server = Server::start(vec![("latest.json".into(), 200, b"{}".to_vec(), None)]);
    let url = format!("{}/latest.json", server.url);
    assert!(Releases::new(true).text(&url).is_err());
    assert!(server.asked().is_empty());
    assert_eq!(Releases::new(false).text(&url).unwrap(), "{}");
}

#[test]
fn the_other_app_and_another_version_are_not_put_in() {
    let installed = Installed::program("good");
    for (other, version) in [(OTHER, NEW), (APP_ID, "1.2.5")] {
        let (file, bytes) = packed(&app(other, version, "good"));
        let (server, archive) = releasing(&installed.place, file, bytes);
        let refused = prepare_with(&server, &archive, &installed, limits()).unwrap_err();
        assert!(
            matches!(&refused, Error::Refused(why) if why.contains(other) && why.contains(version)),
            "{refused}"
        );
        installed.is_untouched();
    }
}

// --- 3. What did not come whole, or is not what it should be, is not put in ---

#[test]
fn a_download_that_is_not_what_was_told_is_refused_and_this_version_goes_on() {
    let installed = Installed::program("good");
    let (file, bytes) = packed(b"never run");
    let right = told(file, &bytes);
    let short = bytes[..bytes.len() - 1].to_vec();
    let mut changed = bytes.clone();
    *changed.last_mut().unwrap() ^= 1;
    let mut longer = bytes.clone();
    longer.push(0);
    // What comes, and the length it is said to have.
    for (what, body, length, refused) in [
        ("shorter", short.clone(), None, true),
        ("longer", longer, None, true),
        ("changed", changed, None, true),
        ("cut off", short, Some(bytes.len()), false),
    ] {
        let server = Server::start(vec![(format!("{NEW}/{file}"), 200, body, length)]);
        let error = prepare_with(&server, &right, &installed, limits()).unwrap_err();
        assert_eq!(matches!(error, Error::Refused(_)), refused, "{what}: {error}");
        assert_eq!(matches!(error, Error::Download(_)), !refused, "{what}: {error}");
        installed.is_untouched();
    }
    let gone = Server::start(vec![]);
    let error = prepare_with(&gone, &right, &installed, limits()).unwrap_err();
    assert!(matches!(error, Error::Download(_)), "{error}");
    installed.is_untouched();
    assert_eq!(installed.says(), Installed::me());
}

#[test]
fn an_archive_that_does_not_unpack_or_reaches_out_of_its_folder_is_refused() {
    let installed = Installed::program("good");
    let program = b"never run".as_slice();
    let mut link = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none()));
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Symlink);
    header.set_size(0);
    link.append_link(&mut header, PROGRAM, "/bin/sh").unwrap();
    let mut zip_link = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip_link
        .add_symlink(PROGRAM, "/bin/sh", zip::write::SimpleFileOptions::default())
        .unwrap();
    for (what, file, bytes) in [
        ("no archive", "a.zip", b"bytes".to_vec()),
        ("no archive", "a.tar.gz", b"bytes".to_vec()),
        ("without the program", "a.zip", zipped(&[("readme", b"")])),
        ("without the program", "a.tar.gz", tarred(&[("readme", b"")])),
        ("out of it", "a.zip", zipped(&[(PROGRAM, program), ("../../out", b"")])),
        (
            "out of it",
            "a.tar.gz",
            tarred(&[(PROGRAM, program), ("../../out", b"")]),
        ),
        ("absolute", "a.tar.gz", tarred(&[(PROGRAM, program), ("/out", b"")])),
        (
            "a Windows path",
            "a.zip",
            zipped(&[(PROGRAM, program), ("..\\..\\out", b"")]),
        ),
        ("a drive", "a.zip", zipped(&[(PROGRAM, program), ("C:out", b"")])),
        ("a link", "a.tar.gz", link.into_inner().unwrap().finish().unwrap()),
        ("a link", "a.zip", zip_link.finish().unwrap().into_inner()),
        ("twice", "a.tar.gz", tarred(&[(PROGRAM, program), (PROGRAM, program)])),
    ] {
        let (server, archive) = releasing(&installed.place, file, bytes);
        let error = prepare_with(&server, &archive, &installed, limits()).unwrap_err();
        assert!(matches!(error, Error::Refused(_)), "{what} in {file}: {error}");
        installed.is_untouched();
        assert_eq!(names(installed.folder()).iter().filter(|n| *n == "out").count(), 0);
    }
}

#[test]
fn a_program_that_does_not_say_which_app_it_is_in_time_is_refused() {
    let installed = Installed::program("good");
    for behavior in ["mute", "garbled"] {
        let (file, bytes) = packed(&app(APP_ID, NEW, behavior));
        let (server, archive) = releasing(&installed.place, file, bytes);
        let limits = Limits {
            identify: Duration::from_secs(5),
            ..limits()
        };
        let from = Instant::now();
        let error = prepare_with(&server, &archive, &installed, limits).unwrap_err();
        assert!(matches!(error, Error::Refused(_)), "{behavior}: {error}");
        assert!(from.elapsed() < Duration::from_secs(45), "{behavior}");
        installed.is_untouched();
    }
}

// --- 4. One update at a time ---

#[test]
fn one_update_runs_at_a_time_whatever_asks_for_one() {
    let installed = Installed::program("good");
    let (file, bytes) = packed(&app(APP_ID, NEW, "good"));
    let (server, archive) = releasing(&installed.place, file, bytes);
    let first = prepare_with(&server, &archive, &installed, limits()).unwrap();
    let asked = server.asked().len();
    // While the app has it ready, and while the process that replaces the app waits for it to end.
    assert_eq!(
        prepare_now(&server, &archive, &installed, limits()).unwrap_err(),
        Error::Busy
    );
    let leaving = first.hand_over().unwrap();
    assert_eq!(
        prepare_now(&server, &archive, &installed, limits()).unwrap_err(),
        Error::Busy
    );
    assert_eq!(server.asked().len(), asked, "nothing more is downloaded");
    assert_eq!(
        installed.says(),
        Installed::me(),
        "nothing is replaced while the app is open"
    );
    drop(leaving);
    installed.opened(1);
    installed.settled();
    assert_eq!(installed.says(), identity(APP_ID, NEW), "{}", installed.log());
    assert_eq!(installed.opened(1).len(), 1, "one was opened");
}

#[test]
fn gasho_installer_and_an_update_keep_off_each_other() {
    let installed = Installed::program("good");
    // As Gasho.Installer leaves its folder (its src/release.rs): the version beside the program.
    fs::write(installed.folder().join("version"), format!("{OLD}\n")).unwrap();
    let lock = File::create(installed.folder().with_file_name("gasho-gpui.lock")).unwrap();
    lock.lock().unwrap();
    let waiting = ready(&installed, "good", limits());
    assert_eq!(waiting.hand_over().unwrap_err(), Error::Busy);
    installed.is_untouched();
    lock.unlock().unwrap();

    fs::create_dir(installed.folder().join("licenses")).unwrap();
    update(ready(&installed, "good", limits()));
    installed.opened(1);
    installed.settled();
    let read = |name: &str| fs::read_to_string(installed.folder().join(name)).unwrap();
    assert_eq!(
        read("version"),
        format!("{NEW}\n"),
        "Gasho.Installer reads the version there is"
    );
    assert_eq!(read("licenses/noto-emoji-OFL.txt"), "new license");
}

// --- 5. A version that does not start is taken away again ---

fn a_version_that_does_not_start_gives_its_place_back(behavior: &str) {
    let installed = Installed::program("good");
    update(ready(&installed, behavior, limits()));
    // One that opened its window and then ended has said so in the log too.
    let opened = installed.opened(if behavior == "late" { 2 } else { 1 });
    installed.settled();
    let last = opened.last().unwrap();
    assert!(
        last.starts_with(&format!("{OLD} back=Some((\"{NEW}\", true))")),
        "{behavior}: {last}"
    );
    assert!(
        fs::read(installed.place.program()).unwrap() == installed.before,
        "{behavior}: {}",
        installed.log()
    );
    // And the next update goes.
    update(ready(&installed, "good", limits()));
    installed.settled();
    assert_eq!(
        installed.says(),
        identity(APP_ID, NEW),
        "{behavior}: {}",
        installed.log()
    );
}

#[test]
fn a_silent_version_gives_its_place_back_and_the_one_before_is_opened() {
    a_version_that_does_not_start_gives_its_place_back("silent");
}

#[test]
fn a_crashing_version_gives_its_place_back_and_the_one_before_is_opened() {
    a_version_that_does_not_start_gives_its_place_back("crash");
}

#[test]
fn a_late_version_gives_its_place_back_and_the_one_before_is_opened() {
    a_version_that_does_not_start_gives_its_place_back("late");
}

#[test]
fn a_version_that_cannot_be_put_in_leaves_the_one_before_open() {
    let installed = Installed::program("good");
    let leaving = ready(&installed, "good", limits()).hand_over().unwrap();
    let work = installed.place.work();
    let run = names(&work)
        .into_iter()
        .find(|n| n != "lock" && n != "applying")
        .unwrap();
    fs::remove_dir_all(work.join(run).join("new")).unwrap();
    drop(leaving);
    let opened = installed.opened(1);
    assert!(
        opened[0].starts_with(&format!("{OLD} back=Some((\"{NEW}\", false))")),
        "{opened:?}"
    );
    assert!(fs::read(installed.place.program()).unwrap() == installed.before);
}

#[test]
fn what_an_update_leaves_is_taken_away_once_the_new_version_goes_on() {
    let installed = Installed::program("good");
    update(ready(&installed, "good", limits()));
    installed.opened(1);
    self_update::clean_up(&installed.place, Duration::from_secs(60));
    let mut left = names(&installed.place.work());
    left.sort();
    assert_eq!(left, ["applying", "lock"]);
    assert_eq!(installed.says(), identity(APP_ID, NEW));
}

#[test]
fn the_only_copy_of_the_app_is_not_taken_away() {
    let installed = Installed::program("good");
    let kept = installed.place.work().join("1-1").join("old").join(PROGRAM);
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::rename(installed.place.program(), &kept).unwrap();
    self_update::clean_up(&installed.place, Duration::ZERO);
    assert!(kept.is_file());
}

// --- 6. A .app is replaced whole ---

// Not on Windows, which has none and renames no folder while a program in it runs.
#[cfg(not(windows))]
#[test]
fn a_dot_app_is_replaced_whole() {
    let installed = Installed::dot_app();
    assert_eq!(installed.place.target.file_name().unwrap(), "Gasho.app");
    assert!(installed.place.platform().unwrap().ends_with("-app"));
    let bytes = zipped(&[
        ("Gasho.app/Contents/Info.plist", b"plist"),
        (
            &format!("Gasho.app/Contents/MacOS/{PROGRAM}"),
            &app(APP_ID, NEW, "good"),
        ),
        ("Gasho.app/Contents/Resources/only-in-the-new", b"new"),
    ]);
    let (server, archive) = releasing(&installed.place, "gasho-gpui-app.zip", bytes);
    assert!(matches!(
        look(&server, &installed, OLD),
        Ok(Some(Offer {
            how: How::Replace(_),
            ..
        }))
    ));
    update(prepare_with(&server, &archive, &installed, limits()).unwrap());
    installed.opened(1);
    installed.settled();
    assert_eq!(installed.says(), identity(APP_ID, NEW), "{}", installed.log());
    let contents = installed.place.target.join("Contents");
    assert_eq!(fs::read(contents.join("Info.plist")).unwrap(), b"plist");
    assert_eq!(names(&contents.join("Resources")), ["only-in-the-new"]);
}

// --- 7. Where the app cannot be replaced, it is got by hand ---

#[test]
fn an_app_something_else_put_there_or_macos_runs_from_a_copy_is_got_by_hand() {
    let by_hand = |path: &str| Place::of(Path::new(path)).by_hand();
    for managed in [
        "/nix/store/abc-gasho-gpui/bin/gasho-gpui",
        "/opt/homebrew/Cellar/gasho-gpui/1.2.3/bin/gasho-gpui",
        "/opt/homebrew/Caskroom/gasho/1.2.3/Gasho.app/Contents/MacOS/gasho-gpui",
        "/snap/gasho/1/gasho-gpui",
        "/no/such/folder/gasho-gpui",
    ] {
        assert_eq!(by_hand(managed), Some(ByHand::Elsewhere), "{managed}");
    }
    assert_eq!(
        by_hand("/private/var/folders/x/T/AppTranslocation/ABC/d/Gasho.app/Contents/MacOS/gasho-gpui"),
        Some(ByHand::Translocated)
    );
    let installed = Installed::program("good");
    assert_eq!(installed.place.by_hand(), None);
    assert!(names(installed.folder()) == [PROGRAM], "asking leaves nothing");
}

// 4rtofl/Gasho.GPUI#1270, 8.
#[test]
fn an_app_a_package_manager_keeps_is_updated_by_its_command_and_not_by_itself() {
    let name = gasho_gpui::edition::PACKAGE;
    for (by, package, command) in [
        (
            "apt",
            Package::Apt,
            format!("sudo apt update && sudo apt install --only-upgrade {name}"),
        ),
        ("dnf", Package::Dnf, format!("sudo dnf upgrade --refresh {name}")),
        ("pacman", Package::Pacman, "sudo pacman -Syu".into()),
        (
            "brew",
            Package::Brew,
            format!("brew update && brew upgrade --cask {name}"),
        ),
    ] {
        let installed = Installed::program("good");
        fs::write(installed.folder().join(INSTALLED_BY), format!("{by}\n")).unwrap();
        // Root can write in its folder too, and is told the same.
        let place = Place::of(&installed.place.target);
        assert_eq!(place.by_hand(), Some(ByHand::Package(package)), "{by}");
        assert_eq!(package.command(), Some(command), "{by}");
        let (file, bytes) = packed(&app(APP_ID, NEW, "good"));
        // The release is out, and the package manager's repository has not got it yet: its command would get nothing.
        let (server, _) = releasing(&installed.place, file, bytes);
        assert!(self_update::look(&server.feed(), Some(&place), OLD).is_err(), "{by}");
        let told = format!("packages/{name}.json");
        for (version, newer) in [(OLD, false), (NEW, true)] {
            let said = format!(r#"{{"version":"{version}","platforms":{{}}}}"#);
            let server = Server::start(vec![(told.clone(), 200, said.into_bytes(), None)]);
            let offer = self_update::look(&server.feed(), Some(&place), OLD).unwrap();
            let how = offer.map(|offer| offer.how);
            assert_eq!(
                how,
                newer.then_some(How::ByHand(ByHand::Package(package))),
                "{by} {version}"
            );
            assert_eq!(server.asked().len(), 1, "nothing is downloaded");
        }
        installed.is_untouched();
    }
    // What a later version's package says is not known here: nothing of it is replaced.
    let installed = Installed::program("good");
    fs::write(installed.folder().join(INSTALLED_BY), "something new\n").unwrap();
    assert_eq!(Place::of(&installed.place.target).by_hand(), Some(ByHand::Elsewhere));
}

// 4rtofl/Gasho.GPUI#1275, 4 and 7: Windows Installer replaces what it put there, and the app none of its own files.
#[test]
fn an_app_of_an_msi_is_replaced_by_the_next_msi_alone() {
    let mut installed = Installed::program("good");
    fs::write(installed.folder().join(INSTALLED_BY), "msi\n").unwrap();
    installed.place = Place::of(&installed.place.target);
    let place = &installed.place;
    assert_eq!((place.package, place.by_hand()), (Some(Package::Msi), None));
    let unpacked = Place {
        package: None,
        ..place.clone()
    };
    assert_eq!(place.platform(), unpacked.platform().map(|zip| format!("{zip}-msi")));
    // What an update needs is not left in the folder that is to go once the app is taken away.
    assert!(!place.work().starts_with(place.folder()), "{:?}", place.work());
    assert_eq!(place.installer_lock(), None);

    // A release from before there was an MSI: the archive of the others is not for it.
    let (file, bytes) = packed(&app(APP_ID, NEW, "good"));
    let (server, _) = releasing(&unpacked, file, bytes);
    let offer = look(&server, &installed, OLD).unwrap().unwrap();
    assert_eq!(offer.how, How::ByHand(ByHand::Elsewhere));

    // What is none is refused before this version ends.
    let (server, archive) = releasing(place, "gasho-canary-windows-x64.msi", b"no installer".to_vec());
    let offer = look(&server, &installed, OLD).unwrap().unwrap();
    assert_eq!(offer.how, How::Replace(archive.clone()));
    let refused = prepare_with(&server, &archive, &installed, limits());
    assert!(matches!(refused, Err(Error::Refused(_))), "{refused:?}");
    installed.is_untouched();
}

// 4rtofl/Gasho.GPUI#1270, 5: what is replaced is the AppImage's file, and only when the app runs from that one.
#[cfg(target_os = "linux")]
#[test]
fn an_appimage_is_replaced_only_when_the_app_runs_from_the_file_the_environment_names() {
    let folder = temp_dir("appimage");
    let (mount, file) = (folder.join("mount"), folder.join("Gasho.AppImage"));
    let program = mount.join(PROGRAM);
    fs::create_dir_all(&mount).unwrap();
    fs::write(&program, "the program").unwrap();
    fs::write(&file, [&[0; 5000][..], b"0123456789abcdef", &[0; 5000]].concat()).unwrap();
    let id = "30313233343536373839616263646566";
    fs::write(mount.join(INSTALLED_BY), format!("appimage {id}\n")).unwrap();
    let started = |appimage: Option<&Path>, appdir: Option<&Path>| {
        Place::started(&program, |name| {
            let path = match name {
                "APPIMAGE" => appimage,
                "APPDIR" => appdir,
                _ => None,
            };
            path.map(|path| path.as_os_str().to_owned())
        })
    };
    let own = started(Some(&file), Some(&mount));
    assert_eq!((own.target.as_path(), own.by_hand()), (file.as_path(), None));
    assert_eq!(own.platform().as_deref(), Some("linux-x64-appimage"));
    assert_eq!(own.menu_program(), Some(file.as_path()));

    let other = folder.join("Other.AppImage");
    fs::write(&other, [0; 10000]).unwrap();
    for (what, place) in [
        ("unpacked, and not run from a file", started(None, Some(&mount))),
        ("of another app's environment", started(Some(&file), Some(&folder))),
        ("another AppImage", started(Some(&other), Some(&mount))),
        ("a file that is gone", started(Some(&folder.join("gone")), Some(&mount))),
        ("no environment", Place::of(&program)),
    ] {
        assert_eq!(place.by_hand(), Some(ByHand::Elsewhere), "{what}");
        assert_eq!(place.target, program, "{what}");
    }
    // An id that is none is in every file.
    for said in ["appimage", "appimage ", "appimage 30", "appimage zz"] {
        fs::write(mount.join(INSTALLED_BY), said).unwrap();
        assert_eq!(
            started(Some(&file), Some(&mount)).by_hand(),
            Some(ByHand::Elsewhere),
            "{said:?}"
        );
    }
    // Without the file, the environment of an AppImage the app was started from (a terminal's) says nothing of it.
    fs::remove_file(mount.join(INSTALLED_BY)).unwrap();
    assert_eq!(started(Some(&file), Some(&mount)).target, program);
}

#[test]
fn a_release_without_this_kind_of_app_is_got_by_hand() {
    let installed = Installed::program("good");
    let archive = told("a.zip", b"a");
    let latest = gasho_gpui::edition::LATEST.into();
    let server = Server::start(vec![(latest, 200, manifest(NEW, "darwin-x64", &archive), None)]);
    let how = |offer: Result<Option<Offer>, Error>| offer.unwrap().unwrap().how;
    assert_eq!(how(look(&server, &installed, OLD)), How::ByHand(ByHand::Elsewhere));
    assert_eq!(
        how(self_update::look(&server.feed(), None, OLD)),
        How::ByHand(ByHand::Elsewhere)
    );
}

#[cfg(unix)]
#[test]
fn an_app_in_a_folder_that_cannot_be_written_is_got_by_hand() {
    use std::os::unix::fs::PermissionsExt;

    let installed = Installed::program("good");
    let mode = |mode: u32| fs::set_permissions(installed.folder(), fs::Permissions::from_mode(mode)).unwrap();
    mode(0o555);
    // root writes everywhere.
    let root = File::create(installed.folder().join("probe")).is_ok();
    let by_hand = installed.place.by_hand();
    mode(0o755);
    assert!(root || by_hand == Some(ByHand::Elsewhere), "{by_hand:?}");
}

// --- 8. The version before updates itself, on each machine ---

#[test]
fn the_version_before_updates_itself_and_the_new_one_opens_as_it_was_opened() {
    let installed = Installed::program("updates");
    let (file, bytes) = packed(&app(APP_ID, NEW, "good"));
    let (server, _) = releasing(&installed.place, file, bytes);
    let mut old = Command::new(installed.place.program());
    old.env("GASHO_FAKE_FEED", &server.url)
        .env("GASHO_GPUI_CONFIG", "/kept/gpui.json");
    let status = run::patiently(|| old.status()).unwrap();
    assert!(status.success(), "{status}");
    // The settings, with the Gasho server and the session open last in them, stay those it was opened with.
    let opened = installed.opened(2);
    assert_eq!(
        opened,
        [OLD, NEW].map(|version| format!("{version} back=None config=\"/kept/gpui.json\""))
    );
    installed.settled();
    assert_eq!(installed.says(), identity(APP_ID, NEW), "{}", installed.log());
}

// 4rtofl/Gasho.GPUI#1257: the log goes on in the same folder, and has nothing of the processes in between, which say which
// app they are and replace it (its completion condition 10).
#[cfg(feature = "canary")]
#[test]
fn the_version_before_and_the_new_one_write_the_same_log_and_what_replaces_them_none() {
    let installed = Installed::program("updates");
    let (file, bytes) = packed(&app(APP_ID, NEW, "good"));
    let (server, _) = releasing(&installed.place, file, bytes);
    let logs = temp_dir("run-log");
    let mut old = Command::new(installed.place.program());
    old.env("GASHO_FAKE_FEED", &server.url)
        .env("GASHO_GPUI_CONFIG", "/kept/gpui.json")
        .env(gasho_gpui::runlog::DIR_VAR, &logs);
    assert!(run::patiently(|| old.status()).unwrap().success());
    installed.opened(2);
    installed.settled();
    let mut files: Vec<_> = names(&logs)
        .into_iter()
        .filter(|name| name.ends_with(".jsonl"))
        .collect();
    files.sort();
    let held: String = (files.iter().map(|name| fs::read_to_string(logs.join(name)).unwrap())).collect();
    let from: Vec<String> = held
        .lines()
        .map(|line| {
            serde_json::from_str::<serde_json::Value>(line).unwrap()["from"]
                .as_str()
                .unwrap()
                .into()
        })
        .collect();
    assert_eq!(from, ["start", "start"], "{held}");
}

#[test]
fn the_version_before_opens_as_it_was_opened_when_the_new_one_does_not_start() {
    let installed = Installed::program("updates");
    let (file, bytes) = packed(&app(APP_ID, NEW, "crash"));
    let (server, _) = releasing(&installed.place, file, bytes);
    let mut old = Command::new(installed.place.program());
    old.env("GASHO_FAKE_FEED", &server.url)
        .env("GASHO_GPUI_CONFIG", "/kept/gpui.json");
    assert!(run::patiently(|| old.status()).unwrap().success());
    let opened = installed.opened(2);
    assert_eq!(
        opened[1],
        format!("{OLD} back=Some((\"{NEW}\", true)) config=\"/kept/gpui.json\"")
    );
    assert_eq!(installed.says(), Installed::me());
}

// 4rtofl/Gasho.GPUI#1270, 5 and 6: the whole update of an AppImage, by the program in it.
#[cfg(target_os = "linux")]
#[test]
fn an_appimage_updates_itself_and_gives_its_place_back_when_the_new_one_does_not_start() {
    for (behavior, back) in [("good", false), ("crash", true)] {
        let installed = Installed::appimage("updates");
        // A file of the folder it is in is none of its own.
        fs::write(installed.folder().join("version"), "another program's").unwrap();
        fs::create_dir(installed.folder().join("licenses")).unwrap();
        let new = appimage(NEW, behavior);
        let (server, _) = releasing(&installed.place, "gasho-linux-x64.AppImage", new.clone());
        let mut old = Command::new(installed.place.program());
        old.env("GASHO_FAKE_FEED", &server.url)
            .env("GASHO_GPUI_CONFIG", "/kept/gpui.json");
        assert!(run::patiently(|| old.status()).unwrap().success(), "{behavior}");
        let opened = installed.opened(2);
        let next = if back {
            format!("{OLD} back=Some((\"{NEW}\", true))")
        } else {
            format!("{NEW} back=None")
        };
        assert_eq!(opened[1], format!("{next} config=\"/kept/gpui.json\""));
        installed.settled();
        let there = fs::read(&installed.place.target).unwrap();
        let want = if back { &installed.before } else { &new };
        assert!(there == *want, "{behavior}: {}", installed.log());
        assert_eq!(
            fs::read(installed.folder().join("version")).unwrap(),
            b"another program's"
        );
        assert_eq!(names(&installed.folder().join("licenses")), [""; 0]);
    }
}

#[test]
fn the_real_app_says_which_one_it_is_and_opens_no_window() {
    let out = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .arg(IDENTIFY)
        .output()
        .unwrap();
    assert!(out.status.success());
    let said: Identity = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(said, identity(APP_ID, env!("CARGO_PKG_VERSION")));
}
