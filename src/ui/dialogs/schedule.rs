// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Picking when a message is sent (4rtofl/Gasho.Epic#849, the trial feature scheduled-messages), as gasho-web's
//! `SchedulePicker` (`components/schedule-message.tsx`): a calendar of days and the 15-minute slots of the day picked,
//! none before now. For the message being written, the time is kept with the chat box until it is sent
//! (`schedule.create`); one gasho-daemon keeps is moved (`schedule.edit`).

use std::rc::Rc;

use gasho_gpui::i18n::{self, dates};
use gasho_gpui::schedule::{self, Clock};
use gasho_gpui::state::{ClientToHub, CommandResult};
use gasho_gpui::usage::now_ms;
use gpui::{App, Context, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::select::{OnPick, Select, SelectOption};
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, Root, Screen, error_text, lost, pressable_button, primary, secondary, title,
};

pub struct SchedulePick {
    pub machine: String,
    /// The kept message it moves; `None` for the message being written.
    pub editing: Option<String>,
    /// The time picked (ms since the epoch).
    pub at: i64,
    /// The first day of the month shown (days since 1970-01-01).
    pub month: i64,
    /// When it opened: nothing before the slot after it is picked.
    pub now: i64,
    pub clock: Clock,
    /// The `requestId` of the `schedule.edit` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl SchedulePick {
    pub fn new(machine: &str, editing: Option<String>, initial: i64, now: i64, clock: Clock) -> Self {
        Self {
            machine: machine.to_owned(),
            editing,
            at: initial,
            month: schedule::first_of_month(schedule::day_of(initial, clock), 0),
            now,
            clock,
            busy: None,
            error: None,
        }
    }

    fn earliest(&self) -> i64 {
        schedule::next_slot(self.now, self.clock)
    }

    fn today(&self) -> i64 {
        schedule::day_of(self.now, self.clock)
    }

    /// Whether 確定 can be pressed: not while it waits, nor on a time past.
    pub(super) fn ready(&self) -> bool {
        self.busy.is_none() && self.at >= self.earliest()
    }

    /// Picks a day: the same hour and minute on it, or, on today, the first slot after now.
    pub(super) fn pick_day(&mut self, day: i64) {
        let earliest = self.earliest();
        let moved = schedule::on_day(self.at, day, self.clock);
        self.at = if moved >= earliest {
            moved
        } else {
            (schedule::slots_of_day(moved, self.clock).into_iter())
                .find(|&slot| slot >= earliest)
                .unwrap_or(earliest)
        };
    }

    /// Shows the month `by` after the one shown: not one before this month.
    pub(super) fn move_month(&mut self, by: i64) {
        let this_month = schedule::first_of_month(self.today(), 0);
        self.month = schedule::first_of_month(self.month, by).max(this_month);
    }

    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if result.ok {
            return Some(true);
        }
        let error = (result.error.clone()).map_or_else(|| i18n::text("composer-schedule-not-changed"), Into::into);
        self.error = Some(error.into());
        Some(false)
    }
}

