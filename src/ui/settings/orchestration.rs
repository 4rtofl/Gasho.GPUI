// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › オーケストレーション (the trial feature orchestration, 4rtofl/Gasho.Epic#1736, Gasho Canary's alone): the
//! roles in columns, each with the model that takes it now and at which effort level, and opened, its candidates, with
//! the orchestrator over them; then what each model is good at. Each change is sent at once (`orchestration.set`, the whole of what is set) and shown so at once;
//! one that was not kept stays as it was made, with why, to be sent again or dropped.

use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gasho_gpui::i18n::{self, plain};
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, MachineInfo, QWEN, agent_name, result_lost};
use gasho_gpui::trial::orchestration::orchestrates;
use gasho_gpui::trial::orchestration::settings::{
    self as kept, Candidate, Commander, Defaults, Known, LEVELS, MAX_CANDIDATES, MAX_NOTE, MAX_ROLE_NAME, MAX_ROLES,
    MAX_TAG, MAX_TAGS, ModelRef, RECOMMENDED, Role, Standing,
};
use gpui::{
    AnyElement, App, Context, CursorStyle, Div, Entity, Focusable, FontWeight, MouseButton, MouseDownEvent, Pixels,
    Point, SharedString, Stateful, Subscription, Svg, Window, div, prelude::*, px,
};

use super::super::accounts::{primary_button, small_button};
use super::super::anim::{GroupHoverExt, HoverColors, HoverColorsExt, Hovered};
use super::super::icons::icon;
use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::select::{OnPick, Select, SelectOption};
use super::super::session_tabs::mark_of;
use super::super::sortable::{Mode, Sorter, moved};
use super::super::tab_stops::{BUTTON_KEYS, Stop, act, focusable, pressable};
use super::super::theme::*;
use super::super::{Live, Root, Screen, tooltip, touch};
use super::items::step_button;
use super::{
    Category, PRIORITY, Page, Settings, SettingsView, agent_effort, card, headed, heading_button, modal, notes,
};

mod limits;

/// The width of the column of the names…
const NAME: f32 = 192.;
/// …of that of the effort levels, which the candidates' are in too…
const EFFORT: f32 = 112.;
/// …and of what a row ends with: its chevron, or the button that takes a candidate out.
const END: f32 = 28.;
/// A section narrower than this has no room for the columns: what takes a role is under its name.
const COLUMNS: f32 = 560.;
/// How far in the text of a small field is: a level shown without its field stays where it is in it.
const FIELD_PAD: f32 = 7.;

/// Where a change was made, and why it was not kept is said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Roles,
    /// In a role: said there while it is open and not removed, else as [`Place::Roles`].
    Role(String),
    Limits,
    Models,
}

/// The form of a role of one's own.
struct NewRole {
    name: Entity<TextInput>,
    first: Option<ModelRef>,
    error: Option<SharedString>,
    _heard: Subscription,
}

/// What a model is good at, being written.
struct Editing {
    of: ModelRef,
    tags: Entity<TextInput>,
    note: Entity<TextInput>,
    error: Option<SharedString>,
    _heard: [Subscription; 2],
}

/// Where the category is, and what was changed in it and is not kept yet.
pub(in crate::ui) struct Orchestration {
    /// What is set with the changes gasho-hub has not told of yet, or did not keep.
    draft: Option<kept::Settings>,
    /// The last sent, while it waits for its answer: it has all of those before it.
    pending: Option<(String, gpui::Task<()>)>,
    pub(super) error: Option<SharedString>,
    place: Place,
    /// The role shown open.
    open: Option<String>,
    /// The candidates of the role open, dragged into another order.
    sort: Sorter<()>,
    new_role: Option<NewRole>,
    editing: Option<Editing>,
    /// 「初期設定に戻す」 was pressed, and asks.
    asking: bool,
    /// 「その他のモデル」 is open.
    other_models: bool,
    /// The control the keys are on.
    focused: Option<SharedString>,
}

impl Default for Orchestration {
    fn default() -> Self {
        Self {
            draft: None,
            pending: None,
            error: None,
            place: Place::Roles,
            open: None,
            sort: Sorter::new(Mode::List).over(PRIORITY),
            new_role: None,
            editing: None,
            asking: false,
            other_models: false,
            focused: None,
        }
    }
}

fn not_kept(why: &str) -> SharedString {
    i18n::text_with("orchestration-not-kept", [("why", why.into())]).into()
}

impl Orchestration {
    /// What is set, as the screen shows it, of gasho-hub's `told`.
    fn shown<'a>(&'a self, told: &'a kept::Settings) -> &'a kept::Settings {
        self.draft.as_ref().unwrap_or(told)
    }

    /// Why what shows is not what gasho-hub keeps, unless it came to be so after all.
    fn unkept(&self, told: &kept::Settings) -> Option<&SharedString> {
        self.error
            .as_ref()
            .filter(|_| self.draft.as_ref().is_some_and(|draft| draft != told))
    }

    /// Takes the answer to `id`, if it is the last change's.
    pub(super) fn answered(&mut self, id: &str, refused: Option<&str>) -> bool {
        if self.pending.take_if(|(pending, _)| pending.as_str() == id).is_none() {
            return false;
        }
        match refused {
            Some(why) => self.error = Some(not_kept(why)),
            // gasho-hub told every client before it answered.
            None => self.draft = None,
        }
        true
    }

    pub(super) fn connection_lost(&mut self) {
        if self.pending.take().is_some() {
            self.error = Some(not_kept(&result_lost()));
        }
    }

    /// Before the settings are drawn: the candidate dragged follows the pointer again, and the one the keys are on shows
    /// what changes it.
    pub(super) fn sorting_frame(&mut self, focused: Option<SharedString>, window: &mut Window, cx: &App) {
        self.focused = focused;
        if self.sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        self.sort.drawing();
    }

    /// The settings are not drawn: a candidate dragged is let go where it was.
    pub(super) fn not_drawn(&mut self) {
        self.sort.cancel();
    }

    /// The fields shown.
    pub(in crate::ui) fn fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        let new_role = self.new_role.iter().map(|new| &new.name);
        new_role.chain(self.editing.iter().flat_map(|editing| [&editing.tags, &editing.note]))
    }
}

/// What gasho-hub keeps and what is built in, or what is to be updated for it to be set.
fn set_and_built_in(live: &Live) -> Result<(&kept::Settings, &Defaults), Cow<'static, str>> {
    let told = live.machines.server.as_ref().and_then(|s| s.orchestration.as_deref());
    Ok((
        told.ok_or_else(|| i18n::text("orchestration-old-hub"))?,
        kept::defaults(&live.machines.list).ok_or_else(|| i18n::text("orchestration-old-daemon"))?,
    ))
}

/// What the category's row says it is set to.
pub(in crate::ui) fn summary(live: &Live) -> String {
    match set_and_built_in(live) {
        Ok((told, defaults)) => {
            let changed = i18n::text(if told.is_empty() {
                "orchestration-value-built-in"
            } else {
                "orchestration-value-changed"
            });
            i18n::text_with(
                "orchestration-value",
                [
                    ("count", plain(told.roles_over(defaults).len())),
                    ("changed", changed.into()),
                ],
            )
        }
        Err(_) => i18n::text("orchestration-needs-update").into(),
    }
}

