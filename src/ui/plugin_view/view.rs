// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! One view of a plugin open on the screen: its tree as last drawn, what the person did in it since (the tab shown, what
//! was typed), its fields and its focus. It draws itself from them and is told what comes of its part by the host
//! ([`super`]), which it tells what to send ([`Said`]).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gasho_gpui::plugin_tree::{FieldKind, NodeId, Part, Tree, ViewState};
use gasho_gpui::plugin_views::{Contributed, Events, Renders, Source, ViewKey, ViewOpen, ViewParts};
use gpui::{
    AnyElement, AnyView, App, Canvas, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, ScrollHandle,
    StyleRefinement, Subscription, Window, canvas, div, prelude::*, px,
};
use serde_json::{Map, Value};

use super::super::dialogs::PluginButtonAsk;
use super::super::icons::icon;
use super::super::input::{InputEvent, TextInput};
use super::super::parts::Spot;
use super::super::plugin_tree_view::{Act, ButtonStyle, Drawing, field_stop, small_button};
use super::super::tab_stops::{BUTTON_KEYS, Stops, pressable, reveal};
use super::super::theme::*;

/// What a view shows while its first tree is on its way.
const LOADING: &str = "読み込み中…";

/// Over the tree of a view whose working server is away.
const OFFLINE: &str = "working server がオフラインです。つながると、続きから使えます。";

/// What a view has its host do.
pub(super) enum Said {
    /// It has events to send ([`PluginView::events`]).
    Events,
    /// What it shows is higher or lower than it was, as laid out last.
    Resized,
    /// 「もう一度」, after its tree did not come.
    Again,
    /// A button with `confirm` was pressed: the person is asked first.
    Ask(PluginButtonAsk),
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

struct Field {
    input: Entity<TextInput>,
    /// Its text as its part has it: what is typed is said as the person leaves the field, once.
    told: String,
    _said: Subscription,
}

/// How a view is drawn in its room ([`room`]).
#[derive(Clone, Copy, Default)]
pub(super) struct Within {
    /// Around what it shows, and scrolled with it.
    pub(super) padding: f32,
    /// How many tab groups deep it is: Tab comes to it after what is in fewer ([`Root::tab_session`](super::super::Root)).
    pub(super) groups: usize,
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
    /// Whether the part that draws it was asked for it, and is to be told once it closes.
    pub(super) asked: bool,
    renders: Renders,
    pub(super) events: Events,
    pub(super) tree: Option<Tree>,
    /// The revision of the parts its tree is of; 0 before it has one.
    pub(super) revision: u32,
    /// The working server of its part is away, or is back and has not answered yet: the last tree stays, and nothing in
    /// it is pressed.
    pub(super) away: bool,
    /// How the session it is for was, as its part was last asked for it.
    pub(super) session: String,
    /// Why it could not be drawn (again), or what was done in it failed: under its tree, while it has one.
    pub(super) trouble: Option<String>,
    state: ViewState,
    /// Its text fields by their node ([`Tree::state_key`]), kept as its tree is drawn again: what is being typed, or
    /// converted by the IME, goes on.
    fields: HashMap<String, Field>,
    pub(super) stops: Stops,
    /// Around all it draws.
    pub(super) focus: FocusHandle,
    /// Where it was laid out in [`Root`](super::super::Root) last ([`room`]).
    pub(super) room: Spot,
    /// How it is drawn there, as its place has it.
    pub(super) within: Within,
    /// What scrolls it there, or in the bubble.
    pub(super) scroll: ScrollHandle,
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
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            key,
            instance,
            label,
            item,
            open,
            parts: ViewParts::new(Vec::new()),
            asked: false,
            renders: Renders::default(),
            events: Events::default(),
            tree: None,
            revision: 0,
            away: false,
            session: String::new(),
            trouble: None,
            state: ViewState::default(),
            fields: HashMap::new(),
            stops: Stops::default(),
            focus: cx.focus_handle(),
            room: Spot::default(),
            within: Within::default(),
            scroll: ScrollHandle::new(),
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

    /// Whether its part is told what changes of the app while it is open: one of the first parts is told as it is made
    /// alone.
    pub(super) fn told_later(&self) -> bool {
        self.revision != 1 && self.parts.current() != Some(&Source::App)
    }

