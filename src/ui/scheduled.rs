// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Messages sent at a time chosen from the chat box's ＋ (4rtofl/Gasho.Epic#849, the trial feature scheduled-messages, Gasho Canary's),
//! as gasho-web's `components/schedule-message.tsx` has them: ＋'s 「メッセージを予約」, which picks when the message
//! being written is sent ([`super::dialogs::SchedulePick`]); the line over the box saying it while one is picked, the
//! message then sent as `schedule.create`; and the session's messages gasho-daemon keeps, waiting or failed with why,
//! which 変更 moves (`schedule.edit`) and 取り消し takes back (`schedule.cancel`). gasho-daemon keeps and sends them:
//! nothing here calls an AI.

use std::borrow::Cow;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::local_time::offset_seconds;
use gasho_gpui::schedule::{default_send_at, next_slot, send_at_label, sending_label};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, ScheduledMessage, SessionInfo};
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};

use super::anim::HoverColorsExt;
use super::dialogs::{Dialog, SchedulePick};
use super::footer::Limits;
use super::icons::icon;
use super::plus_menu::PlusItem;
use super::theme::*;
use super::touch::ScrollsDown as _;
use super::{Detail, Root, Screen, touch};

/// A `schedule.create` or `schedule.cancel` the open session waits the answer to.
pub(super) struct Waiting {
    request_id: String,
    asked: Asked,
}

enum Asked {
    /// `schedule.create`: the box is emptied of its text once gasho-daemon keeps it, if it still holds it.
    Create { text: String },
    /// `schedule.cancel`, of the kept message `id`.
    Cancel { id: String },
}

/// Whether the message being written waits to be kept.
fn creating(detail: &Detail) -> bool {
    (detail.scheduling.iter()).any(|w| matches!(w.asked, Asked::Create { .. }))
}

/// Whether the kept message `id` waits to be taken back.
fn cancelling(detail: &Detail, id: &str) -> bool {
    (detail.scheduling.iter()).any(|w| matches!(&w.asked, Asked::Cancel { id: asked } if asked == id))
}

fn now() -> i64 {
    now_ms() as i64
}

/// The clock where the app runs ([`gasho_gpui::schedule::Clock`]).
pub(super) fn clock(at: i64) -> i64 {
    offset_seconds(at.div_euclid(1000))
}

/// The icon of scheduled messages, gasho-web's `CalendarClock`.
const ICON: &str = "calendar-clock";

/// ＋'s 「メッセージを予約」: where the working server keeps scheduled messages.
pub(super) fn plus_item(machine: &MachineInfo) -> Option<PlusItem> {
    machine.can_schedule_messages.then(|| PlusItem {
        id: "schedule",
        label: i18n::text("composer-schedule").into(),
        icon: ICON,
        disabled: None,
        run: |root, window, cx| root.open_schedule(None, window, cx),
    })
}

/// The session's messages gasho-daemon keeps, the earliest made first.
fn of_session<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> impl Iterator<Item = &'a ScheduledMessage> {
    let session_id = session.session_id.clone();
    (machine.scheduled_messages.iter()).filter(move |m| m.session_id == session_id)
}

/// What a row over the box is written in, its icon too: `text-rose-300` of a message that failed, `text-sky-300` of the
/// others.
fn row_ink(failed: bool) -> gpui::Rgba {
    rgb(if failed { ROSE_300 } else { SKY_300 })
}

type LinkPress = Box<dyn Fn(&mut Root, &mut Window, &mut Context<Root>)>;