impl Root {
    /// Makes `change` to what is set, shows it so, and sends it.
    fn change_orchestration(
        &mut self,
        place: Place,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut kept::Settings, &Defaults),
    ) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Ok((told, defaults)) = set_and_built_in(live) else {
            return;
        };
        self.settings.update(cx, |view, cx| {
            let state = &mut view.page.orchestration;
            let mut next = state.shown(told).clone();
            change(&mut next, defaults);
            let message = ClientToHub::OrchestrationSet {
                request_id: request_id.clone(),
                settings: next.clone(),
            };
            state.draft = Some(next);
            state.place = place;
            state.error = None;
            state.pending = None;
            match live.send(&message) {
                Ok(()) => {
                    let timeout = SettingsView::wait(request_id.clone(), cx);
                    state.pending = Some((request_id, timeout));
                }
                Err(e) => state.error = Some(not_kept(&e.to_string())),
            }
            cx.notify();
        });
    }

    /// `change` of what the category keeps, which only the settings show.
    fn update_orchestration<T>(&self, cx: &mut App, change: impl FnOnce(&mut Orchestration) -> T) -> T {
        self.update_settings(cx, |settings| change(&mut settings.orchestration))
    }

    /// Sends what was not kept again.
    fn retry_orchestration(&mut self, cx: &mut Context<Self>) {
        let place = self.settings_page(cx).orchestration.place.clone();
        self.change_orchestration(place, cx, |_, _| {});
    }

    /// Goes back to what gasho-hub keeps.
    fn discard_orchestration(&mut self, cx: &mut Context<Self>) {
        self.update_orchestration(cx, |state| {
            (state.draft, state.pending, state.error) = (None, None, None);
        });
    }

    fn ask_orchestration_reset(&mut self, asking: bool, cx: &mut Context<Self>) {
        self.update_orchestration(cx, |state| state.asking = asking);
    }

    fn reset_orchestration(&mut self, cx: &mut Context<Self>) {
        self.update_orchestration(cx, |state| (state.asking, state.editing) = (false, None));
        // A field that was open may have had the keys.
        cx.notify();
        self.change_orchestration(Place::Roles, cx, |set, _| *set = kept::Settings::default());
    }

    fn set_commander(&mut self, commander: Option<Commander>, cx: &mut Context<Self>) {
        self.change_orchestration(Place::Roles, cx, |set, defaults| set.set_commander(defaults, commander));
    }

    fn toggle_role(&mut self, name: &str, cx: &mut Context<Self>) {
        self.update_orchestration(cx, |state| {
            state.open = (state.open.as_deref() != Some(name)).then(|| name.to_owned());
        });
    }

    fn set_role_effort(&mut self, role: &str, effort: &str, cx: &mut Context<Self>) {
        self.change_orchestration(Place::Role(role.to_owned()), cx, |set, _| set.set_effort(role, effort));
    }

    /// Makes `change` to who takes `role`.
    fn change_candidates(&mut self, role: &str, cx: &mut Context<Self>, change: impl FnOnce(&mut Vec<Candidate>)) {
        self.change_orchestration(Place::Role(role.to_owned()), cx, |set, defaults| {
            let shown = set.roles_over(defaults).into_iter().find(|r| r.name == role);
            if let Some(Role { mut candidates, .. }) = shown {
                change(&mut candidates);
                set.set_candidates(defaults, role, candidates);
            }
        });
    }

    /// Puts the candidates of `role` in the order of their `keys`.
    fn order_candidates(&mut self, role: &str, keys: &[String], cx: &mut Context<Self>) {
        self.change_candidates(role, cx, |candidates| {
            candidates.sort_by_key(|c| keys.iter().position(|key| *key == c.of.key()));
        });
    }

    fn forget_role(&mut self, role: &str, cx: &mut Context<Self>) {
        self.change_orchestration(Place::Role(role.to_owned()), cx, |set, _| set.forget_role(role));
    }

    /// Opens the form of a role of one's own, or closes it.
    fn show_new_role(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let new_role = on.then(|| {
            let name = cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("orchestration-role-new-name"), cx)
                    .field()
                    .pass_tab()
                    .max_len(MAX_ROLE_NAME)
            });
            window.focus(&name.focus_handle(cx), cx);
            let heard = cx.subscribe(&name, |this, _, event, cx| match event {
                InputEvent::Submit => this.add_role(cx),
                InputEvent::Edited => this.update_orchestration(cx, |state| {
                    if let Some(new) = &mut state.new_role {
                        new.error = None;
                    }
                }),
                _ => {}
            });
            NewRole {
                name,
                first: None,
                error: None,
                _heard: heard,
            }
        });
        self.change_settings(cx, |settings| settings.orchestration.new_role = new_role);
        cx.notify();
    }

    /// Adds the role of the form, and opens it.
    fn add_role(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Ok((told, defaults)) = set_and_built_in(live) else {
            return;
        };
        let state = &self.settings_page(cx).orchestration;
        let set = state.shown(told);
        let (there, full) = (set.roles_over(defaults), set.roles.len() >= MAX_ROLES);
        let Some(new) = &state.new_role else { return };
        let name = new.name.read(cx).text().trim().to_owned();
        let error = if name.is_empty() {
            Some(i18n::text("orchestration-role-no-name").into())
        } else if there.iter().any(|role| role.name == name) {
            Some(i18n::text_with("orchestration-role-there", [("name", name.as_str().into())]).into())
        } else if new.first.is_none() {
            Some(i18n::text("orchestration-role-pick-model").into())
        } else if full {
            Some(i18n::text_with("orchestration-role-too-many", [("max", plain(MAX_ROLES))]).into())
        } else {
            None
        };
        let first = new.first.clone().filter(|_| error.is_none());
        let Some(first) = first else {
            return self.update_orchestration(cx, |state| {
                if let Some(new) = &mut state.new_role {
                    new.error = error;
                }
            });
        };
        self.update_orchestration(cx, |state| {
            state.new_role = None;
            state.open = Some(name.clone());
        });
        // The field of its name had the keys.
        cx.notify();
        self.change_orchestration(Place::Role(name.clone()), cx, |set, _| set.add_role(&name, first));
    }

    /// Opens the fields of what `of` is good at.
    fn edit_model(&mut self, of: &ModelRef, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Ok((told, defaults)) = set_and_built_in(live) else {
            return;
        };
        let profile = self.settings_page(cx).orchestration.shown(told).profile(defaults, of);
        let (tags, note) = profile.map_or_else(Default::default, |p| (i18n::listed(&p.tags), p.note.clone()));
        let mut field = |wraps: bool, text: &str, placeholder: &'static str, max: Option<usize>| {
            let field = cx.new(|cx| {
                let field = TextInput::new(wraps, text, Placeholder::Text(placeholder), cx)
                    .field()
                    .pass_tab();
                match max {
                    Some(max) => field.max_len(max),
                    None => field,
                }
            });
            let heard = cx.subscribe(&field, |this, _, event, cx| match event {
                InputEvent::Submit => this.save_model(cx),
                InputEvent::Edited => this.update_orchestration(cx, |state| {
                    if let Some(editing) = &mut state.editing {
                        editing.error = None;
                    }
                }),
                _ => {}
            });
            (field, heard)
        };
        let (tags, tags_heard) = field(false, &tags, "orchestration-tags-example", None);
        let (note, note_heard) = field(true, &note, "orchestration-note-example", Some(MAX_NOTE));
        window.focus(&tags.focus_handle(cx), cx);
        let editing = Editing {
            of: of.clone(),
            tags,
            note,
            error: None,
            _heard: [tags_heard, note_heard],
        };
        self.change_settings(cx, |settings| settings.orchestration.editing = Some(editing));
        cx.notify();
    }

    fn close_model(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| settings.orchestration.editing = None);
        // The field that had the keys goes with it.
        cx.notify();
    }

    fn save_model(&mut self, cx: &mut Context<Self>) {
        let Some(editing) = &self.settings_page(cx).orchestration.editing else {
            return;
        };
        let of = editing.of.clone();
        let tags = kept::split_tags(editing.tags.read(cx).text());
        // Its field wraps it, and gasho-hub keeps one line.
        let note = editing.note.read(cx).text().split_whitespace().collect::<Vec<_>>();
        let note = note.join(" ");
        let error = if tags.len() > MAX_TAGS {
            Some(i18n::text_with("orchestration-tags-too-many", [("max", plain(MAX_TAGS))]).into())
        } else if tags.iter().any(|tag| tag.encode_utf16().count() > MAX_TAG) {
            Some(i18n::text_with("orchestration-tag-too-long", [("max", plain(MAX_TAG))]).into())
        } else {
            None
        };
        if error.is_some() {
            return self.update_orchestration(cx, |state| {
                if let Some(editing) = &mut state.editing {
                    editing.error = error;
                }
            });
        }
        self.close_model(cx);
        self.change_orchestration(Place::Models, cx, |set, defaults| {
            set.set_profile(defaults, &of, tags, note)
        });
    }

    fn forget_model(&mut self, of: &ModelRef, cx: &mut Context<Self>) {
        self.close_model(cx);
        self.change_orchestration(Place::Models, cx, |set, _| set.forget_profile(of));
    }

    /// Esc, while the category is shown: closes the question, or a form that is open (the one with the keys before the
    /// other), and what opened it has the keys again. Whether there was one.
    pub(super) fn escape_orchestration(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.settings_page(cx).category() != Some(Category::Orchestration) {
            return false;
        }
        let new_role = self.settings_page(cx).orchestration.new_role.as_ref();
        let naming = new_role.is_some_and(|new| new.name.read(cx).focus_handle(cx).is_focused(window));
        let opener = self.change_settings(cx, |settings| {
            let state = &mut settings.orchestration;
            if std::mem::take(&mut state.asking) {
                Some("orchestration-reset".to_owned())
            } else if let Some(editing) = state.editing.take_if(|_| !naming) {
                Some(format!("orchestration-edit-{}", editing.of.key()))
            } else {
                (state.new_role.take()).map(|_| "orchestration-new-role".to_owned())
            }
        });
        let Some(opener) = opener else { return false };
        let opener = self.settings_page(cx).stops.get(opener, cx);
        window.focus(&opener, cx);
        cx.notify();
        true
    }

    fn toggle_other_models(&mut self, cx: &mut Context<Self>) {
        self.update_orchestration(cx, |state| state.other_models = !state.other_models);
    }

    /// The pointer moved to `at`, the button held: the candidate dragged follows it.
    pub(in crate::ui) fn drag_candidate(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.change_settings(cx, |settings| settings.orchestration.sort.pointer(at)) {
            self.update_orchestration(cx, |_| ());
        }
    }

    /// The button was let go: the candidate goes where it was dragged to.
    pub(in crate::ui) fn release_candidate(&mut self, cx: &mut Context<Self>) {
        let (dropped, open) = self.change_settings(cx, |settings| {
            let state = &mut settings.orchestration;
            let dropped = state.sort.release();
            state.sort.clicked();
            (dropped, state.open.clone())
        });
        let Some(dropped) = dropped else { return };
        if let Some(role) = open.filter(|_| dropped.order != dropped.before) {
            self.order_candidates(&role, &dropped.order, cx);
        }
        self.update_orchestration(cx, |_| ());
    }

    /// Esc while a candidate is dragged: the order goes back. Whether one was.
    pub(in crate::ui) fn cancel_candidate_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.change_settings(cx, |settings| settings.orchestration.sort.cancel());
        if cancelled {
            self.update_orchestration(cx, |_| ());
        }
        cancelled
    }
}