    /// Whether it goes on as what it is for changes: one of the first parts is made anew.
    pub(super) fn goes_on(&self) -> bool {
        self.revision > 1 && self.parts.current() != Some(&Source::App)
    }

    /// The working server of the part that draws it is away for a while.
    pub(super) fn went_away(&mut self, cx: &mut Context<Self>) {
        self.away = true;
        self.parts = ViewParts::new(Vec::new());
        self.asked = false;
        self.renders.lost();
        self.events.interrupted();
        self.trouble = None;
        cx.notify();
    }

    /// `parts` draw it from now on; none of them, and why.
    pub(super) fn part_changed(&mut self, parts: ViewParts, why: Option<String>, cx: &mut Context<Self>) {
        self.parts = parts;
        self.asked = false;
        self.renders.lost();
        // Back, it is told what changed meanwhile once it has drawn itself.
        self.away &= matches!(self.parts.current(), Some(Source::Daemon(_)));
        if !self.away {
            self.events.lost();
        }
        self.trouble = why;
        cx.notify();
    }

    /// To be drawn (again): the number of the render to ask its part for, unless one is on its way.
    pub(super) fn ask(&mut self, narrow: bool, session: String) -> Option<u64> {
        let n = self.renders.ask()?;
        self.open.narrow = narrow;
        self.session = session;
        self.asked = true;
        Some(n)
    }

    /// The render `n` was answered. A tree takes the place of the one before; without one, that stays, with why under
    /// it.
    pub(super) fn tree_said(&mut self, n: u64, tree: Result<Value, String>, cx: &mut Context<Self>) -> Next {
        let Some(again) = self.renders.answered(n) else {
            return Next::Nothing;
        };
        self.away = false;
        match tree.and_then(|tree| Tree::from_json(&tree)) {
            Ok(tree) => {
                self.trouble = None;
                self.take_tree(tree, cx);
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
            Err(why) => self.trouble = Some(why),
        }
        cx.notify();
        if again { Next::Again } else { Next::Nothing }
    }

    /// The event `n` was answered: whether it was waited for.
    pub(super) fn event_said(&mut self, n: u64, cx: &mut Context<Self>) -> bool {
        cx.notify();
        self.events.answered(n)
    }

    pub(super) fn trouble(&mut self, why: String, cx: &mut Context<Self>) {
        self.trouble = Some(why);
        cx.notify();
    }

    pub(super) fn connection_lost(&mut self, cx: &mut Context<Self>) {
        self.renders.lost();
        self.events.lost();
        cx.notify();
    }

    /// Closes the list open in it (a select's, a menu's), which Esc closes before the view: whether one was. None of its
    /// parts opens one yet.
    pub(super) fn close_inner(&mut self, _: &mut Context<Self>) -> bool {
        false
    }

    /// Whether there is something in it to see, and not only a tree on its way.
    pub(super) fn shows(&self) -> bool {
        self.trouble.is_some() || self.tree.as_ref().is_some_and(|tree| !tree.is_empty())
    }

    /// Whether its tree has nothing in it: it leaves no room.
    pub(super) fn nothing(&self) -> bool {
        self.trouble.is_none() && self.tree.as_ref().is_some_and(Tree::is_empty)
    }

    /// Its text fields.
    pub(super) fn fields(&self) -> Vec<Entity<TextInput>> {
        self.fields.values().map(|field| field.input.clone()).collect()
    }

    /// Whether it, or a control in it, has the focus.
    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
            || self.stops.focused(window)
            || (self.fields.values()).any(|field| field.input.read(cx).focus_handle(cx).is_focused(window))
    }

    /// Whether a control of it has the focus and is no longer drawn.
    pub(super) fn holds_lost_focus(&self, window: &Window) -> bool {
        (self.stops.focused_stop(window)).is_some_and(|stop| !self.focus.contains(&stop.focus, window))
    }

    pub(super) fn reveal_focused(&self, window: &Window, cx: &App) {
        let field = (self.fields.iter())
            .find(|(_, field)| field.input.read(cx).focus_handle(cx).is_focused(window))
            .map(|(key, _)| self.stops.stop(field_stop(key), cx));
        if let Some(stop) = field.or_else(|| self.stops.focused_stop(window)) {
            reveal(stop.bounds(), [&self.scroll]);
        }
    }

