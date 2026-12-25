// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › オーケストレーション (the trial feature orchestration, 4rtofl/Gasho.Epic#1736, Gasho Canary's alone): who takes
//! each role first, folded to its first candidates and its effort level, with the orchestrator over them, then what each
//! model is good at. Each change is sent at once (`orchestration.set`, the whole of what is set) and shown so at once;
//! one that was not kept stays as it was made, with why, to be sent again or dropped.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, MachineInfo, QWEN, RESULT_LOST, agent_name};
use gasho_gpui::trial::orchestration::settings::{
    self as kept, Candidate, Commander, Defaults, Known, LEVELS, MAX_CANDIDATES, MAX_NOTE, MAX_ROLE_NAME, MAX_ROLES,
    MAX_TAG, MAX_TAGS, ModelRef, RECOMMENDED, Role, Standing,
};
use gpui::{
    AnyElement, App, Context, CursorStyle, Div, Entity, Focusable, FontWeight, MouseButton, MouseDownEvent, Pixels,
    Point, SharedString, Stateful, Subscription, Window, div, prelude::*, px,
};

use super::super::accounts::{primary_button, small_button};
use super::super::icons::icon;
use super::super::input::{InputEvent, TextInput};
use super::super::select::{OnPick, Select, SelectOption};
use super::super::session_tabs::mark_of;
use super::super::sortable::{Mode, Sorter, moved};
use super::super::tab_stops::{BUTTON_KEYS, act, focusable, pressable};
use super::super::theme::*;
use super::super::tooltip;
use super::super::{Live, Root, Screen};
use super::items::step_button;
use super::{Page, SETTINGS_TIMEOUT, Settings, agent_effort, card, headed, heading_button, notes};

const ROLES: &str = "役割を受け持つモデル";
const ROLES_ABOUT: &str = "司令塔が任せる作業の役割です。上の候補から順に、最初に使えるモデルが受け持ちます。";
const MODELS: &str = "モデルの特徴";
const MODELS_ABOUT: &str = "司令塔が、作業を任せるモデルを選ぶときに読みます。";
const COMMANDER: &str = "司令塔";
const COMMANDER_ABOUT: &str = "開始画面で「オーケストレーション」をオンにしたとき、最初に選ぶモデル";
const ASK_RESET: &str =
    "オーケストレーションの設定をすべて消して、組込の既定に戻しますか？ 足した役割と、書きかえた特徴も消えます。";
const OLD_HUB: &str =
    "この設定を保存できる版の Gasho サーバー（gasho-hub）が要ります。gasho-hub を更新すると、ここで変えられます。";
const OLD_DAEMON: &str =
    "この設定に対応した gasho-daemon の working server がありません。gasho-daemon を更新すると、ここで変えられます。";
/// How many of a role's candidates show while it is folded.
const CHIPS: usize = 3;

/// Where a change was made, and why it was not kept is said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Roles,
    /// In a role: said there while it is open, else as [`Place::Roles`].
    Role(String),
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
    /// The models no working server can use show too.
    all_models: bool,
}

impl Default for Orchestration {
    fn default() -> Self {
        Self {
            draft: None,
            pending: None,
            error: None,
            place: Place::Roles,
            open: None,
            sort: Sorter::new(Mode::List),
            new_role: None,
            editing: None,
            asking: false,
            all_models: false,
        }
    }
}

fn not_kept(why: &str) -> SharedString {
    format!("保存できませんでした：{why}").into()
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
            self.error = Some(not_kept(RESULT_LOST));
        }
    }

    /// The fields shown.
    pub(in crate::ui) fn fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        let new_role = self.new_role.iter().map(|new| &new.name);
        new_role.chain(self.editing.iter().flat_map(|editing| [&editing.tags, &editing.note]))
    }
}

/// What gasho-hub keeps and what is built in, or what is to be updated for it to be set.
fn set_and_built_in(live: &Live) -> Result<(&kept::Settings, &Defaults), &'static str> {
    let told = live.machines.server.as_ref().and_then(|s| s.orchestration.as_deref());
    Ok((
        told.ok_or(OLD_HUB)?,
        kept::defaults(&live.machines.list).ok_or(OLD_DAEMON)?,
    ))
}

