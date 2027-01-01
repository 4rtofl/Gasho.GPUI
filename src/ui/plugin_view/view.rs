// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! One view of a plugin open on the screen: its tree as last drawn, what the person did in it since (the tab shown, what
//! was typed), its fields and its focus. It draws itself from them and is told what comes of its part by the host
//! ([`super`]), which it tells what to send ([`Said`]).

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::plugin_drafts::{Owner, OwnerOf, left_of};
use gasho_gpui::plugin_host::asset_of;
use gasho_gpui::plugin_tree::{
    Confirm, FieldKind, Header, MenuEntry, NodeId, Part, Press, Sent, Target, Tree, ViewState, WorktreeRef, event,
    number_text,
};
use gasho_gpui::plugin_views::{
    AddedTab, AppTries, Contributed, Events, Renders, Source, ViewFor, ViewKey, ViewOpen, ViewParts, added_tabs,
    old_daemon, starting,
};
use gasho_gpui::state::{not_connected, result_lost};
use gasho_gpui::terminal_controller::TerminalController;
use gpui::{
    AnyElement, AnyView, App, Canvas, ClipboardItem, Context, Div, Entity, EventEmitter, FocusHandle, Focusable,
    MouseButton, MouseDownEvent, Pixels, ScrollHandle, StyleRefinement, Subscription, Task, WeakEntity, Window, canvas,
    div, point, prelude::*, px,
};
use serde_json::{Map, Value, json};

use super::super::anim;
use super::super::detail::chat_scale;
use super::super::dialogs::{PluginAsks, PluginButtonAsk};
use super::super::focus_ring::watch_pointer;
use super::super::icons::icon;
use super::super::input::{InputEvent, TextInput};
use super::super::markdown_view::COPIED_FOR;
use super::super::parts::Spot;
use super::super::plugin_tree_view::{
    Act, ButtonStyle, By, Drawing, Kept, OnScreen, Open, Placed, data_image, field_stop, press_key, small_button,
    window_stop,
};
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, Stops, pressable, reveal};
use super::super::theme::*;
use super::super::touch::{self, ScrollsDown as _};
use super::super::{MediaEntry, Root, media::decoded};
use super::embeds::{Errand, Turnover};
use super::ends::IN_CONVERSATION;
use super::head::Head;
use super::on_device::OnDevice;
use super::opening::{Opened, node_of};
use super::shortcut::Holding;
use super::writing::Writing;
use super::{Drafts, target};

/// How long the typing in a field stops before its part is told of its text (gasho-web's `TYPING_MS`).
const TYPING: Duration = Duration::from_millis(500);

/// How long what was pressed may take before a spinner shows it (gasho-web's `SLOW_MS`).
const SLOW: Duration = Duration::from_millis(300);

/// The slots whose place scrolls for the view alone: elsewhere, a conversation or a list does, with the view in it.
const OWN_PLACES: [&str; 5] = [
    "answer-selection",
    "page",
    "page-panel",
    "session-panel",
    "worktree-view",
];

/// The most roots whose places a view keeps.
const MOST_PLACES: usize = 100;

/// The slot of the views of a plugin's settings.
pub(super) const SETTINGS: &str = "settings";

/// What a view shows while its first tree is on its way, by its id.
const LOADING: &str = "common-loading";

/// Over the tree of a view whose working server is away, by its id.
const OFFLINE: &str = "plugins-view-offline";

/// Why nothing is told to the part of such a view, in short, by its id.
const AWAY: &str = "common-working-server-offline";

/// What the part of a view that closes is not told yet; and what the person did that has no answer yet, with the drafts
/// that go with it: each by the number of its event.
type Untold = (Vec<(u64, Value)>, Vec<(u64, Drafts)>);

/// What a view has its host do.
pub(super) enum Said {
    /// It has events to send ([`PluginView::events`]).
    Events,
    /// What it shows is higher or lower than it was, as laid out last.
    Resized,
    /// 「もう一度」, after its tree did not come.
    Again,
    /// What has a `confirm` was pressed: the person is asked first.
    Ask(PluginButtonAsk),
    /// What it asked about last is gone, or does something else now.
    AskGone,
    /// What this device keeps of it changed ([`OnDevice`]).
    Keep,
    /// The person changed the widths of the columns of a board of it, which this device keeps too.
    Widths,
    /// What was done to something in it failed, for this reason, and that is gone: it cannot say so itself.
    Failed(String),
    /// Its part took these drafts, each by its key.
    DraftsSent(Vec<(String, String)>),
    /// Its text fields are others.
    Fields,
    /// A press leads there: anywhere but out of Gasho, where it goes by itself.
    Go(Target),
    /// The way back of its header leads there.
    Back(Target),
    /// Something to do for what it holds of the app's own.
    Errand(Errand),
}

/// What a tree's answer leaves to do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Next {
    Nothing,
    /// The view is to be drawn again.
    Again,
    /// So is it, by the next of its parts: the app part cannot.
    OtherPart,
}

/// What went, before what was pressed was answered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Gone {
    /// The connection to gasho-hub.
    Hub,
    /// The working server of its part.
    Machine,
    /// Its part itself.
    Part,
}

impl Gone {
    /// Why nothing is known to have come of what was pressed: of what was `sent`, which may have been done, or of what
    /// was not.
    fn why(self, sent: bool) -> Cow<'static, str> {
        i18n::text(match (self, sent) {
            (Self::Hub, true) => return result_lost(),
            (Self::Hub, false) => "plugins-view-hub-lost-unsent",
            (Self::Machine, true) => "plugins-view-server-lost",
            (Self::Machine, false) => "plugins-view-server-lost-unsent",
            (Self::Part, true) => "plugins-view-part-lost",
            (Self::Part, false) => "plugins-view-part-lost-unsent",
        })
    }
}

struct Field {
    input: Entity<TextInput>,
    kind: FieldKind,
    /// Its text as its part has it: what is typed is said once the typing stops ([`TYPING`]), or as the person leaves
    /// the field, once.
    told: String,
    /// The wait for the typing to stop.
    typing: Option<Task<()>>,
    /// Whether something is written in it, as its part was told (`on-edit`).
    writes: bool,
    /// The IME was converting in it as another value came for it: it takes that once it is done.
    held: bool,
    /// What was sent of it and taken, while the IME was converting what was typed after that.
    taken: Option<Taken>,
    /// The text it was made with, or was given since, before anything was written in it.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    given: String,
    _said: Subscription,
}

/// The start of what is written in a field, which goes from it once the IME is done there.
struct Taken {
    text: String,
    /// The IME may be done without a word of it from the field.
    _done: Subscription,
}

impl Field {
    /// What is written in it, but for what was taken of it ([`Field::taken`]), which goes from it if the IME is done.
    /// `value`: what its part gives it, which it has again once nothing is left.
    fn left(&mut self, value: &str, cx: &mut Context<PluginView>) -> String {
        let input = self.input.read(cx);
        let Some(taken) = &self.taken else {
            return input.text().to_owned();
        };
        let (cursor, before, composing) = (input.cursor(), input.text().len(), input.is_composing());
        let left = left_of(input.text(), &taken.text);
        if left.is_none() && self.told == taken.text {
            self.told = value.to_owned();
        }
        let left = left.unwrap_or(value).to_owned();
        if !composing {
            self.taken = None;
            let cursor = (cursor + left.len()).saturating_sub(before);
            (self.input).update(cx, |input, cx| input.set_text_at(&left, cursor, cx));
        }
        left
    }
}

/// How far the focus ring goes past the edge of a control.
const RING: f32 = 2.;

/// How a view is drawn in its room ([`room`]).
#[derive(Clone, Copy, Default)]
pub(super) struct Within {
    /// Around what it shows, and scrolled with it: the focus ring of what is at its edge shows in it.
    pub(super) padding: f32,
    /// How many tab groups deep it is: Tab comes to it after what is in fewer ([`Root::tab_session`](super::super::Root)).
    pub(super) groups: usize,
}

/// The values of a form on their way to its part.
struct Sending {
    sent: Vec<Sent>,
    reset: bool,
}

