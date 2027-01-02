// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The first run of Gasho Canary on a device registered nowhere (server-setup, 4rtofl/Gasho.Epic#2166): in place of the
//! screen to register at, the person adds machines over SSH, gasho-hub goes on one of them and a gasho-daemon on each
//! ([`gasho_gpui::server_setup`]), this app is registered with it, and the agents, Git and the GitHub CLI are installed.
//!
//! [`Setup`] is a view of its own, over the whole window until the person opens Gasho. The [`Root`] gives it what comes
//! from the Gasho server, and sends what it asks for. It never reads the [`Root`] while that is changed, and the other way
//! round: what one tells the other goes through the functions here.
//!
//! The quick setup (4rtofl/Gasho.Epic#2167) is for this machine alone ([`quick`]): nothing goes over SSH, and the app is
//! registered nowhere.
//!
//! 設定 › 端末 (4rtofl/Gasho.Epic#2165) has one of its own ([`over`]), whose dialogs alone are drawn, over the settings.

mod art;
mod dialogs;
mod flow;
mod over;
#[cfg(all(test, target_os = "linux"))]
mod over_tests;
// Where the app has its direct way to gasho-daemon (`trial/direct.rs`).
#[cfg(all(any(unix, windows), not(target_os = "android")))]
mod quick;
#[cfg(not(all(any(unix, windows), not(target_os = "android"))))]
#[path = "server_setup/no_quick.rs"]
mod quick;
#[cfg(all(test, target_os = "linux"))]
mod quick_tests;
mod screens;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

pub(in crate::ui) use art::{logo, product_mark, system_mark};
pub(in crate::ui) use over::*;
pub(in crate::ui) use screens::{at_terminal, not_installed};

use gasho_gpui::connection_controller::{Phase, Step};
use gasho_gpui::hub::{self, Error};
use gasho_gpui::i18n;
use gasho_gpui::server_setup::hosts::{self, Place};
use gasho_gpui::server_setup::install::{self, Install, Outcome, Part};
use gasho_gpui::server_setup::kept::KeptMachines;
use gasho_gpui::server_setup::software::{Product, Software, Terms};
use gasho_gpui::server_setup::ssh::{Answer, Running, Ssh};
use gasho_gpui::state::{AccountLogin, ClientToHub, CommandResult, HubToClient, MachineInfo};
use gasho_gpui::{config, direct};
use gasho_gpui_ui_kit::modal::{Modal, ModalHost, ModalStop};
use gpui::{
    AnyElement, AnyView, App, Context, DismissEvent, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render,
    ScrollHandle, SharedString, Subscription, Task, WeakEntity, Window, div, prelude::*, px,
};

use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::tab_stops::{Stop, Stops, focusable};
use super::super::theme::{MUTED_FG, TwText as _};
use super::super::{Link, NAME, Root, Screen, URL, touch};
use super::{open_devices, register_from_direct};

/// What the [`Root`] keeps of the setup.
#[derive(Default)]
pub(in crate::ui) struct ServerSetup {
    view: Option<Entity<Setup>>,
    /// The person went on to register with a Gasho server they have: the screen of that shows, and leads back.
    aside: bool,
    /// The one of 設定 › 端末, from the first time the settings open.
    over: Option<Entity<Setup>>,
    /// What waits for the direct way to be left.
    then: Option<Then>,
}

/// What the setup registers the app with, once it is off the direct way.
enum Then {
    /// A Gasho server the person has, at the form to register at.
    Beside(String),
    Relay(Box<NewRelay>),
}

/// The gasho-hub at `server` on `relay`, and the `code` the setup had it make, over `ssh`.
struct NewRelay {
    server: String,
    relay: Place,
    code: String,
    ssh: Ssh,
}

impl ServerSetup {
    /// The setup is over.
    fn close(&mut self) {
        self.view = None;
        self.aside = false;
    }
}