/// What the category's row says it is set to.
pub(in crate::ui) fn summary(live: &Live) -> String {
    match set_and_built_in(live) {
        Ok((told, defaults)) => format!(
            "役割 {} 個・{}",
            told.roles_over(defaults).len(),
            if told.is_empty() {
                "組込のまま"
            } else {
                "変更あり"
            }
        ),
        Err(_) => "更新が要ります".to_owned(),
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
        let state = &mut self.settings.orchestration;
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
                let id = request_id.clone();
                let timer = cx.background_executor().timer(SETTINGS_TIMEOUT);
                let timeout = cx.spawn(async move |this, cx| {
                    timer.await;
                    this.update(cx, |this, cx| {
                        let none = Some("応答がありませんでした。");
                        if this.settings.orchestration.answered(&id, none) {
                            cx.notify();
                        }
                    })
                    .ok();
                });
                state.pending = Some((request_id, timeout));
            }
            Err(e) => state.error = Some(not_kept(&e.to_string())),
        }
        cx.notify();
    }

    /// Sends what was not kept again.
    fn retry_orchestration(&mut self, cx: &mut Context<Self>) {
        let place = self.settings.orchestration.place.clone();
        self.change_orchestration(place, cx, |_, _| {});
    }

    /// Goes back to what gasho-hub keeps.
    fn discard_orchestration(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.settings.orchestration;
        (state.draft, state.pending, state.error) = (None, None, None);
        cx.notify();
    }

    fn ask_orchestration_reset(&mut self, asking: bool, cx: &mut Context<Self>) {
        self.settings.orchestration.asking = asking;
        cx.notify();
    }

    fn reset_orchestration(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.settings.orchestration;
        (state.asking, state.editing) = (false, None);
        self.change_orchestration(Place::Roles, cx, |set, _| *set = kept::Settings::default());
    }

    fn set_commander(&mut self, commander: Option<Commander>, cx: &mut Context<Self>) {
        self.change_orchestration(Place::Roles, cx, |set, _| set.commander = commander);
    }

    fn toggle_role(&mut self, name: &str, cx: &mut Context<Self>) {
        let state = &mut self.settings.orchestration;
        state.open = (state.open.as_deref() != Some(name)).then(|| name.to_owned());
        cx.notify();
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
        self.settings.orchestration.new_role = on.then(|| {
            let name = cx.new(|cx| {
                TextInput::new(false, "", "役割の名前（例：翻訳）", cx)
                    .field()
                    .pass_tab()
                    .max_len(MAX_ROLE_NAME)
            });
            window.focus(&name.focus_handle(cx), cx);
            let heard = cx.subscribe(&name, |this, _, event, cx| match event {
                InputEvent::Submit => this.add_role(cx),
                InputEvent::Edited => {
                    if let Some(new) = &mut this.settings.orchestration.new_role {
                        new.error = None;
                        cx.notify();
                    }
                }
                _ => {}
            });
            NewRole {
                name,
                first: None,
                error: None,
                _heard: heard,
            }
        });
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
        let state = &mut self.settings.orchestration;
        let set = state.shown(told);
        let (there, full) = (set.roles_over(defaults), set.roles.len() >= MAX_ROLES);
        let Some(new) = &mut state.new_role else { return };
        let name = new.name.read(cx).text().trim().to_owned();
        new.error = if name.is_empty() {
            Some("役割の名前を入れてください。".into())
        } else if there.iter().any(|role| role.name == name) {
            Some(format!("「{name}」は、もうあります。").into())
        } else if new.first.is_none() {
            Some("受け持つモデルを選んでください。".into())
        } else if full {
            Some(format!("変えた役割と足した役割は、合わせて {MAX_ROLES} 個までです。").into())
        } else {
            None
        };
        cx.notify();
        let Some(first) = new.first.clone().filter(|_| new.error.is_none()) else {
            return;
        };
        state.new_role = None;
        state.open = Some(name.clone());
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
        let profile = self.settings.orchestration.shown(told).profile(defaults, of);
        let (tags, note) = profile.map_or_else(Default::default, |p| (p.tags.join("、"), p.note.clone()));
        let mut field = |text: &str, placeholder: &'static str, max: Option<usize>| {
            let field = cx.new(|cx| {
                let field = TextInput::new(false, text, placeholder, cx).field().pass_tab();
                match max {
                    Some(max) => field.max_len(max),
                    None => field,
                }
            });
            let heard = cx.subscribe(&field, |this, _, event, cx| match event {
                InputEvent::Submit => this.save_model(cx),
                InputEvent::Edited => {
                    if let Some(editing) = &mut this.settings.orchestration.editing {
                        editing.error = None;
                        cx.notify();
                    }
                }
                _ => {}
            });
            (field, heard)
        };
        let (tags, tags_heard) = field(&tags, "例：高速、調査", None);
        let (note, note_heard) = field(&note, "例：Rust のレビューが得意", Some(MAX_NOTE));
        window.focus(&tags.focus_handle(cx), cx);
        self.settings.orchestration.editing = Some(Editing {
            of: of.clone(),
            tags,
            note,
            error: None,
            _heard: [tags_heard, note_heard],
        });
        cx.notify();
    }

    fn close_model(&mut self, cx: &mut Context<Self>) {
        self.settings.orchestration.editing = None;
        cx.notify();
    }

    fn save_model(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.settings.orchestration;
        let Some(editing) = &mut state.editing else { return };
        let of = editing.of.clone();
        let tags = kept::split_tags(editing.tags.read(cx).text());
        let note = editing.note.read(cx).text().trim().to_owned();
        editing.error = if tags.len() > MAX_TAGS {
            Some(format!("得意なことは {MAX_TAGS} 個までです。").into())
        } else if tags.iter().any(|tag| tag.encode_utf16().count() > MAX_TAG) {
            Some(format!("得意なことは、1 つ {MAX_TAG} 文字までです。").into())
        } else {
            None
        };
        if editing.error.is_some() {
            cx.notify();
            return;
        }
        state.editing = None;
        self.change_orchestration(Place::Models, cx, |set, defaults| {
            set.set_profile(defaults, &of, tags, note)
        });
    }

    fn forget_model(&mut self, of: &ModelRef, cx: &mut Context<Self>) {
        self.settings.orchestration.editing = None;
        self.change_orchestration(Place::Models, cx, |set, _| set.forget_profile(of));
    }

    fn show_all_models(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.orchestration.all_models = on;
        cx.notify();
    }

    /// The pointer moved to `at`, the button held: the candidate dragged follows it.
    pub(in crate::ui) fn drag_candidate(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.settings.orchestration.sort.pointer(at) {
            cx.notify();
        }
    }

    /// The button was let go: the candidate goes where it was dragged to.
    pub(in crate::ui) fn release_candidate(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.settings.orchestration;
        let dropped = state.sort.release();
        state.sort.clicked();
        let Some(dropped) = dropped else { return };
        if let Some(role) = state.open.clone().filter(|_| dropped.order != dropped.before) {
            self.order_candidates(&role, &dropped.order, cx);
        }
        cx.notify();
    }

    /// Esc while a candidate is dragged: the order goes back. Whether one was.
    pub(in crate::ui) fn cancel_candidate_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.settings.orchestration.sort.cancel();
        if cancelled {
            cx.notify();
        }
        cancelled
    }

    /// Before the screen is drawn: the candidate dragged follows the pointer again.
    pub(in crate::ui) fn candidates_sorting_frame(&mut self, window: &mut Window, cx: &App) {
        let sort = &mut self.settings.orchestration.sort;
        if sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        sort.drawing();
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
    narrow: bool,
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

    /// That it is not known yet whether `of` can be used.
    fn unread(&self, of: &ModelRef, id: String) -> Option<Stateful<Div>> {
        let id = SharedString::from(id);
        (kept::standing(self.machines, of) == Standing::Unread).then(|| {
            div()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .tw_text_xs()
                .text_color(SUBTLE_FG())
                .tooltip(tooltip::text(unread_about(of)))
                .child("使えるかは、まだ分かりません")
        })
    }

    /// A button of a card, as those of the headings'.
    fn button(
        &self,
        id: String,
        glyph: &'static str,
        label: Option<&'static str>,
        title: Option<&'static str>,
        secondary: bool,
        act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Div {
        let id = SharedString::from(id);
        let button = heading_button(
            id.clone(),
            glyph,
            label,
            title,
            secondary,
            act,
            id.to_string(),
            self.settings,
            self.cx,
        );
        div().flex_none().debug_selector(move || id.to_string()).child(button)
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
        let at = match &state.place {
            Place::Role(role) if state.open.as_ref() != Some(role) => &Place::Roles,
            at => at,
        };
        let why = self.unkept.filter(|_| at == place)?;
        let stop = |id: &'static str| self.settings.stops.get(id, self.cx);
        Some(
            notice()
                .debug_selector(|| "orchestration-unkept".into())
                .child(why.clone())
                .child(
                    div().text_color(MUTED_FG()).child(
                        "ここに出ているのは、まだ保存していない中身です。ほかの端末と gasho-daemon は、前の設定のままです。",
                    ),
                )
                .child(
                    choices()
                        .child(focusable(
                            small_button("orchestration-discard", "変更を捨てる", None, true)
                                .debug_selector(|| "orchestration-discard".into())
                                .on_click(self.cx.listener(|this, _, _, cx| this.discard_orchestration(cx))),
                            &stop("orchestration-discard"),
                        ))
                        .child(focusable(
                            primary_button("orchestration-retry", "もう一度保存", None, true)
                                .debug_selector(|| "orchestration-retry".into())
                                .on_click(self.cx.listener(|this, _, _, cx| this.retry_orchestration(cx))),
                            &stop("orchestration-retry"),
                        )),
                ),
        )
    }
}

/// What is said in amber over what it is of, as the accounts' `rounded-lg border border-amber-500/40 bg-amber-500/10 p-2
/// text-xs`.
fn notice() -> Div {
    div()
        .p_2()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(alpha(AMBER, 0x66))
        .bg(alpha(AMBER, 0x1a))
        .tw_text_xs()
}

/// The buttons of a [`notice`], at its right.
fn choices() -> Div {
    div().mt_1().flex().justify_end().gap(px(6.))
}

/// The cards of the category.
pub(in crate::ui) fn cards(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    let (live, settings) = (page.live, page.settings);
    let (told, defaults) = match set_and_built_in(live) {
        Ok(set) => set,
        Err(update) => {
            return vec![card(
                "orchestration-update".to_owned(),
                "更新が要ります".into(),
                Some(update.into()),
                None,
                None,
                None,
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
        narrow: page.narrow,
        cx,
    };
    vec![roles_card(&drawn), models_card(&drawn)]
}

/// The rows of a card, with a line between them.
fn rows(rows: impl IntoIterator<Item = Div>) -> Div {
    // It does not cut what goes past its corners: the lists of the fields in it open over the rows.
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .children(
            rows.into_iter()
                .enumerate()
                .map(|(i, row)| row.when(i > 0, |row| row.border_t_1().border_color(border()))),
        )
}

fn roles_card(drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let reset = (!drawn.set.is_empty()).then(|| {
        drawn
            .button(
                "orchestration-reset".to_owned(),
                "rotate-ccw",
                Some("初期設定に戻す"),
                None,
                true,
                Some(act(cx, |this, _, cx| this.ask_orchestration_reset(true, cx))),
            )
            .into_any_element()
    });
    let stop = |id: &'static str| drawn.settings.stops.get(id, cx);
    let asked = (state.asking && !drawn.set.is_empty()).then(|| {
        notice().child(ASK_RESET).child(
            choices()
                .child(focusable(
                    small_button("orchestration-reset-dismiss", "やめる", None, true)
                        .debug_selector(|| "orchestration-reset-dismiss".into())
                        .on_click(cx.listener(|this, _, _, cx| this.ask_orchestration_reset(false, cx))),
                    &stop("orchestration-reset-dismiss"),
                ))
                .child(focusable(
                    primary_button("orchestration-reset-confirm", "組込の既定に戻す", None, true)
                        .debug_selector(|| "orchestration-reset-confirm".into())
                        .on_click(cx.listener(|this, _, _, cx| this.reset_orchestration(cx))),
                    &stop("orchestration-reset-confirm"),
                )),
        )
    });
    let roles = drawn.set.roles_over(drawn.defaults);
    let all = std::iter::once(commander_row(drawn)).chain(roles.iter().map(|role| role_row(role, drawn)));
    headed(
        "orchestration-roles".to_owned(),
        (Some("workflow"), ROLES, None),
        ROLES_ABOUT.into(),
        reset,
        notes(asked.into_iter().chain(drawn.unkept_at(&Place::Roles))),
    )
    .child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .px_4()
            .pb_4()
            .child(rows(all))
            .child(new_role(drawn)),
    )
}

/// The agents, in the order their models are listed.
const AGENTS: [&str; 4] = [CLAUDE, CODEX, ANTIGRAVITY, QWEN];

/// 「司令塔」 over the roles: the model the launch form picks as orchestration is switched on.
fn commander_row(drawn: &Drawn) -> Div {
    let mut picks: Vec<Option<Commander>> = vec![None];
    let mut options = vec![SelectOption::new("決めない（開始画面で選ぶ）")];
    for agent in AGENTS {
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
        options.push(SelectOption::new(format!("{}・既定のモデル", agent_name(agent))));
        options.extend(of_agent.iter().map(|k| SelectOption::new(full_name(&k.of, &k.name))));
        picks.push(Some(own.clone()));
        picks.extend(models.map(Some));
    }
    let mut why = None;
    let selected = picks.iter().position(|pick| *pick == drawn.set.commander);
    // One that cannot be used now is shown as it is set, with why.
    let selected = selected.unwrap_or_else(|| {
        if let Some(set) = &drawn.set.commander {
            let of = ModelRef {
                agent: set.agent.clone(),
                account: set.account.clone(),
                model: set.model.clone().unwrap_or_default(),
            };
            let name = set
                .model
                .as_ref()
                .map_or("既定のモデル".to_owned(), |_| drawn.name(&of));
            options.push(SelectOption::new(full_name(&of, &name)));
            // Its agent's default model has no name to be listed by.
            let standing = kept::standing(drawn.machines, &of);
            why = standing
                .why(&of)
                .filter(|_| set.model.is_some() || standing != Standing::NotListed);
        }
        picks.push(drawn.set.commander.clone());
        picks.len() - 1
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_2()
        .px_3()
        .py(px(10.))
        .child(
            div()
                .flex_1()
                .flex_basis(px(240.))
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(COMMANDER))
                .child(div().tw_text_xs().text_color(MUTED_FG()).child(COMMANDER_ABOUT))
                .children(why.map(warning)),
        )
        .child(
            div().w(px(260.)).max_w_full().child(
                drawn
                    .select("orchestration-commander", options, selected, move |root, i, cx| {
                        root.set_commander(picks[i].clone(), cx)
                    })
                    .small(),
            ),
        )
}

/// A model with its agent, as a list of those of every agent has it.
fn full_name(of: &ModelRef, name: &str) -> String {
    match of.account {
        Some(_) => format!("{}・{name}（API 接続）", agent_name(&of.agent)),
        None => format!("{}・{name}", agent_name(&of.agent)),
    }
}

/// Why something is not used, in amber.
fn warning(why: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .tw_text_xs()
        .text_color(rgb(AMBER_400))
        .child(icon("triangle-alert", 12., rgb(AMBER_400)))
        .child(div().min_w_0().child(why))
}

/// Why it is not known yet whether `of` can be used.
fn unread_about(of: &ModelRef) -> String {
    let agent = agent_name(&of.agent);
    format!("gasho-daemon は、最初に作業を任せるときに、{agent} のモデルの一覧を読みます")
}

/// An effort level's name, 「推奨」 among them.
fn effort_name(effort: &str) -> &str {
    if effort == RECOMMENDED {
        "推奨"
    } else {
        agent_effort(effort).0
    }
}

/// The effort level of `role`, with the one it is recommended for.
pub(super) fn role_effort(role: &Role, narrow: bool) -> String {
    let name = effort_name(&role.effort);
    let Some(recommended) = role.recommended.as_ref().filter(|_| role.effort == RECOMMENDED) else {
        return name.to_owned();
    };
    let usual = effort_name(&recommended.effort);
    match recommended.hard.as_deref().map(effort_name) {
        None => format!("{name}（{usual}）"),
        Some(hard) if narrow => format!("{name}（{usual}〜{hard}）"),
        Some(hard) => format!("{name}（{usual}、難しい作業は {hard}）"),
    }
}

/// What the effort level of `role` does.
fn effort_about(role: &Role) -> String {
    if role.effort != RECOMMENDED {
        return "司令塔がどう決めても、この段階で動かします。モデルに無いときは、近い段階にします。".to_owned();
    }
    let Some(recommended) = &role.recommended else {
        return "司令塔が、作業の難しさに合わせて決めます。モデルに無い段階は、近い段階にします。".to_owned();
    };
    let usual = effort_name(&recommended.effort);
    let hard = recommended.hard.as_deref().map(effort_name);
    let hard = hard.map(|hard| format!("（難しい作業は {hard}）")).unwrap_or_default();
    format!(
        "普段は {usual} で動かします。司令塔が、作業の難しさに合わせて変えることがあります{hard}。モデルに無い段階は、近い段階にします。"
    )
}

/// A role: folded, its first candidates and its effort level; open, all there is to change of it.
fn role_row(role: &Role, drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let open = state.open.as_ref() == Some(&role.name);
    let id = SharedString::from(format!("orchestration-role-{}", role.name));
    let effort_id = format!("orchestration-role-effort-{}-{}", role.name, role.effort);
    let name = role.name.clone();
    let badge = match (role.built_in, role.changed) {
        (false, _) => Some("独自"),
        (true, true) => Some("変更あり"),
        (true, false) => None,
    };
    let head = div()
        .id(id.clone())
        .debug_selector({
            let id = id.clone();
            move || id.to_string()
        })
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(10.))
        .rounded(px(RADIUS_XL))
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_2()
                        .tw_text_sm()
                        .child(div().font_weight(FontWeight::MEDIUM).child(role.name.clone()))
                        .children(badge.map(chip)),
                )
                .when(!open, |b| b.child(first_candidates(role, drawn))),
        )
        .child(
            div()
                .debug_selector(move || effort_id)
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .tw_text_xs()
                .child(div().text_color(SUBTLE_FG()).child("Effort"))
                .child(role_effort(role, drawn.narrow)),
        )
        .child(icon(
            if open { "chevron-down" } else { "chevron-right" },
            16.,
            MUTED_FG(),
        ));
    let head = pressable(
        head,
        &drawn.settings.stops.get(id, cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.toggle_role(&name, cx))),
    );
    div()
        .flex()
        .flex_col()
        .child(head)
        .when(open, |b| b.child(open_role(role, drawn)))
}