pub(super) fn render(d: &SchedulePick, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let earliest = d.earliest();
    let today = d.today();
    let picked = schedule::day_of(d.at, d.clock);
    let (year, month) = schedule::month_of(d.month);
    let can_go_back = d.month > schedule::first_of_month(today, 0);
    let nav = |id: &'static str, name: &'static str, by: i64, enabled: bool| {
        pressable_button(
            div()
                .id(id)
                .debug_selector(move || id.into())
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_LG))
                .when(!enabled, |b| b.opacity(0.3))
                .when(enabled, |b| b.cursor_pointer())
                .child(icon(name, 16., MUTED_FG()))
                .hover_now(move |s| if enabled { s.bg(HIGHLIGHT()) } else { s }),
            focus.get(&Control::ScheduleMonth(by > 0)),
            enabled && !busy,
            cx,
            move |this, _, cx| this.schedule_pick(|d| d.move_month(by), cx),
        )
    };
    let header = div()
        .mb_2()
        .flex()
        .items_center()
        .justify_between()
        .child(nav("schedule-prev-month", "chevron-left", -1, can_go_back))
        .child(
            div()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(dates::year_month(year, month)),
        )
        .child(nav("schedule-next-month", "chevron-right", 1, true));
    let weekdays = div().flex().children(dates::weekdays().into_iter().map(|w| {
        div()
            .flex_1()
            .pb_1()
            .text_center()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(w)
    }));
    let weeks = schedule::month_weeks(d.month).into_iter().map(|week| {
        div().flex().children(week.into_iter().map(|day| {
            let cell = div().flex_1().p(px(2.));
            let Some(day) = day else {
                return cell.into_any_element();
            };
            let enabled = day >= today && !busy;
            let on = day == picked;
            let date = schedule::date_of(day);
            let id = SharedString::from(format!("schedule-day-{date}"));
            let selector = id.clone();
            cell.child(pressable_button(
                div()
                    .id(id)
                    .debug_selector(move || selector.to_string())
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_LG))
                    .tw_text_sm()
                    .when(on, |b| b.bg(PRIMARY()).text_color(PRIMARY_FG()))
                    .when(day < today, |b| b.opacity(0.3))
                    .when(enabled && !on, |b| b.cursor_pointer())
                    .child(date.to_string())
                    .hover_now(move |s| if enabled && !on { s.bg(HIGHLIGHT()) } else { s }),
                focus.get(&Control::ScheduleDay(day)),
                enabled,
                cx,
                move |this, _, cx| this.schedule_pick(|d| d.pick_day(day), cx),
            ))
            .into_any_element()
        }))
    });
    let slots = schedule::slots_of_day(d.at, d.clock);
    let options = (slots.iter())
        .map(|&slot| {
            let option = SelectOption::new(schedule::slot_label(slot, d.clock));
            if slot < earliest { option.disabled() } else { option }
        })
        .collect();
    let selected = slots.iter().position(|&slot| slot == d.at);
    let pick = (!busy).then(|| {
        let listener = cx.listener(move |root, &i: &usize, _, cx| {
            if let Some(&slot) = slots.get(i) {
                root.schedule_pick(|d| d.at = slot, cx);
            }
        });
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
    });
    let time_focus = focus
        .get(&Control::ScheduleTime)
        .map_or_else(|| cx.focus_handle(), |f| f.handle.clone());
    let time = div()
        .mt_4()
        .flex()
        .items_center()
        .gap_3()
        .tw_text_sm()
        .child(
            div()
                .flex_none()
                .text_color(MUTED_FG())
                .child(i18n::text("composer-schedule-time")),
        )
        .child(
            div()
                .flex_1()
                .child(Select::new("schedule-time", time_focus, options, selected, pick)),
        );
    let past = d.at < earliest;
    let said = if past {
        i18n::text("composer-schedule-pick-later").into()
    } else {
        says(d.at, now_ms() as i64, d.clock)
    };
    let ready = d.ready();
    let confirm = i18n::text(if busy {
        "common-changing"
    } else {
        "composer-schedule-confirm"
    });
    div()
        .debug_selector(|| "schedule-dialog".into())
        .flex()
        .flex_col()
        .child(title(
            i18n::text(if d.editing.is_some() {
                "composer-schedule-edit-heading"
            } else {
                "composer-schedule-heading"
            }),
            None,
            busy,
            focus.get(&Control::Close),
            cx,
        ))
        .child(div().mt_4().child(header).child(weekdays).children(weeks))
        .child(time)
        .child(
            div()
                .mt_3()
                .tw_text_sm()
                .debug_selector({
                    let said = said.clone();
                    move || format!("schedule-says-{said}")
                })
                .child(said),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("schedule-cancel", i18n::text("common-stop-doing"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary("schedule-confirm", confirm, ready),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, window, cx| this.confirm_schedule(window, cx),
                )),
        )
}

/// When the message goes, which it does with the screen closed too.
fn says(at: i64, now: i64, clock: Clock) -> String {
    let sending = schedule::sending_label(at, now, clock);
    i18n::text_with("composer-schedule-sends-note", [("sending", sending.into())])
}

impl Root {
    /// Changes the open dialog picking a time.
    pub(in crate::ui) fn schedule_pick(&mut self, change: impl FnOnce(&mut SchedulePick), cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && let Some(Dialog::Schedule(d)) = &mut live.dialog
        {
            change(d);
            cx.notify();
        }
    }