/// Opens the setup where the device has neither a registration nor settings: one that had them is to register again, unless
/// it was on the direct way of a gasho-daemon that stopped. Where the way is open, the app is connected on it, and does not
/// come to this.
pub(in crate::ui) fn open_server_setup(root: &mut Root, cx: &mut Context<Root>) {
    // It asked for the direct way, which was not open after all.
    if let Some(setup) = root.setup.view.clone() {
        return setup.update(cx, |setup, cx| setup.own_not_connected(cx));
    }
    let Ok(config) = root.path.clone() else {
        return;
    };
    // Neither the web nor Android has an ssh.
    let has_ssh = !cfg!(any(target_family = "wasm", target_os = "android"));
    if !has_ssh || touch::on() {
        return;
    }
    let is_new = match config::load(&config) {
        Ok(None) => true,
        Ok(Some(saved)) if saved.device.is_none() => false,
        _ => return,
    };
    let stopped = quick::is_stopped(&config);
    if !is_new && !stopped {
        return;
    }
    let of = cx.weak_entity();
    let view = cx.new(|cx| {
        let mut setup = Setup::new(of, config, None, cx);
        if stopped {
            setup.quick.show_stopped();
        }
        setup
    });
    root.setup.view = Some(view);
    root.setup.aside = false;
    cx.notify();
}

/// Opens the server setup from 設定 › 端末 of the app on its direct way, at the machines: it leads back there.
pub(in crate::ui) fn open_setup_from_app(root: &mut Root, cx: &mut Context<Root>) {
    let Ok(config) = root.path.clone() else {
        return;
    };
    let of = cx.weak_entity();
    let view = cx.new(|cx| {
        let mut setup = Setup::new(of, config, None, cx);
        setup.from_app = true;
        setup.go(Page::Machines, cx);
        setup
    });
    // They are drawn over whatever the window shows.
    root.close_settings(cx);
    root.setup.view = Some(view);
    root.setup.aside = false;
    cx.notify();
}

/// The app is signed out, or could not be: what waited for it goes on.
pub(in crate::ui) fn server_setup_signed_out(root: &mut Root, cx: &mut Context<Root>) {
    let Some(then) = root.setup.then.take() else {
        return;
    };
    let out = matches!(root.connection.controller.phase(), Phase::SignedOut { .. });
    match then {
        Then::Beside(server) if out => root.register_beside_setup(&server, cx),
        Then::Relay(new) if out => root.register_by_setup(*new, cx),
        Then::Beside(_) => {}
        Then::Relay(_) => root.tell_setup_registered(Err(i18n::text("common-not-registered").into()), cx),
    }
}

/// Whether the setup is what the window shows.
pub(in crate::ui) fn server_setup_shown(root: &Root) -> bool {
    root.setup.view.is_some() && !root.setup.aside
}

pub(in crate::ui) fn server_setup_view(root: &Root) -> Option<AnyView> {
    (root.setup.view.clone()).filter(|_| !root.setup.aside).map(Into::into)
}

/// Under the form to register at, the way back to the setup it was come to from.
pub(in crate::ui) fn server_setup_back(root: &Root, cx: &Context<Root>) -> Option<AnyElement> {
    (root.setup.view.is_some() && root.setup.aside).then(|| {
        let back = screens::link("setup-back", i18n::text("setup-back"))
            .debug_selector(|| "setup-back".into())
            .tw_text_sm()
            .text_color(MUTED_FG())
            .on_click(cx.listener(|root, _, _, cx| {
                // Not while the device is being registered from the form.
                if root.task.is_none() {
                    root.setup.aside = false;
                    root.message = None;
                    cx.notify();
                }
            }));
        div()
            .flex()
            .child(focusable(back, &root.auth_stops.get("setup-back", cx)))
            .into_any_element()
    })
}

/// 「変更」 beside the server the form is to register with: the setup asks for its address again. Whether it does.
pub(in crate::ui) fn server_setup_change(root: &mut Root, cx: &mut Context<Root>) -> bool {
    let Some(setup) = root
        .setup
        .view
        .clone()
        .filter(|_| root.setup.aside && root.task.is_none())
    else {
        return false;
    };
    root.setup.aside = false;
    setup.update(cx, |setup, cx| setup.show(Dialog::Relay { asking: None }, cx));
    cx.notify();
    true
}