/// A word beside a name.
fn chip(word: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(RADIUS_SM))
        .bg(alpha(FOREGROUND(), 0x12))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(word.into())
}

/// Who takes a role, folded: its first candidates, as far as the one that takes it now, which is brighter than the
/// others.
fn first_candidates(role: &Role, drawn: &Drawn) -> Div {
    let whys: Vec<Option<String>> = role.candidates.iter().map(|c| drawn.why(&c.of)).collect();
    let takes = whys.iter().position(Option::is_none);
    let shown = CHIPS.max(takes.map_or(0, |at| at + 1)).min(role.candidates.len());
    let more = role.candidates.len() - shown;
    let chips = role.candidates.iter().zip(whys).take(shown).enumerate();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .gap_y_1()
        .tw_text_xs()
        .children(chips.map(|(i, (candidate, why))| {
            let key = candidate.of.key();
            let part = if why.is_some() { "chip-unusable" } else { "chip" };
            let id = SharedString::from(format!("orchestration-{part}-{}-{key}", role.name));
            let own = candidate.effort.as_deref();
            let unread = kept::standing(drawn.machines, &candidate.of) == Standing::Unread;
            div()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .flex()
                .items_center()
                .gap(px(5.))
                .text_color(if takes == Some(i) { FOREGROUND() } else { SUBTLE_FG() })
                .when(i > 0, |b| b.child(icon("chevron-right", 12., SUBTLE_FG())))
                .children(mark_of(&candidate.of.agent, 14.).map(|mark| mark.when(why.is_some(), |m| m.opacity(0.4))))
                .child(drawn.name(&candidate.of))
                .children(own.map(|effort| format!("（{}）", effort_name(effort))))
                .when_some(why, |b, why| {
                    b.child(icon("triangle-alert", 12., rgb(AMBER_400)))
                        .tooltip(tooltip::text(why))
                })
                .when(unread, |b| b.tooltip(tooltip::text(unread_about(&candidate.of))))
        }))
        .when(more > 0, |b| {
            b.child(div().text_color(SUBTLE_FG()).child(format!("ほか {more} 個")))
        })
        .when(takes.is_none(), |b| {
            b.child(warning("いま使えるモデルがありません".to_owned()))
        })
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
        .map(|level| (Some(level), effort_name(level).to_owned()));
    let (ids, options): (Vec<_>, Vec<_>) = (first.into_iter().chain(offered))
        .map(|(id, name)| (id.map(str::to_owned), SelectOption::new(name)))
        .unzip();
    let selected = ids.iter().position(|id| id.as_deref() == set).unwrap_or(0);
    (ids, options, selected)
}

