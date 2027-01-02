// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! This machine's own gasho-daemon, made ready for the quick setup (4rtofl/Gasho.Epic#2167): the numbers are of
//! 4rtofl/Gasho.GPUI#1268's completion conditions. The home is made up, and so are gasho-daemon, its install.sh, curl and
//! what runs services: nothing of the person's machine is read or changed.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gasho_gpui_core::server_setup::this_machine::{Ready, ThisMachine, came_with};
use gasho_gpui_test_support::temp_dir;

/// A gasho-daemon that writes down what it is told. What it is, is beside it: `version`, and `old` where it has no direct
/// way. `started` tells the test that it runs, which then opens its socket.
const DAEMON: &str = r#"#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd -P)
echo "$(cat "$here/version") $*" >>"$MADE_UP/said.log"
echo "$PATH" >"$MADE_UP/path.log"
unit=$(cat "$MADE_UP/unit")
state=$(dirname "$GASHO_DAEMON_CONFIG")
case "$*" in
  version) cat "$here/version" ;;
  "direct "*)
    if [ -e "$here/old" ]; then echo "usage: gasho-daemon run" >&2; exit 1; fi
    if [ "$2" = enable ]; then
      mkdir -p "$state"; echo '{"enabled": true}' >"$state/direct.json"
      if [ -e "$unit" ]; then : >"$MADE_UP/started"; fi
    fi
    echo "enabled, not open"
    if [ -e "$MADE_UP/breaks" ]; then echo "the disk is full"; fi ;;
  install)
    mkdir -p "$GASHO_DAEMON_HOME/versions" "$(dirname "$unit")"
    rm -rf "$GASHO_DAEMON_HOME/versions/new"
    cp -R "$here" "$GASHO_DAEMON_HOME/versions/new"
    ln -sfn versions/new "$GASHO_DAEMON_HOME/current"
    : >"$unit" ;;
  "service install") mkdir -p "$(dirname "$unit")"; : >"$unit"; : >"$MADE_UP/started" ;;
  *) exit 2 ;;
esac
"#;

const CURL: &str = r#"#!/bin/sh
echo "$*" >>"$MADE_UP/curl.log"
if [ -e "$MADE_UP/offline" ]; then echo "curl: (6) Could not resolve host" >&2; exit 6; fi
for last in "$@"; do :; done
cp "$MADE_UP/install.sh" "$last"
"#;

/// gasho-daemon's install.sh: it registers nothing where it is given no code.
const INSTALL: &str = r#"[ $# = 0 ] && [ -z "${GASHO_CODE:-}" ] || exit 2
exec "$MADE_UP/release/gasho-daemon" install
"#;

const SERVICES: &str = r#"#!/bin/sh
echo "$(basename "$0") $*" >>"$MADE_UP/services.log"
case "$*" in *restart*|kickstart*) : >"$MADE_UP/started" ;; esac
"#;

const LOGINS: &str = "#!/bin/sh\nexit 1\n";