/// What the cards are drawn from.
struct Drawn<'a> {
    settings: &'a Settings,
    /// What is set, with the changes not kept yet.
    set: &'a kept::Settings,
    defaults: &'a Defaults,
    machines: &'a [MachineInfo],
    /// The models work can be given to.
    known: Vec<Known>,
    unkept: Option<&'a SharedString>,
    /// There is room for the columns.
    wide: bool,
    cx: &'a Context<'a, Root>,
}

impl Drawn<'_> {
    fn name(&self, of: &ModelRef) -> String {
        kept::name(&self.known, of)
    }

    /// Why `of` cannot be used; none where it can, or where that is not known yet ([`Self::unread`]).
    fn why(&self, of: &ModelRef) -> Option<String> {
        kept::standing(self.machines, of).why(of)
    }

    /// It is not known yet whether `of` can be used.
    fn unread(&self, of: &ModelRef) -> bool {
        kept::standing(self.machines, of) == Standing::Unread
    }

    /// The control `id`, which the category scrolls into view as the keys come to it: where it is drawn is kept by one
    /// of those below, or by [`Stop::drawn`].
    fn stop(&self, id: impl Into<SharedString>) -> Stop {
        self.settings.stops.stop_in(id, &self.settings.scroll, self.cx)
    }

    /// `control`, which the keys come to as `id`.
    fn focusable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        id: &'static str,
        control: E,
    ) -> AnyElement {
        let stop = self.stop(id);
        focusable(stop.drawn(control), &stop.focus)
    }

    /// `around`, as large as the control `id` it is for.
    fn place(&self, id: impl Into<SharedString>, around: Div) -> Stateful<Div> {
        let id = id.into();
        let stop = self.stop(id.clone());
        stop.drawn(around.id(SharedString::from(format!("{id}-place"))))
    }

    /// `input`, which has a focus of its own.
    fn field(&self, id: &'static str, input: &Entity<TextInput>) -> Stateful<Div> {
        self.stop(id)
            .around(div().id(id))
            .debug_selector(move || id.into())
            .flex()
            .flex_col()
            .min_w_0()
            .child(input.clone())
    }

    /// A section of the category, the 「i」 beside its title saying what it is `about`; both are ids of texts.
    fn section(
        &self,
        key: &str,
        (glyph, title): (&'static str, &'static str),
        about: &'static str,
        action: Option<AnyElement>,
        notes: Option<Div>,
    ) -> Div {
        // The 「i」 keeps where it is itself.
        self.stop(format!("info-tip-settings-{key}"));
        let title = (Some(glyph), i18n::text(title).into());
        headed(
            key.to_owned(),
            title,
            Some(i18n::text(about).into()),
            action,
            notes,
            self.settings,
            self.cx,
        )
    }

    /// A button of a card, as those of the headings'; `label` and `title` are ids of texts.
    fn button(
        &self,
        id: String,
        glyph: &'static str,
        label: Option<&'static str>,
        title: Option<&'static str>,
        secondary: bool,
        act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Stateful<Div> {
        let id = SharedString::from(id);
        let button = heading_button(
            id.clone(),
            glyph,
            label.map(|label| i18n::text(label).into()),
            title.map(|title| i18n::text(title).into()),
            secondary,
            act,
            id.to_string(),
            self.settings,
            self.cx,
        );
        self.place(id.clone(), div().flex_none())
            .debug_selector(move || id.to_string())
            .child(button)
    }

    /// A field to pick one of `options` in.
    fn select(
        &self,
        id: impl Into<SharedString>,
        options: Vec<SelectOption>,
        selected: usize,
        pick: impl Fn(&mut Root, usize, &mut Context<Root>) + 'static,
    ) -> Select {
        let id = id.into();
        let listener = self.cx.listener(move |root, &i: &usize, _, cx| pick(root, i, cx));
        let pick = Rc::new(move |i: usize, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick;
        let focus = self.settings.stops.get(id.clone(), self.cx);
        Select::new(id, focus, options, Some(selected), Some(pick))
    }

    /// Why what shows is not kept, where the last change was made, and what to do about it.
    fn unkept_at(&self, place: &Place) -> Option<Div> {
        let state = &self.settings.orchestration;
        // One of one's own that was removed has no row to say it in.
        let open = |role: &String| {
            state.open.as_ref() == Some(role) && self.set.roles_over(self.defaults).iter().any(|r| r.name == *role)
        };
        let at = match &state.place {
            Place::Role(role) if !open(role) => &Place::Roles,
            at => at,
        };
        let why = self.unkept.filter(|_| at == place)?;
        Some(
            notice()
                .debug_selector(|| "orchestration-unkept".into())
                .child(div().text_color(DESTRUCTIVE()).child(why.clone()))
                .child(
                    div()
                        .text_color(MUTED_FG())
                        .child(i18n::text("orchestration-not-saved-yet")),
                )
                .child(
                    choices()
                        .child(
                            self.focusable(
                                "orchestration-discard",
                                small_button("orchestration-discard", i18n::text("orchestration-discard"), None, true)
                                    .debug_selector(|| "orchestration-discard".into())
                                    .on_click(self.cx.listener(|this, _, _, cx| this.discard_orchestration(cx))),
                            ),
                        )
                        .child(
                            self.focusable(
                                "orchestration-retry",
                                primary_button(
                                    "orchestration-retry",
                                    i18n::text("orchestration-save-again"),
                                    None,
                                    true,
                                )
                                .debug_selector(|| "orchestration-retry".into())
                                .on_click(self.cx.listener(|this, _, _, cx| this.retry_orchestration(cx))),
                            ),
                        ),
                ),
        )
    }
}

/// What is said or asked over what it is of, with its buttons.
fn notice() -> Div {
    div()
        .p_3()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(px(RADIUS_LG))
        .bg(SURFACE_RAISED())
        .tw_text_xs()
}

/// The buttons of a [`notice`], at its right.
fn choices() -> Div {
    div().mt_1().flex().justify_end().gap_2()
}

/// The cards of the category.
pub(in crate::ui) fn cards(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    let (live, settings) = (page.live, page.settings);
    let (told, defaults) = match set_and_built_in(live) {
        Ok(set) => set,
        Err(update) => {
            return vec![card(
                "orchestration-update".to_owned(),
                i18n::text("orchestration-needs-update").into(),
                None,
                None,
                notes([div().tw_text_xs().text_color(MUTED_FG()).child(update)]),
                None,
                settings,
                cx,
            )];
        }
    };
    let drawn = Drawn {
        settings,
        set: settings.orchestration.shown(told),
        defaults,
        machines: &live.machines.list,
        known: kept::known(&live.machines.list),
        unkept: settings.orchestration.unkept(told),
        wide: modal::section_width(page) >= COLUMNS,
        cx,
    };
    (std::iter::once(roles_card(&drawn)))
        .chain(limits::card(&drawn))
        .chain([models_card(&drawn)])
        .collect()
}

/// The line between two parts of a card, from where their text begins to where it ends.
fn line() -> Div {
    div().mx_4().h(px(1.)).bg(border())
}

/// The rows of a card, with a line between them: 8 in from its sides, so that the corners of one lit under the pointer
/// follow the card's.
fn rows(rows: impl IntoIterator<Item = Div>) -> Div {
    div()
        .flex()
        .flex_col()
        .children(rows.into_iter().enumerate().map(|(i, row)| {
            div()
                .flex()
                .flex_col()
                .when(i > 0, |b| b.child(line()))
                .child(row.mx_2())
        }))
}

/// What is under the rows of a card.
fn foot(child: Div) -> Div {
    div()
        .flex()
        .flex_col()
        .child(line())
        .child(div().flex().flex_col().px_4().py_3().child(child))
}

/// A row in the columns: `name`, the `model` beside it (under it where there is no room), `effort` and what it ends with.
fn columns(
    name: impl IntoElement,
    model: Option<Div>,
    effort: impl IntoElement,
    end: Option<impl IntoElement>,
    wide: bool,
) -> Div {
    let first = div()
        .flex_1()
        .min_w_0()
        .flex()
        .when_else(wide, |b| b.items_center().gap_4(), |b| b.flex_col().gap_1())
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .when(wide, |b| b.flex_none().w(px(NAME)))
                .child(name),
        )
        .children(model.map(|model| div().flex().min_w_0().when(wide, |b| b.flex_1()).child(model)));
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .child(first)
        .child(div().flex_none().w(px(EFFORT)).px(px(FIELD_PAD)).child(effort))
        .child(div().flex_none().w(px(END)).flex().justify_center().children(end))
}

