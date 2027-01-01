// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The quick setup (4rtofl/Gasho.Epic#2167): Gasho on this machine alone, with neither a Gasho server nor a code. Its
//! gasho-daemon is made ready ([`this_machine`]) behind the page that installs the agents, Git and the GitHub CLI, and the
//! app connects to it directly. The same is done for a gasho-daemon that stopped, from a button.

use gasho_gpui::server_setup::software::{At, Card};
use gasho_gpui::server_setup::this_machine::{self, Ready, ThisMachine};
use gpui::{Div, FontWeight, relative};

use super::over::on_thread;
use super::screens::{LIST_WIDTH, Look, going, link, title_of, wrong};
use super::*;

/// What the setup knows this machine by.
const THIS: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Software,
    /// The app was used here, and gasho-daemon does not run.
    Stopped,
}

enum State {
    Idle,
    /// gasho-daemon is made ready, or the app connects to it.
    Going,
    Failed(String),
}

/// What the setup keeps of this machine.
pub(super) struct Quick {
    pub(super) this: ThisMachine,
    shown: Option<Shown>,
    state: State,
}

impl Quick {
    pub(super) fn new(config: &std::path::Path) -> Self {
        Self {
            this: ThisMachine::of(config),
            shown: None,
            state: State::Idle,
        }
    }

    /// Shows the page that installs the software on this machine.
    pub(super) fn show_software(&mut self) {
        self.shown = Some(Shown::Software);
    }

    /// Shows that gasho-daemon stopped ([`is_stopped`]).
    pub(super) fn show_stopped(&mut self) {
        self.shown = Some(Shown::Stopped);
    }

    /// Whether the software goes on this machine alone.
    pub(super) fn is_shown(&self) -> bool {
        self.shown == Some(Shown::Software)
    }

    /// Whether the setup is over as the app connects: nothing was to be set up.
    pub(super) fn ends_connected(&self) -> bool {
        self.shown == Some(Shown::Stopped)
    }

    /// Why gasho-daemon is not ready.
    pub(super) fn failed(&self) -> Option<&str> {
        match &self.state {
            State::Failed(why) => Some(why),
            _ => None,
        }
    }
}

/// Whether the app was on the direct way of a gasho-daemon that does not run now.
pub(super) fn is_stopped(config: &std::path::Path) -> bool {
    ThisMachine::of(config).is_stopped()
}

pub(super) fn is_laptop() -> bool {
    this_machine::is_laptop()
}

/// One of two texts, for a Mac and for any other machine.
fn of_here(mac: &'static str, pc: &'static str) -> &'static str {
    if cfg!(target_os = "macos") { mac } else { pc }
}

impl Root {
    /// Connects to the gasho-daemon of this machine, which has its direct way open.
    fn connect_directly(&mut self, cx: &mut Context<Self>) {
        let direct = (self.connection.connected()).is_some_and(|way| gasho_gpui::direct::is_direct(&way.server));
        if direct {
            server_setup_follow(self, cx);
        } else if self.task.is_none() {
            self.back_to_direct(cx);
        } else if let Some(setup) = self.setup.view.clone() {
            setup.update(cx, |setup, cx| setup.own_not_connected(cx));
        }
    }
}

impl Setup {
    /// The card of the quick setup, beside the server setup's.
    pub(super) fn quick_way(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let note = of_here("setup-quick-note-mac", "setup-quick-note-pc");
        Some(self.way(
            "setup-quick",
            art::quick(is_laptop()),
            ("setup-quick", note),
            cx,
            |this, cx| {
                this.quick.show_software();
                this.install = None;
                this.software = Software::new([(THIS, "")]);
                this.menu = None;
                this.scroll.set_offset(gpui::Point::default());
                this.make_ready(cx);
            },
        ))
    }

    /// Makes gasho-daemon ready on a thread of its own, unless it is being.
    fn make_ready(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if matches!(self.quick.state, State::Going) {
            return;
        }
        self.quick.state = State::Going;
        let this = self.quick.this.clone();
        cx.spawn(async move |setup, cx| {
            let ready = on_thread(move || this.ready()).await;
            setup
                .update(cx, |setup, cx| {
                    setup.made_ready(ready.unwrap_or_else(|| Err(String::new())), cx);
                })
                .ok();
        })
        .detach();
    }

    fn made_ready(&mut self, ready: Result<Ready, String>, cx: &mut Context<Self>) {
        cx.notify();
        self.quick.state = State::Idle;
        // The person may have gone back meanwhile.
        let shown = self.quick.shown.is_some();
        match ready {
            Err(why) => self.quick.state = State::Failed(why),
            Ok(_) if !shown => {}
            Ok(Ready::Open) => {
                self.quick.state = State::Going;
                let root = self.root.clone();
                // The root tells this how it went.
                cx.defer(move |cx| {
                    root.update(cx, |root, cx| root.connect_directly(cx)).ok();
                });
            }
            Ok(Ready::Registered(server)) => {
                self.quick.shown = None;
                self.go(Page::Choose, cx);
                self.root
                    .update(cx, |root, cx| root.register_beside_setup(&server, cx))
                    .ok();
            }
        }
    }

