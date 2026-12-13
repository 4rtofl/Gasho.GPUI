//! What the agent does in a turn while it works on it, in the conversation itself with no card (the Beta feature
//! activity-while-working, 4rtofl/Gasho.Epic#548), as gasho-web's `WorkingTurn` and `WorkingActivity`
//! (`components/transcript.tsx`) draw it: 「いまの様子」 (what it waits for, or what it said last), its steps on an
//! activity that peeks at the latest of them ([`agent_activity`]), the work it runs in the background, each with its
//! stop button (`BackgroundList`, `components/background-tasks.tsx`), and the rows of the turn that are not steps. Its
//! calls of `gasho-daemon session wait` are neither shown nor counted.

use gasho_gpui::reply_turns;
use gasho_gpui::state::{BackgroundTask, SessionAwaiting};
use gasho_gpui::usage::{elapsed_time, elapsed_time_changes};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, relative, rgb};

use super::super::accordion::smooth_accordion;
use super::super::agent_activity::{self, Activity, Look, Status};
use super::super::anim::{self, HoverColorsExt, mix_oklab};
use super::super::detail::{chat_px, place, reply_body};
use super::super::markdown_view::Look as MarkdownLook;
use super::super::theme::*;
use super::super::tooltip;
use super::{CardState, Drawn, LiveTurn, Root, Turn, activity_steps, closing_time, step_status};

/// `leading-relaxed`.
const RELAXED: f32 = 1.625;

/// A turn the agent works on (`WorkingTurn`): what it does, then `body`, the rows of the turn that are not steps.
pub(super) fn render(
    turn: &Turn<'_>,
    body: Vec<AnyElement>,
    live: &LiveTurn,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let now = cx.background_executor().now();
    let generating = turn.generating();
    // What the latest turn's agent waits for (`useAwaiting`).
    let awaiting = live.awaiting.as_ref().filter(|_| turn.latest);
    let steps = reply_turns::working_steps(&reply_turns::reply_steps(turn.items, turn.entries, true), turn.entries);
    let (activity, told_open) = {
        let mut states = drawn.state.states.borrow_mut();
        let state = states.entry(turn.key.clone()).or_default();
        let activity = activity_of(turn, &steps, state, generating, awaiting.is_some(), drawn, now);
        (activity, state.told_open)
    };
    let said = match awaiting {
        Some(_) => None,
        None => reply_turns::last_said(&steps, turn.entries),
    };
    let now_box = (awaiting.is_some() || said.is_some()).then(|| {
        let mark = if generating {
            div().mt(px(2.)).flex_none().child(place(
                anim::spinner(
                    SharedString::from(format!("working-spinner-{}", turn.key)),
                    "loader-circle",
                    16.,
                    rgb(SKY_400),
                )
                // `motion-reduce:animate-none`.
                .reduced_to(0.),
                drawn.layer,
            ))
        } else {
            div()
                .mt(px(6.))
                .flex_none()
                .size(px(8.))
                .rounded_full()
                .bg(rgb(SKY_400))
        };
        let words = match awaiting {
            Some(awaiting) => {
                let told = reply_turns::said_after_calls(&steps, turn.entries).join("\n\n");
                awaited(awaiting, drawn.scale)
                    .children((!told.is_empty()).then(|| told_fold(&turn.key, &told, told_open, drawn, cx)))
                    .into_any_element()
            }
            None => div()
                .debug_selector(|| "working-said".into())
                .line_clamp(4)
                .text_size(chat_px(14., drawn.scale))
                .line_height(relative(RELAXED))
                .text_color(rgb(FOREGROUND))
                .child(said.unwrap_or_default().to_owned())
                .into_any_element(),
        };
        div()
            .debug_selector(|| "working-now".into())
            .flex()
            .min_w_0()
            .items_start()
            .gap(px(10.))
            .rounded(px(RADIUS_XL))
            .bg(alpha(FOREGROUND, 0x0a))
            .px(px(14.))
            .py(px(12.))
            .child(mark)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        // `tracking-wide`: gpui spaces no letters, so each character has its space after it.
                        div()
                            .flex()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(MUTED_FG))
                            .children(
                                "いまの様子"
                                    .chars()
                                    .map(|c| div().mr(px(0.025 * 11.)).child(SharedString::from(c.to_string()))),
                            ),
                    )
                    .child(words),
            )
    });
    div()
        .debug_selector(|| "working-turn".into())
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .debug_selector(|| "working-activity".into())
                .flex()
                .flex_col()
                .gap_3()
                .children(now_box)
                .child(agent_activity::render(activity, drawn.layer, cx))
                .children(background_list(&turn.key, live, "バックグラウンドで実行中", drawn, cx)),
        )
        .children(body)
        .into_any_element()
}