/// `body` beside its `label`, which is in the column of the names and in the middle of the `height` of the body's first
/// line; under it where there is no room.
fn labelled(label: Div, height: f32, body: Div, wide: bool) -> Div {
    div()
        .flex()
        .px_2()
        .when_else(wide, |b| b.gap_4(), |b| b.flex_col().gap_1())
        .child(label.when(wide, |b| b.flex_none().w(px(NAME)).h(px(height)).flex().items_center()))
        .child(body.min_w_0().when(wide, |b| b.flex_1()))
}

/// The label of a field.
fn field_label(text: impl Into<SharedString>) -> Div {
    div().tw_text_xs().text_color(MUTED_FG()).child(text.into())
}

/// What the columns have, over the roles.
fn columns_head(wide: bool) -> Div {
    let (name, model) = if wide {
        ("orchestration-role", Some("orchestration-role-model"))
    } else {
        ("orchestration-role-and-model", None)
    };
    columns(
        i18n::text(name),
        model.map(|model| div().child(i18n::text(model))),
        "Effort",
        None::<Div>,
        wide,
    )
    .h(px(32.))
    .tw_text_xs()
    .text_color(MUTED_FG())
}

fn roles_card(drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let reset = (!drawn.set.is_empty()).then(|| {
        drawn
            .button(
                "orchestration-reset".to_owned(),
                "rotate-ccw",
                Some("orchestration-reset"),
                None,
                true,
                Some(act(cx, |this, _, cx| this.ask_orchestration_reset(true, cx))),
            )
            .into_any_element()
    });
    let asked = (state.asking && !drawn.set.is_empty()).then(|| {
        notice().child(i18n::text("orchestration-reset-ask")).child(
            choices()
                .child(
                    drawn.focusable(
                        "orchestration-reset-dismiss",
                        small_button(
                            "orchestration-reset-dismiss",
                            i18n::text("common-stop-doing"),
                            None,
                            true,
                        )
                        .debug_selector(|| "orchestration-reset-dismiss".into())
                        .on_click(cx.listener(|this, _, _, cx| this.ask_orchestration_reset(false, cx))),
                    ),
                )
                .child(
                    drawn.focusable(
                        "orchestration-reset-confirm",
                        primary_button(
                            "orchestration-reset-confirm",
                            i18n::text("orchestration-reset-confirm"),
                            None,
                            true,
                        )
                        .debug_selector(|| "orchestration-reset-confirm".into())
                        .on_click(cx.listener(|this, _, _, cx| this.reset_orchestration(cx))),
                    ),
                ),
        )
    });
    let roles = drawn.set.roles_over(drawn.defaults);
    let notes = notes(asked.into_iter().chain(drawn.unkept_at(&Place::Roles)));
    drawn
        .section(
            "orchestration-roles",
            ("workflow", "orchestration-roles"),
            "orchestration-roles-about",
            reset,
            notes,
        )
        .child(commander_row(drawn).mx_2())
        .child(line())
        .child(columns_head(drawn.wide).mx_2())
        .child(rows(roles.iter().map(|role| role_row(role, drawn))))
        .child(foot(new_role(drawn)))
}

/// The agents, in the order their models are listed.
const AGENTS: [&str; 4] = [CLAUDE, CODEX, ANTIGRAVITY, QWEN];

/// The model `commander` starts with, "" for its agent's default, and what it is called.
fn commanding(commander: &Commander, known: &[Known]) -> (ModelRef, String) {
    let of = ModelRef {
        agent: commander.agent.clone(),
        account: commander.account.clone(),
        model: commander.model.clone().unwrap_or_default(),
    };
    let name = match commander.model {
        Some(_) => kept::name(known, &of),
        None => i18n::text("orchestration-own-model").into(),
    };
    (of, name)
}

/// What none set is called: by the orchestrator built in, where there is one.
pub(super) fn no_commander(defaults: &Defaults, known: &[Known]) -> Cow<'static, str> {
    match &defaults.commander {
        Some(built_in) => {
            let (_, name) = commanding(built_in, known);
            i18n::text_with("composer-model-default-on", [("model", name.into())]).into()
        }
        None => i18n::text("orchestration-commander-none"),
    }
}