/// Takes a message that is the setup's: whether it was.
pub(in crate::ui) fn server_setup_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    // Both may be there: each knows its own machines, and what it asked itself.
    let tell = |cx: &mut Context<Root>, told: &dyn Fn(&mut Setup, &mut Context<Setup>)| {
        for setup in root.setup.view.iter().chain(&root.setup.over) {
            setup.update(cx, told);
        }
    };
    match message {
        HubToClient::SetupTool { machine, tool } => {
            tell(cx, &|setup, cx| setup.tool_told(machine, (**tool).clone(), cx));
            true
        }
        HubToClient::CommandResult { request_id, result, .. } if request_id.starts_with(REQUEST) => {
            tell(cx, &|setup, cx| setup.answered(request_id, result, cx));
            true
        }
        _ => false,
    }
}

/// The connection was lost, and with it the answers to what was asked.
pub(in crate::ui) fn server_setup_lost(root: &Root, cx: &mut Context<Root>) {
    for setup in root.setup.view.iter().chain(&root.setup.over) {
        setup.update(cx, Setup::connection_lost);
    }
}

/// The working servers, or the connection, may have changed.
pub(in crate::ui) fn server_setup_follow(root: &mut Root, cx: &mut Context<Root>) {
    follow_over(root, cx);
    let Some(setup) = root.setup.view.clone() else {
        return;
    };
    let Screen::Connected(live) = &root.screen else {
        return;
    };
    let on_direct = (root.connection.connected()).is_some_and(|connected| direct::is_direct(&connected.server));
    // Registered with the server the person had, or back with a gasho-daemon that had stopped.
    if (root.setup.aside && !on_direct) || setup.read(cx).quick.ends_connected() {
        root.setup.close();
        return cx.notify();
    }
    if std::mem::take(&mut root.setup.aside) {
        cx.notify();
    }
    let online = matches!(live.link, Link::Online);
    let machines: Vec<MachineInfo> = live.machines.list.iter().cloned().collect();
    setup.update(cx, |setup, cx| setup.follow(online, machines, cx));
}

impl Root {
    /// Leaves the direct way the app is on for `then`, which is given back where it is on none.
    fn leave_direct_for(&mut self, then: Then, cx: &mut Context<Self>) -> Option<Then> {
        let on_direct = (self.connection.connected()).is_some_and(|connected| direct::is_direct(&connected.server));
        if !on_direct || self.task.is_some() {
            return Some(then);
        }
        self.setup.then = Some(then);
        register_from_direct(self, cx);
        None
    }

    /// Registers this app with a new relay. The registration is kept once the relay, asked over ssh, knows it.
    ///
    /// Where the app is on its direct way, this machine is registered with it.
    fn register_by_setup(&mut self, new: NewRelay, cx: &mut Context<Self>) {
        let Some(Then::Relay(new)) = self.leave_direct_for(Then::Relay(Box::new(new)), cx) else {
            return;
        };
        let NewRelay {
            server,
            relay,
            code,
            ssh,
        } = *new;
        let step = match self.task {
            None => self.connection.controller.register(),
            Some(_) => None,
        };
        let Some(Step::Register(attempt)) = step else {
            let why = i18n::text("common-not-registered").into_owned();
            return self.tell_setup_registered(Err(why), cx);
        };
        let name = self.value(NAME, cx);
        let host = relay.host.clone();
        self.run(
            cx,
            move |agent, path| async move {
                let known = |id: &str| install::check_registered(&ssh, &relay, id, &server).map_err(Error::Other);
                let paired = direct::pair_if(&agent, &path, &server, &name, &code, known).await;
                if matches!(paired, Err(Error::Other(_)))
                    && hub::shuts_out(&agent, &server).await
                    && install::is_on_tailscale(&ssh, &relay.host)
                {
                    return Err(Error::Other(install::shut_out(&relay.host)));
                }
                paired
            },
            move |this, result, cx| {
                let why = match &result {
                    Ok(_) => Ok(()),
                    Err(Error::Unreachable) => Err(install::unreachable_relay(&host)),
                    Err(e) => Err(e.to_string()),
                };
                let show_server = this.show_server;
                this.registered(attempt, result, cx);
                // The setup says why: the form behind it is as it was.
                this.show_server = show_server;
                this.message = None;
                this.tell_setup_registered(why, cx);
            },
        );
    }