/// The activity of a turn the agent works on (`AIAgentActivity bare peek={2}`): its latest steps, the ones before too
/// once its state says so. `waiting`: the agent said it waits to go on (「待機中」).
fn activity_of(
    turn: &Turn<'_>,
    steps: &[reply_turns::Step],
    state: &mut CardState,
    generating: bool,
    waiting: bool,
    drawn: &Drawn<'_>,
    now: std::time::Instant,
) -> Activity {
    state
        .steps_closed
        .retain(|_, at| now.saturating_duration_since(*at) < closing_time());
    let statuses: Vec<Status> = steps.iter().map(|step| step_status(step, turn.at_work)).collect();
    let before = steps.len().saturating_sub(agent_activity::PEEK);
    let from = if state.peek_all { 0 } else { before };
    Activity {
        look: Look::Peek {
            all: state.peek_all,
            waiting,
        },
        key: turn.key.clone(),
        steps: activity_steps(turn, steps, &statuses, from, state),
        total: steps.len(),
        all: Vec::new(),
        done: statuses.iter().filter(|&&s| s == Status::Success).count(),
        errors: statuses.iter().filter(|&&s| s == Status::Error).count(),
        running: generating,
        open: false,
        drawn: true,
        hidden: before,
        wide: drawn.wide,
        scale: drawn.scale,
    }
}

/// What the agent waits for and what it does then, as a list of two terms (`grid-cols-[auto_1fr] gap-x-2 gap-y-0.5`):
/// the terms' column as wide as the wider of them.
fn awaited(awaiting: &SessionAwaiting, scale: f32) -> gpui::Div {
    const TERMS: [&str; 2] = ["待っているもの", "終わったら"];
    let row = |at: usize, what: &str| {
        div()
            .flex()
            .gap_2()
            .child(
                // The other term, laid out with no height: the column is as wide as the wider.
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .text_color(rgb(MUTED_FG))
                    .child(TERMS[at])
                    .child(div().h_0().overflow_hidden().invisible().child(TERMS[1 - at])),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(rgb(FOREGROUND))
                    .child(what.to_owned()),
            )
    };
    div()
        .debug_selector(|| "working-awaiting".into())
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_size(chat_px(14., scale))
        .line_height(relative(RELAXED))
        .child(row(0, &awaiting.waits_for))
        .child(row(1, &awaiting.then))
}

/// What the agent wrote after its last call while it waits, whole (`data-awaiting-said`): folded under its first line
/// that says something (「書いた文」 without one), open or folded for the turn.
fn told_fold(key: &str, told: &str, open: bool, drawn: &Drawn<'_>, cx: &Context<Root>) -> impl IntoElement {
    let title = reply_turns::first_plain_line(told);
    let title = if title.is_empty() {
        "書いた文".to_owned()
    } else {
        title
    };
    let scale = drawn.scale;
    let toggle = key.to_owned();
    let blocks = drawn.detail.transcript_cache.card_markdown(told);
    let body = div()
        .text_size(chat_px(14., scale))
        .text_color(rgb(FOREGROUND))
        .child(reply_body(
            &format!("working-told-{key}"),
            &blocks,
            MarkdownLook::Card,
            drawn.detail,
            drawn.files,
            drawn.layer,
            scale,
            cx,
        ));
    div()
        .debug_selector(|| "working-told".into())
        .mt_2()
        .border_t_1()
        // `border-border/60`.
        .border_color(gpui::rgba(0xffffff0f))
        .pt(px(6.))
        .flex()
        .flex_col()
        .child(smooth_accordion(
            SharedString::from(format!("working-told-{key}")),
            div()
                .w_full()
                .min_w_0()
                .truncate()
                .text_size(chat_px(14., scale))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(RELAXED))
                .child(title),
            open,
            true,
            cx.listener(move |this, _, _, cx| this.toggle_told(&toggle, cx)),
            body,
            cx,
        ))
}