/// 「司令塔」 over the roles: the model the launch form picks as orchestration is switched on.
fn commander_row(drawn: &Drawn) -> Div {
    let mut picks: Vec<Option<Commander>> = vec![None];
    let mut options = vec![SelectOption::new(no_commander(drawn.defaults, &drawn.known))];
    for agent in AGENTS.into_iter().filter(|agent| orchestrates(agent)) {
        let of_agent: Vec<&Known> = drawn.known.iter().filter(|k| k.of.agent == agent).collect();
        if of_agent.is_empty() {
            continue;
        }
        let own = Commander {
            agent: agent.to_owned(),
            account: None,
            model: None,
        };
        // An API connection runs its own model alone: it is picked by its account.
        let models = of_agent.iter().map(|k| Commander {
            agent: agent.to_owned(),
            account: k.of.account.clone(),
            model: k.of.account.is_none().then(|| k.of.model.clone()),
        });
        options.push(SelectOption::new(model_of(
            agent,
            &i18n::text("orchestration-own-model"),
        )));
        options.extend(of_agent.iter().map(|k| SelectOption::new(full_name(&k.of, &k.name))));
        picks.push(Some(own.clone()));
        picks.extend(models.map(Some));
    }
    let selected = picks.iter().position(|pick| *pick == drawn.set.commander);
    // One that cannot be used now is shown as it is set, with why.
    let selected = selected.unwrap_or_else(|| {
        if let Some(set) = &drawn.set.commander {
            let (of, name) = commanding(set, &drawn.known);
            options.push(SelectOption::new(full_name(&of, &name)));
        }
        picks.push(drawn.set.commander.clone());
        picks.len() - 1
    });
    let commander = drawn.set.commander.as_ref().or(drawn.defaults.commander.as_ref());
    let why = commander.and_then(|commander| {
        let (of, _) = commanding(commander, &drawn.known);
        let standing = kept::standing(drawn.machines, &of);
        // Its agent's default model has no name to be listed by.
        (standing.why(&of)).filter(|_| commander.model.is_some() || standing != Standing::NotListed)
    });
    let field = drawn
        .select("orchestration-commander", options, selected, move |root, i, cx| {
            root.set_commander(picks[i].clone(), cx)
        })
        .small();
    labelled(
        div()
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .child(i18n::text("orchestration-commander")),
        28.,
        div()
            .flex()
            .flex_col()
            .gap_1()
            .tw_text_xs()
            .child(
                drawn
                    .place("orchestration-commander", div().w(px(260.)).max_w_full())
                    .child(field),
            )
            .children(why.map(|why| div().debug_selector(|| "orchestration-commander-why".into()).child(why)))
            .child(
                div()
                    .text_color(MUTED_FG())
                    .child(i18n::text("orchestration-commander-about")),
            ),
        drawn.wide,
    )
    .pt_1()
    .pb_3()
}

/// A model with its agent, as a list of those of every agent has it.
fn full_name(of: &ModelRef, name: &str) -> String {
    match of.account {
        Some(_) => i18n::text_with(
            "orchestration-model-of-api",
            [("agent", agent_name(&of.agent).into()), ("model", name.into())],
        ),
        None => model_of(&of.agent, name),
    }
}

fn model_of(agent: &str, name: &str) -> String {
    i18n::text_with(
        "orchestration-model-of",
        [("agent", agent_name(agent).into()), ("model", name.into())],
    )
}

/// Why it is not known yet whether `of` can be used.
fn unread_about(of: &ModelRef) -> String {
    i18n::text_with("orchestration-unread", [("agent", agent_name(&of.agent).into())])
}

/// An effort level's name, 「推奨」 among them.
fn effort_name(effort: &str) -> Cow<'_, str> {
    if effort == RECOMMENDED {
        i18n::text("orchestration-effort-recommended")
    } else {
        agent_effort(effort).0
    }
}

/// What `role` worked on at `effort` says it is: for 「推奨」, the level it is recommended for.
pub(super) fn role_effort(role: &Role, effort: &str) -> String {
    let Some(recommended) = role.recommended.as_ref().filter(|_| effort == RECOMMENDED) else {
        return effort_name(effort).into();
    };
    let usual = effort_name(&recommended.effort);
    match recommended.hard.as_deref().map(effort_name) {
        None => usual.into(),
        Some(hard) => i18n::text_with(
            "orchestration-effort-range",
            [("usual", usual.into()), ("hard", hard.into())],
        ),
    }
}

/// What `effort` does for `role`.
fn effort_about(role: &Role, effort: &str) -> String {
    if effort != RECOMMENDED {
        return i18n::text("orchestration-effort-fixed-about").into();
    }
    let Some(recommended) = &role.recommended else {
        return i18n::text("orchestration-effort-about").into();
    };
    let usual = effort_name(&recommended.effort);
    match recommended.hard.as_deref().map(effort_name) {
        None => i18n::text_with("orchestration-effort-usual-about", [("usual", usual.into())]),
        Some(hard) => i18n::text_with(
            "orchestration-effort-range-about",
            [("usual", usual.into()), ("hard", hard.into())],
        ),
    }
}

/// An effort level in its column: one that was `set` says so, and is brighter than one left to the orchestrator.
fn level(name: String, set: Option<String>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .whitespace_nowrap()
        .tw_text_xs()
        .text_color(if set.is_some() { FOREGROUND() } else { MUTED_FG() })
        .child(name)
        .children(set.map(|id| word(i18n::text("orchestration-effort-fixed")).debug_selector(move || id)))
}

/// A row that is pressed to open it, lit under the pointer.
fn opens(row: Div, id: String) -> Hovered<Stateful<Div>> {
    row.id(SharedString::from(id.clone()))
        .debug_selector(move || id)
        .min_h(px(40.))
        .py_2()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .hover_colors(HoverColors::default().bg(alpha(SURFACE_HOVER(), 0x00), alpha(SURFACE_HOVER(), 0x80)))
}

fn chevron(open: bool) -> Svg {
    icon(if open { "chevron-down" } else { "chevron-right" }, 16., MUTED_FG())
}

/// A role: the model that takes it now and its effort level; open, all there is to change of it.
fn role_row(role: &Role, drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let open = state.open.as_ref() == Some(&role.name);
    let id = format!("orchestration-role-{}", role.name);
    let badge = match (role.built_in, role.changed) {
        (false, _) => Some(i18n::text("orchestration-role-own")),
        (true, true) => Some(i18n::text("orchestration-role-changed")),
        (true, false) => None,
    };
    let takes = role.candidates.iter().find(|c| drawn.why(&c.of).is_none());
    // One can have a level of its own.
    let effort = takes.and_then(|c| c.effort.as_deref()).unwrap_or(&role.effort);
    let name_id = format!("orchestration-role-name-{}", role.name);
    let name = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .debug_selector(move || name_id)
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(role.name.clone()),
        )
        .children(badge.map(word));
    let (effort_id, set_id) = (
        format!("orchestration-role-effort-{}-{effort}", role.name),
        format!("orchestration-role-effort-set-{}", role.name),
    );
    let effort = level(role_effort(role, effort), (effort != RECOMMENDED).then_some(set_id))
        .id(SharedString::from(effort_id.clone()))
        .debug_selector(move || effort_id)
        .tooltip(tooltip::text(effort_about(role, effort)));
    let row = columns(
        name,
        Some(taking(role, takes, drawn)),
        effort,
        Some(chevron(open)),
        drawn.wide,
    );
    let stop = drawn.stop(id.clone());
    let name = role.name.clone();
    let toggle = act(cx, move |this, _, cx| this.toggle_role(&name, cx));
    let head = pressable(stop.drawn(opens(row, id)), &stop.focus, BUTTON_KEYS, Some(toggle));
    div()
        .flex()
        .flex_col()
        .child(head)
        .when(open, |b| b.child(open_role(role, drawn)))
}

/// A quiet word beside a name.
fn word(word: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .whitespace_nowrap()
        .tw_text_xs()
        .text_color(SUBTLE_FG())
        .child(word.into())
}