    /// 確定: the message being written is to be sent then, or the kept one is moved (`schedule.edit`).
    fn confirm_schedule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(Dialog::Schedule(d)) = &mut live.dialog else {
            return;
        };
        if !d.ready() {
            return;
        }
        let Some(id) = d.editing.clone() else {
            let at = d.at;
            live.dialog = None;
            if let Some(detail) = &mut live.detail {
                detail.send_at = Some(at);
            }
            window.focus(&self.focus(crate::ui::INPUT, cx), cx);
            cx.notify();
            return;
        };
        let edit = ClientToHub::ScheduleEdit {
            request_id: request_id.clone(),
            machine: d.machine.clone(),
            id,
            send_at: d.at,
        };
        let sent = live.send(&edit);
        let Some(Dialog::Schedule(d)) = &mut live.dialog else {
            return;
        };
        match sent {
            Ok(()) => {
                d.busy = Some(request_id);
                d.error = None;
            }
            Err(e) => d.error = Some(e.to_string().into()),
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JST: Clock = |_| 9 * 3600;
    /// 2026-12-17 9:07 in Japan.
    const NOW: i64 = 1_797_466_020_000;

    fn pick(initial: i64) -> SchedulePick {
        SchedulePick::new("m", None, initial, NOW, JST)
    }

    #[test]
    fn a_time_past_cannot_be_confirmed_and_a_day_keeps_the_hour_and_minute() {
        let earliest = schedule::next_slot(NOW, JST);
        assert!(!pick(earliest - schedule::SLOT_MS).ready());
        let mut d = pick(earliest + 4 * 3_600_000);
        assert!(d.ready());
        let today = schedule::day_of(NOW, JST);
        d.pick_day(today + 3);
        assert_eq!(d.at, earliest + 4 * 3_600_000 + 3 * 86_400_000);
        // Back on today at a time already past: the first slot after now.
        d.at = schedule::on_day(earliest - 2 * 3_600_000, today + 3, JST);
        d.pick_day(today);
        assert_eq!(d.at, earliest);
    }

    // 4rtofl/Gasho.Epic#1754: on the line of when it goes, in place of a description under the title.
    #[test]
    fn it_says_when_the_message_goes_and_that_the_screen_may_be_closed() {
        let said = says(NOW, NOW - 11_408_000, JST);
        assert_eq!(
            said,
            "12月17日 9時07分に送信（3時間10分後）。画面を閉じていても送られます。"
        );
    }

    #[test]
    fn the_calendar_goes_no_further_back_than_this_month() {
        let mut d = pick(schedule::next_slot(NOW, JST));
        let this_month = d.month;
        d.move_month(-1);
        assert_eq!(d.month, this_month);
        d.move_month(2);
        assert_eq!(schedule::month_of(d.month), (2027, 2));
        d.move_month(-1);
        assert_eq!(schedule::month_of(d.month), (2027, 1));
    }

    // gasho-web's `SchedulePicker` has a × by its title.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_x_by_its_title_closes_it() {
        use crate::ui::{parts::window_for_test, tests::root_for_test};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.open_dialog(Dialog::Schedule(pick(schedule::next_slot(NOW, JST))), cx);
            root
        });
        cx.simulate_resize(gpui::size(px(1200.), px(900.)));
        cx.run_until_parked();
        let dialog = cx.debug_bounds("schedule-dialog").expect("it is open");
        let close = cx.debug_bounds("dialog-close").expect("a × in it");
        assert!(close.right() > dialog.right() - px(48.) && close.bottom() < dialog.top() + px(48.));
        cx.simulate_click(close.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        root.read_with(cx, |root, _| {
            assert!(matches!(&root.screen, Screen::Connected(live) if live.dialog.is_none()));
        });
    }

    #[test]
    fn an_edit_answered_closes_and_one_refused_says_why() {
        let mut d = pick(schedule::next_slot(NOW, JST));
        d.busy = Some("r1".into());
        assert!(d.answered("other", &CommandResult::default()).is_none());
        let refused = CommandResult {
            error: Some("その予約はありません".into()),
            ..CommandResult::default()
        };
        assert_eq!(d.answered("r1", &refused), Some(false));
        assert_eq!(d.error.as_deref(), Some("その予約はありません"));
        d.busy = Some("r2".into());
        let ok = CommandResult {
            ok: true,
            ..CommandResult::default()
        };
        assert_eq!(d.answered("r2", &ok), Some(true));
    }
}