/// The work the session runs in the background, in the conversation (`BackgroundList`), under `title`: each with how
/// long it has run and its button that stops it; what the last stop said under them. None while nothing runs.
pub(super) fn background_list(
    key: &str,
    live: &LiveTurn,
    title: &'static str,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if live.background.is_empty() {
        return None;
    }
    let scale = drawn.scale;
    let enabled = live.connected && live.stopping.is_none();
    let header = div()
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap_2()
        // `motion-reduce:hidden`: the ping stays under the dot.
        .child(place(
            anim::pinging_dot(SharedString::from(format!("background-list-ping-{key}")), SKY_400, 8.),
            drawn.layer,
        ))
        .child(
            div()
                .min_w_0()
                .truncate()
                .tw_text_xs_by(scale)
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(MUTED_FG))
                .child(title),
        )
        .child(
            div()
                .flex_none()
                .rounded_full()
                .bg(alpha(FOREGROUND, 0x14))
                .px(px(6.))
                .py(px(1.))
                .text_size(px(10.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(MUTED_FG))
                .tabular_nums()
                .child(live.background.len().to_string()),
        );
    let rows = live.background.iter().map(|task| {
        let stopping = live
            .stopping
            .as_ref()
            .is_some_and(|t| t.as_deref() == Some(task.id.as_str()));
        div()
            .min_h(px(44.))
            .flex()
            .items_center()
            .gap_3()
            .py_1()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(SharedString::from(format!("background-list-title-{key}-{}", task.id)))
                            .truncate()
                            .text_size(chat_px(13., scale))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(FOREGROUND))
                            .tooltip(tooltip::text(task.title.clone()))
                            .child(task.title.clone()),
                    )
                    .child(task_line(task, drawn).tw_text_xs_by(scale).text_color(rgb(MUTED_FG))),
            )
            .child(stop_button(key, task, stopping, enabled, cx))
    });
    let said = live.stop_said.as_ref().map(|(words, error)| {
        div()
            .debug_selector(|| "background-list-said".into())
            .tw_text_xs_by(scale)
            .text_color(rgb(if *error { DESTRUCTIVE } else { AMBER }))
            .child(words.clone())
    });
    Some(
        div()
            .debug_selector(|| "background-list".into())
            .flex()
            .flex_col()
            .gap_1()
            .rounded(px(RADIUS_XL))
            .border_1()
            // `border-border/70`.
            .border_color(gpui::rgba(0xffffff12))
            .bg(alpha(FOREGROUND, 0x05))
            .px_3()
            .py_2()
            .child(header)
            .child(div().flex().flex_col().children(rows))
            .children(said)
            .into_any_element(),
    )
}

/// A task's button that stops it (`h-8 rounded-lg px-2.5 text-[12.5px] ring-1 ring-border`): red under the pointer,
/// over `transition-[color,background-color]`; at 40% while it cannot.
fn stop_button(
    key: &str,
    task: &BackgroundTask,
    stopping: bool,
    enabled: bool,
    cx: &Context<Root>,
) -> impl IntoElement {
    let id = task.id.clone();
    div()
        .id(SharedString::from(format!("background-list-stop-{key}-{}", task.id)))
        .debug_selector(|| "background-list-stop".into())
        .relative()
        .flex_none()
        .h(px(32.))
        .flex()
        .items_center()
        .px(px(10.))
        .rounded(px(RADIUS_LG))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .tooltip(tooltip::text(
            "Claude Code のタスクの一覧で止めます。止めたことは Claude に伝わります",
        ))
        // `ring-1 ring-border`: a line outside it, which takes no room.
        .child(
            div()
                .absolute()
                .top(px(-1.))
                .left(px(-1.))
                .right(px(-1.))
                .bottom(px(-1.))
                .rounded(px(RADIUS_LG + 1.))
                .border_1()
                .border_color(border()),
        )
        .map(|b| {
            if enabled {
                b.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.stop_task(Some(id.clone()), cx)))
            } else {
                b.opacity(0.4)
            }
        })
        .hover_along(move |b, along| {
            let along = if enabled { along } else { 0. };
            b.bg(mix_oklab(gpui::transparent_black(), alpha(RED_500, 0x1a).into(), along))
                .text_color(mix_oklab(rgb(FOREGROUND).into(), rgb(DESTRUCTIVE).into(), along))
                .child(if stopping { "止めています…" } else { "止める" })
        })
}