pub(in crate::ui) struct PluginView {
    pub(super) key: ViewKey,
    /// The view's id on this app, by which its part knows it.
    pub(in crate::ui) instance: String,
    /// What the place calls it: the contribution's label, or else the plugin's name.
    pub(in crate::ui) label: String,
    pub(super) item: Contributed,
    pub(super) open: ViewOpen,
    pub(super) parts: ViewParts,
    pub(super) tries: AppTries,
    /// Whether the part that draws it was asked for it, and is to be told once it closes.
    pub(super) asked: bool,
    renders: Renders,
    /// The part that draws it is lost (it runs no more, the connection to gasho-hub ended), or has not drawn it since.
    pub(super) silent: bool,
    /// The connection to gasho-hub, or the app part that draws it, ended, and it was not drawn since: what the person
    /// changes waits until then.
    pub(super) lost: bool,
    pub(super) events: Events,
    pub(super) tree: Option<Rc<Tree>>,
    /// The tabs its tree adds to a worktree's.
    pub(super) tabs: Vec<AddedTab>,
    /// The working server of its part is away, or none of its parts runs; or one does again and has not answered yet: the
    /// last tree stays, and nothing in it is pressed.
    pub(super) away: bool,
    /// Why, where that is not that its working server is.
    stopped: Option<String>,
    /// What drew it as it went away, which still has it, until it is asked for again.
    pub(super) left: Option<Source>,
    /// Its part knows nothing of what it was told before: it has another view, or may have. It is told once it has drawn
    /// it: with the tree of the render of this number, or of one after it.
    knows_nothing: Option<u64>,
    /// How the session it is for was, as its part was last asked for it.
    pub(super) session: String,
    /// Why it could not be drawn (again): under its tree, while it has one.
    pub(super) trouble: Option<String>,
    /// The nodes that say why what was done to them failed ([`Kept::failures`]), of which the person may not have read
    /// it: they pressed nothing since.
    unread: Vec<String>,
    pub(super) state: Rc<ViewState>,
    /// Its text fields by their node ([`Tree::state_key`]), kept as its tree is drawn again: what is being typed, or
    /// converted by the IME, goes on.
    fields: HashMap<String, Field>,
    pub(super) stops: Rc<Stops>,
    /// What it keeps to draw its tree.
    pub(super) kept: Rc<Kept>,
    pub(super) root: WeakEntity<Root>,
    /// The terminals of the window, of which its own are.
    pub(super) terminals: Entity<TerminalController>,
    /// It shows what is the app's own: terminals, conversations, sessions, worktrees.
    pub(super) embeds: bool,
    /// How its place holds it.
    pub(super) placed: Placed,
    /// Whether what a target names is on the screen now: as its place knows it.
    pub(super) on_screen: Option<OnScreen>,
    /// What this device keeps of the views.
    pub(super) on_device: Rc<OnDevice>,
    /// The forms sent and not answered yet, by their nodes.
    sending: HashMap<String, Sending>,
    /// What the person was asked about last, and the node it is of.
    asking: Option<(String, PluginAsks)>,
    /// What opens in it.
    pub(super) opened: Opened,
    /// The button whose key is held down for it.
    pub(super) holding: Option<Holding>,
    /// The field to type in at once: it appeared with its last tree.
    pub(super) autofocus: Option<String>,
    /// What was pressed and has been waiting for its answer for a while; and the waits for that.
    pub(super) slow: HashSet<String>,
    slow_waits: HashMap<String, Task<()>>,
    /// The sessions whose id /clear changed, each with the one it goes on under: its part may still name the one before.
    pub(super) cleared: HashMap<(String, String), String>,
    /// What was being written to the sessions whose message box is gone, which the views share.
    pub(super) writing: Writing,
    /// Hears its message box.
    pub(super) box_said: Option<Subscription>,
    /// The terminals that came and went, whose keys are given on as it is drawn.
    pub(super) turnover: Turnover,
    /// What reads its images.
    agent: hub::Agent,
    /// How many images it asked for.
    images_asked: u64,
    /// Until the code copied last no longer says so.
    copied_until: Option<Task<()>>,
    /// The wait for the first of its times drawn to say something else, and when that is.
    waits: Option<(f64, Task<()>)>,
    /// So of the parts at the end of its header, which its place draws.
    head_waits: Option<(f64, Task<()>)>,
    /// Its place heads itself with its header ([`Head`]).
    pub(super) headed: bool,
    /// Around its header, where its place draws it.
    pub(super) head_focus: FocusHandle,
    /// How much later than the clock says it is to it, ms: the tests' way through time.
    #[cfg(test)]
    pub(super) late: f64,
    /// Draws its parts that move, over it.
    moving: Entity<anim::Layer>,
    /// Around all it draws, and around its dialog.
    pub(super) focus: FocusHandle,
    pub(super) dialog_focus: FocusHandle,
    /// Where it was laid out in [`Root`](super::super::Root) last ([`room`]).
    pub(super) room: Spot,
    /// How it is drawn there, as its place has it.
    pub(super) within: Within,
    /// What scrolls it there, or in the bubble.
    pub(super) scroll: ScrollHandle,
    /// Where it was scrolled with the roots it showed before.
    places: HashMap<String, Pixels>,
    /// How high what it shows is, as laid out last.
    height: Rc<Cell<Option<Pixels>>>,
}

impl EventEmitter<Said> for PluginView {}

impl PluginView {
    pub(super) fn new(
        instance: String,
        key: ViewKey,
        label: String,
        item: Contributed,
        open: ViewOpen,
        (agent, root, terminals): (hub::Agent, WeakEntity<Root>, Entity<TerminalController>),
        cx: &mut Context<Self>,
    ) -> Self {
        let kept = Rc::new(Kept::default());
        let scroll = kept.scroll.borrow().clone();
        let moving = kept.moving.clone();
        let on_screen = target::on_screen(root.clone(), key.clone());
        cx.on_release(|view, cx| {
            let images = view.kept.images.take().into_values();
            for image in images.filter_map(loaded) {
                cx.defer(move |cx| cx.drop_image(image, None));
            }
        })
        .detach();
        Self {
            key,
            instance,
            label,
            item,
            open,
            parts: ViewParts::new(Vec::new()),
            tries: AppTries::default(),
            asked: false,
            renders: Renders::default(),
            silent: false,
            lost: false,
            events: Events::default(),
            tree: None,
            tabs: Vec::new(),
            away: false,
            stopped: None,
            left: None,
            knows_nothing: None,
            session: String::new(),
            trouble: None,
            unread: Vec::new(),
            state: Rc::default(),
            fields: HashMap::new(),
            stops: kept.stops.clone(),
            scroll,
            kept,
            root,
            terminals,
            embeds: false,
            placed: Placed::default(),
            on_screen: Some(on_screen),
            on_device: Rc::default(),
            sending: HashMap::new(),
            asking: None,
            opened: Opened::default(),
            holding: None,
            autofocus: None,
            slow: HashSet::new(),
            slow_waits: HashMap::new(),
            cleared: HashMap::new(),
            writing: Writing::default(),
            box_said: None,
            turnover: Turnover::default(),
            agent,
            images_asked: 0,
            copied_until: None,
            waits: None,
            head_waits: None,
            headed: false,
            head_focus: cx.focus_handle(),
            #[cfg(test)]
            late: 0.,
            moving: cx.new(|_| anim::Layer::new(moving)),
            focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
            room: Spot::default(),
            within: Within::default(),
            places: HashMap::new(),
            height: Rc::default(),
        }
    }

    /// Asked for again by its place with `open`: whether that changes what it is drawn from.
    pub(super) fn reopened(&mut self, mut open: ViewOpen) -> bool {
        // The width is told with each render.
        open.narrow = self.open.narrow;
        let changed = self.open != open;
        self.open = open;
        changed
    }

    /// It goes on as the view `key`, for `open`, as it was: whether that changes what it is drawn from.
    pub(super) fn moved(&mut self, key: ViewKey, open: ViewOpen) -> bool {
        self.on_screen = Some(target::on_screen(self.root.clone(), key.clone()));
        self.key = key;
        self.reopened(open)
    }

    /// The plugin's settings are `settings` now (none: the plugin is gone): whether they changed.
    pub(super) fn settings_changed(&mut self, settings: Option<Map<String, Value>>) -> bool {
        match settings {
            Some(settings) if settings != self.open.settings => {
                self.open.settings = settings;
                true
            }
            _ => false,
        }
    }

    /// Of which revision the parts of its tree are; 0 before it has one.
    fn revision(&self) -> u32 {
        self.tree.as_ref().map_or(0, |tree| tree.revision)
    }

    /// Whether its part is told what changes of the app while it is open: one of the first parts is told as it is made
    /// alone.
    pub(super) fn told_later(&self) -> bool {
        self.revision() != 1
    }

    /// Whether it goes on as what it is for changes: one of the first parts is made anew.
    pub(super) fn goes_on(&self) -> bool {
        self.revision() > 1
    }

    /// The part that draws it is away, or runs no more, as `gone` went.
    pub(super) fn went_away(&mut self, gone: Gone, cx: &mut Context<Self>) {
        self.away = true;
        self.made_anew();
        if self.asked {
            self.left = self.parts.current().cloned();
        }
        self.parts = ViewParts::new(Vec::new());
        self.asked = false;
        self.renders.lost();
        self.follow_holding();
        self.kept.carried.take();
        self.close_what_waits();
        self.trouble = None;
        self.interrupted(gone, cx);
        cx.notify();
    }

    /// Why it is away, where that is not that its working server is.
    pub(super) fn stopped_by(&mut self, why: Option<String>, cx: &mut Context<Self>) {
        if self.stopped != why {
            self.stopped = why;
            cx.notify();
        }
    }

    /// Its part has a new view, or none, once it is asked for it again (the plugin has other files, or the part started
    /// again): what answers a render on its way may be of the one before.
    pub(super) fn made_anew(&mut self) {
        self.knows_nothing = Some(self.renders.to_come());
    }