    /// Its new tree, and its fields, each kept by its node.
    fn take_tree(&mut self, tree: Tree, cx: &mut Context<Self>) {
        let mut fields = HashMap::new();
        for (id, node) in tree.nodes.iter().enumerate() {
            let Part::Field { kind, placeholder, .. } = &node.part else {
                continue;
            };
            let key = tree.state_key(id);
            let field = self.fields.remove(&key).unwrap_or_else(|| {
                let text = self.state.text(&tree, id);
                let (multiline, placeholder) = (*kind == FieldKind::Multiline, placeholder.clone().unwrap_or_default());
                let input = cx.new(|cx| TextInput::new(multiline, &text, placeholder, cx).bare().pass_tab());
                let of = key.clone();
                let said = cx.subscribe(&input, move |view, input, event: &InputEvent, cx| {
                    let text = input.read(cx).text().to_owned();
                    view.field_said(&of, &text, event, cx);
                });
                Field {
                    input,
                    told: text,
                    _said: said,
                }
            });
            fields.insert(key, field);
        }
        self.fields = fields;
        if tree.is_empty() {
            // Not drawn, where nothing is to have no room: as high as it is, once something is in it.
            self.height.set(None);
        }
        self.tree = Some(tree);
    }

    fn field_said(&mut self, key: &str, text: &str, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(tree) = &self.tree else { return };
        let Some(id) = field_of(tree, key) else { return };
        self.state.type_text(tree, id, text);
        let form = form_of(tree, id).filter(|_| matches!(event, InputEvent::Submit) && !self.away);
        if let Some(form) = form {
            if let Some(event) = self.state.form_event(tree, form) {
                self.press(event, cx);
            }
        } else if matches!(event, InputEvent::Submit | InputEvent::Blur) {
            let event = self.state.change_event(tree, id);
            let told = (self.fields.get_mut(key)).map(|field| std::mem::replace(&mut field.told, text.to_owned()));
            if told.is_some_and(|told| told != text) {
                self.changed(event, cx);
            }
        }
    }

    /// A button, a row or a form: its event goes to the part, unless one pressed before is not answered yet.
    pub(super) fn press(&mut self, event: Value, cx: &mut Context<Self>) {
        if !self.away && self.events.press(event) {
            cx.emit(Said::Events);
        }
        cx.notify();
    }

    /// A field, a tab, a box or a select changed, with the event of its `on-change`, if it has one.
    fn changed(&mut self, event: Option<Value>, cx: &mut Context<Self>) {
        if let Some(event) = event {
            self.events.change(event);
            cx.emit(Said::Events);
        }
        cx.notify();
    }

    fn act(&mut self, act: Act, cx: &mut Context<Self>) {
        let Some(tree) = &self.tree else { return };
        match act {
            Act::Event(event) => self.press(event, cx),
            Act::Ask {
                text,
                label,
                danger,
                event,
            } => cx.emit(Said::Ask(PluginButtonAsk {
                instance: self.instance.clone(),
                text,
                label,
                danger,
                event,
            })),
            Act::Submit(id) => {
                if let Some(event) = self.state.form_event(tree, id) {
                    self.press(event, cx);
                }
            }
            Act::PickTab(id, tab) => {
                let event = self.state.pick_tab(tree, id, &tab);
                self.changed(event, cx);
            }
            Act::Toggle(id) => {
                self.state.toggle(tree, id);
                cx.notify();
            }
            Act::Check(id) => {
                let event = self.state.toggle_check(tree, id);
                self.changed(event, cx);
            }
            Act::Pick(id, value) => {
                let event = self.state.pick(tree, id, &value);
                self.changed(event, cx);
            }
            Act::Open(url) => {
                if url.starts_with("https://") {
                    cx.open_url(&url);
                }
            }
        }
    }