/// What a task's second line says (`TaskLine`): its kind and since when it runs, then its command when that is not its
/// title, in the monospaced font (`font-mono text-[11.5px]`). How long it has run is said again every 10 seconds, as
/// gasho-web's `useNow(10_000)` says it.
pub(in crate::ui) fn task_line(task: &BackgroundTask, drawn: &Drawn<'_>) -> gpui::Div {
    let (said, command) = task_words(task, drawn.clock.now);
    if let Some(at) = task.started_at {
        let clock = drawn.clock;
        clock.changes_at(elapsed_time_changes(at, clock.now).max(clock.now + 10_000.));
    }
    div()
        .flex()
        .min_w_0()
        .items_baseline()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(div().flex_none().child(said))
        .children(command.map(|command| {
            div()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_size(px(11.5))
                .child(command)
        }))
}

/// What a task's second line says, `now`: its kind and since when (with ` · ` after them when its command follows), and
/// its command when that is not its title.
pub(in crate::ui) fn task_words(task: &BackgroundTask, now: f64) -> (String, Option<String>) {
    let kind = match task.kind.as_str() {
        "monitor" => "監視",
        "agent" => "サブエージェント",
        "workflow" => "ワークフロー",
        _ => "シェル",
    };
    let mut said = kind.to_owned();
    if let Some(at) = task.started_at {
        said.push_str(&format!(" · {}前から", elapsed_time(at, now)));
    }
    let command = task.command.clone().filter(|c| *c != task.title);
    if command.is_some() {
        said.push_str(" · ");
    }
    (said, command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(kind: &str, title: &str, command: Option<&str>, started_at: Option<f64>) -> BackgroundTask {
        BackgroundTask {
            id: "t1".into(),
            kind: kind.into(),
            title: title.into(),
            command: command.map(Into::into),
            started_at,
        }
    }

    // gasho-web's `TaskLine`: `[label, since].join(" · ")`, then ` · ` and the command when it is not the title.
    #[test]
    fn a_task_s_line_says_its_kind_since_when_it_runs_and_its_command_when_that_is_not_its_title() {
        const MIN: f64 = 60_000.;
        assert_eq!(
            task_words(&task("shell", "npm test", Some("npm test"), Some(0.)), 5. * MIN),
            ("シェル · 5分前から".to_owned(), None)
        );
        assert_eq!(
            task_words(&task("monitor", "ログ", Some("tail -f log"), Some(0.)), 65. * MIN),
            ("監視 · 1時間5分前から · ".to_owned(), Some("tail -f log".to_owned()))
        );
        assert_eq!(
            task_words(&task("agent", "調べもの", None, None), 0.),
            ("サブエージェント".to_owned(), None)
        );
        assert_eq!(task_words(&task("other", "x", None, None), 0.).0, "シェル");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gasho_gpui::state::{ACTIVITY_WHILE_WORKING, AI_RESPONSE_CARDS};
    use gpui::{Entity, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::super::anim;
    use super::super::super::parts::window_for_test;
    use super::super::super::tests::{hub_event, root_for_test};
    use super::super::window_tests::{click, moving, redraw, set_with};
    use super::*;

    const BOTH: &[&str] = &[AI_RESPONSE_CARDS, ACTIVITY_WHILE_WORKING];

    /// The session s1, `status`, started from Gasho, its agent waiting for a test (`awaiting`) and running it in the
    /// background (`background`).
    fn session(status: &str, awaiting: bool, background: bool) -> Value {
        let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true});
        if awaiting {
            session["awaiting"] = json!({"for": "テストの終わり", "then": "結果を伝える", "at": 1});
        }
        if background {
            session["background"] = json!([
                {"id": "b1", "kind": "shell", "title": "npm test", "command": "npm test", "startedAt": 1}
            ]);
        }
        session
    }

    /// A question Claude works on: it looked, ran the tests, waits for them with `gasho-daemon session wait`, and said
    /// so; the message after it, unanswered (`next`).
    fn conversation(next: bool) -> Value {
        let call = |id: &str, command: &str| json!({"type": "tool_use", "id": id, "name": "Bash", "input": json!({"command": command}).to_string()});
        let result = |id: &str| json!({"type": "tool_result", "toolUseId": id, "content": "ok"});
        let mut entries = vec![
            json!({"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}),
            json!({"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "調べます。"}, call("t1", "ls")
            ]}),
            json!({"uuid": "r1", "role": "user", "blocks": [result("t1")]}),
            json!({"uuid": "a2", "role": "assistant", "blocks": [
                {"type": "text", "text": "試験を流します。"}, call("t2", "npm test")
            ]}),
            json!({"uuid": "r2", "role": "user", "blocks": [result("t2")]}),
            json!({"uuid": "a3", "role": "assistant", "blocks": [
                call("t3", "gasho-daemon session wait --for 試験 --then 伝える")
            ]}),
            json!({"uuid": "r3", "role": "user", "blocks": [result("t3")]}),
            json!({"uuid": "a4", "role": "assistant", "blocks": [
                {"type": "text", "text": "## 試験を待ちます\n\n終わったら伝えます。"}
            ]}),
        ];
        if next {
            entries.push(json!({"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "次"}]}));
        }
        Value::Array(entries)
    }

    fn window<'a>(
        app: &'a mut TestAppContext,
        session: Value,
        entries: Value,
        features: &'static [&'static str],
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set_with(&mut root, session, entries, features);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, session: Value, entries: Value) {
        root.update(cx, |root, _| set_with(root, session, entries, BOTH));
        redraw(root, cx);
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    fn state(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, bool) {
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            let states = detail.reply_cards.states.borrow();
            states.get("0").map_or((false, false), |s| (s.peek_all, s.told_open))
        })
    }

    // gasho-web's `TurnRows` with both Beta features: while Claude works on the turn, what it does in place of its
    // card, and once it is done, its card with the agent's mark and no activity. Either feature alone does not.
    #[test]
    fn with_both_beta_features_a_turn_at_work_shows_what_claude_does_and_once_done_its_card() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), conversation(false), BOTH);
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "reply-card"));
        assert!(drawn(cx, "working-said"), "what it said last");
        assert!(drawn(cx, "activity"), "its steps");
        assert!(!drawn(cx, "activity-toggle"), "which do not open and close");
        let ids = moving(&root, cx);
        assert!(ids.iter().any(|id| id == "working-spinner-0"), "{ids:?}");

        change(&root, cx, session("idle", false, false), conversation(false));
        assert!(drawn(cx, "reply-card"));
        assert!(!drawn(cx, "working-turn"));
        assert!(drawn(cx, "reply-agent"), "the agent's mark in its header");
        assert!(!drawn(cx, "activity"), "no activity in it");
        assert!(moving(&root, cx).is_empty(), "no orb");

        for features in [&[AI_RESPONSE_CARDS][..], &[ACTIVITY_WHILE_WORKING]] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, session("busy", false, false), conversation(false), features);
            assert!(!drawn(cx, "working-turn"), "{features:?}");
            assert!(!drawn(cx, "reply-agent"), "{features:?}");
            assert_eq!(drawn(cx, "reply-card"), features == [AI_RESPONSE_CARDS], "{features:?}");
        }
    }

    // `showsWorking` once the turn is done: the latest turn, whose agent said it waits, shows what it waits for and,
    // folded under its heading, what it wrote; a turn before it shows its card.
    #[test]
    fn the_latest_turn_whose_agent_waits_shows_what_it_waits_for_and_what_it_wrote_folded() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("idle", true, false), conversation(false), BOTH);
        assert!(drawn(cx, "working-turn"));
        assert!(drawn(cx, "working-awaiting"));
        assert!(
            !drawn(cx, "working-said"),
            "said in what it wrote, not as its last words"
        );
        assert!(drawn(cx, "working-told"));
        assert!(moving(&root, cx).iter().all(|id| !id.starts_with("working-spinner")));
        assert_eq!(state(&root, cx), (false, false));
        click(cx, "accordion-button");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (false, true), "what it wrote, open");

        change(&root, cx, session("idle", true, false), conversation(true));
        assert!(!drawn(cx, "working-turn"));
        assert!(drawn(cx, "reply-card"), "a turn before the latest");
    }

    // `AIAgentActivity peek={2}`: the latest two steps, under a line that shows the ones before and takes them away.
    // The call of `gasho-daemon session wait` is not one of them.
    #[test]
    fn the_line_over_the_latest_steps_shows_the_ones_before_and_takes_them_away() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), conversation(false), BOTH);
        click(cx, "activity-peek");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (true, false));
        click(cx, "activity-peek");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (false, false));

        let mut app = TestAppContext::single();
        let two = json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "調べます。"},
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
            ]}
        ]);
        let (_, cx) = window(&mut app, session("busy", false, false), two, BOTH);
        assert!(drawn(cx, "activity-step"));
        assert!(!drawn(cx, "activity-peek"), "no step before the latest two");
    }

    // `BackgroundList` and `useBackgroundInConversation`: the work in the background shows in the latest turn, while
    // Claude works and in its card once it is done, and the list over the message box and its button do not.
    #[test]
    fn the_work_in_the_background_shows_in_the_latest_turn_in_place_of_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, true), conversation(false), BOTH);
        let list = cx.debug_bounds("background-list").expect("in what Claude does");
        let turn = cx.debug_bounds("working-turn").expect("what Claude does");
        assert!(turn.contains(&list.center()));
        assert!(!drawn(cx, "background-tasks"));
        assert!(!drawn(cx, "toggle-background"));
        assert!(moving(&root, cx).iter().any(|id| id == "background-list-ping-0"));

        change(&root, cx, session("idle", false, true), conversation(false));
        let list = cx.debug_bounds("background-list").expect("in its card");
        let card = cx.debug_bounds("reply-card").expect("its card");
        assert!(card.contains(&list.center()));
        assert!(!drawn(cx, "background-tasks"));

        let mut app = TestAppContext::single();
        let features = &[AI_RESPONSE_CARDS][..];
        let (_, cx) = window(&mut app, session("idle", false, true), conversation(false), features);
        assert!(!drawn(cx, "background-list"));
        assert!(
            drawn(cx, "background-tasks"),
            "over the message box without activity-while-working"
        );
        assert!(drawn(cx, "toggle-background"));
    }

    // `motion-reduce:animate-none` on the spinner and on the dot of 「実行中」, and `motion-reduce:hidden` on the ping
    // (still under the dot, it does not show).
    #[test]
    fn where_the_os_asks_for_less_motion_the_spinner_the_running_dot_and_the_ping_stand_still() {
        for (reduce, moving) in [(true, 0), (false, 3)] {
            let mut app = TestAppContext::single();
            app.update(|cx| anim::set_motion_reduced(cx, reduce));
            let (root, cx) = window(&mut app, session("busy", false, true), conversation(false), BOTH);
            let layer = root.read_with(cx, |root, _| root.parts.over_conversation.entity_id());
            let before = anim::moving::times(layer);
            cx.update(|_, cx| cx.notify(layer));
            assert_eq!(anim::moving::times(layer) - before, moving, "reduced: {reduce}");
        }
    }

    // `useStopTasks`: what a stop said is under the list, red when it failed, until a stop starts again or nothing
    // runs.
    #[test]
    fn what_a_stop_said_is_under_the_list_until_nothing_runs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("idle", false, true), conversation(false), BOTH);
        let result = |request: &str, result: Value| {
            hub_event(json!({"type": "command.result", "requestId": request, "machine": "m1", "result": result}))
        };
        let said = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                (root.detail_ref().expect("the session is open").stop_said.clone())
                    .map(|(said, error)| (said.to_string(), error))
            })
        };
        for (answer, told) in [
            (json!({"ok": false}), Some(("止められませんでした。", true))),
            (json!({"ok": false, "error": "理由"}), Some(("理由", true))),
            (json!({"ok": true, "warning": "注意"}), Some(("注意", false))),
            (json!({"ok": true}), None),
        ] {
            root.update(cx, |root, cx| {
                root.detail_mut().expect("the session is open").stopping = Some(("r1".into(), Some("b1".into())));
                root.ws_event(result("r1", answer.clone()), cx);
            });
            redraw(&root, cx);
            let told = told.map(|(said, error)| (said.to_owned(), error));
            assert_eq!(said(&root, cx), told, "{answer}");
            assert_eq!(drawn(cx, "background-list-said"), told.is_some(), "{answer}");
        }

        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").stopping = Some(("r2".into(), None));
            root.ws_event(result("r2", json!({"ok": false, "error": "理由"})), cx);
            root.ws_event(
                hub_event(json!({"type": "machine", "machine": {
                    "id": "m1", "name": "box", "connected": true, "sessions": [session("idle", false, false)]
                }})),
                cx,
            );
        });
        redraw(&root, cx);
        assert_eq!(said(&root, cx), None, "nothing runs");
        assert!(!drawn(cx, "background-list"));
    }
}