    /// So with the render `n`, just asked for: the app part starts again for it.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn made_anew_by(&mut self, n: u64) {
        self.knows_nothing = Some(n);
    }

    /// Why its part is away, in short: after what could not be done for that.
    fn why_away(&self) -> Cow<'_, str> {
        self.stopped.as_deref().map_or_else(|| i18n::text(AWAY), Cow::Borrowed)
    }

    /// While its part is away, what the person said yes to is not done, and the node kept by `of`, which asked, says
    /// why: whether it is. So with what only copies or opens something, as in gasho-web.
    fn yes_too_late(&mut self, of: &str, cx: &mut Context<Self>) -> bool {
        if self.away {
            let why = i18n::text_with("plugins-view-not-sent-why", [("why", self.why_away().into())]);
            self.failed(of, why, cx);
            cx.notify();
        }
        self.away
    }

    /// Why nothing can be told to its part now; `online` says whether gasho-hub is there.
    pub(super) fn cannot_tell(&self, online: bool) -> Option<String> {
        let by_app = self.parts.current() == Some(&Source::App);
        if !online && !by_app {
            Some(not_connected().into())
        } else if self.parts.current().is_some() {
            (self.away || self.lost).then(|| i18n::text("plugins-view-still-loading").into())
        } else {
            let why = self.stopped.clone().or_else(|| self.trouble.clone());
            Some(why.unwrap_or_else(|| i18n::text(OFFLINE).into()))
        }
    }

    /// Closes the list open in it, unless what is picked in it is only kept: that goes on while its part is away.
    fn close_what_waits(&self) {
        let kept = |open: &Open| {
            let tree = self.tree.as_ref()?;
            Some(matches!(
                tree.nodes[tree.node_of(open.key())?].part,
                Part::Select { on_change: None, .. }
            ))
        };
        self.kept.open.borrow_mut().take_if(|open| kept(open) != Some(true));
    }

    /// `parts` draw it from now on; none of them, and why.
    pub(super) fn part_changed(&mut self, parts: ViewParts, why: Option<String>, cx: &mut Context<Self>) {
        self.parts = parts;
        self.asked = false;
        self.silent = true;
        self.made_anew();
        self.renders.lost();
        self.kept.carried.take();
        // Of what is added to a list, what there was stays, as it is.
        self.trouble = why.filter(|_| !self.is_added());
        // Back, it is told what changed meanwhile once it has drawn itself.
        self.away &= self.parts.current().is_some();
        if !self.away {
            self.lost = false;
            self.interrupted(Gone::Part, cx);
            self.lose_events();
        }
        cx.notify();
    }

    /// Whether a render of it is on its way.
    pub(super) fn waits_for_tree(&self) -> bool {
        self.renders.waiting()
    }

    /// To be drawn (again): the number of the render to ask its part for, unless one is on its way.
    pub(super) fn ask(&mut self, narrow: bool, session: String) -> Option<u64> {
        let n = self.renders.ask()?;
        self.open.narrow = narrow;
        self.session = session;
        self.asked = true;
        self.left = None;
        self.tries.asked();
        Some(n)
    }

    /// The render `n` was answered: a tree with the revision of its parts, or why there is none. A tree takes the place
    /// of the one before; without one, that stays, with why under it.
    pub(super) fn tree_said(&mut self, n: u64, tree: Result<(Value, u32), String>, cx: &mut Context<Self>) -> Next {
        let Some(again) = self.renders.answered(n) else {
            return Next::Nothing;
        };
        let back = std::mem::take(&mut self.away);
        if back {
            self.stopped = None;
            // An image it could not read meanwhile is read again.
            (self.kept.images.borrow_mut()).retain(|_, image| !matches!(image, MediaEntry::Failed));
        }
        if let Ok((tree, _)) = &tree
            && self.is_added()
        {
            self.tabs = added_tabs(tree);
        }
        let tree = tree.and_then(|(tree, revision)| Tree::read(&tree, revision));
        (self.tries).answered(self.parts.current(), tree.is_ok(), self.tree.is_some());
        match tree {
            Ok(tree) => {
                self.trouble = None;
                self.silent = false;
                // Of the first one, there is nothing to tell: what a field has of a draft is no change the person made.
                let new = self.knows_nothing.take_if(|from| n >= *from).is_some();
                let tells = new && self.tree.is_some();
                self.take_tree(tree, cx);
                if tells {
                    self.tell_all_again(cx);
                }
                self.follow_pick(!again);
                if back || self.lost {
                    // What was looked for as it went away, or as the connection ended, had no answer.
                    self.look(cx);
                }
                self.tell_taken(cx);
            }
            Err(why)
                if self.tree.is_none()
                    && self.parts.current() == Some(&Source::App)
                    && self.parts.at + 1 < self.parts.sources.len() =>
            {
                eprintln!(
                    "plugin {} の app の部分を使えないので、次の部分で描きます: {why}",
                    self.key.plugin
                );
                self.parts.next_source();
                self.asked = false;
                return Next::OtherPart;
            }
            Err(why) if self.is_added() => {
                eprintln!("plugin {} の {} を出せません: {why}", self.key.plugin, self.key.slot);
                self.tree = None;
                self.tabs.clear();
                self.fields.clear();
            }
            Err(why) => {
                self.kept.carried.take();
                self.trouble = Some(why);
            }
        }
        cx.notify();
        if again { Next::Again } else { Next::Nothing }
    }

    /// The event `n` was answered, or failed with `why`: whether it was waited for.
    pub(super) fn event_said(&mut self, n: u64, why: Option<String>, cx: &mut Context<Self>) -> bool {
        cx.notify();
        let Some(told) = self.events.answered(n) else {
            return false;
        };
        if told.press {
            Rc::make_mut(&mut self.state).press_answered();
            self.slow.remove(&told.of);
            self.slow_waits.remove(&told.of);
        }
        if self.look_said(&told.of, why.as_deref(), cx) {
            return true;
        }
        let failed = why.is_some();
        let sending = if told.press {
            self.sending.remove(&told.of)
        } else {
            None
        };
        match (why, sending) {
            (Some(why), _) => self.failed(&told.of, why, cx),
            (None, Some(sending)) => self.form_sent(sending, cx),
            (None, None) => {}
        }
        if told.press {
            self.opening_said(&told.of, failed, cx);
            self.tell_taken(cx);
        }
        true
    }

    /// Its part took the values of a form: they go from its fields, if it says so, and from the drafts in any case.
    fn form_sent(&mut self, Sending { sent, reset }: Sending, cx: &mut Context<Self>) {
        for one in &sent {
            if let Some(field) = self.fields.get_mut(&one.of) {
                field.writes = false;
            }
        }
        if let Some(tree) = self.tree.clone().filter(|_| reset) {
            Rc::make_mut(&mut self.state).reset(&tree, &sent);
            for one in &sent {
                self.goes_later(one, cx);
            }
            self.sync_fields(&tree, cx);
        }
        let drafts: Vec<_> = sent.into_iter().filter_map(|one| one.draft).collect();
        if !drafts.is_empty() {
            cx.emit(Said::DraftsSent(drafts));
        }
    }

    /// The text `sent` of a field goes from it once the IME is done converting what was typed after it.
    fn goes_later(&mut self, sent: &Sent, cx: &mut Context<Self>) {
        let (Some(field), Some(text)) = (self.fields.get_mut(&sent.of), sent.text()) else {
            return;
        };
        let text = match &field.taken {
            Some(before) => format!("{}{text}", before.text),
            None => text.to_owned(),
        };
        let input = field.input.read(cx);
        let after = input.composing_from().is_some_and(|from| from >= text.len());
        if text.is_empty() || !after || !input.text().starts_with(&text) {
            return;
        }
        let of = sent.of.clone();
        let done = cx.observe(&field.input, move |view, _, cx| view.ime_done(&of, cx));
        field.taken = Some(Taken { text, _done: done });
    }

    /// The IME may be done in the field kept by `key`, which said nothing: what was taken of it goes.
    fn ime_done(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let (Some(id), Some(field)) = (tree.node_of(key), self.fields.get_mut(key)) else {
            return;
        };
        let Part::Field { value, .. } = &tree.nodes[id].part else {
            return;
        };
        if field.taken.is_some() && !field.input.read(cx).is_composing() {
            let text = field.left(value, cx);
            Rc::make_mut(&mut self.state).type_text(&tree, id, &text);
            cx.notify();
        }
    }

    /// The fields show the text they have now, as it was changed but by typing.
    fn sync_fields(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        for (key, field) in &mut self.fields {
            let Some(id) = tree.node_of(key) else { continue };
            let text = self.state.text(tree, id);
            field.input.update(cx, |input, cx| {
                if input.text() != text && !input.is_composing() {
                    input.set_text(&text, cx);
                }
            });
            if !self.state.is_made(key) {
                field.told = text;
                field.typing = None;
            }
        }
    }

    /// The plugin whose detail it is in: a view of the settings.
    pub(super) fn detail(&self) -> Option<&str> {
        (self.open.slot == SETTINGS).then_some(self.key.plugin.as_str())
    }

    /// Whose its drafts are.
    pub(in crate::ui) fn owner(&self) -> Owner {
        Owner {
            plugin: self.key.plugin.clone(),
            view: self.open.id.clone(),
            of: match &self.open.view_for {
                // A page on each of the working servers is one, as gasho-web has it.
                ViewFor::Gasho | ViewFor::On { .. } => OwnerOf::Plugin,
                ViewFor::Session { machine, session_id } => OwnerOf::Session {
                    machine: machine.clone(),
                    session_id: session_id.clone(),
                },
                ViewFor::Worktree { machine, path } => OwnerOf::Worktree {
                    machine: machine.clone(),
                    path: path.clone(),
                },
            },
        }
    }

    /// Another view of the same took `sent`, its drafts by their keys: a field that still has one of them, and is not
    /// being sent from here, is as its part gives it.
    pub(super) fn drafts_sent(&mut self, sent: &[(String, String)], cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        for (key, text) in sent {
            let field = (0..tree.nodes.len()).find(|&id| tree.draft_of(id) == Some(key));
            let Some(id) = field.filter(|&id| self.state.text(&tree, id) == *text) else {
                continue;
            };
            let of = tree.state_key(id);
            let mut sending = self.sending.values().flat_map(|sending| &sending.sent);
            if self.state.is_made(of) && !sending.any(|one| one.of == of) {
                Rc::make_mut(&mut self.state).undo(of);
            }
        }
        self.sync_fields(&tree, cx);
        cx.notify();
    }

    /// Its part, which knows nothing of the view, is told of all that the person made of its values and that it does not
    /// give, whether it was before or not (Gasho.Web's `useBack`): once, before what was pressed since.
    fn tell_all_again(&mut self, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let state = Rc::make_mut(&mut self.state);
        let (mut of, mut told) = (Vec::new(), Vec::new());
        for (id, node) in tree.nodes.iter().enumerate() {
            if !matches!(
                node.part,
                Part::Tabs { .. }
                    | Part::Disclosure { .. }
                    | Part::Field { .. }
                    | Part::Select { .. }
                    | Part::Checkbox { .. }
            ) {
                continue;
            }
            let key = tree.state_key(id);
            of.push(key);
            if let Some(field) = self.fields.get_mut(key) {
                let text = state.text(&tree, id);
                let given = matches!(&node.part, Part::Field { value, .. } if *value == text);
                if field.writes && !given {
                    told.extend(state.edit_event(&tree, id, true).map(|event| (key.to_owned(), event)));
                }
                if field.input.read(cx).is_composing() {
                    // It is told once it is converted.
                    continue;
                }
                field.typing = None;
                field.told = text;
            }
            told.extend(state.tell_again(&tree, id).map(|event| (key.to_owned(), event)));
        }
        self.events.tell_first(&of, told);
        cx.emit(Said::Events);
    }

    /// It is closed: its part is told of what is typed and not told yet, as one leaves a field.
    pub(super) fn leave(&mut self, cx: &mut Context<Self>) {
        if self.tree.as_ref().is_some_and(|tree| tree.revision >= 2) {
            let tree = self.tree.clone();
            let mut fields: Vec<_> = self.fields.keys().cloned().collect();
            fields.sort_by_key(|key| tree.as_ref().and_then(|tree| tree.node_of(key)));
            for key in fields {
                self.tell_field(&key, cx);
            }
        }
    }

    /// What its part is not told yet as it closes, by number; and what the person did that has no answer yet, that on its
    /// way too, with the drafts that go with a form.
    pub(super) fn leaving(&mut self) -> Untold {
        let sent = self.events.on_its_way().map(|(n, told)| (n, told.clone()));
        let rest = self.events.rest_to_send();
        let done = (sent.iter().map(|(n, told)| (*n, told)))
            .chain(rest.iter().map(|(n, _, told)| (*n, told)))
            .filter(|(_, told)| told.press || self.picks(&told.of))
            .map(|(n, told)| {
                let sent = (self.sending.get(&told.of).into_iter()).flat_map(|sending| &sending.sent);
                (n, sent.filter_map(|one| one.draft.clone()).collect())
            })
            .collect();
        (rest.into_iter().map(|(n, event, _)| (n, event)).collect(), done)
    }

    /// Whether `of` is a select or a box, whose change is something the person did, as a press is.
    fn picks(&self, of: &str) -> bool {
        let node = (self.tree.as_ref()).and_then(|tree| Some(&tree.nodes[tree.node_of(of)?]));
        node.is_some_and(|node| matches!(node.part, Part::Select { .. } | Part::Checkbox { .. }))
    }

    /// What was done to the node kept by `of` failed with `why`, which it says itself, or a notice once it is gone
    /// ([`Said::Failed`]); what was picked in it is as before.
    fn failed(&mut self, of: &str, why: String, cx: &mut Context<Self>) {
        let (pressed, of) = (of, node_of(of));
        (self.kept.carried.borrow_mut()).take_if(|carried| carried.board == of);
        let part = (self.tree.as_ref()).and_then(|tree| Some(&tree.nodes[tree.node_of(of)?].part));
        match part {
            Some(part) => {
                let picks = match part {
                    Part::Select { .. } | Part::Checkbox { .. } | Part::Markdown { .. } => true,
                    // Not as its list opens.
                    Part::Picker(_) => pressed == of,
                    _ => false,
                };
                if picks {
                    Rc::make_mut(&mut self.state).undo(of);
                }
                self.kept.failures.borrow_mut().insert(of.to_owned(), why);
                if !self.unread.iter().any(|unread| unread == of) {
                    self.unread.push(of.to_owned());
                }
            }
            None => cx.emit(Said::Failed(why)),
        }
    }

    /// Its new `tree` has no more some of the nodes that say why what was done to them failed: a notice says it for them,
    /// unless the person went on since.
    fn tell_failures_gone(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        let mut failures = self.kept.failures.borrow_mut();
        self.unread.retain(|of| {
            let there = tree.node_of(of).is_some();
            if !there && let Some(why) = failures.remove(of) {
                cx.emit(Said::Failed(why));
            }
            there
        });
    }

    /// Whether the node kept by `of` is not pressed now: it was, and has no answer yet, or its part is away.
    pub(super) fn waits(&self, of: &str) -> bool {
        self.away || self.events.waits(of)
    }

    /// No answer comes to what was pressed, as `gone` went: each says so where it was pressed, as when it failed. What
    /// changed waits on.
    fn interrupted(&mut self, gone: Gone, cx: &mut Context<Self>) {
        let presses = self.events.interrupted();
        self.presses_lost();
        for press in presses {
            self.failed(&press.of, gone.why(press.sent).into(), cx);
        }
    }

    /// No answer comes to what was done.
    pub(super) fn lose_events(&mut self) {
        self.events.lost();
        self.presses_lost();
    }

    /// No press is on its way any more, nor the form it sent.
    fn presses_lost(&mut self) {
        self.sending.clear();
        self.slow.clear();
        self.slow_waits.clear();
        self.looks_lost();
        Rc::make_mut(&mut self.state).presses_lost();
    }

    pub(super) fn trouble(&mut self, why: String, cx: &mut Context<Self>) {
        self.kept.carried.take();
        self.trouble = Some(why);
        cx.notify();
    }

    /// The app part that draws it ended, and is to start again as it is drawn: what the person does waits until then.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn part_ended(&mut self) {
        self.lost = true;
        self.renders.lost();
        self.made_anew();
    }

    /// The connection to gasho-hub ended: what was pressed is lost with it, and what changed is told once it is back.
    pub(super) fn connection_lost(&mut self, cx: &mut Context<Self>) {
        self.silent = true;
        self.lost = true;
        self.made_anew();
        self.renders.lost();
        self.kept.carried.take();
        self.interrupted(Gone::Hub, cx);
        cx.notify();
    }

    /// It is scrolled by `scroll`, with what is around it in its place.
    // Said each time its place is seen to, with the same one while it goes on there: what is on its way back to where it was
    // ([`Kept::returns`]) goes on too.
    pub(super) fn scroll_with(&mut self, scroll: &ScrollHandle) {
        self.scroll = scroll.clone();
        self.kept.scroll.replace(scroll.clone());
    }

    /// The text picked in it with the mouse.
    pub(super) fn picked_text(&self) -> Option<String> {
        self.kept.picks.text()
    }

    /// Whether a control in it that shows where the screen is leads somewhere.
    pub(super) fn leads(&self) -> bool {
        (self.tree.as_ref()).is_some_and(|tree| {
            tree.nodes.iter().any(|node| {
                matches!(
                    &node.part,
                    Part::WorktreeTab { .. }
                        | Part::Button {
                            press: Press::Open(_),
                            ..
                        }
                        | Part::Row {
                            press: Some(Press::Open(_)),
                            ..
                        }
                        | Part::Card {
                            press: Some(Press::Open(_)),
                            ..
                        }
                )
            })
        })
    }

    /// Whether there is something in it to see, and not only a tree on its way.
    pub(super) fn shows(&self) -> bool {
        self.trouble.is_some() || self.tree.as_ref().is_some_and(|tree| !tree.is_empty())
    }

    /// Whether its tree has nothing in it: it leaves no room.
    pub(super) fn nothing(&self) -> bool {
        self.trouble.is_none() && self.tree.as_ref().is_some_and(|tree| tree.is_empty())
    }

    /// Its text fields.
    pub(super) fn fields(&self) -> Vec<Entity<TextInput>> {
        let search = self.kept.pick.borrow().as_ref().map(|pick| pick.input.clone());
        (self.kept.inputs.borrow().values().cloned()).chain(search).collect()
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn field_for_test(&self, key: &str) -> Entity<TextInput> {
        let tree = self.tree.as_ref().expect("it shows a tree");
        let id = (tree.nodes.iter()).position(|node| node.key.as_deref() == Some(key));
        self.fields[tree.state_key(id.expect("a node has the key"))]
            .input
            .clone()
    }

    /// Whether something is written in one of its fields: other than what the field was made with, and than what the
    /// plugin has of it by now; or in its message box, and not sent. A search is not looked at.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn written(&self, cx: &App) -> bool {
        let Some(tree) = &self.tree else { return false };
        if (self.message_box(tree)).is_some_and(|(_, input)| !input.read(cx).text().trim().is_empty()) {
            return true;
        }
        tree.nodes.iter().enumerate().any(|(id, node)| {
            let Part::Field { kind, value, .. } = &node.part else {
                return false;
            };
            // A draft comes back once the app is open again.
            let kept = *kind == FieldKind::Search || tree.draft_of(id).is_some();
            let Some(field) = (self.fields.get(tree.state_key(id))).filter(|_| !kept) else {
                return false;
            };
            let text = field.input.read(cx).text();
            !text.trim().is_empty() && text != value && text != field.given
        })
    }

    /// Whether it, or a control in it, has the focus.
    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
            || self.dialog_focus.contains_focused(window, cx)
            || self.stops.focused(window)
            || self.turnover.focused(window)
            || (self.kept.inputs.borrow().values()).any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    /// Whether a control of it has the focus and is no longer drawn.
    pub(super) fn holds_lost_focus(&self, window: &Window) -> bool {
        let drawn = |focus: &FocusHandle| {
            [&self.focus, &self.head_focus, &self.dialog_focus]
                .iter()
                .any(|at| at.contains(focus, window))
        };
        (self.stops.focused_stop(window)).is_some_and(|stop| !drawn(&stop.focus))
    }

    /// Whether `focus` is not a control of it, but what is around them.
    pub(super) fn is_around(&self, focus: &FocusHandle, window: &Window) -> bool {
        *focus == self.focus
            || *focus == self.head_focus
            || *focus == self.dialog_focus
            || (self.stops.focused_id(window)).is_some_and(|id| id.starts_with(&window_stop("")))
    }

    pub(super) fn reveal_focused(&self, window: &Window, cx: &App) {
        let field = (self.kept.inputs.borrow().iter())
            .find(|(_, input)| input.read(cx).focus_handle(cx).is_focused(window))
            .map(|(key, _)| self.stops.stop(field_stop(key), cx));
        let Some(stop) = field.or_else(|| self.stops.focused_stop(window)) else {
            return;
        };
        // Over what scrolls.
        if self.headed && self.head_focus.contains(&stop.focus, window) {
            return;
        }
        let node = (self.tree.as_ref()).and_then(|tree| Some((tree, self.kept.focused(tree, window, cx)?)));
        let ringed = stop.bounds().dilate(px(RING));
        match node {
            Some((tree, id)) => reveal(ringed, &self.kept.scrolls_around(tree, id)),
            None => reveal(ringed, [&self.scroll]),
        }
    }

    /// Whether it is as high as its place, which it scrolls in itself.
    pub(super) fn fills(&self) -> bool {
        (self.tree.as_ref()).is_some_and(|tree| tree.fill && self.placed.high)
    }

    /// Its place holds it as `placed` says.
    pub(super) fn placed_as(&mut self, placed: Placed, cx: &mut Context<Self>) {
        if self.placed != placed {
            self.placed = placed;
            cx.notify();
        }
    }

    /// Its place is `height` high, where it is all there is in it ([`Kept::least`]).
    pub(super) fn place_measured(&mut self, height: Pixels, cx: &mut Context<Self>) {
        if self.kept.least.replace(height) != height && self.edges() {
            cx.notify();
        }
    }

    /// Whether it has the room at the edges of its place itself: a split at its root does.
    pub(super) fn edges(&self) -> bool {
        let split =
            |tree: &Rc<Tree>| (tree.root()).is_some_and(|root| matches!(tree.nodes[root].part, Part::Split { .. }));
        self.placed.edged.is_some() && self.tree.as_ref().is_some_and(split)
    }

    /// `tree` takes the place of the one shown: scrolled to where one of its root was, if it was shown before.
    fn scroll_to_root(&mut self, tree: &Tree) {
        if !OWN_PLACES.contains(&self.key.slot.as_str()) {
            return;
        }
        let root = |tree: &Tree| {
            tree.root()
                .map_or_else(String::new, |root| tree.state_key(root).to_owned())
        };
        let now = root(tree);
        let before = match &self.tree {
            Some(shown) if shown.revision >= 2 && tree.revision >= 2 => root(shown),
            _ => return,
        };
        if before == now {
            return;
        }
        self.kept.leave(|of| of.is_none());
        let at = self.places.remove(&now).unwrap_or_default();
        if self.places.len() == MOST_PLACES {
            self.places.clear();
        }
        self.places.insert(before, self.scroll.offset().y);
        self.scroll.set_offset(point(px(0.), at));
        self.kept.returns(None, &self.scroll, at);
        // As high as it comes out, for it to scroll there at once.
        self.height.set(None);
    }

    /// Its new tree: what the person made of the one before stays where the part gives the same as before, and its
    /// fields, each kept by its node, say what they do now.
    fn take_tree(&mut self, tree: Tree, cx: &mut Context<Self>) {
        self.scroll_to_root(&tree);
        self.follow_drafts(&tree, cx);
        let state = Rc::make_mut(&mut self.state);
        let mut fields = HashMap::new();
        for (id, node) in tree.nodes.iter().enumerate() {
            let Part::Field {
                kind,
                placeholder,
                max_length,
                disabled,
                #[cfg(not(any(target_family = "wasm", target_os = "android")))]
                value,
                ..
            } = &node.part
            else {
                continue;
            };
            let key = tree.state_key(id).to_owned();
            let placeholder = placeholder.clone().unwrap_or_default();
            let kept = self.fields.remove(&key).filter(|field| field.kind == *kind);
            let field = match kept {
                Some(mut field) => {
                    field.input.update(cx, |input, cx| {
                        input.set_placeholder(placeholder, cx);
                        let text = state.text(&tree, id);
                        if input.text() == text {
                            return;
                        }
                        if input.is_composing() {
                            // What the IME is converting is not taken from under it.
                            if field.taken.is_none() {
                                let typed = input.text().to_owned();
                                state.type_text(&tree, id, &typed);
                            }
                        } else {
                            field.taken = None;
                            input.set_text(&text, cx);
                            #[cfg(not(any(target_family = "wasm", target_os = "android")))]
                            if text == *value {
                                field.given = input.text().to_owned();
                            }
                            field.told = text;
                            field.typing = None;
                        }
                    });
                    field
                }
                None => {
                    let text = state.text(&tree, id);
                    let input = cx.new(|cx| {
                        let input = TextInput::new(*kind == FieldKind::Multiline, &text, placeholder, cx);
                        // In a box of the tree's, with the size of the text of the other controls.
                        let input = input.search().pass_tab();
                        match kind {
                            // Enter goes on to the next line, as in a `<textarea>`.
                            FieldKind::Multiline => input.send_with_modifier(),
                            _ => input,
                        }
                    });
                    let of = key.clone();
                    let said = cx.subscribe(&input, move |view, _, event: &InputEvent, cx| {
                        view.field_said(&of, event, cx);
                    });
                    Field {
                        // One of another kind has what was written in the one before it, which the plugin may not have.
                        #[cfg(not(any(target_family = "wasm", target_os = "android")))]
                        given: if text == *value {
                            input.read(cx).text().to_owned()
                        } else {
                            value.clone()
                        },
                        input,
                        kind: *kind,
                        told: text,
                        typing: None,
                        writes: false,
                        held: false,
                        taken: None,
                        _said: said,
                    }
                }
            };
            field.input.update(cx, |input, _| {
                input.set_max_len(max_length.map(|max| max as usize));
                input.set_disabled(*disabled);
                if *kind == FieldKind::Multiline {
                    input.set_send_with_modifier(tree.enter_breaks(id));
                }
            });
            fields.insert(key, field);
        }
        self.hold(&tree, cx);
        self.kept.inputs.replace(
            (fields.iter())
                .map(|(key, field)| (key.clone(), field.input.clone()))
                .chain(self.message_box(&tree))
                .collect(),
        );
        self.kept.return_scrolls(self.tree.as_deref(), &tree);
        self.tell_failures_gone(&tree, cx);
        for image in self.kept.follow(&tree) {
            cx.defer(move |cx| cx.drop_image(image, None));
        }
        self.fields = fields;
        if tree.is_empty() {
            // Not drawn, where nothing is to have no room: as high as it is, once something is in it.
            self.height.set(None);
        }
        self.tree = Some(Rc::new(tree));
        self.follow_holding();
        self.follow_question(cx);
    }

    /// What was typed follows its new `tree`, and the drafts of its fields: that of one that appears shows in the place
    /// of its value, and goes once its part gives another. A field that appears and is to be typed in at once is.
    fn follow_drafts(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        for field in self.fields.values_mut() {
            field.held = field.input.read(cx).is_composing();
        }
        let state = Rc::make_mut(&mut self.state);
        let replaced = state.follow_but(tree, |key| self.fields.get(key).is_some_and(|field| field.held));
        for key in replaced {
            self.replaced(tree, &key, cx);
        }
        let appears =
            |id: NodeId| (self.tree.as_ref()).is_none_or(|before| before.node_of(tree.state_key(id)).is_none());
        // Where it shows: one in a window has the keys as that opens, and none behind a dialog does.
        let shows = |id: NodeId| {
            let dialog = self.kept.dialog.borrow();
            self.kept.shows(tree, &self.state, id, None)
                && (dialog.as_ref()).is_none_or(|key| tree.holding(id).any(|at| tree.state_key(at) == key))
        };
        let mut focus = None;
        let owner = self.owner();
        let mut drafts = Vec::new();
        for (id, node) in tree.nodes.iter().enumerate() {
            if !appears(id) {
                continue;
            }
            let Part::Field {
                value,
                autofocus,
                disabled,
                ..
            } = &node.part
            else {
                let typed_in = matches!(node.part, Part::MessageInput { autofocus: true, .. })
                    && tree.talk().is_some_and(|talk| talk.input == Some(id));
                if typed_in && focus.is_none() && shows(id) {
                    focus = Some(tree.state_key(id).to_owned());
                }
                continue;
            };
            if *autofocus && !*disabled && focus.is_none() && shows(id) {
                focus = Some(tree.state_key(id).to_owned());
            }
            let draft = tree.draft_of(id).and_then(|key| self.on_device.draft(&owner, key));
            drafts.extend(draft.filter(|draft| draft != value).map(|draft| (id, draft)));
        }
        let state = Rc::make_mut(&mut self.state);
        for (id, draft) in drafts {
            state.type_text(tree, id, &draft);
        }
        if focus.is_some() {
            self.autofocus = focus;
        }
    }

    /// The value its part gave the field kept by `key` took the place of what was typed: its draft goes too.
    fn replaced(&mut self, tree: &Tree, key: &str, cx: &mut Context<Self>) {
        let Some(id) = tree.node_of(key) else { return };
        if self.state.text(tree, id).is_empty()
            && let Some(field) = self.fields.get_mut(key)
        {
            field.writes = false;
        }
        self.write_draft(tree, id, "", cx);
    }

    /// Keeps `text` as the draft of the field `id`, if it is to be; what its part has, or nothing, is none.
    fn write_draft(&mut self, tree: &Tree, id: NodeId, text: &str, cx: &mut Context<Self>) {
        let (Some(key), Part::Field { value, .. }) = (tree.draft_of(id), &tree.nodes[id].part) else {
            return;
        };
        let text = if text == value { "" } else { text };
        if self.on_device.write_draft(&self.owner(), key, text) {
            cx.emit(Said::Keep);
        }
    }

    /// The question asked last goes once what it is about is gone, or does something else.
    fn follow_question(&mut self, cx: &mut Context<Self>) {
        let (Some((of, asks)), Some(tree)) = (&self.asking, &self.tree) else {
            return;
        };
        if !tree.node_of(of).is_some_and(|id| asks.is_of(&tree.nodes[id].part)) {
            self.asking = None;
            cx.emit(Said::AskGone);
        }
    }

    /// `event` of the field kept by `key`: its text is told once the typing stops, or at once as the person sends it or
    /// leaves the field.
    fn field_said(&mut self, key: &str, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let (Some(id), Some(field)) = (tree.node_of(key), self.fields.get_mut(key)) else {
            return;
        };
        let Part::Field { value, .. } = &tree.nodes[id].part else {
            return;
        };
        let (composing, secondary) = {
            let input = field.input.read(cx);
            (input.is_composing(), input.sent_with_modifier())
        };
        let mut text = field.left(value, cx);
        if field.kind == FieldKind::Number && !composing {
            let number = number_text(&text);
            if number != text {
                field.input.update(cx, |input, cx| {
                    // After what is before it now, as far as that is kept.
                    let cursor = number_text(&text[..input.cursor()]).len();
                    input.set_text_at(&number, cursor, cx);
                });
                text = number;
            }
        }
        let edits = self.state.text(&tree, id) != text;
        let state = Rc::make_mut(&mut self.state);
        state.type_text(&tree, id, &text);
        if field.held && !composing {
            field.held = false;
            if state.settle(&tree, key) {
                // Another value came while it was being converted: that is it now.
                field.typing = None;
                self.replaced(&tree, key, cx);
                self.sync_fields(&tree, cx);
                cx.notify();
                return;
            }
        }
        if edits {
            let writes = !text.is_empty();
            let told = (std::mem::replace(&mut field.writes, writes) != writes)
                .then(|| state.edit_event(&tree, id, writes))
                .flatten();
            if self.kept.problems.borrow_mut().remove(key).is_some() {
                cx.notify();
            }
            self.write_draft(&tree, id, &text, cx);
            if told.is_some() {
                self.changed(key, told, cx);
            }
        }
        let Some(field) = self.fields.get_mut(key) else { return };
        match event {
            InputEvent::Edited => {
                let key = key.to_owned();
                field.typing = Some(cx.spawn(async move |view, cx| {
                    loop {
                        cx.background_executor().timer(TYPING).await;
                        let again = view.update(cx, |view, cx| view.typing_stopped(&key, cx));
                        if !again.unwrap_or(false) {
                            return;
                        }
                    }
                }));
            }
            InputEvent::Submit if tree.form_of(id).is_some() => match tree.sent_by_enter(id, secondary) {
                Some(form) => {
                    // Not sent while the one before it is not answered, its text is still to be told.
                    if self.submit(&tree, form, 0, false, cx)
                        && let Some(field) = self.fields.get_mut(key)
                    {
                        field.typing = None;
                        field.told = text;
                    }
                }
                None => self.tell_field(key, cx),
            },
            InputEvent::Submit | InputEvent::Blur => self.tell_field(key, cx),
            _ => {}
        }
    }

    /// The typing in the field kept by `key` stopped: its text is told, unless the IME is still converting it. Whether
    /// to look again.
    fn typing_stopped(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let composing = (self.fields.get(key)).is_some_and(|field| field.input.read(cx).is_composing());
        if !composing {
            self.tell_field(key, cx);
        }
        composing
    }

    /// The part is told of the text of the field kept by `key`, unless it was.
    fn tell_field(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let (Some(id), Some(field)) = (tree.node_of(key), self.fields.get_mut(key)) else {
            return;
        };
        let Part::Field { value, .. } = &tree.nodes[id].part else {
            return;
        };
        field.typing = None;
        let text = field.left(value, cx);
        if field.told == text {
            return;
        }
        field.told = text;
        let state = Rc::make_mut(&mut self.state);
        state.tell(&tree, id);
        let event = state.change_event(&tree, id);
        self.changed(key, event, cx);
    }

    /// The node kept by `of` pressed (a button, a row, a form): its event goes to the part, unless the one before of the
    /// same node is not answered yet. Whether it does.
    pub(super) fn press(&mut self, of: &str, event: Value, cx: &mut Context<Self>) -> bool {
        let taken = !self.away && self.events.press(of, event);
        if taken {
            self.kept.failures.borrow_mut().remove(node_of(of));
            self.unread.clear();
            Rc::make_mut(&mut self.state).press_sent();
            self.watch(of, cx);
            cx.emit(Said::Events);
        }
        cx.notify();
        taken
    }

    /// The press of the node kept by `of` is shown to be waiting once it does for a while.
    fn watch(&mut self, of: &str, cx: &mut Context<Self>) {
        let key = of.to_owned();
        let wait = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(SLOW).await;
            view.update(cx, |view, cx| {
                if view.events.waits(&key) {
                    view.slow.insert(key);
                    cx.notify();
                }
            })
            .ok();
        });
        self.slow_waits.insert(of.to_owned(), wait);
    }

    /// Sends the form `id` by its button `at`, once the person said yes to what that asks (`asked`), unless one of its
    /// numbers is not to be sent, which its field then says. Whether it is sent.
    fn submit(&mut self, tree: &Tree, id: NodeId, at: usize, asked: bool, cx: &mut Context<Self>) -> bool {
        let of = tree.state_key(id);
        let Some(submit) = tree.submit_of(id, at).filter(|_| !self.waits(of)) else {
            return false;
        };
        let problems = self.state.problems(tree, id);
        if !problems.is_empty() {
            self.kept.problems.borrow_mut().extend(problems);
            cx.notify();
            return false;
        }
        if let Some(confirm) = (submit.confirm.as_ref()).filter(|_| !asked) {
            let danger = submit.style == ButtonStyle::Danger;
            self.ask_first(
                of,
                PluginAsks::Submit(submit.clone()),
                confirm,
                &submit.label,
                danger,
                cx,
            );
            return false;
        }
        if tree.revision >= 2 {
            // What a field still waits to tell comes before the form it is in.
            for control in tree.controls_of(id) {
                self.tell_field(tree.state_key(control), cx);
            }
        }
        let Some(event) = self.state.submit_event(tree, id, at) else {
            return false;
        };
        let sent = self.state.sends(tree, id);
        let taken = self.press(of, event, cx);
        if taken {
            let reset = matches!(tree.nodes[id].part, Part::Form { reset: true, .. });
            self.sending.insert(of.to_owned(), Sending { sent, reset });
            self.closes_later(tree, id);
        }
        taken
    }

    /// Asks the person `confirm` before the node kept by `of` does what `asks` says.
    fn ask_first(
        &mut self,
        of: &str,
        asks: PluginAsks,
        confirm: &Confirm,
        label: &str,
        danger: bool,
        cx: &mut Context<Self>,
    ) {
        self.asking = Some((of.to_owned(), asks.clone()));
        cx.emit(Said::Ask(PluginButtonAsk {
            instance: self.instance.clone(),
            of: of.to_owned(),
            asks,
            confirm: confirm.clone(),
            label: label.to_owned(),
            danger,
            since: cx.background_executor().now(),
            over: None,
        }));
    }

    /// The person said yes to `asked`: it is done, if it is still there to be.
    pub(super) fn answered_yes(&mut self, asked: &PluginButtonAsk, cx: &mut Context<Self>) {
        self.asking = None;
        let Some(tree) = self.tree.clone() else { return };
        let Some(id) = tree.node_of(&asked.of) else { return };
        match &asked.asks {
            PluginAsks::Submit(submit) => {
                if let Part::Form { submits, .. } = &tree.nodes[id].part
                    && let Some(at) = submits.iter().position(|other| other == submit)
                    && !self.yes_too_late(&asked.of, cx)
                {
                    self.submit(&tree, id, at, true, cx);
                }
            }
            PluginAsks::Press(press) => {
                let items = match &tree.nodes[id].part {
                    Part::Menu { entries, .. } => (0..entries.len()).map(Some).collect(),
                    _ => vec![None],
                };
                let item = (items.into_iter()).find(|&item| tree.press_of(id, item) == Some(press));
                if let Some(item) = item
                    && !self.yes_too_late(&asked.of, cx)
                {
                    self.does(&tree, id, item, cx);
                }
            }
        }
    }

    /// Does what pressing the node `id` (or the item of the menu) does.
    fn does(&mut self, tree: &Tree, id: NodeId, item: Option<usize>, cx: &mut Context<Self>) {
        match tree.press_of(id, item) {
            Some(Press::Action(_)) => {
                if let Some(event) = self.state.button_event(tree, id, item)
                    && self.press(tree.state_key(id), event, cx)
                {
                    self.closes_later(tree, id);
                }
            }
            Some(Press::Copy(text)) => {
                self.copy_code(press_key(tree.state_key(id)), text.clone(), cx);
                self.closes_now(tree, id, cx);
            }
            Some(press) => {
                go(press, cx);
                self.closes_now(tree, id, cx);
            }
            None => {}
        }
    }

    /// The node kept by `of` changed (a field, a tab, a box, a select), with the event of its `on-change`, if it has one.
    fn changed(&mut self, of: &str, event: Option<Value>, cx: &mut Context<Self>) {
        if let Some(event) = event {
            self.events.change(of, event);
            self.kept.failures.borrow_mut().remove(of);
            cx.emit(Said::Events);
        }
        cx.notify();
    }

    /// Does what the person did to a node of `tree`, the one drawn as they did.
    pub(super) fn act(&mut self, tree: &Tree, act: Act, cx: &mut Context<Self>) {
        match act {
            Act::Press(id, item) => {
                self.close_list(cx);
                let (Some(confirm), Some(press)) = (tree.confirm_of(id, item), tree.press_of(id, item)) else {
                    self.does(tree, id, item, cx);
                    return;
                };
                let (label, danger) = match (&tree.nodes[id].part, item) {
                    (
                        Part::Button {
                            label, tooltip, style, ..
                        },
                        _,
                    ) => {
                        let named = Some(label).filter(|label| !label.is_empty()).or(tooltip.as_ref());
                        (named.cloned().unwrap_or_default(), *style == ButtonStyle::Danger)
                    }
                    (Part::Menu { entries, .. }, Some(at)) => (entries.get(at).and_then(MenuEntry::item))
                        .map_or((String::new(), false), |item| (item.label.clone(), item.danger)),
                    _ => (String::new(), false),
                };
                let of = tree.state_key(id);
                if !self.waits(of) {
                    self.ask_first(of, PluginAsks::Press(press.clone()), confirm, &label, danger, cx);
                }
            }
            Act::Follow(id, link) => {
                let Part::Markdown { links, .. } = &tree.nodes[id].part else {
                    return;
                };
                match links.get(link) {
                    Some((_, Press::Action(action))) => {
                        if self.press_plain(tree, id, action, cx) {
                            self.closes_later(tree, id);
                        }
                    }
                    Some((_, press)) => {
                        go(press, cx);
                        self.closes_now(tree, id, cx);
                    }
                    None => {}
                }
            }
            Act::Remove(id) => {
                if let Part::Badge {
                    on_remove: Some(action),
                    ..
                } = &tree.nodes[id].part
                {
                    self.press_plain(tree, id, action, cx);
                }
            }
            Act::CheckTask(id, mark, checked) => self.check_task(tree, id, mark, checked, cx),
            Act::Redraw => cx.notify(),
            Act::Submit(id, at) => {
                self.submit(tree, id, at, false, cx);
            }
            Act::PickTab(id, tab) => {
                if self.state.tab(tree, id).as_ref() != Some(&tab) {
                    let event = Rc::make_mut(&mut self.state).pick_tab(tree, id, &tab);
                    self.changed(tree.state_key(id), event, cx);
                }
            }
            Act::Toggle(id) => {
                let event = Rc::make_mut(&mut self.state).toggle(tree, id);
                self.changed(tree.state_key(id), event, cx);
            }
            Act::Check(id) => {
                if self.waits_to_change(tree, id) {
                    return;
                }
                let event = Rc::make_mut(&mut self.state).toggle_check(tree, id);
                self.changed(tree.state_key(id), event, cx);
            }
            Act::Pick(id, value) => {
                self.close_list(cx);
                if self.state.text(tree, id) != value && !self.waits_to_change(tree, id) {
                    let event = Rc::make_mut(&mut self.state).pick(tree, id, &value);
                    self.changed(tree.state_key(id), event, cx);
                }
            }
            Act::OpenList(id, part, at) => {
                let open = Open::new(tree.state_key(id), part, at);
                self.kept.open.replace(Some(open));
                cx.notify();
            }
            Act::MoveTo(at, reveal) => {
                if let Some(open) = self.kept.open.borrow_mut().as_mut() {
                    open.move_to(at, reveal);
                }
                cx.notify();
            }
            Act::CloseList => {
                self.close_list(cx);
            }
            Act::CopyCode(key, code) => self.copy_code(key, code, cx),
            Act::ReadImage(src) => self.read_image(src, cx),
            Act::OpenFold(call) => {
                if let Some(talk) = self.kept.talk.borrow_mut().as_mut() {
                    talk.toggle(call);
                }
                cx.notify();
            }
            Act::ReadOn => self.read_on(cx),
            Act::Send => self.send_message(cx),
            Act::Interrupt => self.interrupt(cx),
            Act::PutBack => self.of_unsent(Errand::PutBack, cx),
            Act::CloseSaid(source) => self.close_said(source, cx),
            Act::Switch(pick) => {
                self.close_list(cx);
                if let Some(talk) = tree.talk() {
                    cx.emit(Said::Errand(Errand::Switch(self.session_now(&talk.session), pick)));
                }
            }
            Act::OpenTab(id) => {
                if let Some(target) = self.worktree().and_then(|worktree| tree.tab_target(id, &worktree)) {
                    cx.emit(Said::Go(target));
                    self.closes_now(tree, id, cx);
                }
            }
            Act::OpenSession(of) => cx.emit(Said::Errand(Errand::OpenSession(of))),
            Act::OpenWorktree(key) => cx.emit(Said::Errand(Errand::OpenWorktree(key))),
            Act::Drop(id, dropped) => self.dropped(tree, id, &dropped, cx),
            Act::CardOver {
                board,
                card,
                column,
                index,
            } => self.card_over(tree, board, card, (column, index), cx),
            Act::LiftCard(board, card) => self.lift_card(tree, board, card, cx),
            Act::CarryCard(board, way) => self.carry_card(tree, board, way, cx),
            Act::PutCard(board) => self.put_card(tree, board, cx),
            Act::ShiftCard(board, card, way) => self.shift_card(tree, board, card, way, cx),
            Act::Pull(board, column, pull) => self.pull(tree, board, column, pull, cx),
            Act::MarkdownRead(key, blocks) => {
                self.kept.markdown_read(&key, blocks);
                cx.notify();
            }
            act @ (Act::TogglePopover(_)
            | Act::ClosePopover(_)
            | Act::TogglePicker(_)
            | Act::ClosePicker(_)
            | Act::PointAt(_)
            | Act::StepPick(_)
            | Act::PickOption(_)
            | Act::CloseDialog) => self.opening(tree, act, cx),
        }
    }

    /// Whether the select or the box `id` waits for its part to have taken what was picked before, or, where it tells it
    /// of what is picked, to be back. While the connection is lost, what is picked takes the place of what was before.
    fn waits_to_change(&self, tree: &Tree, id: NodeId) -> bool {
        let tells = matches!(
            &tree.nodes[id].part,
            Part::Select { on_change: Some(_), .. } | Part::Checkbox { on_change: Some(_), .. }
        );
        self.away && tells || !self.lost && tree.revision >= 2 && self.events.telling(tree.state_key(id))
    }

    /// The node `id` pressed where it sends its part `action` with nothing more: whether it does.
    pub(super) fn press_plain(&mut self, tree: &Tree, id: NodeId, action: &str, cx: &mut Context<Self>) -> bool {
        let event = event(action, tree.nodes[id].key.as_deref(), json!({"tag": "none"}));
        self.press(tree.state_key(id), event, cx)
    }

    /// The task of the Markdown `id` whose box is at `mark` in its text is checked, or not: its part is told, and it is
    /// as before if that fails.
    fn check_task(&mut self, tree: &Tree, id: NodeId, mark: usize, checked: bool, cx: &mut Context<Self>) {
        let of = tree.state_key(id);
        let key = (of.to_owned(), String::new());
        let Some(index) = self.kept.task_at(&key, mark).filter(|_| !self.waits(of)) else {
            return;
        };
        let state = Rc::make_mut(&mut self.state);
        if let Some(event) = state.check_task(tree, id, (index, mark), checked) {
            self.kept.task_checked(&key, mark, checked, &state.text(tree, id));
            self.press(of, event, cx);
        }
    }

    /// Copies the code of the block kept by `key`, which says so for a while.
    fn copy_code(&mut self, key: String, code: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(code));
        self.kept.copied.replace(Some(key));
        self.copied_until = Some(cx.spawn(async move |view, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            view.update(cx, |view, cx| {
                view.kept.copied.replace(None);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Reads the image at `src`, once, and decodes it, both off the window's thread.
    fn read_image(&mut self, src: String, cx: &mut Context<Self>) {
        if self.kept.images.borrow().contains_key(&src) {
            return;
        }
        self.images_asked += 1;
        let asked = self.images_asked;
        self.kept
            .images
            .borrow_mut()
            .insert(src.clone(), MediaEntry::Loading(asked));
        let (agent, svg_renderer, at) = (self.agent.clone(), cx.svg_renderer(), src.clone());
        // One the host of plugins gave is read through gasho-hub, as the conversation's own.
        let asset = asset_of(&src).and_then(|(machine, sha256)| {
            let root = self.root.upgrade()?;
            let connected = root.read(cx).connection.connected()?;
            let (server, device) = (connected.server.clone(), connected.device.clone());
            Some((
                server,
                device,
                machine.to_owned(),
                self.key.plugin.clone(),
                sha256.to_owned(),
            ))
        });
        let work = cx.background_executor().spawn(async move {
            // A `data:` URL is as long as its image.
            let named: String = at.chars().take(80).collect();
            let of_view = at.get(..5).is_some_and(|start| start.eq_ignore_ascii_case("data:"));
            let read = if of_view {
                data_image(&at).ok_or_else(|| i18n::text("plugins-view-bad-image").into())
            } else if let Some((server, device, machine, plugin, sha256)) = asset {
                (hub::fetch_plugin_asset(&agent, &server, &device, &machine, &plugin, &sha256).await)
                    .map_err(|e| e.to_string())
            } else {
                hub::fetch_web_image(&agent, &at).await.map_err(|e| e.to_string())
            };
            match read {
                Ok(media) => decoded(&named, &media.mime, media.bytes, svg_renderer).into(),
                Err(e) => {
                    eprintln!("画像を読めませんでした（{named}）: {e}");
                    MediaEntry::Failed
                }
            }
        });
        cx.spawn(async move |view, cx| {
            let entry = work.await;
            view.update(cx, |view, cx| {
                // Its tree may no longer have it, or have asked for it again since.
                if let Some(slot) = (view.kept.images.borrow_mut().get_mut(&src))
                    .filter(|slot| matches!(slot, MediaEntry::Loading(of) if *of == asked))
                {
                    *slot = entry;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Its message box sends as the session's own does (「Ctrl+Enter で送信する」).
    fn follow_ctrl_enter(&self, cx: &mut Context<Self>) {
        let input = (self.kept.talk.borrow().as_ref()).and_then(|talk| talk.input.clone());
        let (Some(input), Some(root)) = (input, self.root.upgrade()) else {
            return;
        };
        let on = root.read(cx).ctrl_enter_send && gasho_gpui::trial::CTRL_ENTER_SEND;
        if input.read(cx).is_ctrl_enter_send() != on {
            input.update(cx, |input, _| input.set_ctrl_enter_send(on));
        }
    }

    /// The field that appeared to be typed in at once has the keys, unless the person types elsewhere
    /// ([`Root::types`]).
    fn focus_first(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.autofocus.take() else { return };
        let input = self.kept.inputs.borrow().get(&key).cloned();
        let Some(focus) = input.map(|input| input.read(cx).focus_handle(cx)) else {
            return;
        };
        let (root, view) = (self.root.clone(), cx.weak_entity());
        window.defer(cx, move |window, cx| {
            // How it is laid out, and whose dialog shows, is known by now.
            if !view.upgrade().is_some_and(|view| view.read(cx).may_focus(&key, cx)) {
                return;
            }
            if !root.upgrade().is_some_and(|root| root.read(cx).types(window, cx)) {
                window.focus(&focus, cx);
            }
        });
    }

    /// Whether the field or the terminal kept by `key` is there to be typed in: drawn, and behind neither the dialog of a
    /// view nor an image or a file open over the window.
    pub(super) fn may_focus(&self, key: &str, cx: &App) -> bool {
        let Some((tree, id)) = (self.tree.as_ref()).and_then(|tree| Some((tree, tree.node_of(key)?))) else {
            return false;
        };
        let (dialog, under_viewer) = (self.root.upgrade()).map_or((None, false), |root| {
            let root = root.read(cx);
            (root.plugin_dialog(), root.viewer_shown(cx))
        });
        self.kept.shows(tree, &self.state, id, None)
            && dialog.map_or(!under_viewer, |dialog| {
                dialog.instance == self.instance && tree.holding(id).any(|at| tree.state_key(at) == dialog.key)
            })
    }

    /// Now, to it: ms since the epoch.
    fn now(&self) -> f64 {
        let now = gasho_gpui::usage::now_ms();
        #[cfg(test)]
        let now = now + self.late;
        now
    }

    /// It is drawn again as the first of its times drawn, those in its dialog too, says something else.
    pub(super) fn wait_for_times(&mut self, cx: &mut Context<Self>) {
        let next = [self.kept.next.get(), self.kept.next_in_dialog.get()];
        self.wait_for(next.into_iter().flatten().min_by(f64::total_cmp), cx);
    }

    /// Its times drawn say something else at `next` first: it is drawn again then, and not before for them. One that is
    /// drawn no more is drawn no more by this either.
    fn wait_for(&mut self, next: Option<f64>, cx: &mut Context<Self>) {
        let waits = self.waits.take();
        self.waits = self.waiting(waits, next, cx);
    }

    /// The wait for `next`: `waits`, if that is it already.
    fn waiting(
        &self,
        waits: Option<(f64, Task<()>)>,
        next: Option<f64>,
        cx: &mut Context<Self>,
    ) -> Option<(f64, Task<()>)> {
        let next = next?;
        if waits.as_ref().is_some_and(|(at, _)| *at == next) {
            return waits;
        }
        let wait = Duration::from_millis((next - self.now()).max(0.) as u64 + 1);
        let task = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(wait).await;
            view.update(cx, |view, cx| {
                for waits in [&mut view.waits, &mut view.head_waits] {
                    waits.take_if(|(at, _)| *at == next);
                }
                cx.notify();
            })
            .ok();
        });
        Some((next, task))
    }

    pub(super) fn header(&self) -> Option<&Header> {
        self.tree.as_ref()?.header.as_ref()
    }

    /// The parts at the end of its header, drawn with it (`inside`) or by its place, whose times are waited for apart.
    pub(super) fn header_end(&mut self, inside: bool, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(drawing) = self.drawing(window, cx) else {
            return Vec::new();
        };
        let ends = drawing.tree.header.iter().flat_map(|header| &header.actions);
        let draw = |cx: &App| -> Vec<AnyElement> { ends.map(|&id| drawing.node(id, cx)).collect() };
        if inside {
            return draw(cx);
        }
        let of_view = self.kept.next.take();
        let end = draw(cx);
        let next = self.kept.next.replace(of_view);
        let waits = self.head_waits.take();
        self.head_waits = self.waiting(waits, next, cx);
        end
    }

    fn press_text(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        (self.kept.picks).press(event.position, event.modifiers.shift, event.click_count);
        cx.notify();
    }

    fn press_out(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == MouseButton::Left && self.kept.picks.clear() {
            cx.notify();
        }
    }

    /// `drawn`, its tree, as high as its place: scrolled in it as far as the parts that take what the others leave do not
    /// make room.
    fn filled(&self, drawn: AnyElement) -> AnyElement {
        div()
            .id("filled")
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .scroll_down()
            .track_scroll(&self.scroll)
            .child(drawn)
            .scrollbars()
            .handle(&self.scroll)
            .into_any_element()
    }

    /// The worktree it is of.
    fn worktree(&self) -> Option<WorktreeRef> {
        match &self.open.view_for {
            ViewFor::Worktree { machine, path } => Some(WorktreeRef {
                machine: machine.clone(),
                path: path.clone(),
            }),
            _ => None,
        }
    }

    /// What draws its tree, or a part of it, as it is now.
    pub(super) fn drawing(&self, window: &Window, cx: &Context<Self>) -> Option<Rc<Drawing>> {
        let tree = self.tree.as_ref()?;
        let (view, of, now) = (cx.weak_entity(), tree.clone(), self.now());
        let boards = (tree.nodes.iter().enumerate()).filter(|(_, node)| matches!(node.part, Part::Board { .. }));
        let columns = boards
            .filter_map(|(id, _)| Some((id, self.columns_of(tree, id)?)))
            .collect();
        let root = self.root.upgrade();
        let scale = (root.as_ref()).map_or(1., |root| chat_scale(root.read(cx).chat_text_size));
        self.kept.read_at(scale);
        Some(Rc::new(Drawing {
            tree: tree.clone(),
            state: self.state.clone(),
            kept: self.kept.clone(),
            key: format!("plugin-view-{}", self.instance).into(),
            plugin: self.key.plugin.clone(),
            in_detail: self.detail().is_some(),
            scale,
            root,
            act: Rc::new(move |act, cx: &mut App| {
                view.update(cx, |view, cx| view.act(&of, act, cx)).ok();
            }),
            now,
            offset: gasho_gpui::local_time::offset_seconds((now / 1000.) as i64),
            pressed: self.events.pressed(),
            away: self.away,
            slow: self.slow.clone(),
            holding: self.holding.as_ref().map(|holding| (holding.of.clone(), holding.ms)),
            focused: self.kept.focused(tree, window, cx),
            window_height: touch::room(window).height,
            columns,
            worktree: self.worktree(),
            on_screen: self.on_screen.clone(),
        }))
    }

    /// Over the tree left on the screen while its part is away: why, unless what it is in says so.
    fn away_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.away || !self.shows() {
            return None;
        }
        Some(match self.stopped.as_deref() {
            None if IN_CONVERSATION.contains(&self.open.slot.as_str()) => return None,
            None => self.waits_line(Some("wifi-off"), i18n::text(OFFLINE).into()),
            Some(why) if why == starting() => self.waits_line(None, starting()),
            Some(why) if why == old_daemon() => self.waits_line(Some("triangle-alert"), old_daemon()),
            Some(why) => self.trouble_line(why, cx),
        })
    }

    /// What is waited for, over a tree left on the screen: with `mark` where something is wrong.
    fn waits_line(&self, mark: Option<&'static str>, said: String) -> AnyElement {
        let color = if mark.is_some() { rgb(AMBER_400) } else { MUTED_FG() };
        let instance = self.instance.clone();
        div()
            .debug_selector(move || format!("{instance}-why"))
            .flex()
            .items_center()
            .gap(px(6.))
            .tw_text_xs()
            .text_color(color)
            .children(mark.map(|mark| icon(mark, 14., color)))
            .child(div().min_w_0().child(said))
            .into_any_element()
    }

    /// Why it could not be drawn, or what failed, with 「もう一度」 to have it drawn again.
    fn trouble_line(&self, why: &str, cx: &mut Context<Self>) -> AnyElement {
        let again = cx.weak_entity();
        // A view none of whose parts can draw has none to ask again: it is drawn as one can.
        let retry = self.parts.current().map(|_| {
            let stop = self.stops.stop("again", cx);
            let button = small_button(
                format!("{}-again", self.instance).into(),
                i18n::text("common-retry").into(),
                None,
                ButtonStyle::Secondary,
                true,
            );
            pressable(
                stop.drawn(button),
                &stop.focus,
                BUTTON_KEYS,
                Some(move |_: &mut Window, cx: &mut App| {
                    again.update(cx, |_, cx| cx.emit(Said::Again)).ok();
                }),
            )
        });
        // A part that starts is waited for: nothing went wrong.
        let color = if why == starting() { MUTED_FG() } else { rgb(RED_400) };
        let instance = self.instance.clone();
        div()
            .debug_selector(move || format!("{instance}-why"))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(div().min_w_0().tw_text_sm().text_color(color).child(why.to_owned()))
            .children(retry)
            .into_any_element()
    }
}

/// `line`, over or under a view that goes to the edges of its place, if it does (`edges`): in the margins of `room`.
fn beside_edges(edges: bool, room: Div, line: AnyElement) -> AnyElement {
    if edges {
        room.flex_none().px_4().child(line).into_any_element()
    } else {
        line
    }
}

/// Goes where `press` leads, or copies what it says to.
fn go(press: &Press, cx: &mut Context<PluginView>) {
    match press {
        Press::Open(target) => match target.url() {
            Some(url) => cx.open_url(url),
            None if target.leads() => cx.emit(Said::Go(target.clone())),
            None => {}
        },
        Press::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text.clone())),
        Press::Action(_) => {}
    }
}

/// The image of `entry`, for the window to free it.
fn loaded(entry: MediaEntry) -> Option<std::sync::Arc<gpui::RenderImage>> {
    match entry {
        MediaEntry::Loaded(image) => Some(image),
        _ => None,
    }
}

impl Render for PluginView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        self.kept.picks.forget_drawn();
        self.kept.moving.clear();
        self.kept.next.set(None);
        self.kept.placed.set(self.placed);
        let (fills, edges) = (self.fills(), self.edges());
        // A drag that ended over no column.
        if !cx.has_active_drag() {
            self.kept
                .carried
                .borrow_mut()
                .take_if(|carried| carried.by == By::Pointer);
        }
        self.follow_ctrl_enter(cx);
        self.follow_windows(window, cx);
        // Before the terminals that come with it, which the person types in from then on.
        self.focus_first(window, cx);
        self.follow_terminals(window, cx);
        // A key held down for a button is one typed, once a field has the keys.
        if self.holding.is_some() && (self.root.upgrade()).is_some_and(|root| root.read(cx).types_in_field(window, cx))
        {
            self.holding = None;
        }
        let lines_high = touch::room(window).height * 0.6;
        if self.tree.as_ref().is_some_and(|tree| tree.revision >= 2) {
            for field in self.fields.values() {
                (field.input).update(cx, |input, _| input.set_max_height(lines_high));
            }
        }
        self.kept.waits_until.set(None);
        #[cfg(test)]
        self.kept.made.set(0);
        let drawn = match (&self.tree, &self.trouble) {
            (Some(_), _) => self.drawing(window, cx).and_then(|drawing| drawing.root(cx)),
            (None, Some(_)) => None,
            (None, None) if self.is_added() => None,
            (None, None) => Some(
                div()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(i18n::text(LOADING))
                    .into_any_element(),
            ),
        };
        let trouble = self.trouble.clone().map(|why| self.trouble_line(&why, cx));
        let head = (!self.headed && self.header().is_some()).then(|| div().mb(px(4.)).child(Head::over(cx.entity())));
        let (height, kept, view) = (self.height.clone(), self.kept.clone(), cx.weak_entity());
        // Drawn from gpui's cache as high as it was: once more, when it is no longer.
        let measured = canvas(
            move |bounds, window, cx| {
                let now = Some(bounds.size.height);
                let grown = height.replace(now) != now;
                let settles = kept.settle();
                kept.width.set(Some(bounds.size.width));
                // Its times are all drawn by now, those of the rows made as they came into view too.
                window.defer(cx, move |_, cx| {
                    view.update(cx, |view, cx| {
                        view.wait_for_times(cx);
                        if grown {
                            cx.emit(Said::Resized);
                        }
                        if grown || settles {
                            cx.notify();
                        }
                    })
                    .ok();
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let drawn = drawn.map(|drawn| if fills { self.filled(drawn) } else { drawn });
        let whole = watch_pointer(div())
            .w_full()
            .text_color(FOREGROUND())
            .track_focus(&self.focus);
        whole.when(fills, |whole| whole.h_full()).child(
            div()
                .debug_selector({
                    let instance = self.instance.clone();
                    move || instance
                })
                .relative()
                .w_full()
                .when(fills, |b| b.h_full())
                .flex()
                .flex_col()
                .gap(px(8.))
                .on_mouse_down(MouseButton::Left, cx.listener(Self::press_text))
                .on_mouse_down_out(cx.listener(Self::press_out))
                .children(head)
                .children(self.away_line(cx).map(|why| beside_edges(edges, div().pt_4(), why)))
                .children(drawn)
                .children(trouble.map(|why| beside_edges(edges, div().pb_4(), why)))
                .child(self.kept.picks.over(self.scroll.clone()))
                .child(measured),
        )
    }
}

/// `view`, as wide as what it is in and as high as what it shows (or as its place, one that fills that:
/// [`PluginView::fills`]), drawn from gpui's cache until something in it changes: not in [`Root`](super::super::Root),
/// which would be drawn again with it ([`room`]).
pub(in crate::ui) fn fitted(view: &Entity<PluginView>, cx: &App) -> AnyElement {
    let of = view.read(cx);
    if of.fills() {
        return div()
            .relative()
            .size_full()
            .child(AnyView::from(view.clone()).cached(StyleRefinement::default().size_full()))
            .child(of.moving.clone())
            .into_any_element();
    }
    let shown = match of.height.get() {
        Some(height) => AnyView::from(view.clone())
            .cached(StyleRefinement::default().w_full().h(height).flex_none())
            .into_any_element(),
        None => view.clone().into_any_element(),
    };
    // What moves in it is drawn over it, and not by drawing it again.
    div()
        .relative()
        .w_full()
        .flex_none()
        .child(shown)
        .child(of.moving.clone())
        .into_any_element()
}

/// The room of `view` in [`Root`](super::super::Root)'s drawing, for the place to style as any element (`flex_1`,
/// `h`…): the views' layer draws the view there, over [`Root`](super::super::Root), scrolled in it.
pub(in crate::ui) fn room(view: &Entity<PluginView>, cx: &App) -> Canvas<()> {
    view.read(cx).room.hold()
}