    /// The direct way closed again before the app was on it.
    pub(super) fn own_not_connected(&mut self, cx: &mut Context<Self>) {
        if matches!(self.quick.state, State::Going) {
            self.quick.state = State::Failed(String::new());
            cx.notify();
        }
    }

    /// Takes the one machine of the direct way for this one, as the app comes to it.
    pub(super) fn follow_own(&mut self) {
        if self.online {
            self.quick.state = State::Idle;
        }
        if self.quick.is_shown()
            && self.install.is_none()
            && let Some(here) = self.told.first()
        {
            let install = Install::of_registered([(THIS, here.id.clone(), here.name.clone())]);
            // What the person agreed to before it came is kept.
            self.software.follow(install.workers());
            self.install = Some(install);
        }
    }

    /// Whether 「Gasho を開く」 opens it, where this machine alone is set up.
    pub(super) fn may_open_own(&self) -> Option<bool> {
        (self.quick.is_shown()).then(|| self.online && self.software.has_agent())
    }

    /// The heading of a login, which names no machine where there is but this one.
    pub(super) fn own_login_title(&self, product: Product) -> Option<String> {
        let args = [("product", product.name().into())];
        (self.quick.is_shown()).then(|| i18n::text_with("setup-quick-login", args))
    }

    /// The page of this machine, in place of the server setup's.
    pub(super) fn own_page(&self, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        Some(match self.quick.shown? {
            Shown::Software => self.own_software(window, cx),
            Shown::Stopped => self.stopped(cx),
        })
    }

    /// Why gasho-daemon is not ready, as it is told.
    fn not_ready(&self) -> Option<Div> {
        let why = self.quick.failed()?.trim();
        let text = i18n::text("setup-daemon-not-ready");
        Some(wrong(match why {
            "" => text.into_owned(),
            why => format!("{text}\n{why}"),
        }))
    }

    fn own_software(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let cards = || Product::ALL.into_iter().map(|product| self.software.card(product));
        let busy = cards().any(|card| matches!(card, Card::Running | Card::Waiting));
        let failed = (Product::ALL.into_iter())
            .flat_map(|product| self.software.on(product))
            .filter(|(_, _, at)| matches!(at, At::Failed(_)))
            .count();
        let (heading, note) = if busy {
            let installing = of_here("setup-quick-installing-mac", "setup-quick-installing-pc");
            (i18n::text(installing).into_owned(), None)
        } else if failed > 0 {
            let args = [("count", failed.into())];
            (i18n::text_with("setup-quick-failed", args), None)
        } else if self.software.has_agent() {
            let here = of_here("setup-quick-title-mac", "setup-quick-title-pc");
            (i18n::text(here).into_owned(), None)
        } else {
            (
                i18n::text("setup-quick-agent").into_owned(),
                Some("setup-software-none"),
            )
        };
        let columns = if f32::from(window.viewport_size().width) > 600. {
            (4, 2)
        } else {
            (2, 1)
        };
        let page = self.software_cards(title_of(heading, note), columns, cx);
        let state = div().flex_1().min_w_0().flex().items_center().gap(px(12.));
        let state = if let Some(why) = self.not_ready() {
            state.child(div().min_w_0().child(why)).child(self.small_button(
                "setup-own-again",
                i18n::text("common-retry"),
                true,
                cx,
                Self::make_ready,
            ))
        } else if self.online {
            state
        } else {
            state.child(going("setup-own-goes", i18n::text("setup-connecting")))
        };
        let back = (!busy).then(|| {
            div().ml(px(-19.)).child(self.button(
                "setup-own-back",
                Look::Ghost,
                i18n::text("common-back"),
                true,
                cx,
                |this, cx| {
                    this.quick.shown = None;
                    this.go(Page::Choose, cx);
                },
            ))
        });
        let under = div().children(back).child(state).child(self.open_button(cx));
        self.stepped(LIST_WIDTH, page, under)
    }

    /// That gasho-daemon does not run, with the button that starts it again.
    fn stopped(&self, cx: &Context<Self>) -> AnyElement {
        let have = link("setup-have-server", i18n::text("setup-have-server"))
            .debug_selector(|| "setup-have-server".into())
            .text_size(px(14.));
        div()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(art::logo(72.))
            .child(
                div()
                    .mt(px(20.))
                    .text_center()
                    .text_size(px(24.))
                    .line_height(relative(1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n::text("setup-daemon-stopped")),
            )
            .child(div().mt(px(28.)).child(self.waiting_button(
                "setup-daemon-start",
                ("machines-restart", "machines-restarting"),
                matches!(self.quick.state, State::Going),
                cx,
                Self::make_ready,
            )))
            .children(
                self.not_ready()
                    .map(|why| why.mt(px(16.)).max_w(px(480.)).text_center()),
            )
            .child(
                div()
                    .mt(px(24.))
                    .child(self.pressed("setup-have-server", have, true, cx, Self::ask_for_server)),
            )
            .into_any_element()
    }
}