/// Who `takes` `role` now, the first of its candidates that can be used, and how many others it has. That there is none
/// is all that warns: with another to take it, a role goes on, and why those before it do not is said as the pointer
/// rests on it, and where they are listed.
fn taking(role: &Role, takes: Option<&Candidate>, drawn: &Drawn) -> Div {
    let Some(Candidate { of, .. }) = takes else {
        let id = format!("orchestration-none-{}", role.name);
        return div()
            .debug_selector(move || id)
            .min_w_0()
            // As high as a model's name.
            .h(px(20.))
            .flex()
            .items_center()
            .gap_2()
            .tw_text_xs()
            .text_color(rgb(AMBER_400))
            .child(icon("triangle-alert", 16., rgb(AMBER_400)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(i18n::text("orchestration-role-no-model")),
            );
    };
    let passed = (role.candidates.iter()).map_while(|c| {
        let why = drawn.why(&c.of)?;
        Some(i18n::text_with(
            "orchestration-passed",
            [("model", drawn.name(&c.of).into()), ("why", why.into())],
        ))
    });
    let said: Vec<String> = passed.chain(drawn.unread(of).then(|| unread_about(of))).collect();
    let id = format!("orchestration-takes-{}-{}", role.name, of.key());
    let others = role.candidates.len() - 1;
    div().min_w_0().flex().child(
        div()
            .id(SharedString::from(id.clone()))
            .debug_selector(move || id)
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .when(!said.is_empty(), |b| b.tooltip(tooltip::text(said.join("\n"))))
            .children(mark_of(&of.agent, 16.))
            .child(div().min_w_0().truncate().tw_text_sm().child(drawn.name(of)))
            .children(
                (others > 0).then(|| word(i18n::text_with("orchestration-role-others", [("count", plain(others))]))),
            ),
    )
}

/// The options of an effort level: `first` of them, then the levels in `levels` and the one `set`, with the place of the
/// one set.
fn effort_options(
    first: Vec<(Option<&str>, String)>,
    levels: Option<&[String]>,
    set: Option<&str>,
) -> (Vec<Option<String>>, Vec<SelectOption>, usize) {
    let offered = LEVELS
        .into_iter()
        .filter(|&level| set == Some(level) || levels.is_none_or(|levels| levels.iter().any(|l| l == level)))
        .map(|level| (Some(level), effort_name(level).into_owned()));
    let (ids, options): (Vec<_>, Vec<_>) = (first.into_iter().chain(offered))
        .map(|(id, name)| (id.map(str::to_owned), SelectOption::new(name)))
        .unzip();
    let selected = ids.iter().position(|id| id.as_deref() == set).unwrap_or(0);
    (ids, options, selected)
}

/// A role open, under its name.
fn open_role(role: &Role, drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let recommended = match &role.recommended {
        Some(_) => i18n::text_with(
            "orchestration-effort-recommended-of",
            [("levels", role_effort(role, RECOMMENDED).into())],
        ),
        None => effort_name(RECOMMENDED).into(),
    };
    let (ids, options, selected) = effort_options(vec![(Some(RECOMMENDED), recommended)], None, Some(&role.effort));
    let name = role.name.clone();
    let field = drawn
        .select("orchestration-effort", options, selected, move |root, i, cx| {
            root.set_role_effort(&name, ids[i].as_deref().unwrap_or(RECOMMENDED), cx)
        })
        .small();
    let effort = labelled(
        field_label("Effort"),
        28.,
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(drawn.place("orchestration-effort", div().w(px(192.))).child(field))
            .child(field_label(effort_about(role, &role.effort))),
        drawn.wide,
    );

    let full = role.candidates.len() >= MAX_CANDIDATES;
    let addable: Vec<&Known> = (drawn.known.iter())
        .filter(|known| !full && role.candidates.iter().all(|c| c.of != known.of))
        .collect();
    let add = (!addable.is_empty()).then(|| {
        let options = std::iter::once(SelectOption::new(i18n::text("orchestration-candidate-add")).disabled())
            .chain(addable.iter().map(|k| SelectOption::new(full_name(&k.of, &k.name))))
            .collect();
        let models: Vec<ModelRef> = addable.iter().map(|k| k.of.clone()).collect();
        let name = role.name.clone();
        let around = div().w(px(260.)).max_w_full();
        drawn.place("orchestration-add-model", around).child(
            drawn
                .select("orchestration-add-model", options, 0, move |root, i, cx| {
                    let Some(of) = i.checked_sub(1).and_then(|i| models.get(i)).cloned() else {
                        return;
                    };
                    root.change_candidates(&name, cx, |candidates| candidates.push(Candidate { of, effort: None }));
                })
                .small(),
        )
    });
    let forget = role.changed.then(|| {
        let name = role.name.clone();
        let (glyph, label) = if role.built_in {
            ("rotate-ccw", "orchestration-role-reset")
        } else {
            ("trash-2", "orchestration-role-delete")
        };
        drawn.button(
            "orchestration-forget-role".to_owned(),
            glyph,
            Some(label),
            None,
            false,
            Some(act(cx, move |this, _, cx| this.forget_role(&name, cx))),
        )
    });

    let sort = &state.sort;
    sort.scroll_in(&drawn.settings.scroll);
    // While one is dragged, in the order it would be dropped in.
    let shown: Vec<&Candidate> = match sort.order(&()) {
        Some(order) => (order.iter())
            .filter_map(|key| role.candidates.iter().find(|c| c.of.key() == *key))
            .collect(),
        None => role.candidates.iter().collect(),
    };
    let keys: Vec<String> = role.candidates.iter().map(|c| c.of.key()).collect();
    let generation = {
        let mut hasher = DefaultHasher::new();
        (&role.name, shown.iter().map(|c| c.of.key()).collect::<Vec<_>>()).hash(&mut hasher);
        hasher.finish()
    };
    let list = shown.iter().enumerate().map(|(i, candidate)| {
        let row = candidate_row(role, candidate, i, &keys, drawn);
        sort.item((), candidate.of.key(), generation, row)
    });
    let unkept = drawn.unkept_at(&Place::Role(role.name.clone()));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .pt_1()
        .pb_3()
        .children(unkept.map(|unkept| unkept.mx_2()))
        .child(effort)
        .child(div().flex().flex_col().children(list))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .px_2()
                .children(add)
                .children(forget),
        )
}