/// A role open, under its name.
fn open_role(role: &Role, drawn: &Drawn) -> Div {
    let (state, cx) = (&drawn.settings.orchestration, drawn.cx);
    let recommended = vec![(Some(RECOMMENDED), effort_name(RECOMMENDED).to_owned())];
    let (ids, options, selected) = effort_options(recommended, None, Some(&role.effort));
    let name = role.name.clone();
    let effort = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_1()
        .tw_text_xs()
        .child(div().text_color(MUTED_FG()).child("Effort"))
        .child(
            div().w(px(130.)).child(
                drawn
                    .select("orchestration-effort", options, selected, move |root, i, cx| {
                        root.set_role_effort(&name, ids[i].as_deref().unwrap_or(RECOMMENDED), cx)
                    })
                    .small(),
            ),
        )
        .child(
            div()
                .flex_1()
                .flex_basis(px(260.))
                .min_w_0()
                .text_color(MUTED_FG())
                .child(effort_about(role)),
        );

    let full = role.candidates.len() >= MAX_CANDIDATES;
    let addable: Vec<&Known> = (drawn.known.iter())
        .filter(|known| !full && role.candidates.iter().all(|c| c.of != known.of))
        .collect();
    let add = (!addable.is_empty()).then(|| {
        let options = std::iter::once(SelectOption::new("モデルを足す…").disabled())
            .chain(addable.iter().map(|k| SelectOption::new(full_name(&k.of, &k.name))))
            .collect();
        let models: Vec<ModelRef> = addable.iter().map(|k| k.of.clone()).collect();
        let name = role.name.clone();
        div().w(px(260.)).max_w_full().child(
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
            ("rotate-ccw", "この役割を組込に戻す")
        } else {
            ("trash-2", "この役割を消す")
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
    div()
        .flex()
        .flex_col()
        .gap_3()
        .px_3()
        .pb_3()
        .children(drawn.unkept_at(&Place::Role(role.name.clone())))
        .child(effort)
        .child(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(list),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .children(add)
                .children(forget),
        )
}

/// A candidate of the role open, the `i`th shown; `keys` are those of all of them, in the order set.
fn candidate_row(role: &Role, candidate: &Candidate, i: usize, keys: &[String], drawn: &Drawn) -> Stateful<Div> {
    let cx = drawn.cx;
    let key = candidate.of.key();
    let at = keys.iter().position(|k| *k == key).unwrap_or(i);
    let why = drawn.why(&candidate.of);
    let lifted = drawn.settings.orchestration.sort.lifted(&(), &key);
    let id = |part: &str| format!("orchestration-{part}-{key}");
    let known = drawn.known.iter().find(|k| k.of == candidate.of);
    let efforts = known.and_then(|k| k.efforts.as_deref());
    let effort = if efforts.is_some_and(<[String]>::is_empty) && candidate.effort.is_none() {
        div()
            .px(px(6.))
            .tw_text_xs()
            .text_color(SUBTLE_FG())
            .child("Effort なし")
            .into_any_element()
    } else {
        let first = vec![
            (None, "役割と同じ".to_owned()),
            (Some(RECOMMENDED), effort_name(RECOMMENDED).to_owned()),
        ];
        let (ids, options, selected) = effort_options(first, efforts, candidate.effort.as_deref());
        let (role, of) = (role.name.clone(), candidate.of.clone());
        drawn
            .select(id("candidate-effort"), options, selected, move |root, i, cx| {
                root.change_candidates(&role, cx, |candidates| {
                    if let Some(candidate) = candidates.iter_mut().find(|c| c.of == of) {
                        candidate.effort.clone_from(&ids[i]);
                    }
                });
            })
            .small()
            .into_any_element()
    };
    let step = |part: &str, glyph: &'static str, title: &'static str, to: Option<usize>| {
        let step = to.map(|to| {
            let (role, keys) = (role.name.clone(), moved(keys, at, to));
            act(cx, move |this, _, cx| this.order_candidates(&role, &keys, cx))
        });
        step_button(id(part), glyph, title, step, drawn.settings, cx)
    };
    // A role is taken by someone: its last candidate stays.
    let remove = (keys.len() > 1).then(|| {
        let (role, of) = (role.name.clone(), candidate.of.clone());
        act(cx, move |this, _, cx| {
            this.change_candidates(&role, cx, |candidates| candidates.retain(|c| c.of != of))
        })
    });
    let (row_id, why_id) = (id("candidate"), id("why"));
    let unread = drawn.unread(&candidate.of, id("unread"));
    let (pressed, order) = (key.clone(), keys.to_vec());
    div()
        .id(SharedString::from(row_id.clone()))
        .debug_selector(move || row_id)
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(6.))
        .pl(px(6.))
        .pr(px(6.))
        .bg(BACKGROUND())
        .when(i > 0, |b| b.border_t_1().border_color(border()))
        .when(lifted, |b| {
            b.bg(SURFACE())
                .rounded(px(RADIUS_LG))
                .shadow(with_ring(TwShadow::Lg.layers(), 1., alpha(0xffffff, 0x1a)))
        })
        // Pressed anywhere but on its controls, which take the press, it is dragged.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                if !window.default_prevented() {
                    let sort = &mut this.settings.orchestration.sort;
                    sort.press((), &pressed, order.clone(), 0, event.position);
                    cx.notify();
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
                .w(px(14.))
                .tw_text_xs()
                .tabular_nums()
                .text_color(SUBTLE_FG())
                .child(format!("{}", i + 1)),
        )
        .children(mark_of(&candidate.of.agent, 16.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_1()
                .child(
                    div()
                        .flex_1()
                        .flex_basis(px(if drawn.narrow { 120. } else { 160. }))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .tw_text_sm()
                                .truncate()
                                .when(why.is_some(), |b| b.text_color(MUTED_FG()))
                                .child(drawn.name(&candidate.of)),
                        )
                        .child(match (why, unread) {
                            (Some(why), _) => warning(why).debug_selector(move || why_id).into_any_element(),
                            (None, Some(unread)) => unread.into_any_element(),
                            (None, None) => div()
                                .tw_text_xs()
                                .text_color(SUBTLE_FG())
                                .child(agent_label(&candidate.of))
                                .into_any_element(),
                        }),
                )
                // Its field takes the press, and does not lift the row.
                .child(
                    div()
                        .w(px(124.))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(effort),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .child(step("up", "chevron-up", "上へ", at.checked_sub(1)))
                .child(step(
                    "down",
                    "chevron-down",
                    "下へ",
                    (at + 1 < keys.len()).then_some(at + 1),
                ))
                .child(step_button(
                    id("remove"),
                    "x",
                    "候補から外す",
                    remove,
                    drawn.settings,
                    cx,
                )),
        )
}

/// Whose model it is, under its name.
fn agent_label(of: &ModelRef) -> String {
    match of.account {
        Some(_) => format!("{} の API 接続", agent_name(&of.agent)),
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
            Some("役割を足す"),
            None,
            true,
            Some(act(cx, |this, window, cx| this.show_new_role(true, window, cx))),
        ));
    };
    let options = std::iter::once(SelectOption::new("受け持つモデル…").disabled())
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
                .child(div().flex_1().flex_basis(px(180.)).min_w_0().child(new.name.clone()))
                .child(div().w(px(240.)).max_w_full().child(drawn.select(
                    "orchestration-new-role-model",
                    options,
                    selected.map_or(0, |at| at + 1),
                    move |root, i, cx| {
                        if let Some(new) = &mut root.settings.orchestration.new_role {
                            new.first = i.checked_sub(1).and_then(|i| models.get(i)).cloned();
                            cx.notify();
                        }
                    },
                )))
                .child(drawn.button(
                    "orchestration-new-role-add".to_owned(),
                    "plus",
                    Some("足す"),
                    None,
                    true,
                    Some(act(cx, |this, _, cx| this.add_role(cx))),
                ))
                .child(drawn.button(
                    "orchestration-new-role-dismiss".to_owned(),
                    "x",
                    None,
                    Some("やめる"),
                    false,
                    Some(act(cx, |this, window, cx| this.show_new_role(false, window, cx))),
                )),
        )
        .children(super::error(new.error.as_ref()))
}