    fn tell_setup_registered(&mut self, ended: Result<(), String>, cx: &mut Context<Self>) {
        // The setup may be what asked, and is being changed.
        if let Some(setup) = self.setup.view.clone() {
            cx.defer(move |cx| setup.update(cx, |setup, cx| setup.app_registered(ended, cx)));
        }
    }

    /// 「次へ」 of 「中継サーバーに接続」: the form to register at opens with that server.
    fn register_beside_setup(&mut self, server: &str, cx: &mut Context<Self>) {
        if self.leave_direct_for(Then::Beside(server.to_owned()), cx).is_none() {
            return;
        }
        self.set_value(URL, server, cx);
        self.message = None;
        self.show_server = false;
        self.setup.aside = true;
        cx.notify();
    }
}

/// What the requests of the setup are known by, each with a number no other setup has used.
const REQUEST: &str = "setup-";
static REQUESTS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Welcome,
    Choose,
    Machines,
    Software,
}

/// What ssh waits for the person to say.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// It waits for the machine.
    Going,
    /// Whether this fingerprint is right, by itself or (`written`) as the person was told it.
    Trust {
        print: String,
        written: bool,
    },
    Password,
    Refused,
}

/// Which machine is connected to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joins {
    Listed(u64),
    New { for_relay: bool },
}

/// A machine being connected to.
struct Joining {
    what: Joins,
    place: Place,
    stage: Stage,
    /// What ssh waits for an answer on.
    asks: Option<mpsc::Sender<Answer>>,
    /// Ends ssh as it is dropped.
    _running: Running,
    _heard: Task<()>,
}

/// The login of an agent or the GitHub CLI, a machine at a time.
#[derive(Debug, Clone)]
struct Login {
    product: Product,
    machine: u64,
    rest: Vec<u64>,
    /// As the answer to its start told it, until the machine tells it itself.
    started: Option<AccountLogin>,
    was_told: bool,
    /// The accounts there were before it, by their ids.
    before: HashSet<String>,
    /// The page was opened, or its URL copied.
    opened: bool,
    sending: bool,
    code_ok: bool,
    /// Why it did not start.
    failed: Option<String>,
}

enum Dialog {
    Add {
        for_relay: bool,
        more: bool,
        /// What is written is how this machine is connected to, rather than a new one's.
        of: Option<u64>,
    },
    Edit(u64),
    Connect,
    Confirm {
        picking: bool,
    },
    Terms(Terms),
    Login(Login),
    /// The person logs in at the machine's own terminal.
    AtTerminal {
        product: Product,
        machine: u64,
    },
    Git {
        machines: Vec<u64>,
        waits: usize,
    },
    Relay {
        asking: Option<Task<()>>,
    },
}

/// What a request was for.
enum Asked {
    Tools(u64),
    Install(u64, Product),
    Git(u64),
    LoginStart,
    LoginCode,
    /// That another account of a machine is its default: whether an agent is logged in there is told of the default.
    Default(u64),
    /// Its answer changes nothing.
    Nothing,
}

/// The fields of the dialogs. What a password field had goes as soon as it is used.
struct Fields {
    name: Entity<TextInput>,
    host: Entity<TextInput>,
    user: Entity<TextInput>,
    address: Entity<TextInput>,
    port: Entity<TextInput>,
    print: Entity<TextInput>,
    password: Entity<TextInput>,
    find: Entity<TextInput>,
    code: Entity<TextInput>,
    git_name: Entity<TextInput>,
    git_email: Entity<TextInput>,
    relay: Entity<TextInput>,
}

