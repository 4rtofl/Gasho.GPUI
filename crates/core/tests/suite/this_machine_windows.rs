// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! `this_machine` on Windows: the numbers are of 4rtofl/Gasho.GPUI#1274's completion conditions. The home is made up, and
//! so are gasho-daemon, its install.ps1 and curl: nothing of the person's machine is read or changed. Against a real
//! gasho-daemon, `../windows_daemon.rs` is run by a workflow of its own.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use gasho_gpui_core::server_setup::this_machine::{DONE, Ready, TO_INSTALL, ThisMachine};
use gasho_gpui_test_support::{DirectWay, closed_url, pipe_name, temp_dir};
use windows_registry::CURRENT_USER;

/// gasho-daemon and curl, by the name it has, for only a program of Windows' own kind is found by its name. As
/// gasho-daemon, it writes down what it is told. What it is, is beside it: `version`, and `old` where it has no direct way.
/// `started` tells the test that it runs, which then opens its way.
const PROGRAM: &str = r#"
using System;
using System.Diagnostics;
using System.IO;
using Microsoft.Win32;

static class Program {
    static readonly string Made = Environment.GetEnvironmentVariable("MADE_UP");

    static bool Is(string name) { return File.Exists(Path.Combine(Made, name)); }

    static void Log(string name, string text) { File.AppendAllText(Path.Combine(Made, name), text + "\n"); }

    /// Has the sign-in start it, and starts it now.
    static void Activate() {
        using (RegistryKey run = Registry.CurrentUser.CreateSubKey(Environment.GetEnvironmentVariable("MADE_UP_RUN")))
            run.SetValue("GashoDaemon", "gasho-daemon-service.exe");
        File.WriteAllText(Path.Combine(Made, "started"), "");
    }

    static int Main(string[] args) {
        string here = AppDomain.CurrentDomain.BaseDirectory;
        string words = string.Join(" ", args);
        if (Process.GetCurrentProcess().ProcessName == "curl") {
            Log("curl.log", words);
            if (Is("offline")) { Console.Error.WriteLine("curl: (6) Could not resolve host"); return 6; }
            File.Copy(Path.Combine(Made, "install.ps1"), args[args.Length - 1], true);
            return 0;
        }
        string version = File.ReadAllText(Path.Combine(here, "version")).Trim();
        string state = Path.GetDirectoryName(Environment.GetEnvironmentVariable("GASHO_DAEMON_CONFIG"));
        string root = Environment.GetEnvironmentVariable("GASHO_DAEMON_HOME");
        string service = Path.Combine(root, "service.json");
        Log("said.log", version + " " + words);
        Log("path.log", Environment.GetEnvironmentVariable("PATH"));
        if (words == "version") { Console.WriteLine(version); return 0; }
        if (args[0] == "direct") {
            if (File.Exists(Path.Combine(here, "old"))) { Console.Error.WriteLine("usage: gasho-daemon run"); return 1; }
            if (args[1] == "enable") {
                File.WriteAllText(Path.Combine(state, "direct.json"), "{\"enabled\": true}");
                if (File.Exists(service)) Activate();
            }
            Console.WriteLine("enabled, not open");
            if (Is("breaks")) Console.WriteLine("the disk is full");
            return 0;
        }
        if (words == "install") {
            if (Is("no-install")) { Console.Error.WriteLine("no space is left"); return 1; }
            string current = Path.Combine(root, "current");
            if (Directory.Exists(current)) Directory.Delete(current, true);
            Directory.CreateDirectory(current);
            foreach (string file in Directory.GetFiles(here)) File.Copy(file, Path.Combine(current, Path.GetFileName(file)));
            File.WriteAllText(service, "{}");
            // One that nothing uses is not started, nor is it by the sign-in.
            if (File.Exists(Path.Combine(state, "direct.json"))) Activate();
            Log("installed.log", version);
            return 0;
        }
        if (words == "service install") {
            File.WriteAllText(service, "{}");
            if (Is("no-service")) { Console.Error.WriteLine("could not have the sign-in start it"); return 1; }
            Activate();
            return 0;
        }
        if (words == "uninstall") {
            if (Is("terminals")) { Console.Error.WriteLine("1 terminal(s) still run"); return 1; }
            File.Delete(service);
            using (RegistryKey run = Registry.CurrentUser.CreateSubKey(Environment.GetEnvironmentVariable("MADE_UP_RUN")))
                run.DeleteValue("GashoDaemon", false);
            return 0;
        }
        return 2;
    }
}
"#;