fn models_card(drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    // Those that can be used, then those that cannot: folded, but what is set of them.
    let known = drawn.known.iter().map(|k| &k.of);
    let others: Vec<&ModelRef> = (drawn.set.models.iter().chain(&drawn.defaults.models))
        .map(|p| &p.of)
        .filter(|of| drawn.known.iter().all(|k| k.of != **of))
        .collect();
    let set = |of: &ModelRef| drawn.set.models.iter().any(|p| p.of == *of);
    let folds = |of: &ModelRef| !set(of) && drawn.why(of).is_some();
    let all = drawn.settings.orchestration.all_models;
    let mut shown: Vec<&ModelRef> = Vec::new();
    for of in known.chain(others.iter().copied().filter(|of| all || !folds(of))) {
        if !shown.contains(&of) {
            shown.push(of);
        }
    }
    let folded = others.iter().filter(|of| folds(of)).count();
    let more = (folded > 0).then(|| {
        let label = if all {
            "いま使えないモデルをたたむ".to_owned()
        } else {
            format!("いま使えないモデル {folded} 個も出す")
        };
        let id = "orchestration-all-models";
        div().flex().child(focusable(
            small_button(id, label, None, true)
                .debug_selector(move || id.into())
                .on_click(cx.listener(move |this, _, _, cx| this.show_all_models(!all, cx))),
            &drawn.settings.stops.get(id, cx),
        ))
    });
    headed(
        "orchestration-models".to_owned(),
        (Some("tag"), MODELS, None),
        MODELS_ABOUT.into(),
        None,
        notes(drawn.unkept_at(&Place::Models)),
    )
    .child(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .px_4()
            .pb_4()
            .child(rows(shown.into_iter().map(|of| model_row(of, set(of), drawn))))
            .children(more),
    )
}