    /// Why it could not be drawn, or what failed, with 「もう一度」 to have it drawn again.
    fn trouble_line(&self, why: &str, cx: &mut Context<Self>) -> AnyElement {
        let again = cx.weak_entity();
        // A view none of whose parts can draw has none to ask again: it is drawn as one can.
        let retry = self.parts.current().map(|_| {
            let stop = self.stops.stop("again", cx);
            let button = small_button(
                format!("{}-again", self.instance).into(),
                "もう一度".into(),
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
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .min_w_0()
                    .tw_text_sm()
                    .text_color(rgb(RED_400))
                    .child(why.to_owned()),
            )
            .children(retry)
            .into_any_element()
    }
}

/// Over a tree left on the screen while its working server is away.
fn offline() -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(rgb(AMBER_400))
        .child(icon("wifi-off", 14., rgb(AMBER_400)))
        .child(div().min_w_0().child(OFFLINE))
        .into_any_element()
}

/// The field kept by `key` ([`Tree::state_key`]).
fn field_of(tree: &Tree, key: &str) -> Option<NodeId> {
    (0..tree.nodes.len()).find(|&at| matches!(tree.nodes[at].part, Part::Field { .. }) && tree.state_key(at) == key)
}

/// The form the field `id` is in.
fn form_of(tree: &Tree, id: NodeId) -> Option<NodeId> {
    (0..tree.nodes.len()).find(|&at| matches!(tree.nodes[at].part, Part::Form { .. }) && tree.under(at).contains(&id))
}

impl Render for PluginView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let now = gasho_gpui::usage::now_ms();
        let drawn = match (&self.tree, &self.trouble) {
            (Some(tree), _) => {
                let view = cx.weak_entity();
                let inputs = (self.fields.iter())
                    .map(|(key, field)| (key.clone(), field.input.clone()))
                    .collect();
                Drawing {
                    tree,
                    state: &self.state,
                    inputs: &inputs,
                    key: format!("plugin-view-{}", self.instance).into(),
                    act: Rc::new(move |act, _: &mut Window, cx: &mut App| {
                        view.update(cx, |view, cx| view.act(act, cx)).ok();
                    }),
                    now,
                    offset: gasho_gpui::local_time::offset_seconds((now / 1000.) as i64),
                    stops: &self.stops,
                    drawn: RefCell::default(),
                    busy: self.away || self.events.pressing(),
                    cx,
                }
                .root()
            }
            (None, Some(_)) => None,
            (None, None) => Some(
                div()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(LOADING)
                    .into_any_element(),
            ),
        };
        let trouble = self.trouble.clone().map(|why| self.trouble_line(&why, cx));
        let (height, view) = (self.height.clone(), cx.weak_entity());
        // Drawn from gpui's cache as high as it was: once more, when it is no longer.
        let measured = canvas(
            move |bounds, window, cx| {
                let now = Some(bounds.size.height);
                if height.replace(now) != now {
                    window.defer(cx, move |_, cx| {
                        view.update(cx, |_, cx| {
                            cx.emit(Said::Resized);
                            cx.notify();
                        })
                        .ok();
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        div().w_full().text_color(FOREGROUND()).track_focus(&self.focus).child(
            div()
                .debug_selector({
                    let instance = self.instance.clone();
                    move || instance
                })
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children((self.away && self.shows()).then(offline))
                .children(drawn)
                .children(trouble)
                .child(measured),
        )
    }
}

/// `view`, as wide as what it is in and as high as what it shows, drawn from gpui's cache until something in it changes:
/// not in [`Root`](super::super::Root), which would be drawn again with it ([`room`]).
pub(in crate::ui) fn fitted(view: &Entity<PluginView>, cx: &App) -> AnyElement {
    match view.read(cx).height.get() {
        Some(height) => AnyView::from(view.clone())
            .cached(StyleRefinement::default().w_full().h(height).flex_none())
            .into_any_element(),
        None => div().w_full().flex_none().child(view.clone()).into_any_element(),
    }
}

/// The room of `view` in [`Root`](super::super::Root)'s drawing, for the place to style as any element (`flex_1`,
/// `h`…): the views' layer draws the view there, over [`Root`](super::super::Root), scrolled in it.
pub(in crate::ui) fn room(view: &Entity<PluginView>, cx: &App) -> Canvas<()> {
    view.read(cx).room.hold()
}