fn program(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A release of the made-up gasho-daemon, unpacked in `dir`.
fn release(dir: &Path, version: &str, has_direct: bool) {
    program(&dir.join("gasho-daemon"), DAEMON);
    fs::write(dir.join("version"), format!("{version}\n")).unwrap();
    if !has_direct {
        fs::write(dir.join("old"), "").unwrap();
    }
}

struct MadeUp {
    dir: PathBuf,
    this: ThisMachine,
    /// gasho-daemon's socket, once it is started.
    way: Option<std::thread::JoinHandle<Option<UnixListener>>>,
}

impl MadeUp {
    fn new(name: &str) -> Self {
        let dir = temp_dir(name);
        for (name, text) in [
            ("curl", CURL),
            ("systemctl", SERVICES),
            ("launchctl", SERVICES),
            ("loginctl", LOGINS),
        ] {
            program(&dir.join("bin").join(name), text);
        }
        release(&dir.join("release"), "1.185.0", true);
        fs::write(dir.join("install.sh"), INSTALL).unwrap();
        let mut this = ThisMachine::beside(&dir.join("gpui.json"));
        let path = std::env::var("PATH").unwrap();
        this.path = Some(format!("{}:{path}", dir.join("bin").display()));
        this.env.push(("MADE_UP".into(), dir.clone().into()));
        this.waits = Duration::from_secs(5);
        fs::write(dir.join("unit"), this.service_file().to_str().unwrap()).unwrap();
        Self { dir, this, way: None }
    }

    fn install(&self, version: &str, has_direct: bool) {
        let root = &self.this.root;
        release(&root.join("versions").join(version), version, has_direct);
        std::os::unix::fs::symlink(Path::new("versions").join(version), root.join("current")).unwrap();
        let unit = self.this.service_file();
        fs::create_dir_all(unit.parent().unwrap()).unwrap();
        fs::write(unit, "").unwrap();
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.dir.join(name), text).unwrap();
    }

    /// Opens the direct way once gasho-daemon is started, as it does itself.
    fn runs_once_started(&mut self) {
        let (started, socket) = (self.dir.join("started"), self.dir.join("direct.sock"));
        self.way = Some(std::thread::spawn(move || {
            for _ in 0..1000 {
                if started.exists() {
                    return Some(UnixListener::bind(&socket).unwrap());
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        }));
    }

    fn log(&self, name: &str) -> Vec<String> {
        let log = fs::read_to_string(self.dir.join(name)).unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }
}

// 1, 2
#[test]
fn a_machine_with_nothing_gets_gasho_daemon_and_its_way_with_no_code() {
    let mut made = MadeUp::new("this-nothing");
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let curl = made.log("curl.log");
    assert_eq!(curl.len(), 1, "{curl:?}");
    assert!(
        curl[0].contains("https://gasho.4rtofl.org/daemon/install.sh"),
        "{curl:?}"
    );
    let said = made.log("said.log");
    assert!(
        said.contains(&"1.185.0 install".into()),
        "registered with nothing: {said:?}"
    );
    assert!(said.contains(&"1.185.0 direct enable".into()), "{said:?}");
}

#[test]
fn a_way_that_is_open_is_left_as_it_is() {
    let made = MadeUp::new("this-open");
    let _way = UnixListener::bind(made.dir.join("direct.sock")).unwrap();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    for log in ["said.log", "curl.log", "services.log"] {
        assert_eq!(made.log(log), Vec::<String>::new(), "{log}");
    }
}

#[test]
fn an_installed_gasho_daemon_is_not_installed_again() {
    let mut made = MadeUp::new("this-closed");
    made.install("1.185.0", true);
    // Newer, and not for the setup to update to.
    release(&made.dir.join("bundled"), "1.190.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert_eq!(made.log("curl.log"), Vec::<String>::new());
    let said = made.log("said.log");
    assert!(!said.iter().any(|said| said.ends_with(" install")), "{said:?}");
}

#[test]
fn the_one_beside_the_app_is_installed_in_place_of_a_download() {
    let mut made = MadeUp::new("this-bundled");
    release(&made.dir.join("bundled"), "1.186.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert_eq!(made.log("curl.log"), Vec::<String>::new());
    assert!(made.log("said.log").contains(&"1.186.0 install".into()));
}

// 4rtofl/Gasho.GPUI#1270, 9: where scripts/packages.ts and scripts/app.ts put it.
#[test]
fn the_one_that_came_with_the_app_is_found_beside_it_and_in_a_mac_app_among_its_resources() {
    let dir = temp_dir("this-came-with");
    let linux = dir.join("usr/lib/gasho-canary");
    release(&linux.join("gasho-daemon"), "1.190.0", true);
    assert_eq!(came_with(&linux.join("gasho-gpui")), Some(linux.join("gasho-daemon")));

    let contents = dir.join("Gasho Canary.app/Contents");
    release(&contents.join("Resources/gasho-daemon"), "1.190.0", true);
    let program = contents.join("MacOS/gasho-gpui");
    assert_eq!(came_with(&program), Some(contents.join("Resources/gasho-daemon")));

    // Gasho, and one that was built by hand: nothing came with them, and another's is not taken for theirs.
    let stable = dir.join("Gasho.app/Contents");
    fs::create_dir_all(stable.join("Resources")).unwrap();
    assert_eq!(came_with(&stable.join("MacOS/gasho-gpui")), None);
    release(&dir.join("target/Resources/gasho-daemon"), "1.190.0", true);
    assert_eq!(came_with(&dir.join("target/release/gasho-gpui")), None);
}

// 4rtofl/Gasho.GPUI#1270, 9 and 10.
#[test]
fn a_mac_app_installs_its_own_gasho_daemon_and_never_in_place_of_a_newer_one() {
    for (name, there, installs) in [
        ("this-mac-app", None, true),
        ("this-mac-app-newer", Some("1.191.0"), false),
    ] {
        let mut made = MadeUp::new(name);
        let contents = made.dir.join("Gasho Canary.app/Contents");
        release(&contents.join("Resources/gasho-daemon"), "1.190.0", true);
        made.this.bundled = came_with(&contents.join("MacOS/gasho-gpui"));
        if let Some(version) = there {
            made.install(version, true);
        }
        made.runs_once_started();
        assert_eq!(made.this.ready(), Ok(Ready::Open));
        assert_eq!(made.log("curl.log"), Vec::<String>::new());
        let said = made.log("said.log");
        assert_eq!(said.contains(&"1.190.0 install".into()), installs, "{said:?}");
    }
}

#[test]
fn an_old_one_without_a_way_is_replaced_by_a_newer_one_alone() {
    let mut made = MadeUp::new("this-old");
    made.install("1.100.0", false);
    // Older than the one installed, though "1.99" sorts after "1.100".
    release(&made.dir.join("bundled"), "1.99.0", true);
    made.this.bundled = Some(made.dir.join("bundled"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let said = made.log("said.log");
    assert!(!said.contains(&"1.99.0 install".into()), "{said:?}");
    assert!(said.contains(&"1.185.0 install".into()), "{said:?}");
}

// 5
#[test]
fn one_that_stopped_is_started_again() {
    let mut made = MadeUp::new("this-stopped");
    made.install("1.185.0", true);
    assert!(!made.this.is_stopped(), "its way was never opened");
    made.write("direct.json", r#"{"enabled": true}"#);
    assert!(made.this.is_stopped());
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert!(!made.this.is_stopped());
    let services = made.log("services.log");
    assert!(!services.is_empty(), "the service is started again");
    assert!(!made.log("said.log").iter().any(|said| said.ends_with(" install")));
}

#[test]
fn one_without_its_service_gets_it() {
    let mut made = MadeUp::new("this-no-service");
    made.install("1.185.0", true);
    fs::remove_file(made.this.service_file()).unwrap();
    made.write("direct.json", r#"{"enabled": true}"#);
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    assert!(made.log("said.log").contains(&"1.185.0 service install".into()));
}

// 6
#[test]
fn what_could_not_be_done_is_told_and_can_be_tried_again() {
    let mut made = MadeUp::new("this-offline");
    made.write("offline", "");
    let why = made.this.ready().unwrap_err();
    assert!(why.contains("https://gasho.4rtofl.org/daemon/install.sh"), "{why}");

    fs::remove_file(made.dir.join("offline")).unwrap();
    made.write("breaks", "");
    made.this.waits = Duration::from_millis(50);
    let why = made.this.ready().unwrap_err();
    assert!(why.contains("the disk is full"), "{why}");

    fs::remove_file(made.dir.join("breaks")).unwrap();
    made.this.waits = Duration::from_secs(5);
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
}

// 8
#[test]
fn a_registration_is_left_as_it_is_and_told() {
    let made = MadeUp::new("this-registered");
    made.install("1.185.0", true);
    let registration = r#"{"server": "http://192.0.2.1:7742", "machineId": "m", "token": "t", "name": "desk"}"#;
    made.write("daemon.json", registration);
    assert_eq!(made.this.ready(), Ok(Ready::Registered("http://192.0.2.1:7742".into())));
    assert!(!made.this.is_stopped());
    assert_eq!(fs::read_to_string(made.dir.join("daemon.json")).unwrap(), registration);
    for log in ["said.log", "curl.log", "services.log"] {
        assert_eq!(made.log(log), Vec::<String>::new(), "{log}");
    }

    // One that cannot be read is not taken for none.
    made.write("daemon.json", "{");
    assert!(made.this.ready().is_err());
    assert_eq!(made.log("said.log"), Vec::<String>::new());
}

// 3: the service finds the agents on the PATH it is installed with.
#[test]
fn gasho_daemon_is_given_the_path_of_the_login_shell() {
    let mut made = MadeUp::new("this-path");
    let bin = made.dir.join("bin");
    program(
        &made.dir.join("shell"),
        &format!(
            "#!/bin/sh\necho 'Welcome!'\nPATH=/of/the/shell:{}:$PATH\nexport PATH\nfor last in \"$@\"; do :; done\neval \"$last\"\n",
            bin.display()
        ),
    );
    made.this.path = None;
    made.this.shell = Some(made.dir.join("shell"));
    made.runs_once_started();
    assert_eq!(made.this.ready(), Ok(Ready::Open));
    let path = made.log("path.log").join("");
    assert!(path.starts_with("/of/the/shell:"), "{path}");
}