/// What a model is good at, or its fields while it is written. `set`: it is not as it is built in.
fn model_row(of: &ModelRef, set: bool, drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    let key = of.key();
    let editing = (drawn.settings.orchestration.editing.as_ref()).filter(|editing| editing.of == *of);
    let why = drawn.why(of);
    let profile = drawn.set.profile(drawn.defaults, of);
    let name = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .gap_y_1()
        .child(
            div()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .when(why.is_some(), |b| b.text_color(MUTED_FG()))
                .child(drawn.name(of)),
        )
        .children(of.account.is_some().then(|| chip("API 接続")))
        .children(set.then(|| chip("変更あり")));
    let body = match editing {
        Some(editing) => model_fields(editing, set, drawn),
        None => {
            let (tags, note) = profile.map_or((&[][..], ""), |p| (p.tags.as_slice(), p.note.as_str()));
            let nothing = tags.is_empty() && note.is_empty();
            div()
                .flex()
                .flex_col()
                .gap_1()
                .when(!tags.is_empty(), |b| {
                    b.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .children(tags.iter().map(|tag| chip(tag.clone()))),
                    )
                })
                .when(!note.is_empty() || nothing, |b| {
                    let note = if nothing {
                        "特徴はまだ書かれていません"
                    } else {
                        note
                    };
                    b.child(
                        div()
                            .tw_text_xs()
                            .text_color(if nothing { SUBTLE_FG() } else { MUTED_FG() })
                            .child(note.to_owned()),
                    )
                })
        }
    };
    let row_id = format!("orchestration-model-{key}");
    let edit = editing.is_none().then(|| {
        let of = of.clone();
        drawn.button(
            format!("orchestration-edit-{key}"),
            "pencil",
            None,
            Some("特徴を書きかえる"),
            false,
            Some(act(cx, move |this, window, cx| this.edit_model(&of, window, cx))),
        )
    });
    div()
        .debug_selector(move || row_id)
        .flex()
        .items_start()
        .gap(px(10.))
        .px_3()
        .py(px(10.))
        .children(mark_of(&of.agent, 16.).map(|mark| mark.mt(px(2.)).when(why.is_some(), |m| m.opacity(0.4))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(name)
                .children(why.map(warning))
                .children(drawn.unread(of, format!("orchestration-model-unread-{key}")))
                .child(body),
        )
        .children(edit)
}