/// A candidate of the role open, the `i`th shown; `keys` are those of all of them, in the order set. At rest it says who
/// it is, why it cannot be used and an effort level of its own; what changes it shows while the pointer is over it or the
/// keys are in it, and always by touch, which has no pointer to rest.
fn candidate_row(
    role: &Role,
    candidate: &Candidate,
    i: usize,
    keys: &[String],
    drawn: &Drawn,
) -> Hovered<Stateful<Div>> {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let of = &candidate.of;
    let key = of.key();
    let at = keys.iter().position(|k| *k == key).unwrap_or(i);
    let why = drawn.why(of);
    let takes = role.candidates.iter().find(|c| drawn.why(&c.of).is_none()) == Some(candidate);
    let lifted = state.sort.lifted(&(), &key);
    let id = |part: &str| format!("orchestration-{part}-{key}");
    let row_id = id("candidate");
    let group = SharedString::from(row_id.clone());
    let controls = ["candidate-effort", "up", "down", "remove"];
    let focused = (state.focused.as_ref()).is_some_and(|focused| controls.iter().any(|part| *focused == id(part)));
    let shown = touch::on() || focused;
    let reveal = |control: Div| {
        if shown {
            return control.into_any_element();
        }
        let control = control.opacity(0.).group_hover_now(group.clone(), |b| b.opacity(1.));
        control.into_any_element()
    };

    let known = drawn.known.iter().find(|k| k.of == *of);
    let efforts = known.and_then(|k| k.efforts.as_deref());
    let field = if efforts.is_some_and(<[String]>::is_empty) && candidate.effort.is_none() {
        div()
            .h_full()
            .flex()
            .items_center()
            .px(px(FIELD_PAD))
            .child(word(i18n::text("settings-no-effort")))
            .into_any_element()
    } else {
        let first = vec![
            (None, i18n::text("orchestration-effort-as-role").into()),
            (Some(RECOMMENDED), effort_name(RECOMMENDED).into()),
        ];
        let (ids, options, selected) = effort_options(first, efforts, candidate.effort.as_deref());
        let (role, of) = (role.name.clone(), of.clone());
        let field = drawn
            .select(id("candidate-effort"), options, selected, move |root, i, cx| {
                root.change_candidates(&role, cx, |candidates| {
                    if let Some(candidate) = candidates.iter_mut().find(|c| c.of == of) {
                        candidate.effort.clone_from(&ids[i]);
                    }
                });
            })
            .small();
        drawn
            .place(id("candidate-effort"), div().w_full())
            .child(field)
            .into_any_element()
    };
    // Its own level shows also at rest, where its field has it.
    let own = candidate.effort.as_deref().filter(|_| !shown).map(|effort| {
        let set = (effort != RECOMMENDED).then(|| id("candidate-effort-set"));
        level(effort_name(effort).into(), set)
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .px(px(FIELD_PAD))
            .group_hover_now(group.clone(), |b| b.opacity(0.))
    });
    let effort = div()
        .relative()
        .flex_none()
        .w(px(EFFORT))
        .h(px(28.))
        .children(own)
        // Its field takes the press, and does not lift the row.
        .child(reveal(
            div()
                .size_full()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(field),
        ));

    let step = |part: &str, glyph: &'static str, title: &'static str, to: Option<usize>| {
        let step = to.map(|to| {
            let (role, keys) = (role.name.clone(), moved(keys, at, to));
            act(cx, move |this, _, cx| this.order_candidates(&role, &keys, cx))
        });
        let button = step_button(id(part), glyph, i18n::text(title).into(), step, drawn.settings, cx);
        drawn.place(id(part), div().flex_none()).child(button)
    };
    let steps_id = id(if shown { "controls-shown" } else { "controls" });
    let steps = reveal(
        div()
            .debug_selector(move || steps_id)
            .flex_none()
            .flex()
            .child(step("up", "chevron-up", "settings-move-up", at.checked_sub(1)))
            .child(step(
                "down",
                "chevron-down",
                "settings-move-down",
                (at + 1 < keys.len()).then_some(at + 1),
            )),
    );
    // A role is taken by someone: its last candidate stays.
    let remove = (keys.len() > 1).then(|| {
        let (role, of) = (role.name.clone(), of.clone());
        act(cx, move |this, _, cx| {
            this.change_candidates(&role, cx, |candidates| candidates.retain(|c| c.of != of))
        })
    });
    let remove = step_button(
        id("remove"),
        "x",
        i18n::text("orchestration-candidate-remove").into(),
        remove,
        drawn.settings,
        cx,
    );
    let remove = drawn.place(id("remove"), div()).child(remove);
    let remove = reveal(div().flex_none().child(remove));

    let name = div()
        .min_w_0()
        .truncate()
        .tw_text_sm()
        .text_color(if takes { FOREGROUND() } else { MUTED_FG() })
        .child(drawn.name(of));
    let (note_id, note, about) = match &why {
        Some(why) => (id("why"), why.clone(), Some(why.clone())),
        None if drawn.unread(of) => {
            let note = i18n::text("orchestration-unread-short").into();
            (id("unread"), note, Some(unread_about(of)))
        }
        None => (id("agent"), agent_label(of), None),
    };
    let note = div()
        .id(SharedString::from(note_id.clone()))
        .debug_selector(move || note_id)
        .flex_1()
        .min_w_0()
        // A narrow row has less room beside its effort than most reasons take.
        .when(drawn.wide, |b| b.truncate())
        .tw_text_xs()
        .text_color(if why.is_some() { MUTED_FG() } else { SUBTLE_FG() })
        .when_some(about, |b, about| b.tooltip(tooltip::text(about)))
        .child(note);

    let (pressed, order) = (key.clone(), keys.to_vec());
    let row = div()
        .id(group.clone())
        .debug_selector(move || row_id)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded(px(RADIUS_LG))
        .when(lifted, |b| {
            b.shadow(with_ring(TwShadow::Lg.layers(), 1., alpha(0xffffff, 0x1a)))
        })
        // Pressed anywhere but on its controls, which take the press, it is dragged.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                if !window.default_prevented() {
                    this.update_orchestration(cx, |state| {
                        let sort = &mut state.sort;
                        sort.press((), &pressed, order.clone(), 0, event.position);
                    });
                }
            }),
        )
        .child(
            div()
                .flex_none()
                .cursor(CursorStyle::OpenHand)
                .child(icon("grip-vertical", 16., SUBTLE_FG())),
        )
        .child(
            div()
                .flex_none()
                .w(px(16.))
                .tw_text_xs()
                .tabular_nums()
                .text_color(SUBTLE_FG())
                .child(format!("{}", i + 1)),
        )
        .children(mark_of(&of.agent, 16.).map(|mark| mark.when(why.is_some(), |m| m.opacity(0.4))));
    let row = if drawn.wide {
        row.child(name.flex_none().max_w(px(208.)))
            .child(note)
            .child(steps)
            .child(effort)
            .child(remove)
    } else {
        let line = || div().flex().items_center().gap_2();
        row.child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(line().child(name.flex_1()).child(steps).child(remove))
                .child(line().items_start().gap_0().child(note).child(effort)),
        )
    };
    let (rest, over) = if lifted {
        (rgb(SURFACE()), rgb(SURFACE()))
    } else {
        (alpha(SURFACE_HOVER(), 0x00), alpha(SURFACE_HOVER(), 0x80))
    };
    row.hover_colors(HoverColors::default().bg(rest, over))
        .hover_group(group)
}

/// Whose model it is, beside its name.
pub(in crate::ui) fn agent_label(of: &ModelRef) -> String {
    match of.account {
        Some(_) => i18n::text_with("orchestration-api-of", [("agent", agent_name(&of.agent).into())]),
        None => agent_name(&of.agent).to_owned(),
    }
}

/// 「役割を足す」 under the roles, or its form.
fn new_role(drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    let Some(new) = &drawn.settings.orchestration.new_role else {
        return div().flex().child(drawn.button(
            "orchestration-new-role".to_owned(),
            "plus",
            Some("orchestration-role-new"),
            None,
            true,
            Some(act(cx, |this, window, cx| this.show_new_role(true, window, cx))),
        ));
    };
    let options = std::iter::once(SelectOption::new(i18n::text("orchestration-role-new-model")).disabled())
        .chain(drawn.known.iter().map(|k| SelectOption::new(full_name(&k.of, &k.name))))
        .collect();
    let models: Vec<ModelRef> = drawn.known.iter().map(|k| k.of.clone()).collect();
    let selected = models.iter().position(|of| Some(of) == new.first.as_ref());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    drawn
                        .field("orchestration-new-role-name", &new.name)
                        .flex_1()
                        .flex_basis(px(180.)),
                )
                .child(
                    drawn
                        .place("orchestration-new-role-model", div().w(px(240.)).max_w_full())
                        .child(drawn.select(
                            "orchestration-new-role-model",
                            options,
                            selected.map_or(0, |at| at + 1),
                            move |root, i, cx| {
                                let first = i.checked_sub(1).and_then(|i| models.get(i)).cloned();
                                root.update_orchestration(cx, |state| {
                                    if let Some(new) = &mut state.new_role {
                                        new.first = first;
                                    }
                                });
                            },
                        )),
                )
                .child(drawn.button(
                    "orchestration-new-role-add".to_owned(),
                    "plus",
                    Some("orchestration-role-new-add"),
                    None,
                    true,
                    Some(act(cx, |this, _, cx| this.add_role(cx))),
                ))
                .child(drawn.button(
                    "orchestration-new-role-dismiss".to_owned(),
                    "x",
                    None,
                    Some("common-stop-doing"),
                    false,
                    Some(act(cx, |this, window, cx| this.show_new_role(false, window, cx))),
                )),
        )
        .children(super::error(new.error.as_ref()))
}