/// Whether [`render`] draws anything over the box.
pub(super) fn shown(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> bool {
    of_session(machine, session).next().is_some() || detail.send_at.is_some()
}

/// Over the box: the session's kept messages, and the time the message being written is sent at, if one is picked.
pub(super) fn render(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if !shown(machine, session, detail) {
        return None;
    }
    // Its text, or a × for the one that has none.
    let link = |id: SharedString, label: Option<Cow<'static, str>>, busy: bool, press: LinkPress| {
        let selector = id.clone();
        div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .flex_none()
            .rounded(px(RADIUS_MD))
            .map(|b| match label {
                Some(label) => b.px(px(6.)).py(px(2.)).child(label),
                None => b.p(px(2.)).child(icon("x", 14., rgb(SKY_300))),
            })
            .when(busy, |b| b.opacity(0.4))
            .when(!busy, |b| {
                b.cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| press(this, window, cx)))
            })
            .hover_now(move |s| if !busy { s.bg(overlay(0x14)) } else { s })
    };
    let row = |failed: bool| {
        div()
            .flex()
            .items_start()
            .gap_2()
            .rounded(px(RADIUS_XL))
            .px_3()
            .py(px(6.))
            .tw_text_xs()
            .bg(alpha(if failed { ROSE_500 } else { SKY_400 }, 0x1a))
            .text_color(row_ink(failed))
    };
    let now = now();
    let rows = of_session(machine, session).map(|m| {
        let failed = m.failed();
        let (id, at) = (m.id.clone(), m.send_at as i64);
        let busy = cancelling(detail, &id);
        let cancel_id = id.clone();
        let said = if failed {
            i18n::text_with("composer-schedule-failed", [("time", send_at_label(at, clock).into())])
        } else {
            sending_label(at, now, clock)
        };
        row(failed)
            .debug_selector({
                let id = id.clone();
                move || format!("scheduled-{id}")
            })
            .child(div().mt(px(1.)).child(icon(ICON, 14., row_ink(failed))))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .debug_selector({
                                let said = said.clone();
                                move || format!("scheduled-says-{said}")
                            })
                            .child(said),
                    )
                    .children(m.error.clone().filter(|_| failed))
                    .child(div().truncate().text_color(MUTED_ON_GRAY()).child(m.text.clone())),
            )
            .child(link(
                format!("scheduled-edit-{id}").into(),
                Some(i18n::text("composer-schedule-change")),
                busy,
                Box::new(move |this: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
                    this.open_schedule(Some((id.clone(), at)), window, cx)
                }),
            ))
            .child(link(
                format!("scheduled-cancel-{cancel_id}").into(),
                Some(i18n::text(if failed {
                    "composer-schedule-dismiss"
                } else {
                    "composer-schedule-cancel"
                })),
                busy,
                Box::new(move |this: &mut Root, _: &mut Window, cx: &mut Context<Root>| {
                    this.cancel_scheduled(&cancel_id, cx)
                }),
            ))
    });
    let busy = creating(detail);
    let chosen = detail.send_at.map(|at| {
        let said = sending_label(at, now, clock);
        row(false)
            .items_center()
            .debug_selector(|| "schedule-chosen".into())
            .child(icon(ICON, 14., rgb(SKY_300)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .debug_selector({
                        let said = said.clone();
                        move || format!("schedule-chosen-{said}")
                    })
                    .child(said),
            )
            .child(link(
                "schedule-chosen-edit".into(),
                Some(i18n::text("composer-schedule-change")),
                busy,
                Box::new(|this: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
                    this.open_schedule(None, window, cx)
                }),
            ))
            .child(link(
                "schedule-chosen-clear".into(),
                None,
                busy,
                Box::new(|this: &mut Root, _: &mut Window, cx: &mut Context<Root>| {
                    if let Some(detail) = this.detail_mut() {
                        detail.send_at = None;
                    }
                    cx.notify();
                }),
            ))
    });
    Some(
        div()
            .w_full()
            .mb(px(6.))
            .flex()
            .flex_col()
            .gap_1()
            .map(|b| match touch::prompt::share(None) {
                None => b.children(rows),
                Some(room) => b.child(
                    div()
                        .id("scheduled-scroll")
                        .max_h(room)
                        .scroll_down()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .children(rows.map(|row| row.flex_none())),
                ),
            })
            .children(chosen)
            .into_any_element(),
    )
}

impl Root {
    /// While the screen says how long until a message goes, draws it again as each minute of the clock begins, when
    /// that reads otherwise: the times picked are on the minute.
    pub(super) fn tick_send_times(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let picking = matches!(live.dialog(cx), Some(Dialog::Schedule(_)));
        let waiting =
            (live.open_session()).is_some_and(|(machine, session)| of_session(machine, session).any(|m| !m.failed()));
        let Some(detail) = &mut live.detail else {
            return;
        };
        if !picking && !waiting && detail.send_at.is_none() {
            detail.send_tick = None;
            return;
        }
        detail.send_tick.get_or_insert_with(|| {
            cx.spawn(async move |this, cx| {
                // Just past it: on it, the minute that ends is still whole.
                let wait = 60_001 - now().rem_euclid(60_000);
                cx.background_executor().timer(Duration::from_millis(wait as u64)).await;
                this.update(cx, |this, cx| {
                    if let Some(detail) = this.detail_mut() {
                        detail.send_tick = None;
                    }
                    // Drawn again, to wait for the next minute.
                    cx.notify();
                })
                .ok();
            })
        });
    }

