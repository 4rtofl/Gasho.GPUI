// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The subtasks a turn used, listed under its reply once it is over (4rtofl/Gasho.Epic#2071).

use gasho_gpui::i18n;
use gasho_gpui::trial::orchestration::subtasks::{self, Doing, Outcome, Used};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::super::anim::HoverColorsExt as _;
use super::super::super::detail::chat_px;
use super::super::super::reply_card::{CardsOf, Drawn, Of, Turn};
use super::super::super::session_tabs::agent_mark_sized;
use super::super::super::tab_stops::act;
use super::super::super::theme::*;
use super::super::super::{Root, tooltip};
use super::list::{AGENT, row_state};

/// How many are listed until the others are asked for.
const LISTED: usize = 8;
/// How wide the name of one is at most: the whole of a longer one is in its tooltip.
const NAME: f32 = 280.;

/// Whether the subtasks `turn` used are listed under its card, where the skills it used are: on its page, once it is
/// over and its agent waits for nothing to go on after.
pub(super) fn listed_under(turn: &Turn<'_>, cards: &CardsOf) -> bool {
    let goes_on = turn.at_work || (turn.latest && cards.live.awaiting.is_some());
    matches!(turn.of, Of::Page { .. }) && !goes_on
}

/// The subtasks `turn` handed out, and those whose results it took, in a line that wraps; none where it used none.
pub(in crate::ui) fn used_subtasks(turn: &Turn<'_>, drawn: &Drawn<'_>, cx: &Context<Root>) -> Option<AnyElement> {
    if !listed_under(turn, drawn.cards) {
        return None;
    }
    let (handed_out, taken) = turn.subtask_answers();
    if handed_out.is_empty() && taken.is_empty() {
        return None;
    }
    let cache = &drawn.detail.transcript_cache;
    let mut parsed_handed = Vec::new();
    for result in &handed_out {
        parsed_handed.extend_from_slice(&cache.delegated_tasks(result));
    }
    let mut parsed_taken = Vec::new();
    for result in &taken {
        parsed_taken.extend_from_slice(&cache.collected_subtasks(result));
    }
    let used = subtasks::used_from(parsed_handed, parsed_taken, &drawn.cards.live.delegated.rows);
    if used.is_empty() {
        return None;
    }
    let fold = format!("used-subtasks-{}", turn.key);
    let all = drawn.detail.toggled.contains(&fold);
    let shown = if all { used.len() } else { LISTED };
    let others = used.len().saturating_sub(LISTED);
    let list = div()
        .debug_selector(|| "used-subtasks".into())
        .mt_4()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .tw_text_xs_by(drawn.scale)
        .text_color(MUTED_FG())
        .child(div().mr(px(2.)).child(i18n::text("conversation-subtasks-used")))
        .children((used.iter().take(shown).enumerate()).map(|(n, used)| subtask(&turn.key, n, used, drawn, cx)))
        .when(others > 0, |list| {
            let stop = drawn.detail.stops.stop(fold.clone(), cx);
            let button = div()
                .id(SharedString::from(fold.clone()))
                .debug_selector(|| "used-subtasks-more".into())
                .flex()
                .items_center()
                .min_h(px(32.))
                .px_1()
                .text_color(rgb(SKY_300))
                .cursor_pointer()
                .hover_now(|b| b.underline())
                .child(if all {
                    i18n::text("turns-activity-less")
                } else {
                    i18n::text_with("conversation-subtasks-more", [("count", others.into())]).into()
                });
            let toggle = act(cx, move |root, _, cx| root.toggle_fold(&fold, cx));
            list.child(stop.button(button, Some(toggle)))
        });
    Some(list.into_any_element())
}

/// The `n`th subtask the turn `key` used: its agent, its name, how it goes unless it is done, and that it opens, which
/// a press anywhere on it does while its session is there; and why it could not be started.
fn subtask(key: &str, n: usize, used: &Used<'_>, drawn: &Drawn<'_>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let scale = drawn.scale;
    let id = |part: &str| SharedString::from(format!("used-subtask-{part}-{key}-{n}"));
    let selector = |part: &str| {
        let selector = format!("used-subtask-{part}-{n}");
        move || selector
    };
    let mark = (used.agent())
        .and_then(|agent| agent_mark_sized(id("agent"), agent, AGENT))
        .map(|mark| mark.debug_selector(selector("agent")).flex_none());
    let name = used.name().to_owned();
    let state = (used.row)
        .filter(|row| row.doing != Doing::Ended(Outcome::Done))
        .map(|row| row_state(row, id("state"), |part| format!("used-subtask-{part}-{n}")).flex_none());
    let line = div()
        .max_w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .children(mark)
        .child(
            div()
                .id(id("name"))
                .debug_selector(selector("name"))
                .min_w_0()
                .max_w(px(NAME))
                .truncate()
                .text_size(chat_px(13., scale))
                .text_color(FOREGROUND())
                .tooltip(tooltip::text(name.clone()))
                .child(name),
        )
        .children(state)
        .children(used.row.is_some().then(|| {
            div()
                .debug_selector(selector("open"))
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(SKY_300))
                .child(i18n::text("conversation-subtask-open"))
        }));
    let subtask = div()
        .id(id("all"))
        .debug_selector(move || format!("used-subtask-{n}"))
        .max_w_full()
        .min_h(px(32.))
        .flex()
        .flex_col()
        .justify_center()
        .px_2()
        .py(px(4.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .when(used.row.is_some(), |b| b.cursor_pointer())
        .child(line)
        .children(used.error().map(|error| {
            div()
                .debug_selector(selector("error"))
                .text_color(DESTRUCTIVE_ON_RED())
                .child(i18n::text_with(
                    "conversation-subtask-not-started",
                    [("error", error.into())],
                ))
        }));
    let open = used.row.map(|row| {
        let session = row.session_id.clone();
        act(cx, move |root, _, cx| root.open_subtask(&session, cx))
    });
    (drawn.detail.stops.stop(id("all"), cx)).button(subtask, open)
}
