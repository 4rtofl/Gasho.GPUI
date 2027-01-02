// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The quick setup on Windows against a real gasho-daemon (4rtofl/Gasho.GPUI#1274), with no agent but its own mock. Both
//! tests use the gasho-daemon of the user who runs them, so that they run in workflows alone: one installs it from a
//! release unpacked (GASHO_TEST_DAEMON, `.github/workflows/windows-setup.yml`), the other has it from the MSI of the app
//! at GASHO_TEST_APP (`.github/workflows/msi.yml`, scripts/check-msi.ts).

#![cfg(all(feature = "canary", windows))]

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use gasho_gpui_core::config;
use gasho_gpui_core::connection_controller::{HubEndpoint, check};
use gasho_gpui_core::direct;
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub;
use gasho_gpui_core::server_setup::this_machine::{self, Ready, ThisMachine};
use gasho_gpui_core::state::{ClientToHub, CommandResult, HubToClient, TranscriptRole};
use gasho_gpui_core::ws::{Client, Event, Options};

const WAIT: Duration = Duration::from_secs(60);

struct App {
    client: Client,
    events: Receiver<Event>,
}

impl App {
    /// As the app does where it is registered nowhere.
    fn open(config: &Path) -> Self {
        let connected = block_on(check(&hub::agent(), config, &HubEndpoint::Saved));
        let connected = connected.unwrap().expect("the direct way is open");
        assert!(direct::is_direct(&connected.server));
        let (tx, events) = mpsc::channel();
        let client = Client::start_checked(
            &connected.server,
            &connected.device,
            Options::default(),
            hub::agent(),
            move |event| {
                tx.send(event).ok();
            },
        );
        let client = client.unwrap();
        Self { client, events }
    }

    /// The first message `want` takes, of those to come.
    fn until<T>(&self, what: &str, mut want: impl FnMut(&HubToClient) -> Option<T>) -> T {
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let event = (self.events.recv_timeout(left)).unwrap_or_else(|_| panic!("waited for {what}"));
            if let Event::Message(message) = &event
                && let Some(found) = want(message)
            {
                return found;
            }
        }
    }

    /// Sends the command made with a request's id, and waits until it is done.
    fn done(&self, what: &str, command: impl FnOnce(String) -> ClientToHub) -> CommandResult {
        self.client.send(&command(what.to_owned())).unwrap();
        let result = self.until(what, |message| match message {
            HubToClient::CommandResult { request_id, result, .. } if request_id == what => Some(result.clone()),
            _ => None,
        });
        assert!(result.ok, "{what}: {result:?}");
        result
    }
}

// 1, 2
#[test]
#[ignore = "it installs gasho-daemon for the user who runs it"]
fn a_windows_with_nothing_gets_gasho_daemon_and_is_used() {
    let config = config::path().unwrap();
    let mut this = ThisMachine::of(&config);
    assert!(!this.root.exists(), "{} is there already", this.root.display());
    let release = std::env::var_os("GASHO_TEST_DAEMON").expect("a release of gasho-daemon");
    this.bundled = Some(PathBuf::from(release));
    assert_eq!(this.ready(), Ok(Ready::Open));
    assert!(this.service_file().exists());
    // 3: as it is opened again.
    assert_eq!(this.ready(), Ok(Ready::Open));
    assert!(!this.is_stopped());
    is_used(&config);
}

// 4rtofl/Gasho.GPUI#1275, 2
#[test]
#[ignore = "it uses the gasho-daemon of the user who runs it"]
fn the_gasho_daemon_an_msi_put_there_is_used() {
    let config = config::path().unwrap();
    let app = PathBuf::from(std::env::var_os("GASHO_TEST_APP").expect("the app's program"));
    let mut this = ThisMachine::of(&config);
    this.bundled = this_machine::came_with(&app);
    assert!(this.bundled.is_some(), "no gasho-daemon is beside {}", app.display());
    assert!(this.service_file().exists(), "it was not installed");
    assert_eq!(this.ready(), Ok(Ready::Open));
    is_used(&config);
}

/// A session is launched and replies, and its terminal is used: as the app does once the setup is done.
fn is_used(config: &Path) {
    let app = App::open(config);
    let machine = app.until("the machine", |message| match message {
        HubToClient::Snapshot { machines, .. } => machines.first().map(|machine| machine.id.clone()),
        _ => None,
    });
    // What the setup's page of the agents is drawn from.
    let told = app.done("setup.get", |request_id| ClientToHub::SetupGet {
        request_id,
        machine: machine.clone(),
    });
    assert!(!told.setup_tools.is_empty());

    let folder = std::env::temp_dir().join("gasho 作業");
    std::fs::create_dir_all(&folder).unwrap();
    let launched = app.done("session.launch", |request_id| ClientToHub::SessionLaunch {
        account: None,
        request_id,
        machine: machine.clone(),
        cwd: folder.to_str().unwrap().into(),
        name: None,
        agent: None,
        trust: Some(true),
        model: None,
        effort: None,
        profile: None,
        tables: false,
        browser: false,
        g2rusl: false,
        orchestration: false,
        gassho_mode: None,
    });
    let session = launched.session_id.expect("the session's id");
    app.done("session.input", |request_id| ClientToHub::SessionInput {
        request_id,
        machine: machine.clone(),
        session_id: session.clone(),
        text: "hello".into(),
        model: None,
        effort: None,
        ultracode: None,
        fast: None,
        plan: None,
        goal: None,
        orchestration: None,
        simplify: None,
        gassho_mode: None,
        agent_model: None,
        agent_effort: None,
        files: None,
        via: None,
    });
    let asked = Instant::now();
    while !app.has_replied(&machine, &session) {
        assert!(asked.elapsed() < WAIT, "waited for the reply");
        std::thread::sleep(Duration::from_millis(500));
    }

    app.client
        .send(&ClientToHub::TerminalOpen {
            request_id: "terminal.open".into(),
            plugin: String::new(),
            machine: machine.clone(),
            session_id: session.clone(),
            cols: 80,
            rows: 24,
        })
        .unwrap();
    let terminal = app.until("the terminal", |message| match message {
        HubToClient::TerminalOpened { terminal, error, .. } => {
            assert_eq!(*error, None);
            terminal.clone()
        }
        _ => None,
    });
    let typed = ClientToHub::TerminalInput {
        terminal: terminal.clone(),
        data: "echo gasho-$(40 + 2)\r".into(),
    };
    app.client.send(&typed).unwrap();
    let mut shown = String::new();
    app.until("what the terminal says", |message| match message {
        HubToClient::TerminalOutput { data, .. } => {
            shown.push_str(data);
            shown.contains("gasho-42").then_some(())
        }
        _ => None,
    });
    app.client.send(&ClientToHub::TerminalEnd { terminal }).unwrap();
    app.client.join();
}

impl App {
    /// Whether the agent has said something in the conversation.
    fn has_replied(&self, machine: &str, session: &str) -> bool {
        let get = ClientToHub::TranscriptGet {
            machine: machine.into(),
            session_id: session.into(),
            before: None,
            limit: 50,
            turns: false,
        };
        self.client.send(&get).unwrap();
        self.until("the conversation", |message| match message {
            HubToClient::TranscriptPage { entries, .. } => {
                Some((entries.iter()).any(|entry| entry.role == TranscriptRole::Assistant && !entry.blocks.is_empty()))
            }
            _ => None,
        })
    }
}
