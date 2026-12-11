//! The parts of the window drawn as views of their own, so that what changes in one part does not lay out the others
//! again. [`Root`] keeps the state, and each part draws from it. GPUI draws a view again when it is notified, and its
//! parent views with it; a cached view, only then. A part is notified by what changes in it (a hover, a scroll, its
//! clock) and, through [`Root::parts_changed`], once what it is drawn from in [`Root`] changes.
//!
//! The work going on is drawn under the transcript, which scrolls it, and its time goes on each second and its star and
//! word move on each frame: the transcript lays it out without drawing it, and a view of its own is drawn over where it
//! was laid out. So are the parts of the conversation that go on moving ([`super::anim::Motion::over`]).

use std::ops::Deref;
use std::time::Duration;

use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, AnyView, ContentMask, Context, Empty, Entity, MouseButton, MouseMoveEvent, MouseUpEvent, Render,
    SharedString, StyleRefinement, Task, WeakEntity, Window, canvas, div, prelude::*, rgb,
};

use super::anim::{Layer, Slots};
use super::clock::Clock;
use super::detail::{self, Files, WorkingSlot};
use super::theme::{BACKGROUND, FOREGROUND};
use super::{Loading, PAGE_QUERY, PendingState, Popover, Root, Route, Screen, fonts, terminal};

/// A value with how many times it was taken to be changed, for what is drawn from it to tell whether it changed.
#[derive(Default)]
pub(super) struct Versioned<T> {
    value: T,
    version: u64,
}

impl<T> Versioned<T> {
    pub(super) fn version(&self) -> u64 {
        self.version
    }

    /// The value to change: counted as changed, whether it is or not.
    pub(super) fn make_mut(&mut self) -> &mut T {
        self.version += 1;
        &mut self.value
    }
}

impl<T> Deref for Versioned<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

/// A part of the window, drawn from [`Root`] as a view of its own.
pub(super) struct Part {
    root: WeakEntity<Root>,
    draw: fn(&mut Root, &mut Window, &mut Context<Root>) -> AnyElement,
}

