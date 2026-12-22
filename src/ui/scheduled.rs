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
use super::{Detail, INPUT, Root, Screen};

/// A `schedule.create` or `schedule.cancel` the open session waits the answer to.
pub(super) struct Waiting {
    request_id: String,
    /// `schedule.create`'s text: the box is emptied of it once gasho-daemon keeps it, if it still holds it.
    text: Option<String>,
}

fn now() -> i64 {
    now_ms() as i64
}

fn offset(at: i64) -> i64 {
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
    let offset = offset(now());
    let busy = detail.scheduling.is_some();
    let link = |id: SharedString, label: Cow<'static, str>, press: LinkPress| {
        let selector = id.clone();
        div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .flex_none()
            .rounded(px(RADIUS_MD))
            .px(px(6.))
            .py(px(2.))
            .child(label)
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
            .text_color(rgb(if failed { RED_400 } else { SKY_300 }))
    };
    let rows = of_session(machine, session).map(|m| {
        let failed = m.failed();
        let (id, at) = (m.id.clone(), m.send_at as i64);
        let cancel_id = id.clone();
        row(failed)
            .debug_selector({
                let id = id.clone();
                move || format!("scheduled-{id}")
            })
            .child(
                div()
                    .mt(px(1.))
                    .child(icon(ICON, 14., rgb(if failed { RED_400 } else { SKY_300 }))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(if failed {
                        i18n::text_with("composer-schedule-failed", [("time", send_at_label(at, offset).into())])
                    } else {
                        sends_at_label(at, offset)
                    })
                    .children(m.error.clone().filter(|_| failed))
                    .child(div().truncate().text_color(MUTED_FG()).child(m.text.clone())),
            )
            .child(link(
                format!("scheduled-edit-{id}").into(),
                i18n::text("composer-schedule-change"),
                Box::new(move |this: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
                    this.open_schedule(Some((id.clone(), at)), window, cx)
                }),
            ))
            .child(link(
                format!("scheduled-cancel-{cancel_id}").into(),
                i18n::text(if failed {
                    "composer-schedule-dismiss"
                } else {
                    "composer-schedule-cancel"
                }),
                Box::new(move |this: &mut Root, _: &mut Window, cx: &mut Context<Root>| {
                    this.cancel_scheduled(&cancel_id, cx)
                }),
            ))
    });
    let chosen = chosen_at(detail, carded).map(|at| {
        row(false)
            .items_center()
            .debug_selector(|| "schedule-chosen".into())
            .child(icon(ICON, 14., rgb(SKY_300)))
            .child(div().flex_1().min_w_0().truncate().child(sends_at_label(at, offset)))
            .child(link(
                "schedule-chosen-edit".into(),
                i18n::text("composer-schedule-change"),
                Box::new(|this: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
                    this.open_schedule(None, window, cx)
                }),
            ))
            .child(link(
                "schedule-chosen-clear".into(),
                i18n::text("composer-schedule-clear"),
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
            .children(rows)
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
        let offset = offset(now);
        let initial = match &editing {
            Some((_, at)) if *at > now => *at,
            Some(_) => next_slot(now, offset),
            None => (detail.send_at.filter(|&at| at > now)).unwrap_or_else(|| default_send_at(session, now, offset)),
        };
        let dialog = SchedulePick::new(&machine.id, editing.map(|(id, _)| id), initial, now, offset);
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
                    detail.scheduling = Some(Waiting { request_id, text: None });
                }
                Err(e) => {
                    let error =
                        i18n::text_with("composer-schedule-not-canceled-why", [("error", e.to_string().into())]);
                    detail.error = Some(error.into());
                }
            }
        }
        cx.notify();
    }

    /// The message written is sent at the time picked (`schedule.create`), not now: whether it was one to schedule.
    /// Files are sent at once only.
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
        if detail.scheduling.is_some() {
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
            None if text.is_empty() => return true,
            None => live
                .send(&ClientToHub::ScheduleCreate {
                    request_id: request_id.clone(),
                    machine: machine.id.clone(),
                    session_id: session.session_id.clone(),
                    text: text.to_owned(),
                    send_at,
                })
                .map_err(|e| {
                    i18n::text_with("composer-schedule-not-kept-why", [("error", e.to_string().into())]).into()
                }),
        };
        if let Some(detail) = &mut live.detail {
            detail.notice = None;
            match sent {
                Ok(()) => {
                    detail.error = None;
                    detail.scheduling = Some(Waiting {
                        request_id,
                        text: Some(text.to_owned()),
                    });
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
        let Some(waiting) = detail.scheduling.take_if(|w| w.request_id == request_id) else {
            return;
        };
        if !result.ok {
            let failed = i18n::text(if waiting.text.is_some() {
                "composer-schedule-not-kept"
            } else {
                "composer-schedule-not-canceled"
            });
            detail.said(result, failed);
            cx.notify();
            return;
        }
        let Some(text) = waiting.text else {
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