impl Fields {
    fn new(cx: &mut App) -> Self {
        let mut field = |sample: Placeholder| cx.new(|cx| TextInput::new(false, "", sample, cx).search());
        let fields = Self {
            name: field("".into()),
            host: field("user@192.168.1.10".into()),
            user: field("".into()),
            address: field("".into()),
            port: field("22".into()),
            print: field("SHA256:…".into()),
            password: field("".into()),
            find: field(Placeholder::Text("setup-relay-find")),
            code: field(Placeholder::Text("accounts-code")),
            git_name: field("".into()),
            git_email: field("".into()),
            relay: field("192.168.1.20".into()),
        };
        fields.password.update(cx, |password, cx| password.set_masked(true, cx));
        fields
    }

    fn all(&self) -> [&Entity<TextInput>; 12] {
        [
            &self.name,
            &self.host,
            &self.user,
            &self.address,
            &self.port,
            &self.print,
            &self.password,
            &self.find,
            &self.code,
            &self.git_name,
            &self.git_email,
            &self.relay,
        ]
    }
}

/// What came of a job of the installation.
struct Ended {
    machine: u64,
    part: Part,
    came: Result<Outcome, String>,
}

pub(in crate::ui) struct Setup {
    root: WeakEntity<Root>,
    /// Where its dialogs are drawn over 設定 › 端末, and nothing else of it: what that waits for.
    over: Option<Over>,
    /// It was opened from the app on its direct way, and leads back to it.
    from_app: bool,
    /// This machine alone.
    quick: quick::Quick,
    ssh: Ssh,
    home: Option<PathBuf>,
    page: Page,
    machines: KeptMachines,
    /// The machines ssh knows were read, or are.
    looked: bool,
    /// The machines that could not be connected to.
    lost: HashSet<u64>,
    joining: Option<Joining>,
    install: Option<Install>,
    software: Software,
    ended: async_channel::Sender<Ended>,
    _ends: Task<()>,
    /// What the Gasho server tells.
    online: bool,
    told: Vec<MachineInfo>,
    asked: HashMap<String, Asked>,
    out: Vec<ClientToHub>,
    /// The accounts there were before a login on a machine with none to use: the one that comes is made its default.
    to_default: Vec<(u64, Product, HashSet<String>)>,
    dialog: Option<Dialog>,
    /// Counts the dialogs opened, and their stages: each is drawn by a [`Panel`] of its own.
    opened: usize,
    drawn: Option<usize>,
    host: Entity<ModalHost>,
    controls: Rc<Controls>,
    fields: Fields,
    /// What is wrong in the dialog open.
    wrong: Option<SharedString>,
    /// The card whose list of machines is open.
    menu: Option<Product>,
    stops: Stops,
    focus: FocusHandle,
    scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl Setup {
    /// `over`: the focus of the window, for the one of 設定 › 端末.
    fn new(root: WeakEntity<Root>, config: PathBuf, over: Option<FocusHandle>, cx: &mut Context<Self>) -> Self {
        let is_over = over.is_some();
        let focus = over.unwrap_or_else(|| cx.focus_handle());
        let host = {
            let focus = focus.clone();
            cx.new(|cx| ModalHost::new(focus, cx))
        };
        let fields = Fields::new(cx);
        let mut subscriptions = vec![cx.observe(&host, |this, host, cx| {
            // Closed by itself: Esc, or a press beside it.
            if this.drawn.is_some() && !host.read(cx).is_open() {
                this.drawn = None;
                this.close_dialog(cx);
            }
        })];
        subscriptions.extend(fields.all().map(|field| {
            cx.subscribe(field, |this, _, event: &InputEvent, cx| match event {
                InputEvent::Submit => this.submit(cx),
                InputEvent::Edited => {
                    this.wrong = None;
                    cx.notify();
                }
                _ => {}
            })
        }));
        let (ended, ends) = async_channel::unbounded();
        let ends = cx.spawn(async move |this, cx| {
            while let Ok(ended) = ends.recv().await {
                if this.update(cx, |this, cx| this.job_ended(ended, cx)).is_err() {
                    break;
                }
            }
        });
        // It asks what ssh asks ([`gasho_gpui::server_setup::askpass`]).
        let me = std::env::current_exe().unwrap_or_else(|_| "gasho-gpui".into());
        Self {
            root,
            over: is_over.then(Over::default),
            from_app: false,
            quick: quick::Quick::new(&config),
            machines: KeptMachines::open(&config),
            ssh: Ssh::new(me),
            home: hosts::home(),
            page: Page::Welcome,
            looked: false,
            lost: HashSet::new(),
            joining: None,
            install: None,
            software: Software::default(),
            ended,
            _ends: ends,
            online: false,
            told: Vec::new(),
            asked: HashMap::new(),
            out: Vec::new(),
            to_default: Vec::new(),
            dialog: None,
            opened: 0,
            drawn: None,
            host,
            controls: Rc::default(),
            fields,
            wrong: None,
            menu: None,
            stops: Stops::default(),
            focus,
            scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.menu = None;
        self.scroll.set_offset(gpui::Point::default());
        if page == Page::Machines {
            self.machines.read();
            self.look_for_machines(cx);
        }
        cx.notify();
    }

    fn field_text(field: &Entity<TextInput>, cx: &App) -> String {
        field.read(cx).text().to_owned()
    }

    fn write(field: &Entity<TextInput>, text: &str, cx: &mut App) {
        field.update(cx, |field, cx| field.set_text(text, cx));
    }

    /// Opens `dialog` in place of the one open.
    fn show(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        self.dialog = Some(dialog);
        self.restage(cx);
    }

    /// The dialog open shows something else: the keys go to its first control again.
    fn restage(&mut self, cx: &mut Context<Self>) {
        self.opened += 1;
        self.wrong = None;
        self.menu = None;
        Self::write(&self.fields.password, "", cx);
        cx.notify();
    }

    /// Closes the dialog open as 「キャンセル」 does: what it was about is given up.
    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        let closed = self.dialog.take();
        self.restage(cx);
        match closed {
            Some(Dialog::Connect) => {
                let was = self.joining.take().map(|joining| joining.what);
                if was == Some(Joins::New { for_relay: true }) {
                    self.show(Dialog::Confirm { picking: false }, cx);
                }
            }
            Some(Dialog::Add { for_relay: true, .. }) => self.show(Dialog::Confirm { picking: false }, cx),
            Some(Dialog::Login(login)) => self.cancel_login(&login, cx),
            // The person may have logged in there meanwhile.
            Some(Dialog::AtTerminal { machine, .. }) => self.look_again(machine, cx),
            _ => {}
        }
    }

    /// Closes the list of the machines that may be the relay: whether it was open.
    fn close_picker(&mut self, cx: &mut Context<Self>) -> bool {
        let open = matches!(self.dialog, Some(Dialog::Confirm { picking: true }));
        if open {
            self.show(Dialog::Confirm { picking: false }, cx);
        }
        open
    }

    /// Enter in a field: what the dialog's main button does.
    fn submit(&mut self, cx: &mut Context<Self>) {
        match &self.dialog {
            Some(Dialog::Add { .. }) => self.add_machine(cx),
            Some(Dialog::Edit(id)) => self.save_edit(*id, cx),
            Some(Dialog::Connect) => match self.joining.as_ref().map(|joining| &joining.stage) {
                Some(Stage::Trust { written: true, .. }) => self.match_print(cx),
                Some(Stage::Password) => self.give_password(cx),
                _ => {}
            },
            Some(Dialog::Login(_)) => self.send_code(cx),
            Some(Dialog::Git { .. }) => self.save_git(cx),
            Some(Dialog::Confirm { picking: true }) => {
                let found = Self::field_text(&self.fields.find, cx);
                if let Some(id) = self.machines.relays(&found).first().map(|machine| machine.id) {
                    self.pick_relay(id, cx);
                }
            }
            Some(Dialog::Relay { .. }) => self.find_relay(cx),
            _ => {}
        }
    }

    /// 「Gasho を開く」.
    fn open_gasho(&mut self, cx: &mut Context<Self>) {
        self.root
            .update(cx, |root, cx| {
                root.setup.close();
                cx.notify();
            })
            .ok();
    }

    /// 「戻る」 from what was opened from 設定 › 端末: that shows again, on the direct way.
    fn back_to_app(&mut self, cx: &mut Context<Self>) {
        let root = self.root.clone();
        cx.defer(move |cx| {
            root.update(cx, |root, cx| {
                root.setup.close();
                if matches!(root.connection.controller.phase(), Phase::SignedOut { .. }) {
                    root.back_to_direct(cx);
                } else {
                    open_devices(root, cx);
                }
                cx.notify();
            })
            .ok();
        });
    }

    /// Sends what was asked for, once whoever tells this something is done: it may be the [`Root`], which sends it. What
    /// could not be sent is told to be lost as the connection is ([`server_setup_lost`]).
    fn send(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let out = std::mem::take(&mut self.out);
        if out.is_empty() {
            return;
        }
        let root = self.root.clone();
        cx.defer(move |cx| {
            root.update(cx, |root, _| {
                if let Screen::Connected(live) = &root.screen {
                    for message in &out {
                        live.send(message).ok();
                    }
                }
            })
            .ok();
        });
    }

    /// Has the [`ModalHost`] show the dialog open, as the state says.
    fn sync_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.dialog.as_ref().map(|_| self.opened);
        if open == self.drawn {
            return;
        }
        self.drawn = open;
        self.controls.drawn.borrow_mut().clear();
        let Some(dialog) = &self.dialog else {
            return self.host.update(cx, |host, cx| host.close(window, cx));
        };
        let (name, width) = dialog.frame();
        let panel = Panel {
            setup: cx.weak_entity(),
            controls: self.controls.clone(),
            name,
            width,
            first: self.first_of_dialog(cx),
            rest: cx.focus_handle(),
        };
        let panel = cx.new(|_| panel);
        self.host.update(cx, |host, cx| host.open(panel, window, cx));
    }
}