fn model_fields(editing: &Editing, set: bool, drawn: &Drawn) -> Div {
    let cx = drawn.cx;
    let stop = |id: &'static str| drawn.settings.stops.get(id, cx);
    let field = |label: &'static str, input: &Entity<TextInput>| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().tw_text_xs().text_color(MUTED_FG()).child(label))
            .child(input.clone())
    };
    let of = editing.of.clone();
    let built_in = drawn.defaults.models.iter().any(|p| p.of == of);
    let forget = if built_in { "組込に戻す" } else { "特徴を消す" };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(field("得意なこと（、で区切ります）", &editing.tags))
        .child(field("メモ", &editing.note))
        .children(super::error(editing.error.as_ref()))
        .child(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(6.))
                .when(set, |b| {
                    b.child(focusable(
                        small_button("orchestration-model-forget", forget, None, true)
                            .debug_selector(|| "orchestration-model-forget".into())
                            .on_click(cx.listener(move |this, _, _, cx| this.forget_model(&of, cx))),
                        &stop("orchestration-model-forget"),
                    ))
                })
                .child(focusable(
                    small_button("orchestration-model-dismiss", "やめる", None, true)
                        .debug_selector(|| "orchestration-model-dismiss".into())
                        .on_click(cx.listener(|this, _, _, cx| this.close_model(cx))),
                    &stop("orchestration-model-dismiss"),
                ))
                .child(focusable(
                    primary_button("orchestration-model-save", "保存", None, true)
                        .debug_selector(|| "orchestration-model-save".into())
                        .on_click(cx.listener(|this, _, _, cx| this.save_model(cx))),
                    &stop("orchestration-model-save"),
                )),
        )
}