/// gasho-daemon's install.ps1: it registers nothing where it is given no code.
const INSTALL: &str = r#"& {
    $ErrorActionPreference = 'Stop'
    if ($args.Count -or $env:GASHO_CODE) { throw 'it would register' }
    & "$env:MADE_UP\release\gasho-daemon.exe" install
    if ($LASTEXITCODE -ne 0) { throw "gasho-daemon install ended with $LASTEXITCODE" }
} @args
"#;

/// [`PROGRAM`], compiled once by the compiler that every Windows has.
fn program() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let dir = temp_dir("this-program");
        fs::write(dir.join("program.cs"), PROGRAM).unwrap();
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        let output = Command::new(windows.join(r"Microsoft.NET\Framework64\v4.0.30319\csc.exe"))
            .args(["/nologo", "/target:exe", "/out:program.exe", "program.cs"])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
        dir.join("program.exe")
    })
}

/// A release of the made-up gasho-daemon, unpacked in `dir`.
fn release(dir: &Path, version: &str, has_direct: bool) {
    fs::create_dir_all(dir).unwrap();
    fs::copy(program(), dir.join("gasho-daemon.exe")).unwrap();
    fs::write(dir.join("version"), version).unwrap();
    if !has_direct {
        fs::write(dir.join("old"), "").unwrap();
    }
}

struct MadeUp {
    dir: PathBuf,
    this: ThisMachine,
    /// gasho-daemon's way, once it is started.
    way: Option<std::thread::JoinHandle<Option<DirectWay>>>,
}

impl MadeUp {
    fn new(name: &str) -> Self {
        let dir = temp_dir(name);
        let bin = dir.join("bin");
        fs::create_dir(&bin).unwrap();
        fs::copy(program(), bin.join("curl.exe")).unwrap();
        release(&dir.join("release"), "1.189.0", true);
        fs::write(dir.join("install.ps1"), INSTALL).unwrap();
        let mut this = ThisMachine::beside(&dir.join("gpui.json"));
        let path = std::env::var_os("PATH").unwrap();
        let path = std::env::join_paths([bin].into_iter().chain(std::env::split_paths(&path))).unwrap();
        this.path = Some(path.into_string().unwrap());
        this.env.push(("MADE_UP".into(), dir.clone().into()));
        // In place of the one Windows reads.
        let folder = dir.file_name().unwrap().to_string_lossy();
        this.sign_in = format!(r"Software\gasho-gpui-tests\{}-{folder}", std::process::id());
        this.env.push(("MADE_UP_RUN".into(), this.sign_in.clone().into()));
        this.waits = Duration::from_secs(5);
        Self { dir, this, way: None }
    }