/// What each model is good at: of the main models, of those written of and of those usable that take a role; the rest are
/// folded in 「その他のモデル」.
fn models_card(drawn: &Drawn) -> Div {
    let state = &drawn.settings.orchestration;
    // Those that can be used, then those that cannot.
    let unlisted = (drawn.set.models.iter().chain(&drawn.defaults.models))
        .map(|p| &p.of)
        .filter(|of| drawn.known.iter().all(|k| k.of != **of));
    let mut models: Vec<&ModelRef> = Vec::new();
    for of in drawn.known.iter().map(|k| &k.of).chain(unlisted) {
        if !models.contains(&of) {
            models.push(of);
        }
    }
    let set = |of: &ModelRef| drawn.set.models.iter().any(|p| p.of == *of);
    let others = kept::others(drawn.machines);
    let roles = drawn.set.roles_over(drawn.defaults);
    let takes_role = |of: &ModelRef| roles.iter().flat_map(|role| &role.candidates).any(|c| c.of == *of);
    let (folded, main): (Vec<&ModelRef>, Vec<&ModelRef>) = (models.into_iter())
        .partition(|of| !set(of) && (drawn.why(of).is_some() || others.contains(*of) && !takes_role(of)));
    let head = (!folded.is_empty()).then(|| other_models_row(folded.len(), drawn));
    // What is being written of one stays in sight, whatever folds it meanwhile.
    let editing = state.editing.as_ref().map(|editing| &editing.of);
    let shown = (folded.into_iter()).filter(|of| state.other_models || Some(*of) == editing);
    let row = |of: &ModelRef| model_row(of, set(of), drawn);
    let notes = notes(drawn.unkept_at(&Place::Models));
    drawn
        .section(
            "orchestration-models",
            ("tag", "orchestration-models"),
            "orchestration-models-about",
            None,
            notes,
        )
        .child(rows(main.into_iter().map(row).chain(head).chain(shown.map(row))).pb_2())
}

/// 「その他のモデル」, pressed to show the `count` models it has under it.
fn other_models_row(count: usize, drawn: &Drawn) -> Div {
    let id = "orchestration-other-models";
    let label = div()
        .debug_selector(move || format!("{id}-{count}"))
        .flex_1()
        .min_w_0()
        .truncate()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(i18n::text_with(
            "orchestration-models-others",
            [("count", plain(count))],
        ));
    let row = div().flex().items_center().gap_2().px_2().child(label).child(
        div()
            .flex_none()
            .w(px(END))
            .flex()
            .justify_center()
            .child(chevron(drawn.settings.orchestration.other_models)),
    );
    let stop = drawn.stop(id);
    let toggle = act(drawn.cx, |this, _, cx| this.toggle_other_models(cx));
    let row = stop.drawn(opens(row, id.to_owned()));
    div()
        .flex()
        .flex_col()
        .child(pressable(row, &stop.focus, BUTTON_KEYS, Some(toggle)))
}

/// A model with what it is good at in a line; open, its fields. `set`: it is not as it is built in.
fn model_row(of: &ModelRef, set: bool, drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    let key = of.key();
    let editing = (drawn.settings.orchestration.editing.as_ref()).filter(|editing| editing.of == *of);
    let open = editing.is_some();
    let why = drawn.why(of);
    let usable = why.is_none();
    let (tags, note) =
        (drawn.set.profile(drawn.defaults, of)).map_or((&[][..], ""), |p| (p.tags.as_slice(), p.note.as_str()));
    let (line, color) = match why {
        Some(why) => (why, SUBTLE_FG()),
        // Its fields say it.
        None if open => (String::new(), SUBTLE_FG()),
        None if !note.is_empty() => (note.to_owned(), MUTED_FG()),
        None if !tags.is_empty() => (i18n::listed(tags), MUTED_FG()),
        None => (i18n::text("orchestration-models-none").into(), SUBTLE_FG()),
    };
    let name = div()
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .children(mark_of(&of.agent, 16.).map(|mark| mark.when(!usable, |m| m.opacity(0.4))))
        .child(
            div()
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .text_color(if usable { FOREGROUND() } else { MUTED_FG() })
                .child(drawn.name(of)),
        );
    let why_id = format!("orchestration-model-why-{key}");
    let line = div()
        .when(!usable, |b| b.debug_selector(move || why_id))
        .min_w_0()
        .truncate()
        .tw_text_xs()
        .text_color(color)
        .child(line);
    let wide = drawn.wide;
    let first = div()
        .flex_1()
        .min_w_0()
        .flex()
        .when_else(wide, |b| b.items_center().gap_4(), |b| b.flex_col())
        .child(name.when(wide, |b| b.flex_none().w(px(NAME))))
        .child(line.when_else(wide, |b| b.flex_1(), |b| b.pl_6()));
    let row = div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .child(first)
        .children(of.account.is_some().then(|| word(i18n::text("accounts-api"))))
        .children(set.then(|| word(i18n::text("orchestration-role-changed"))))
        .child(
            div()
                .flex_none()
                .w(px(END))
                .flex()
                .justify_center()
                .child(chevron(open)),
        );
    let id = format!("orchestration-edit-{key}");
    let stop = drawn.stop(id.clone());
    let of = of.clone();
    let toggle = act(cx, move |this, window, cx| {
        if open {
            this.close_model(cx)
        } else {
            this.edit_model(&of, window, cx)
        }
    });
    let head = pressable(stop.drawn(opens(row, id)), &stop.focus, BUTTON_KEYS, Some(toggle));
    let row_id = format!("orchestration-model-{key}");
    div()
        .debug_selector(move || row_id)
        .flex()
        .flex_col()
        .child(head)
        .children(editing.map(|editing| model_fields(editing, set, drawn)))
}

fn model_fields(editing: &Editing, set: bool, drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    let field = |label: &'static str, id: &'static str, input: &Entity<TextInput>| {
        let input = div().flex().flex_col().child(drawn.field(id, input));
        labelled(field_label(i18n::text(label)), 34., input, drawn.wide)
    };
    let unread = drawn.unread(&editing.of).then(|| unread_about(&editing.of));
    let of = editing.of.clone();
    let built_in = drawn.defaults.models.iter().any(|p| p.of == of);
    let forget = i18n::text(if built_in {
        "orchestration-model-reset"
    } else {
        "orchestration-model-clear"
    });
    div()
        .flex()
        .flex_col()
        .gap_3()
        .pt_1()
        .pb_3()
        .child(field("orchestration-tags", "orchestration-model-tags", &editing.tags))
        .child(field("orchestration-note", "orchestration-model-note", &editing.note))
        .children(unread.map(|unread| field_label(unread).px_2()))
        .children(super::error(editing.error.as_ref()).map(|error| error.px_2()))
        .child(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .px_2()
                .when(set, |b| {
                    b.child(
                        drawn.focusable(
                            "orchestration-model-forget",
                            small_button("orchestration-model-forget", forget, None, true)
                                .debug_selector(|| "orchestration-model-forget".into())
                                .on_click(cx.listener(move |this, _, _, cx| this.forget_model(&of, cx))),
                        ),
                    )
                })
                .child(
                    drawn.focusable(
                        "orchestration-model-dismiss",
                        small_button(
                            "orchestration-model-dismiss",
                            i18n::text("common-stop-doing"),
                            None,
                            true,
                        )
                        .debug_selector(|| "orchestration-model-dismiss".into())
                        .on_click(cx.listener(|this, _, _, cx| this.close_model(cx))),
                    ),
                )
                .child(
                    drawn.focusable(
                        "orchestration-model-save",
                        primary_button("orchestration-model-save", i18n::text("common-save"), None, true)
                            .debug_selector(|| "orchestration-model-save".into())
                            .on_click(cx.listener(|this, _, _, cx| this.save_model(cx))),
                    ),
                ),
        )
}
