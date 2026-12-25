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

use gasho_gpui::i18n;
use gasho_gpui::local_time::offset_seconds;
use gasho_gpui::schedule::{default_send_at, next_slot, send_at_label, sends_at_label};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, ScheduledMessage, SessionInfo};
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px, rgba};

use super::anim::HoverColorsExt;
use super::dialogs::{Dialog, SchedulePick};
use super::icons::icon;
use super::plus_menu::PlusItem;
use super::theme::*;
use super::touch::ScrollsDown as _;
use super::{Detail, INPUT, Root, Screen, touch};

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
fn clock(at: i64) -> i64 {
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

/// The time picked for the message being written, said over the box: not while a card of Claude's takes the box's
/// place (`carded`), where gasho-web hides its `ChosenSendAt`.
fn chosen_at(detail: &Detail, carded: bool) -> Option<i64> {
    detail.send_at.filter(|_| !carded)
}

/// Whether [`render`] draws anything over the box, or over the card that takes its place (`carded`).
pub(super) fn shown(machine: &MachineInfo, session: &SessionInfo, detail: &Detail, carded: bool) -> bool {
    of_session(machine, session).next().is_some() || chosen_at(detail, carded).is_some()
}

/// Over the box: the session's kept messages, and the time the message being written is sent at, if one is picked.
/// Over the card that takes the box's place (`carded`), the kept messages alone, as gasho-web's `ScheduledMessages`.
pub(super) fn render(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    carded: bool,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if !shown(machine, session, detail, carded) {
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
            .hover_now(move |s| if !busy { s.bg(rgba(0xffffff14)) } else { s })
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
    let rows = of_session(machine, session).map(|m| {
        let failed = m.failed();
        let (id, at) = (m.id.clone(), m.send_at as i64);
        let busy = cancelling(detail, &id);
        let cancel_id = id.clone();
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
                    .child(if failed {
                        i18n::text_with("composer-schedule-failed", [("time", send_at_label(at, clock).into())])
                    } else {
                        sends_at_label(at, clock)
                    })
                    .children(m.error.clone().filter(|_| failed))
                    .child(div().truncate().text_color(MUTED_FG()).child(m.text.clone())),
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
    let chosen = chosen_at(detail, carded).map(|at| {
        row(false)
            .items_center()
            .debug_selector(|| "schedule-chosen".into())
            .child(icon(ICON, 14., rgb(SKY_300)))
            .child(div().flex_1().min_w_0().truncate().child(sends_at_label(at, clock)))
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
        if live.modal_busy() {
            return;
        }
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return;
        };
        let now = now();
        let initial = match &editing {
            Some((_, at)) if *at > now => *at,
            Some(_) => next_slot(now, clock),
            None => (detail.send_at.filter(|&at| at > now)).unwrap_or_else(|| default_send_at(session, now, clock)),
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
        let refused = if !detail.attachments.is_empty() {
            Some("composer-schedule-no-files")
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
                    let key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
                    let history = self.prompt_histories.entry(key).or_default();
                    history.on_edit();
                    history.push(text);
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
        let input = self.inputs[INPUT].read(cx);
        if input.text().trim() == text && !input.is_composing() {
            self.inputs[INPUT].update(cx, |input, cx| input.set_text("", cx));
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

    use gasho_gpui::state::result_lost;
    use gasho_gpui::ws;
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::input::HistoryNav;
    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::*;

    /// A window on the session s1 of a working server that keeps the messages `kept`.
    fn window(app: &mut TestAppContext, kept: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "canScheduleMessages": true, "scheduledMessages": kept,
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
                }))
                .expect("a machine"),
            ]
            .into();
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
            root.inputs[INPUT].update(cx, |input, cx| input.set_text(text, cx));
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
            assert_eq!(root.inputs[INPUT].read(cx).text(), "");
        });
        root.update(cx, |root, cx| {
            root.recall_history(HistoryNav::Up, cx);
            let key = ("m1".to_owned(), "s1".to_owned());
            assert_eq!(root.prompt_histories[&key].entries(), ["あとで続けて".to_owned()]);
            assert_eq!(root.inputs[INPUT].read(cx).text(), "あとで続けて");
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
            assert_eq!(root.inputs[INPUT].read(cx).text(), long);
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
        root.read_with(cx, |root, _| {
            assert!(matches!(&root.screen, Screen::Connected(live) if live.dialog.is_none()));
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

    // `text-rose-300`, of the icon and the time and why it failed alike.
    #[test]
    fn a_message_that_failed_is_written_in_rose_300() {
        assert_eq!(row_ink(true), rgb(ROSE_300));
        assert_eq!(row_ink(false), rgb(SKY_300));
    }
}