impl Render for Part {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draw = self.draw;
        self.root
            .update(cx, |root, cx| draw(root, window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

pub(super) struct Parts {
    /// The open session's transcript, or the page of its turns.
    pub(super) conversation: Entity<Part>,
    /// The parts of the conversation that go on moving, drawn over it: their frames draw it, and not the conversation.
    pub(super) over_conversation: Entity<Layer>,
    conversation_motion: Slots,
    /// What the conversation was last told to be drawn from.
    conversation_key: Option<ConversationKey>,
    /// Draws the conversation again once a time it shows reads otherwise.
    clock: Option<Task<()>>,
    /// The work going on, drawn over [`Self::working_slot`].
    pub(super) working: Entity<Part>,
    working_slot: WorkingSlot,
    /// The terminal of the side panel: its output draws it again, and not the rest of the window's state.
    pub(super) terminal: Entity<Part>,
}

/// The window's view: [`Root`], drawn from gpui's cache until it is notified. It takes the window's keys, focus and
/// mouse for [`Root`], for them to reach what is drawn beside [`Root`] as well as in it.
pub struct Shell {
    root: Entity<Root>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            root: cx.new(|cx| Root::new(window, cx)),
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = self.root.read(cx);
        div()
            .key_context("Gasho")
            .track_focus(&root.focus)
            .on_key_down(window.listener_for(&self.root, Root::key_down))
            .on_mouse_move(
                window.listener_for(&self.root, |this, event: &MouseMoveEvent, window, cx| {
                    this.resize_to(event, cx);
                    this.resize_panel(event, window, cx);
                    this.drag_panel_image(event, cx);
                    this.drag_attached_image(event, cx);
                    this.drag_notification(event, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                window.listener_for(&self.root, |this, _: &MouseUpEvent, _, cx| {
                    this.stop_resize(cx);
                    this.panel_drag = None;
                    this.stop_panel_image_drag(cx);
                    this.stop_attached_image_drag(cx);
                    this.release_notification(cx);
                }),
            )
            .relative()
            .size_full()
            .bg(rgb(BACKGROUND))
            .font_family(fonts::sans())
            .text_color(rgb(FOREGROUND))
            .text_sm()
            .child(AnyView::from(self.root.clone()).cached(StyleRefinement::default().size_full()))
    }
}

impl Parts {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let root = cx.weak_entity();
        let conversation_motion = Slots::default();
        Self {
            conversation: cx.new(|_| Part {
                root: root.clone(),
                draw: draw_conversation,
            }),
            over_conversation: cx.new(|_| Layer::new(conversation_motion.clone())),
            conversation_motion,
            conversation_key: None,
            clock: None,
            working: cx.new(|_| Part {
                root: root.clone(),
                draw: draw_working,
            }),
            working_slot: WorkingSlot::default(),
            terminal: cx.new(|_| Part {
                root,
                draw: draw_terminal,
            }),
        }
    }

    /// The conversation, and the work going on drawn over it while there is some.
    pub(super) fn transcript(&self, working: bool) -> AnyElement {
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(AnyView::from(self.conversation.clone()).cached(StyleRefinement::default().flex_1().min_h_0()))
            .child(self.over_conversation.clone())
            .when(working, |b| b.child(self.working_over()))
            .into_any_element()
    }

    /// The work going on, where the conversation laid it out, cut to the conversation.
    fn working_over(&self) -> impl IntoElement + use<> {
        let slot = self.working_slot.clone();
        let working = self.working.clone();
        canvas(
            move |bounds, window, cx| {
                let at = slot.get()?;
                let mut row = AnyView::from(working).into_any_element();
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    row.layout_as_root(at.size.into(), window, cx);
                    row.prepaint_at(at.origin, window, cx);
                });
                Some(row)
            },
            |bounds, row, window, cx| {
                if let Some(mut row) = row {
                    window.with_content_mask(Some(ContentMask { bounds }), |window| row.paint(window, cx));
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

/// What the conversation is drawn from, besides the times it shows: once it changes, the conversation is drawn again.
#[derive(PartialEq)]
struct ConversationKey {
    detail: u64,
    revision: u64,
    start: u64,
    entries: usize,
    loaded: bool,
    loading: Option<Loading>,
    older_error: Option<SharedString>,
    toggled: u64,
    media: u64,
    copied: Option<String>,
    saving: Option<String>,
    scrolled: u64,
    /// Of each input sent and not in the transcript yet: its `requestId`, its state, and whether it was typed in
    /// while the session worked.
    pending: Vec<(String, PendingState, bool)>,
    chat_text_size: u16,
    sent_prompts: bool,
    files: Files,
    /// The work going on, laid out under the transcript: whether it says how long it has been going on or how many
    /// tokens it wrote, and whether it says its tool. What it says is drawn over it.
    working: Option<(bool, bool)>,
    /// The turns are shown a page at a time: drawn from much of the session's state, the page is drawn again each time
    /// [`Root`] is.
    pages: bool,
}

impl Root {
    fn conversation_key(&self) -> Option<ConversationKey> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live
            .detail
            .as_ref()
            .filter(|_| matches!(live.route, Route::Session { .. }))?;
        let transcript = &detail.transcript;
        let pending = self
            .pending_inputs
            .iter()
            .find(|((machine, session_id), _)| transcript.is_for(machine, session_id))
            .map_or_else(Vec::new, |(_, list)| {
                list.iter()
                    .map(|p| (p.request_id.clone(), p.state, p.while_working))
                    .collect()
            });
        Some(ConversationKey {
            detail: detail.id,
            revision: transcript.revision,
            start: transcript.start,
            entries: transcript.entries.len(),
            loaded: transcript.loaded,
            loading: detail.loading,
            older_error: detail.older_error.clone(),
            toggled: detail.toggled.version(),
            media: detail.media.version(),
            copied: detail.copied.clone(),
            saving: detail.saving_file.as_ref().map(|(_, path)| path.clone()),
            scrolled: detail.scrolled,
            pending,
            chat_text_size: self.chat_text_size,
            sent_prompts: self.popover == Some(Popover::SentPrompts),
            files: Files::of(live),
            working: self
                .shown_working()
                .map(|work| (work.started_at.is_some() || work.tokens.is_some(), work.tool.is_some())),
            pages: live.shown_turns().is_some(),
        })
    }

    /// Tells the parts whose state changed to be drawn again. Run each time [`Root`] is notified.
    pub(super) fn parts_changed(&mut self, cx: &mut Context<Self>) {
        let key = self.conversation_key();
        if key.as_ref().is_some_and(|key| key.pages) || key != self.parts.conversation_key {
            self.parts.conversation_key = key;
            self.parts.conversation.update(cx, |_, cx| cx.notify());
        }
    }
}

impl Parts {
    /// Draws the conversation again at `at` (in ms since the epoch), once a time it shows reads otherwise.
    fn redraw_conversation_at(&mut self, at: f64, cx: &mut Context<Root>) {
        if !at.is_finite() {
            self.clock = None;
            return;
        }
        let wait = Duration::from_millis((at - now_ms()).max(0.) as u64);
        self.clock = Some(cx.spawn(async move |root, cx| {
            cx.background_executor().timer(wait).await;
            root.update(cx, |root, cx| root.parts.conversation.update(cx, |_, cx| cx.notify()))
                .ok();
        }));
    }
}

fn draw_conversation(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    root.parts.conversation_motion.clear();
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let Some(detail) = &live.detail else {
        return Empty.into_any_element();
    };
    detail.transcript_cache.hold();
    root.parts.working_slot.set(None);
    let key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
    let view = detail::TranscriptView {
        popover: root.popover,
        chat_text_size: root.chat_text_size,
        pending: root.pending_inputs.get(&key).map_or(&[][..], Vec::as_slice),
        working: root
            .working
            .as_ref()
            .map(|work| (work, root.parts.working_slot.clone())),
        page_query: Some(root.inputs[PAGE_QUERY].clone()),
        narrow: root.sidebar.narrow,
        layer: Some(&root.parts.conversation_motion),
    };
    let clock = Clock::new(now_ms());
    let area = detail::render_transcript_area(live, detail, &view, &clock, cx);
    root.parts.redraw_conversation_at(clock.changes.get(), cx);
    div().size_full().flex().flex_col().child(area).into_any_element()
}

fn draw_terminal(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    terminal::render(root, root.panel_alone(), cx)
}

fn draw_working(root: &mut Root, _: &mut Window, _: &mut Context<Root>) -> AnyElement {
    match &root.working {
        Some(work) => {
            let scale = detail::chat_scale(root.chat_text_size);
            detail::render_working(work, now_ms(), scale, detail::Shown::Moving).into_any_element()
        }
        None => Empty.into_any_element(),
    }
}

impl Root {
    /// A second of the work going on has passed: what it says is drawn again, and the transcript is not. The next
    /// second is waited for here, as [`Root`] is not drawn again for it.
    pub(super) fn tick_working(&mut self, cx: &mut Context<Self>) {
        self.working_tick = None;
        self.tick_each_second(super::timed(self.working.as_ref()), cx);
        self.parts.working.update(cx, |_, cx| cx.notify());
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::App;

    use super::super::tests::{hub_event, root_for_test};
    use super::super::{MediaEntry, Pending};
    use super::*;

    /// Changes `root` as `change` does, then notifies it, as each change made from an event does: whether the
    /// conversation was told to be drawn again.
    fn drawn_again(
        root: &Entity<Root>,
        drawn: &Cell<usize>,
        cx: &mut App,
        change: impl FnOnce(&mut Root, &mut Context<Root>),
    ) -> bool {
        let before = drawn.get();
        root.update(cx, |root, cx| {
            change(root, cx);
            cx.notify();
        });
        drawn.get() > before
    }

    #[test]
    fn the_conversation_is_drawn_again_only_once_what_it_is_drawn_from_changes() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let drawn = Rc::new(Cell::new(0));
            let _counted = cx.observe(&root.read(cx).parts.conversation.clone(), {
                let drawn = drawn.clone();
                move |_, _| drawn.set(drawn.get() + 1)
            });
            let snapshot = hub_event(serde_json::json!({
                "type": "snapshot",
                "machines": [{
                    "id": "m1", "name": "box", "connected": true, "sessionsSeq": 1,
                    "sessions": [
                        {"sessionId": "s1", "cwd": "/repo", "status": "idle"},
                        {"sessionId": "s2", "cwd": "/repo", "status": "idle"}
                    ]
                }]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(snapshot, cx)));

            // A hover outside the conversation, a key typed in the message box, another session working.
            assert!(!drawn_again(&root, &drawn, cx, |_, _| {}));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.set_value(
                super::super::INPUT,
                "途中",
                cx
            )));
            let other = hub_event(serde_json::json!({
                "type": "machine.sessions", "machine": "m1", "seq": 2, "ids": ["s1", "s2"],
                "sessions": [{"sessionId": "s2", "cwd": "/repo", "status": "busy"}]
            }));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(other, cx)));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.toggle_popover(Popover::Model, cx)));

            let said = hub_event(serde_json::json!({
                "type": "transcript.append", "machine": "m1", "sessionId": "s1",
                "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": "はい"}]}]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(said, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.toggle_fold("0-0", cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                let media = &mut root.detail_mut().unwrap().media;
                media
                    .make_mut()
                    .insert("/a.png".into(), MediaEntry::Failed("壊れています".into()));
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root
                .toggle_popover(Popover::SentPrompts, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.scroll_to_latest(cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, _| root.chat_text_size += 1));
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                root.pending_inputs
                    .entry(("m1".into(), "s1".into()))
                    .or_default()
                    .push(Pending {
                        text: "次へ".into(),
                        files: vec![],
                        state: PendingState::Sending,
                        request_id: "r1".into(),
                        after: 1,
                        while_working: false,
                        sent_at: None,
                    });
            }));
            let busy = hub_event(serde_json::json!({
                "type": "machine.sessions", "machine": "m1", "seq": 3, "ids": ["s1", "s2"],
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "busy"}]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(busy, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.open_session("m1", "s2", cx)));
            assert!(!drawn_again(&root, &drawn, cx, |_, _| {}));
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    /// How many times `entity` is notified from now on, for as long as the subscription is kept.
    fn counter<T: 'static>(entity: &Entity<T>, cx: &mut App) -> (Rc<Cell<usize>>, gpui::Subscription) {
        let count = Rc::new(Cell::new(0));
        let counting = cx.observe(entity, {
            let count = count.clone();
            move |_, _| count.set(count.get() + 1)
        });
        (count, counting)
    }

    #[test]
    fn a_frame_of_what_moves_over_the_conversation_draws_it_and_not_the_conversation() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let over = root.read(cx).parts.over_conversation.clone();
            let (conversation, _counting) = counter(&root.read(cx).parts.conversation.clone(), cx);
            let (drawn, _counting) = counter(&over, cx);
            let (parts_changed, _counting) = counter(&root, cx);

            // An animation asks for its next frame for the view it is drawn in: what moves over the conversation is
            // drawn in the layer.
            over.update(cx, |_, cx| cx.notify());
            assert_eq!(drawn.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(parts_changed.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn a_second_of_the_work_going_on_draws_what_it_says_and_not_the_conversation() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let (conversation, _counting) = counter(&root.read(cx).parts.conversation.clone(), cx);
            let (working, _counting) = counter(&root.read(cx).parts.working.clone(), cx);
            let (parts_changed, _counting) = counter(&root, cx);

            root.update(cx, |root, cx| root.tick_working(cx));
            assert_eq!(working.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(parts_changed.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }
}