    /// Opens the dialog picking when to send: for the message being written (`editing` none), on the time picked
    /// before or the slot after the session's plan's usage starts again; for a kept message, on its time.
    pub(super) fn open_schedule(
        &mut self,
        editing: Option<(String, i64)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy(cx) {
            return;
        }
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return;
        };
        let now = now();
        let initial = match &editing {
            Some((_, at)) if *at > now => *at,
            Some(_) => next_slot(now, clock),
            None => (detail.send_at.filter(|&at| at > now)).unwrap_or_else(|| {
                let limits = Limits::of(live, machine, session).rows;
                default_send_at(session, &limits, now, clock)
            }),
        };
        let dialog = SchedulePick::new(&machine.id, editing.map(|(id, _)| id), initial, now, clock);
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::Schedule(dialog), cx);
        self.dialog_opener = opener;
    }

    /// 取り消し (消す, of one that failed): gasho-daemon takes the message back.
    fn cancel_scheduled(&mut self, id: &str, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine, _)) = live.open_session() else {
            return;
        };
        let sent = live.send(&ClientToHub::ScheduleCancel {
            request_id: request_id.clone(),
            machine: machine.id.clone(),
            id: id.to_owned(),
        });
        if let Some(detail) = &mut live.detail {
            detail.notice = None;
            match sent {
                Ok(()) => {
                    detail.error = None;
                    detail.scheduling.push(Waiting {
                        request_id,
                        asked: Asked::Cancel { id: id.to_owned() },
                    });
                }
                Err(e) => detail.error = Some(e.to_string().into()),
            }
        }
        cx.notify();
    }

    /// The message written, which could be sent, is sent at the time picked (`schedule.create`), not now: whether it was
    /// one to schedule. Files are sent at once only.
    pub(super) fn schedule_input(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return false;
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return false;
        };
        let Some(send_at) = detail.send_at else {
            return false;
        };
        if creating(detail) {
            return true;
        }
        // None of the tools is kept with it: it would come as a plain message, and the next one sent would be the goal.
        let goal = (super::agent_tools::offered(machine, session, &detail.picks).goal).is_some_and(|goal| goal.value);
        let refused = if !detail.attachments.is_empty() {
            Some("composer-schedule-no-files")
        } else if goal {
            Some("composer-schedule-no-goal")
        } else if send_at <= now() {
            Some("composer-schedule-past")
        } else {
            None
        };
        let sent = match refused {
            Some(refused) => Err(SharedString::from(i18n::text(refused))),
            None => live
                .send(&ClientToHub::ScheduleCreate {
                    request_id: request_id.clone(),
                    machine: machine.id.clone(),
                    session_id: session.session_id.clone(),
                    text: text.to_owned(),
                    send_at,
                })
                .map_err(|e| e.to_string().into()),
        };
        if let Some(detail) = &mut live.detail {
            detail.notice = None;
            match sent {
                Ok(()) => {
                    detail.error = None;
                    detail.scheduling.push(Waiting {
                        request_id,
                        asked: Asked::Create { text: text.to_owned() },
                    });
                    let key = (
                        detail.transcript().machine.clone(),
                        detail.transcript().session_id.clone(),
                    );
                    self.composer.update(cx, |composer, _| composer.remember(key, text));
                }
                Err(e) => detail.error = Some(e),
            }
        }
        cx.notify();
        true
    }

    /// gasho-daemon's answer to the open session's `schedule.create` or `schedule.cancel`, if it is `request_id`'s.
    pub(super) fn scheduled_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let Some(at) = (detail.scheduling.iter()).position(|w| w.request_id == request_id) else {
            return;
        };
        let asked = detail.scheduling.remove(at).asked;
        if !result.ok {
            let failed = i18n::text(match asked {
                Asked::Create { .. } => "composer-schedule-not-kept",
                Asked::Cancel { .. } => "composer-schedule-not-canceled",
            });
            detail.said(result, failed);
            cx.notify();
            return;
        }
        let Asked::Create { text } = asked else {
            cx.notify();
            return;
        };
        detail.send_at = None;
        let message = self.message_box(cx);
        let input = message.read(cx);
        if input.text().trim() == text && !input.is_composing() {
            message.update(cx, |input, cx| input.set_text("", cx));
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // gasho-web's 「メッセージを予約」, with `CalendarClock` as the messages over the box have.
    #[test]
    fn plus_has_the_item_only_where_the_working_server_keeps_them() {
        let keeps = MachineInfo {
            can_schedule_messages: true,
            ..MachineInfo::default()
        };
        assert!(
            plus_item(&keeps).is_some_and(|item| item.id == "schedule" && item.label.as_ref() == "メッセージを予約")
        );
        assert_eq!(plus_item(&keeps).map(|item| item.icon), Some("calendar-clock"));
        assert!(plus_item(&MachineInfo::default()).is_none());
    }

    #[test]
    fn only_the_sessions_own_messages_show_over_its_box() {
        let message = |id: &str, session_id: &str| ScheduledMessage {
            id: id.into(),
            session_id: session_id.into(),
            state: "waiting".into(),
            ..ScheduledMessage::default()
        };
        let machine = MachineInfo {
            scheduled_messages: vec![message("a", "s1"), message("b", "s2"), message("c", "s1")],
            ..MachineInfo::default()
        };
        let session = SessionInfo {
            session_id: "s1".into(),
            ..SessionInfo::default()
        };
        let ids: Vec<&str> = of_session(&machine, &session).map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["a", "c"]);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod lost_tests {
    use gasho_gpui::state::result_lost;
    use gasho_gpui::ws;
    use gpui::TestAppContext;

    use super::super::INPUT;
    use super::super::sidebar::heading::tests::{connect, live, machine};
    use super::super::tests::root_for_test;
    use super::*;

    // gasho-web's `endWaits`: the text stays in the box, at the time picked, to be sent again.
    #[test]
    fn a_message_can_be_scheduled_or_taken_back_again_after_the_connection_was_lost_in_it() {
        type Ask = fn(&mut Root, &mut Context<Root>);
        let asks: [(&str, Ask); 2] = [
            ("schedule.create", |root, cx| {
                assert!(root.schedule_input("続けて", cx), "it is one to schedule");
            }),
            ("schedule.cancel", |root, cx| root.cancel_scheduled("k1", cx)),
        ];
        for (kind, ask) in asks {
            let mut app = TestAppContext::single();
            let root = app.new(|cx| root_for_test("m1", "s1", cx));
            root.update(&mut app, |root, cx| {
                live(root).machines.list = vec![machine()].into();
                root.set_value(INPUT, "続けて", cx);
                root.detail_mut().expect("the session is open").send_at = Some(i64::MAX);
                let sent = connect(root, kind, cx);
                ask(root, cx);
                sent().expect(kind);
                root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
                assert_eq!(root.value(INPUT, cx), "続けて");
                let detail = root.detail_mut().expect("the session is open");
                assert_eq!(detail.error.as_deref(), Some(&*result_lost()), "{kind}");
                assert_eq!(detail.send_at, Some(i64::MAX));

                let sent = connect(root, kind, cx);
                ask(root, cx);
                sent().unwrap_or_else(|| panic!("{kind}, again"));
            });
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::time::Duration;

    use gasho_gpui::state::{ANTIGRAVITY, MachineList, result_lost};
    use gasho_gpui::ws;
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::input::HistoryNav;
    use super::super::parts::window_for_test;
    use super::super::sidebar::heading::tests::live;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::*;

    /// The working server m1 that keeps the messages `kept`, with what `told` says of it besides.
    fn machine(kept: Value, told: Value) -> MachineList {
        let mut machine = json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
            "canScheduleMessages": true, "scheduledMessages": kept,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        });
        machine
            .as_object_mut()
            .expect("an object")
            .extend(told.as_object().expect("an object").clone());
        vec![serde_json::from_value(machine).expect("a machine")].into()
    }

    /// A window on the session s1 of a working server that keeps the messages `kept`.
    fn window(app: &mut TestAppContext, kept: Value) -> (Entity<Root>, &mut VisualTestContext) {
        window_on(app, machine(kept, json!({})))
    }

    /// A window on the session s1 of `machines`.
    fn window_on(app: &mut TestAppContext, machines: MachineList) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let live = live(&mut root);
            live.machines.list = machines;
            live.follow_open_session();
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let on = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(on.center(), Modifiers::none());
        cx.run_until_parked();
    }

    /// Writes `text` with a time picked an hour from now, and sends it.
    fn send_later(root: &Entity<Root>, text: &str, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").send_at = Some(now() + 3_600_000);
            root.message_box(cx).update(cx, |input, cx| input.set_text(text, cx));
            root.send_input(cx);
        });
        cx.run_until_parked();
    }

    // gasho-web's `submit` is one for a message to be sent later too: it goes in the history of ↑ (`PromptDraft.history`).
    #[test]
    fn a_message_to_be_sent_later_is_in_the_history_of_the_box() {
        let (url, next) = ws_hub(&["schedule.create"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!([]));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        send_later(&root, "あとで続けて", cx);
        let sent = next();
        assert_eq!(sent["text"], "あとで続けて");
        root.update(cx, |root, cx| {
            let taken = CommandResult {
                ok: true,
                ..CommandResult::default()
            };
            root.scheduled_result(sent["requestId"].as_str().expect("its id"), &taken, cx);
            assert_eq!(root.message_box(cx).read(cx).text(), "");
        });
        root.update(cx, |root, cx| {
            root.recall_history(HistoryNav::Up, cx);
            let key = ("m1".to_owned(), "s1".to_owned());
            assert_eq!(
                root.composer.read(cx).prompt_histories[&key].entries(),
                ["あとで続けて".to_owned()]
            );
            assert_eq!(root.message_box(cx).read(cx).text(), "あとで続けて");
        });
    }

    // `t.length <= maxLength`, whenever it is sent.
    #[test]
    fn a_message_too_long_is_not_kept_to_be_sent_later() {
        let (url, _next) = ws_hub(&["schedule.create"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!([]));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        let long = "あ".repeat(super::super::MAX_INPUT + 1);
        send_later(&root, &long, cx);
        root.read_with(cx, |root, cx| {
            let detail = root.detail_ref().expect("the session is open");
            assert!(detail.scheduling.is_empty(), "not asked of the working server");
            assert_eq!(
                detail.error.as_deref(),
                Some("入力が長すぎます。20,000 文字までにしてください。")
            );
            assert_eq!(root.message_box(cx).read(cx).text(), long);
        });
        send_later(&root, &long[..long.len() - "あ".len()], cx);
        root.read_with(cx, |root, _| {
            assert_eq!(root.detail_ref().expect("the session is open").scheduling.len(), 1);
        });
    }

    // `ChosenSendAt`: its 予約をやめる is a × (`rounded-md p-0.5` around `size-3.5`).
    #[test]
    fn the_time_picked_is_dropped_with_a_x() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!([]));
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").send_at = Some(now() + 3_600_000);
            cx.notify();
        });
        cx.run_until_parked();
        let clear = cx.debug_bounds("schedule-chosen-clear").expect("the × is drawn");
        assert_eq!(clear.size, size(px(18.), px(18.)));
        click(cx, "schedule-chosen-clear");
        assert!(cx.debug_bounds("schedule-chosen").is_none());
        root.read_with(cx, |root, _| {
            assert_eq!(root.detail_ref().expect("the session is open").send_at, None);
        });
    }

    // `ScheduledMessages`: `disabled={busy === m.id}`, of the row alone whose 取り消し is awaited.
    #[test]
    fn a_message_taken_back_stops_its_own_buttons_alone_until_the_answer() {
        let at = now() + 3_600_000;
        let kept = |id: &str| json!({"id": id, "sessionId": "s1", "text": "続けて", "sendAt": at, "state": "waiting"});
        let (url, next) = ws_hub(&["schedule.cancel"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!([kept("k1"), kept("k2")]));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        cx.run_until_parked();
        click(cx, "scheduled-cancel-k1");
        let first = next();
        assert_eq!(first["id"], "k1");
        // Its own do nothing meanwhile; the other's do.
        click(cx, "scheduled-cancel-k1");
        click(cx, "scheduled-edit-k1");
        root.read_with(cx, |root, cx| {
            assert!(matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_none()));
        });
        click(cx, "scheduled-cancel-k2");
        let second = next();
        assert_eq!(second["id"], "k2", "not k1 again");
        // Each answer is its own message's.
        let refused = |why: &str| CommandResult {
            error: Some(why.into()),
            ..CommandResult::default()
        };
        let answer = |sent: &Value, why: &str, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                root.scheduled_result(sent["requestId"].as_str().expect("its id"), &refused(why), cx);
                root.detail_ref().expect("the session is open").error.clone()
            })
        };
        assert_eq!(
            answer(&first, "k1 はありません", cx).as_deref(),
            Some("k1 はありません")
        );
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        click(cx, "scheduled-cancel-k1");
        assert_eq!(next()["id"], "k1", "its buttons can be pressed again");
        assert_eq!(
            answer(&second, "k2 はありません", cx).as_deref(),
            Some("k2 はありません")
        );
    }

    // 4rtofl/Gasho.Epic#1235 (3-2): the answer does not come on the next connection.
    #[test]
    fn a_message_whose_taking_back_the_connection_was_lost_in_can_be_taken_back_again() {
        let kept =
            json!({"id": "k1", "sessionId": "s1", "text": "続けて", "sendAt": now() + 3_600_000, "state": "waiting"});
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!([kept]));
        for time in ["at first", "again"] {
            let (url, next) = ws_hub(&["schedule.cancel"]);
            root.update(cx, |root, cx| connect_for_test(root, &url, cx));
            cx.run_until_parked();
            click(cx, "scheduled-cancel-k1");
            assert_eq!(next()["id"], "k1", "{time}");
            root.update(cx, |root, cx| {
                root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
                let detail = root.detail_ref().expect("the session is open");
                assert!(!cancelling(detail, "k1"), "{time}: its buttons can be pressed");
                assert_eq!(detail.error.as_deref(), Some(&*result_lost()), "{time}");
            });
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
        }
    }

    /// Opens 「メッセージを予約」: the time picked first, and when it opened.
    fn open_picker(root: &Entity<Root>, cx: &mut VisualTestContext) -> (i64, i64) {
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_schedule(None, window, cx)));
        cx.run_until_parked();
        root.update(cx, |root, cx| match live(root).dialog(cx) {
            Some(Dialog::Schedule(d)) => (d.at, d.now),
            _ => panic!("the picker is open"),
        })
    }

    // 4rtofl/Gasho.Epic#1783: a session of Antigravity has no usage of its own, only its account has.
    #[test]
    fn the_picker_starts_after_the_reset_the_footer_shows_of_the_model_s_group_of_antigravity() {
        const HOUR: i64 = 3_600_000;
        let reset = now() + 2 * HOUR;
        let limit = |resets_at: i64| json!({"percent": 12, "resetsAt": resets_at});
        let mut app = TestAppContext::single();
        let agy = json!({
            "canReadUsage": true, "canReadAccountUsage": true, "canReadAntigravityUsage": true,
            "agents": {"antigravity": {"status": "available", "models": [
                {"id": "gemini-4-neon", "name": "Gemini 4 Neon", "efforts": []},
            ]}},
            "sessions": [{
                "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "agent": "antigravity",
                "model": "gemini-4-neon",
            }],
        });
        let (root, cx) = window_on(&mut app, machine(json!([]), agy));
        root.update(cx, |root, cx| {
            let usage = json!({"antigravity": {"at": 0, "groups": [
                {"name": "Claude and GPT models", "models": ["Claude Opus 5.5"], "fiveHour": limit(reset - HOUR)},
                {
                    "name": "Gemini Models", "models": ["Gemini 4 Neon"],
                    "fiveHour": limit(reset), "weekly": limit(reset + 50 * HOUR),
                },
            ]}});
            live(root).machines.account_usage.insert(
                ("m1".into(), ANTIGRAVITY.into(), None),
                serde_json::from_value(usage).expect("the usage"),
            );
            cx.notify();
        });
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("footer-limit-0").is_some(),
            "the footer shows its reset"
        );
        assert_eq!(open_picker(&root, cx).0, next_slot(reset, clock));
    }

    // …and one of Claude Code has none until its first reply since gasho-daemon started.
    #[test]
    fn the_picker_starts_after_the_reset_told_to_another_session_of_the_same_account() {
        const HOUR: i64 = 3_600_000;
        let reset = now() + 2 * HOUR;
        let session = |id: &str, account: &str| {
            json!({
                "sessionId": id, "cwd": "/repo", "managed": true, "status": "idle", "account": account,
            })
        };
        let told = |id: &str, account: &str, at: i64, resets_at: i64| {
            let mut session = session(id, account);
            session["limits"] = json!({"at": at, "fiveHour": {"percent": 12, "resetsAt": resets_at}});
            session
        };
        // The other account's is the newer.
        let others = told("s3", "work", 2, reset + HOUR);
        for (sessions, same_account) in [
            (
                json!([session("s1", "home"), told("s2", "home", 1, reset), others]),
                true,
            ),
            (json!([session("s1", "home"), others]), false),
        ] {
            let mut app = TestAppContext::single();
            let accounts = json!({"claude": {"accounts": [
                {"id": "home", "status": "available", "default": true},
                {"id": "work", "status": "available", "default": false},
            ]}});
            let machines = machine(
                json!([]),
                json!({"canPickAccount": true, "accounts": accounts, "sessions": sessions}),
            );
            let (root, cx) = window_on(&mut app, machines);
            let (at, opened) = open_picker(&root, cx);
            let from = if same_account { reset } else { opened };
            assert_eq!(at, next_slot(from, clock), "told of the same account: {same_account}");
        }
    }

    /// The messages k1, waiting to go at `at`, and k2, which failed then.
    fn waiting_and_failed(at: i64) -> Value {
        json!([
            {"id": "k1", "sessionId": "s1", "text": "続けて", "sendAt": at, "state": "waiting"},
            {"id": "k2", "sessionId": "s1", "text": "続けて", "sendAt": at, "state": "failed", "error": "切れました"},
        ])
    }

    // Over the box, of the messages kept and of the time picked, and in the picker.
    #[test]
    fn how_long_until_a_message_goes_is_said_beside_each_time_and_counts_down() {
        #[track_caller]
        fn says(cx: &mut VisualTestContext, at: i64, left: &str) {
            let time = send_at_label(at, clock);
            for said in [
                format!("scheduled-says-{time}に送信（{left}）"),
                format!("scheduled-says-{time}の予約は失敗しました"),
                format!("schedule-chosen-{time}に送信（{left}）"),
                format!("schedule-says-{time}に送信（{left}）。画面を閉じていても送られます。"),
            ] {
                assert!(cx.debug_bounds(said.clone().leak()).is_some(), "{said}");
            }
        }
        // 3 hours, 10 minutes and a half.
        let at = now() + 11_430_000;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, waiting_and_failed(at));
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").send_at = Some(at);
        });
        assert_eq!(open_picker(&root, cx).0, at);
        says(cx, at, "3時間10分後");
        // The tests' clock moves the timers alone, not `now`: a minute goes by as the times come a minute nearer, which
        // the window is not told.
        let at = at - 60_000;
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").send_at = Some(at);
            let live = live(root);
            live.machines.list = machine(waiting_and_failed(at), json!({}));
            if let Some(Dialog::Schedule(d)) = &mut live.overlay.as_mut(cx).dialog {
                d.at = at;
            }
        });
        cx.executor().advance_clock(Duration::from_secs(61));
        cx.run_until_parked();
        says(cx, at, "3時間9分後");
    }

    #[test]
    fn the_minutes_are_waited_for_only_while_a_message_is_to_go() {
        let waits = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            cx.run_until_parked();
            root.read_with(cx, |root, _| {
                root.detail_ref().expect("the session is open").send_tick.is_some()
            })
        };
        let at = now() + 3_600_000;
        let [waiting, failed] = [0_usize, 1].map(|i| json!([waiting_and_failed(at)[i]]));
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, waiting);
        assert!(waits(&root, cx));
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, failed);
        assert!(!waits(&root, cx));
        for send_at in [Some(at), None] {
            root.update(cx, |root, cx| {
                root.detail_mut().expect("the session is open").send_at = send_at;
                cx.notify();
            });
            assert_eq!(waits(&root, cx), send_at.is_some());
        }
        open_picker(&root, cx);
        assert!(waits(&root, cx));
    }

    // `text-rose-300`, of the icon and the time and why it failed alike.
    #[test]
    fn a_message_that_failed_is_written_in_rose_300() {
        assert_eq!(row_ink(true), rgb(ROSE_300));
        assert_eq!(row_ink(false), rgb(SKY_300));
    }
}