    fn install(&self, version: &str, has_direct: bool) {
        release(&self.this.root.join("current"), version, has_direct);
        fs::write(self.this.service_file(), "{}").unwrap();
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.dir.join(name), text).unwrap();
    }

    /// Opens the direct way once gasho-daemon is started, as it does itself.
    fn runs_once_started(&mut self) {
        let (started, file) = (self.dir.join("started"), self.dir.join("direct.sock"));
        self.way = Some(std::thread::spawn(move || {
            for _ in 0..4000 {
                if started.exists() {
                    return Some(DirectWay::open(&file, &closed_url()));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        }));
    }

    /// Whether the sign-in starts gasho-daemon.
    fn starts(&self) -> bool {
        CURRENT_USER
            .open(&self.this.sign_in)
            .is_ok_and(|run| run.get_string("GashoDaemon").is_ok())
    }

    /// Has the sign-in not start it, as the person may.
    fn start_no_more(&self) {
        CURRENT_USER.remove_tree(&self.this.sign_in).unwrap();
    }

    fn is_put(&self) -> bool {
        self.dir.join(DONE).exists()
    }

    fn log(&self, name: &str) -> Vec<String> {
        let log = fs::read_to_string(self.dir.join(name)).unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }

    fn nothing_was_run(&self) {
        for log in ["said.log", "curl.log"] {
            assert_eq!(self.log(log), Vec::<String>::new(), "{log}");
        }
    }
}

impl Drop for MadeUp {
    fn drop(&mut self) {
        CURRENT_USER.remove_tree(&self.this.sign_in).ok();
    }
}

fn installs(said: &[String]) -> Vec<&String> {
    said.iter().filter(|said| said.ends_with(" install")).collect()
}

// 2
#[test]
fn a_machine_with_nothing_gets_gasho_daemon_and_its_way_with_no_code() {
    let mut made = MadeUp::new("this-nothing");
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let curl = made.log("curl.log");
    assert_eq!(curl.len(), 1, "{curl:?}");
    assert!(
        curl[0].contains("https://gasho.4rtofl.org/daemon/install.ps1"),
        "{curl:?}"
    );
    let said = made.log("said.log");
    assert!(said.contains(&"1.189.0 install".into()), "{said:?}");
    assert!(said.contains(&"1.189.0 direct enable".into()), "{said:?}");
}

// 2
#[test]
fn what_could_not_be_done_is_told_and_can_be_tried_again() {
    let mut made = MadeUp::new("this-offline");
    made.write("offline", "");
    let why = made.this.ready().unwrap_err();
    assert!(why.contains("https://gasho.4rtofl.org/daemon/install.ps1"), "{why}");

    fs::remove_file(made.dir.join("offline")).unwrap();
    made.write("install.ps1", "throw 'not for this machine'");
    let why = made.this.ready().unwrap_err();
    assert!(why.contains("not for this machine"), "{why}");

    made.write("install.ps1", INSTALL);
    made.write("breaks", "");
    made.this.waits = Duration::from_millis(50);
    let why = made.this.ready().unwrap_err();
    assert!(why.contains("the disk is full"), "{why}");

    made.this.waits = Duration::from_secs(5);
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
}

// 3
#[test]
fn a_way_that_is_open_is_left_as_it_is() {
    let made = MadeUp::new("this-open");
    let _way = DirectWay::open(&made.dir.join("direct.sock"), &closed_url());
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    made.nothing_was_run();
}

// 3
#[test]
fn an_installed_gasho_daemon_is_not_installed_again() {
    let mut made = MadeUp::new("this-closed");
    made.install("1.189.0", true);
    // Newer, and not for the setup to update to.
    release(&made.dir.join("bundled"), "1.190.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    // Left by the one that was there before the machine was started again.
    made.write("direct.sock", &format!("{}\n", pipe_name()));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert_eq!(made.log("curl.log"), Vec::<String>::new());
    let said = made.log("said.log");
    assert!(installs(&said).is_empty(), "{said:?}");
}

// 3
#[test]
fn a_registration_is_left_as_it_is_and_told() {
    let made = MadeUp::new("this-registered");
    made.install("1.189.0", true);
    let registration = r#"{"server": "http://192.0.2.1:7742", "machineId": "m", "token": "t", "name": "desk"}"#;
    made.write("daemon.json", registration);
    assert_eq!(made.this.ready(), Ok(Ready::Registered("http://192.0.2.1:7742".into())));
    assert!(!made.this.is_stopped());
    assert_eq!(fs::read_to_string(made.dir.join("daemon.json")).unwrap(), registration);
    assert!(!made.dir.join("direct.json").exists());
    assert_eq!(fs::read_to_string(made.this.service_file()).unwrap(), "{}");

    // One that cannot be read is not taken for none.
    made.write("daemon.json", "{");
    assert!(made.this.ready().is_err());
    made.nothing_was_run();
}

// 3
#[test]
fn one_that_stopped_is_started_again() {
    let mut made = MadeUp::new("this-stopped");
    made.install("1.189.0", true);
    assert!(!made.this.is_stopped(), "its way was never opened");
    made.write("direct.json", r#"{"enabled": true}"#);
    assert!(made.this.is_stopped());
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert!(!made.this.is_stopped());
    let said = made.log("said.log");
    assert_eq!(installs(&said), ["1.189.0 service install"], "{said:?}");
}

// 2: as the MSI of 4rtofl/Gasho.GPUI#1275 brings it.
#[test]
fn the_one_beside_the_app_is_installed_in_place_of_a_download() {
    let mut made = MadeUp::new("this-bundled");
    release(&made.dir.join("bundled"), "1.190.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert_eq!(made.log("curl.log"), Vec::<String>::new());
    assert!(made.log("said.log").contains(&"1.190.0 install".into()));
}

// 3
#[test]
fn an_old_one_without_a_way_is_replaced_by_a_newer_one_alone() {
    let mut made = MadeUp::new("this-old");
    made.install("1.100.0", false);
    release(&made.dir.join("bundled"), "1.99.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let said = made.log("said.log");
    assert!(!said.contains(&"1.99.0 install".into()), "{said:?}");
    assert!(said.contains(&"1.189.0 install".into()), "{said:?}");
}

// 4: gasho-daemon finds the agents on the PATH it is installed with.
#[test]
fn gasho_daemon_is_given_the_path_of_the_app() {
    let mut made = MadeUp::new("this-path");
    made.install("1.189.0", true);
    made.this.path = None;
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let path = made.log("path.log");
    assert_eq!(path[0], std::env::var("PATH").unwrap());
}

/// A machine the app's MSI is installed on, with the gasho-daemon `version` in it.
fn with_msi(name: &str, version: &str) -> MadeUp {
    let mut made = MadeUp::new(name);
    release(&made.dir.join("bundled"), version, true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.this.brought = Some(made.dir.join("brought"));
    made
}

/// What the next MSI, with the gasho-daemon `version`, changes beside the app.
fn next_msi(made: &mut MadeUp, version: &str) {
    let dir = made.dir.join(version);
    release(&dir, version, true);
    made.this.bundled = Some(dir);
    fs::remove_file(made.dir.join(DONE)).unwrap();
}

/// What was asked of gasho-daemon beside its version, once it was installed `times`: that may go on by itself.
fn asked(made: &MadeUp, times: usize) -> Vec<String> {
    for _ in 0..1000 {
        if made.log("installed.log").len() >= times {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let said = made.log("said.log");
    said.into_iter().filter(|said| !said.ends_with(" version")).collect()
}

// 4rtofl/Gasho.GPUI#1275, 3 and 6
#[test]
fn the_msi_puts_gasho_daemon_on_a_machine_without_one_and_takes_that_one_away() {
    let made = with_msi("msi-nothing", "1.190.0");
    made.this.put().unwrap();
    assert_eq!(asked(&made, 1), ["1.190.0 install", "1.190.0 service install"]);
    assert!(made.starts(), "it starts as the person signs in");
    assert_eq!(made.log("curl.log"), Vec::<String>::new());

    // While a session's terminal runs, it stays, and so does what says whose it is.
    made.write("terminals", "");
    let why = made.this.take_away().unwrap_err();
    assert!(why.contains("1 terminal(s) still run"), "{why}");
    fs::remove_file(made.dir.join("terminals")).unwrap();
    made.this.take_away().unwrap();
    assert!(!made.starts());
    assert!(!made.dir.join("brought").exists());
}

// 4rtofl/Gasho.GPUI#1275, 4
#[test]
fn the_next_msi_brings_a_newer_gasho_daemon_and_has_it_run() {
    let mut made = with_msi("msi-newer", "1.190.0");
    made.this.put().unwrap();
    next_msi(&mut made, "1.191.0");
    made.this.put().unwrap();
    assert_eq!(
        asked(&made, 2)[2..],
        ["1.191.0 install", "1.191.0 service install"],
        "used by nothing, it is not started by its install"
    );

    // One that is used starts itself again, and is waited for by nothing.
    next_msi(&mut made, "1.192.0");
    made.write("direct.json", r#"{"enabled": true}"#);
    made.this.put().unwrap();
    assert_eq!(asked(&made, 3)[4..], ["1.192.0 install"]);
    // It is the MSI's still.
    made.this.take_away().unwrap();
    assert!(!made.this.service_file().exists());
}

// 4rtofl/Gasho.GPUI#1275, 5 and 6: the person's own is theirs, whichever version the MSI brings.
#[test]
fn a_gasho_daemon_from_before_the_msi_is_not_taken_back_and_not_taken_away() {
    for (there, bundled, installs) in [
        ("1.191.0", "1.190.0", false),
        ("1.190.0", "1.190.0", false),
        ("1.189.0", "1.190.0", true),
    ] {
        let made = with_msi("msi-own", bundled);
        made.install(there, true);
        made.this.put().unwrap();
        assert!(!made.starts(), "{there}: how it starts is the person's to say");
        let want = if installs { vec!["1.190.0 install"] } else { Vec::new() };
        assert_eq!(asked(&made, want.len()), want, "{there}");
        made.this.take_away().unwrap();
        assert!(made.this.service_file().exists(), "{there}");
        assert_eq!(asked(&made, want.len()), want, "{there}");
    }
}

// 4rtofl/Gasho.GPUI#1275, 3: it is asked at every sign-in, and each time the app opens.
#[test]
fn a_gasho_daemon_the_person_took_away_is_not_put_there_again() {
    let mut made = with_msi("msi-again", "1.190.0");
    made.this.put().unwrap();
    made.this.put().unwrap();
    let once = ["1.190.0 install", "1.190.0 service install"];
    assert_eq!(asked(&made, 1), once);
    fs::remove_dir_all(made.this.root.join("current")).unwrap();
    made.this.put().unwrap();
    next_msi(&mut made, "1.191.0");
    made.this.put().unwrap();
    assert_eq!(asked(&made, 1), once);
}

// 4rtofl/Gasho.GPUI#1275, 6: what the quick setup installs where the MSI could not is the MSI's too.
#[test]
fn what_the_setup_of_an_app_of_the_msi_installs_is_taken_away_with_it() {
    let mut made = with_msi("msi-setup", "1.190.0");
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    made.this.take_away().unwrap();
    assert!(!made.this.service_file().exists());
    // Taken away already, by the person's own hand.
    made.this.take_away().unwrap();
}

// 4rtofl/Gasho.GPUI#1275, 3
#[test]
fn a_sign_in_that_could_not_be_set_up_is_set_up_the_next_time() {
    let mut made = with_msi("msi-no-service", "1.190.0");
    made.write("no-service", "");
    let why = made.this.put().unwrap_err();
    assert!(why.contains("could not have the sign-in start it"), "{why}");
    assert!(!made.starts() && !made.is_put());

    fs::remove_file(made.dir.join("no-service")).unwrap();
    made.this.put().unwrap();
    assert!(made.starts() && made.is_put());
    let twice = ["1.190.0 install", "1.190.0 service install", "1.190.0 service install"];
    assert_eq!(asked(&made, 1), twice);

    // So it is where the next one's was put there, and could not be started.
    next_msi(&mut made, "1.191.0");
    made.write("no-service", "");
    made.this.put().unwrap_err();
    assert!(!made.is_put());
    fs::remove_file(made.dir.join("no-service")).unwrap();
    made.this.put().unwrap();
    assert!(made.is_put());
    let twice = ["1.191.0 install", "1.191.0 service install", "1.191.0 service install"];
    assert_eq!(asked(&made, 2)[3..], twice);
}

// 4rtofl/Gasho.GPUI#1275, 3: what is not done for the person's own doing is not done the next time either.
#[test]
fn a_gasho_daemon_taken_away_before_it_was_set_up_is_not_put_there_again() {
    let made = with_msi("msi-no-service-gone", "1.190.0");
    made.write("no-service", "");
    made.this.put().unwrap_err();
    fs::remove_dir_all(made.this.root.join("current")).unwrap();
    made.this.put().unwrap();
    assert_eq!(asked(&made, 1), ["1.190.0 install", "1.190.0 service install"]);
}

// 4rtofl/Gasho.GPUI#1275, 3, 4 and 6
#[test]
fn an_install_that_failed_or_was_cut_off_is_done_the_next_time() {
    let mut made = with_msi("msi-no-install", "1.190.0");
    made.write("no-install", "");
    let why = made.this.put().unwrap_err();
    assert!(why.contains("no space is left"), "{why}");
    assert!(!made.is_put());
    assert!(
        !made.dir.join("brought").exists(),
        "what the person installs now is theirs"
    );
    fs::remove_file(made.dir.join("no-install")).unwrap();
    made.this.put().unwrap();
    assert!(made.starts() && made.is_put());

    // One that is used is updated by its install alone.
    made.write("direct.json", r#"{"enabled": true}"#);
    next_msi(&mut made, "1.191.0");
    made.write("no-install", "");
    made.this.put().unwrap_err();
    assert!(!made.is_put());
    fs::remove_file(made.dir.join("no-install")).unwrap();
    made.this.put().unwrap();
    assert!(made.is_put());
    assert_eq!(asked(&made, 2)[3..], ["1.191.0 install", "1.191.0 install"]);

    // The person signed out as it was installed: it was there already, or was not yet.
    for (is_there, want) in [
        (true, vec!["1.190.0 service install"]),
        (false, vec!["1.190.0 install", "1.190.0 service install"]),
    ] {
        let made = with_msi("msi-cut-off", "1.190.0");
        made.write("brought", TO_INSTALL);
        if is_there {
            made.install("1.190.0", true);
        }
        made.this.put().unwrap();
        assert_eq!(asked(&made, want.len() - 1), want);
        assert!(made.starts() && made.is_put());
        made.this.take_away().unwrap();
        assert!(!made.starts());
    }
}

// 4rtofl/Gasho.GPUI#1275, 5 and 6
#[test]
fn nothing_is_changed_where_it_could_not_be_told_whose_or_how_new_it_is() {
    let mut made = with_msi("msi-no-mark", "1.190.0");
    made.this.brought = Some(made.dir.join("none").join("brought"));
    made.this.put().unwrap_err();
    assert_eq!(asked(&made, 0), Vec::<String>::new());

    for (there, bundled) in [("?", "1.190.0"), ("1.189.0", "?")] {
        let made = with_msi("msi-no-version", bundled);
        made.install(there, true);
        made.this.put().unwrap_err();
        assert!(!made.is_put(), "{there}");
        assert_eq!(asked(&made, 0), Vec::<String>::new(), "{there}");
    }
}

// 4rtofl/Gasho.GPUI#1275, 4: that it does not start as the person signs in is theirs to say.
#[test]
fn the_next_msi_does_not_have_the_sign_in_start_it_again() {
    let mut made = with_msi("msi-start-no-more", "1.190.0");
    made.this.put().unwrap();
    made.start_no_more();
    made.this.put().unwrap();
    next_msi(&mut made, "1.190.0");
    made.this.put().unwrap();
    assert!(!made.starts() && made.is_put());
    next_msi(&mut made, "1.191.0");
    made.this.put().unwrap();
    assert!(!made.starts() && made.is_put());
    let want = ["1.190.0 install", "1.190.0 service install", "1.191.0 install"];
    assert_eq!(asked(&made, 2), want);

    // The install of one that is used would have it started.
    made.write("direct.json", r#"{"enabled": true}"#);
    next_msi(&mut made, "1.192.0");
    made.this.put().unwrap();
    assert!(!made.starts() && made.is_put());
    assert_eq!(asked(&made, 2), want);
}