/// The controls of the dialog open, in the order they are drawn: what Tab goes through.
#[derive(Default)]
struct Controls {
    drawn: RefCell<Vec<Control>>,
    /// The dialog is being drawn, and not the page under it.
    drawing: Cell<bool>,
}

enum Control {
    Button(Stop, bool),
    Field(Entity<TextInput>),
}

impl Controls {
    fn keep(&self, control: Control) {
        if self.drawing.get() {
            self.drawn.borrow_mut().push(control);
        }
    }
}

/// What the [`ModalHost`] shows: the dialog open, as [`Setup`] draws it.
struct Panel {
    setup: WeakEntity<Setup>,
    controls: Rc<Controls>,
    name: &'static str,
    width: Pixels,
    first: Option<FocusHandle>,
    /// Its own focus, where nothing in it is to have it as it opens.
    rest: FocusHandle,
}

impl EventEmitter<DismissEvent> for Panel {}

impl Modal for Panel {
    fn stops(&self, _: &App) -> Vec<ModalStop> {
        let drawn = self.controls.drawn.borrow();
        (drawn.iter())
            .map(|control| match control {
                Control::Button(stop, usable) => ModalStop::control(stop).usable_if(*usable),
                Control::Field(field) => ModalStop::field(field),
            })
            .collect()
    }

    fn opens_on(&self, _: &App) -> FocusHandle {
        self.first.clone().unwrap_or_else(|| self.rest.clone())
    }

    /// The list of the machines that may be the relay.
    fn close_inner(&mut self, cx: &mut Context<Self>) -> bool {
        self.setup.update(cx, Setup::close_picker).unwrap_or(false)
    }

    fn width(&self) -> Pixels {
        self.width
    }

    fn named(&self) -> Option<SharedString> {
        Some(self.name.into())
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.controls.drawn.borrow_mut().clear();
        self.controls.drawing.set(true);
        let body = (self.setup).update(cx, |setup, cx| setup.dialog_body(window, cx));
        self.controls.drawing.set(false);
        // The frame's own padding is 20px, and the dialogs' of the setup 28px.
        div()
            .p(px(8.))
            .child(div().absolute().size_0().track_focus(&self.rest))
            .children(body.ok().flatten())
    }
}

impl Focusable for Setup {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
