// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::dashboard::{
    MemoryLevel, OperationRow, compact, heatmap_note, home_sessions, memory_meter, operation_icon, operation_text,
    recent_operations, sent_trend, session_tokens_title, share, status_summary, token_day_of, token_trend,
    tokens_period, waiting_count, waiting_label,
};
use gasho_gpui_core::i18n::{ENGLISH, use_language_on_this_thread};
use gasho_gpui_core::state::{
    BackgroundTask, MAX_OPERATIONS, MachineHookEvent, MachineInfo, MachineMemory, SessionInfo, SessionProfile,
    SessionStatus, TokenUsage,
};

const HOUR: f64 = 3_600_000.;
/// 2026-12-08 12:00 in Japan Standard Time.
const NOW: f64 = 1_796_698_800_000.;

fn session(id: &str, status: SessionStatus, at: f64) -> SessionInfo {
    SessionInfo {
        session_id: id.into(),
        cwd: format!("/home/a/{id}"),
        name: Some(id.into()),
        status,
        managed: true,
        last_activity_at: Some(at),
        ..SessionInfo::default()
    }
}

fn machine(id: &str, connected: bool, sessions: Vec<SessionInfo>) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: id.into(),
        connected,
        sessions,
        ..MachineInfo::default()
    }
}

fn operation(event: &str, at: f64, summary: &str) -> MachineHookEvent {
    MachineHookEvent {
        machine: "m1".into(),
        session_id: "s1".into(),
        event: event.into(),
        at,
        summary: Some(summary.into()).filter(|s: &String| !s.is_empty()),
        ..MachineHookEvent::default()
    }
}

#[test]
fn counts_the_sessions_online_by_state_with_their_names() {
    let working_in_background = SessionInfo {
        background: vec![BackgroundTask {
            id: "t1".into(),
            ..BackgroundTask::default()
        }],
        ..session("bg", SessionStatus::Idle, 5.)
    };
    let machines = [
        machine(
            "m1",
            true,
            vec![
                session("a", SessionStatus::Busy, 1.),
                working_in_background,
                session("b", SessionStatus::Busy, 3.),
                session("w", SessionStatus::Waiting, 2.),
                // Not started from Gasho: not shown.
                SessionInfo {
                    managed: false,
                    ..session("outside", SessionStatus::Idle, 9.)
                },
            ],
        ),
        // Offline: not counted.
        machine("m2", false, vec![session("off", SessionStatus::Idle, 4.)]),
    ];
    let summary = status_summary(&machines);
    assert_eq!(summary.online, 4);
    assert_eq!(summary.busy.count, 3);
    // The latest first, two named and the rest counted.
    assert_eq!(summary.busy.names, "bg、b ほか 1 件");
    assert_eq!((summary.waiting.count, summary.waiting.names.as_str()), (1, "w"));
    assert_eq!((summary.idle.count, summary.idle.names.as_str()), (0, "なし"));
}

// gasho-web's `waitingCount`: the sessions the home shows waiting, of the connected working servers only.
#[test]
fn counts_the_sessions_waiting_on_the_connected_working_servers_for_the_app_icon() {
    let chat = SessionInfo {
        profile: Some(SessionProfile::Chat),
        ..session("chat", SessionStatus::Waiting, 0.)
    };
    let outside = SessionInfo {
        managed: false,
        ..session("outside", SessionStatus::Waiting, 0.)
    };
    let mut machines = [
        machine("m2", false, vec![session("off", SessionStatus::Waiting, 0.)]),
        machine(
            "m1",
            true,
            vec![
                session("a", SessionStatus::Waiting, 0.),
                session("b", SessionStatus::Busy, 0.),
                chat,
                outside,
            ],
        ),
    ];
    assert_eq!(waiting_count(&machines), 1);
    machines[0].connected = true;
    machines[1].sessions[1].status = SessionStatus::Waiting;
    assert_eq!(waiting_count(&machines), 3);
    assert_eq!(waiting_count(&[]), 0);
}

#[test]
fn lists_waiting_then_working_then_idle_then_offline() {
    let machines = [
        machine("m2", false, vec![session("off", SessionStatus::Waiting, 9.)]),
        machine(
            "m1",
            true,
            vec![
                session("idle", SessionStatus::Idle, 8.),
                session("busy-old", SessionStatus::Busy, 1.),
                session("busy-new", SessionStatus::Busy, 2.),
                session("wait", SessionStatus::Waiting, 0.),
            ],
        ),
    ];
    let order: Vec<&str> = home_sessions(&machines)
        .iter()
        .map(|(_, s)| s.session_id.as_str())
        .collect();
    assert_eq!(order, ["wait", "busy-new", "busy-old", "idle", "off"]);
}

#[test]
fn counts_the_instructions_sent_in_each_two_hours_and_the_day_before() {
    let operations = [
        operation("Gasho:session.input", NOW - 30. * HOUR, "older"),
        operation("Gasho:session.input", NOW - 23. * HOUR, "first step"),
        operation("Gasho:session.rename", NOW - 2. * HOUR, "not sent"),
        operation("Gasho:session.input", NOW - HOUR, "last step"),
        operation("Gasho:session.input", NOW - 0.5 * HOUR, "last step"),
    ];
    let trend = sent_trend(&operations, None, NOW);
    assert_eq!(trend.total, 3);
    assert_eq!(trend.steps.len(), 12);
    assert_eq!((trend.steps[0], trend.steps[11]), (1, 2));
    assert_eq!(trend.previous, Some(1));
}

#[test]
fn counts_the_instructions_from_the_times_gasho_hub_sends_not_from_the_few_operations() {
    // gasho-hub sends the latest operations only: the times are what the count comes from.
    let operations = [operation("Gasho:session.input", NOW - HOUR, "only one of them")];
    let sent_at = [
        NOW - 30. * HOUR,
        NOW - 23. * HOUR,
        NOW - 3. * HOUR,
        NOW - HOUR,
        NOW - 0.5 * HOUR,
    ];
    let trend = sent_trend(&operations, Some(&sent_at), NOW);
    assert_eq!(trend.total, 4);
    assert_eq!((trend.steps[0], trend.steps[10], trend.steps[11]), (1, 1, 2));
    assert_eq!(trend.previous, Some(1));
    // Without times (an older gasho-hub), the same operations are what is counted.
    assert_eq!(sent_trend(&operations, None, NOW).total, 1);
}

#[test]
fn the_day_before_is_unknown_when_the_most_times_are_kept_and_the_oldest_is_within_48_hours() {
    let sent_at: Vec<f64> = (0..MAX_OPERATIONS).map(|i| NOW - 10. * HOUR + i as f64).collect();
    assert_eq!(sent_trend(&[], Some(&sent_at), NOW).previous, None);
    let mut older = sent_at;
    older[0] = NOW - 49. * HOUR;
    assert_eq!(sent_trend(&[], Some(&older), NOW).previous, Some(0));
}

fn usage(input: u64, output: u64, cache_write: u64, cache_read: u64) -> TokenUsage {
    TokenUsage {
        input,
        output,
        cache_write,
        cache_read,
    }
}

#[test]
fn adds_the_tokens_of_the_last_day_by_kind_and_ranks_the_sessions() {
    let hour_now = (NOW / HOUR).floor() * HOUR;
    let with_hours = |id: &str, hours: Vec<(f64, TokenUsage)>| SessionInfo {
        token_hours: hours,
        ..session(id, SessionStatus::Idle, 0.)
    };
    let mut sessions = vec![
        with_hours("small", vec![(hour_now, usage(1, 1, 0, 0))]),
        with_hours(
            "big",
            vec![
                (hour_now - 23. * HOUR, usage(100, 10, 5, 1000)),
                // The day before: counted apart.
                (hour_now - 30. * HOUR, usage(7, 0, 0, 0)),
            ],
        ),
        with_hours("none", vec![]),
    ];
    for i in 0..5 {
        sessions.push(with_hours(
            &format!("s{i}"),
            vec![(hour_now - HOUR, usage(10 + i, 0, 0, 0))],
        ));
    }
    let machines = [machine("m1", true, sessions)];
    let rows = home_sessions(&machines);
    let trend = token_trend(&rows, NOW);
    assert_eq!(trend.by_kind, usage(1 + 100 + 60, 1 + 10, 5, 1000));
    assert_eq!(trend.total, 161 + 11 + 5 + 1000);
    assert_eq!(trend.steps[0], 1115);
    assert_eq!(trend.steps[11], 2 + 60);
    assert_eq!(trend.previous, Some(7));
    let top: Vec<(&str, u64)> = trend.top(5).iter().map(|t| (t.label.as_str(), t.total)).collect();
    assert_eq!(top, [("big", 1115), ("s4", 14), ("s3", 13), ("s2", 12), ("s1", 11)]);
    assert_eq!(trend.by_session.len(), 7);
}

#[test]
fn no_tokens_used_makes_an_empty_trend() {
    let machines = [machine("m1", true, vec![session("a", SessionStatus::Idle, 0.)])];
    let trend = token_trend(&home_sessions(&machines), NOW);
    assert_eq!((trend.total, trend.previous), (0, None));
    assert!(trend.top(5).is_empty());
}

#[test]
fn writes_numbers_in_japanese_at_a_glance() {
    assert_eq!(compact(0), "0");
    assert_eq!(compact(1_847), "1,847");
    assert_eq!(compact(9_999), "9,999");
    assert_eq!(compact(10_000), "1万");
    assert_eq!(compact(75_808), "7.6万");
    assert_eq!(compact(144_000), "14.4万");
    assert_eq!(compact(140_000), "14万");
    assert_eq!(compact(12_345_678), "1,234.6万");
    assert_eq!(compact(99_999_999), "1億");
    assert_eq!(compact(120_000_000), "1.2億");
    assert_eq!(compact(3_000_000_000_000), "3兆");
}

#[test]
fn numbers_at_a_glance_are_in_the_units_of_the_language() {
    use_language_on_this_thread(&ENGLISH);
    for (n, said) in [
        (999, "999"),
        (1_847, "1.8K"),
        (75_808, "75.8K"),
        (999_999, "1M"),
        (12_345_678, "12.3M"),
        (1_200_000_000, "1.2B"),
        (3_000_000_000_000, "3T"),
    ] {
        assert_eq!(compact(n), said);
    }
}

// What gasho-daemon marks an answer with chooses the words: a mark this app does not know has no text after it, in any
// language.
#[test]
fn an_operation_is_told_by_its_mark_in_either_language() {
    let told = |summary: &str| {
        operation_text(&MachineHookEvent {
            event: "Gasho:permission.answer".into(),
            summary: Some(summary.into()),
            ..MachineHookEvent::default()
        })
    };
    assert_eq!(told("[allow] Bash npm test"), "許可：Bash npm test");
    assert_eq!(told("[new] Bash npm test"), "権限の確認に回答");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(told("[allow] Bash npm test"), "Allowed: Bash npm test");
    assert_eq!(told("[new] Bash npm test"), "Answered a permission request");
}

#[test]
fn writes_shares_with_one_decimal_and_never_a_small_one_as_zero() {
    assert_eq!(share(1, 2), "50%");
    assert_eq!(share(1, 3), "33.3%");
    assert_eq!(share(1, 10_000), "0.1% 未満");
    assert_eq!(share(0, 10), "0%");
    assert_eq!(share(0, 0), "0%");
}

#[test]
fn the_day_of_a_moment_is_that_of_japan() {
    assert_eq!(token_day_of(NOW), "2026-12-08");
    // 2026-12-08 23:30 UTC is already the 9th in Japan.
    assert_eq!(token_day_of(1_796_772_600_000.), "2026-12-09");
}

#[test]
fn memory_turns_amber_from_80_and_red_from_90_percent() {
    const GB: f64 = 1024. * 1024. * 1024.;
    let meter = |used: f64| {
        memory_meter(&MachineMemory {
            total: 16. * GB,
            used: used * GB,
        })
    };
    let normal = meter(9.9);
    assert_eq!((normal.percent, normal.level), (62, MemoryLevel::Normal));
    assert_eq!(normal.amount, "9.9 / 16.0 GB");
    assert_eq!(meter(12.7).level, MemoryLevel::Normal);
    let caution = meter(12.8);
    assert_eq!((caution.percent, caution.level), (80, MemoryLevel::Caution));
    assert_eq!(caution.level.word().as_deref(), Some("注意"));
    let warning = meter(14.4);
    assert_eq!((warning.percent, warning.level), (90, MemoryLevel::Warning));
    assert_eq!(warning.level.word().as_deref(), Some("警告"));
    assert_eq!(meter(20.).percent, 100);
}

// gasho-web's `waitingLabel`, which the session's header shows.
#[test]
fn says_why_a_session_waits_in_words() {
    assert_eq!(waiting_label(Some("permission prompt")).as_deref(), Some("権限の確認"));
    assert_eq!(waiting_label(Some("input needed")).as_deref(), Some("回答待ち"));
    assert_eq!(waiting_label(Some("other")).as_deref(), Some("other"));
    assert_eq!(waiting_label(Some("")), None);
    assert_eq!(waiting_label(None), None);
}

#[test]
fn lists_the_latest_operations_in_words() {
    let operations = [
        operation("Gasho:session.launch", 1., "/home/a/web [trust] (by desk)"),
        operation("Stop", 2., ""),
        operation("Gasho:folder.create", 3., "/home/a/new"),
        operation("Gasho:repo.clone", 4., "owner/web → /home/a/web"),
        operation(
            "Gasho:worktree.remove",
            5.,
            "/home/a/web-x [branch: x] [force] [sessions: s1]",
        ),
        operation("Gasho:permission.answer", 6., "[deny] ExitPlanMode Plan title"),
        operation(
            "Gasho:session.input",
            7.,
            "fix it [model: opus] [file: a.png] (by desk)",
        ),
        operation("Gasho:session.input", 8., "[file: a.png] [file: b.png]"),
    ];
    let texts: Vec<String> = recent_operations(&operations, 6, false)
        .iter()
        .map(OperationRow::text)
        .collect();
    assert_eq!(
        texts,
        [
            "ファイルを 2 件送った",
            "fix it",
            "計画を承認せずに止めた：Plan title",
            "worktree を削除（変更を捨てて）：web-x",
            "clone：owner/web",
            "フォルダーを作成：new",
        ]
    );
    assert_eq!(operation_text(&operations[0]), "信頼して起動：web");
    assert_eq!(
        operation_text(&operation("Gasho:file.write", 0., "notes/a.md [new] [1KB]")),
        "ファイルを作成：a.md"
    );
    assert_eq!(
        operation_text(&operation("Gasho:permission.answer", 0., "[allow] Bash npm test")),
        "許可：Bash npm test"
    );
}

// gasho-hub writes what an instruction switched after its text: 「回答を簡略化」 as Ultracode and Fast
// (4rtofl/Gasho.GPUI#786), and none of it is said.
#[test]
fn an_instruction_is_said_without_what_it_switched() {
    for (summary, text) in [
        ("直して [simplify: on]", "直して"),
        ("直して [simplify: off] (by desk)", "直して"),
        (
            "直して [ultracode: on] [fast: off] [simplify: on] [file: a.png, 1KB]",
            "直して",
        ),
        ("[simplify: on] [file: a.png, 1KB]", "ファイルを 1 件送った"),
        ("[simplify: on]", "指示を送った"),
        ("[simplify: off] (by desk)", "指示を送った"),
    ] {
        assert_eq!(
            operation_text(&operation("Gasho:session.input", 0., summary)),
            text,
            "{summary}"
        );
    }
}

// gasho-hub writes what an instruction switched after its text: Plan, the goal and the orchestration as Ultracode and
// Fast (4rtofl/Gasho.GPUI#1154), and none of it is said.
#[test]
fn an_instruction_that_switches_the_tools_of_an_agent_is_told_by_its_text() {
    for (summary, text) in [
        (
            "直して [fast: on] [plan: on] [goal: on] [orchestration: off] (by desk)",
            "直して",
        ),
        ("[plan: off]", "指示を送った"),
        ("[goal: on] [file: a.png, 1KB]", "ファイルを 1 件送った"),
        ("[orchestration: on]", "指示を送った"),
    ] {
        assert_eq!(
            operation_text(&operation("Gasho:session.input", 0., summary)),
            text,
            "{summary}"
        );
    }
}

// A tab pinned or unpinned (gasho-web's `OPERATION_ICONS` and `operationText`, the Beta feature session-tab-pin):
// listed with the pin, by the session's name, from wherever it was done.
#[test]
fn a_tab_pinned_or_unpinned_is_among_the_operations_as_on_gasho_web() {
    assert_eq!(operation_icon("Gasho:session.pin"), Some("pin"));
    for (summary, text) in [
        ("web [pin]", "タブを固定：web"),
        ("web [unpin]", "タブの固定を解除：web"),
        ("web [unpin] (by iPhone)", "タブの固定を解除：web"),
        ("[pin]", "タブを固定"),
        ("[unpin]", "タブの固定を解除"),
        ("", "タブを固定"),
    ] {
        assert_eq!(
            operation_text(&operation("Gasho:session.pin", 0., summary)),
            text,
            "{summary}"
        );
    }
}

// A plugin's terminal opened, closed and ended (gasho-web's `operationText`): listed, by the plugin's name.
#[test]
fn a_plugins_terminal_is_among_the_operations() {
    let operations = [
        operation("Gasho:terminal.open", 1., "Shell：/home/a/web (by desk)"),
        operation("Gasho:terminal.close", 2., "Shell：/home/a/web"),
        operation("Gasho:terminal.end", 3., ""),
    ];
    let texts: Vec<String> = recent_operations(&operations, 6, false)
        .iter()
        .map(OperationRow::text)
        .collect();
    assert_eq!(
        texts,
        [
            "ターミナルを終了",
            "ターミナルを閉じた：Shell",
            "ターミナルを開いた：Shell"
        ]
    );
}

/// A call of a screen tool, as gasho-daemon records it, in the session `session`.
fn screen(command: &str, session: &str, at: f64, summary: &str) -> MachineHookEvent {
    MachineHookEvent {
        session_id: session.into(),
        ..operation(&format!("Gasho:screen.{command}"), at, summary)
    }
}

/// The rows as words, with the number of calls in each.
fn rows(operations: &[MachineHookEvent], screens: bool) -> Vec<(String, usize)> {
    recent_operations(operations, 6, screens)
        .iter()
        .map(|row| {
            let calls = match row {
                OperationRow::One(_) => 1,
                OperationRow::Screen(calls) => calls.len(),
            };
            (row.text(), calls)
        })
        .collect()
}

// A session's screen operations in a row are one row, of the latest call's time and Senju, which lists each call.
#[test]
fn a_sessions_screen_operations_in_a_row_are_one_row() {
    let operations = [
        operation("Gasho:session.input", 1., "見て"),
        screen("screenshot", "s1", 2., "モックの Senju: 撮る → 済み"),
        screen("click", "s1", 3., "モックの Senju: 押す (120, 340) → 済み"),
        // A record the operations do not list does not part them.
        operation("Stop", 4., ""),
        operation("Gasho:session.unknown", 4.5, ""),
        screen("type_text", "s1", 5., "モックの Senju: 打つ「こんにちは」 → 済み"),
    ];
    let listed = recent_operations(&operations, 6, true);
    assert_eq!(listed.len(), 2);
    let OperationRow::Screen(calls) = &listed[0] else {
        panic!("not one row: {listed:?}");
    };
    assert_eq!(listed[0].text(), "画面の操作 3 回・モックの Senju");
    assert_eq!(listed[0].icon(), "monitor");
    assert_eq!(listed[0].latest().at, 5.);
    // The calls, the latest first, each with its icon and its summary as it is.
    let each: Vec<(&str, String, f64)> = calls
        .iter()
        .map(|e| (operation_icon(&e.event).unwrap(), operation_text(e), e.at))
        .collect();
    assert_eq!(
        each,
        [
            ("keyboard", "モックの Senju: 打つ「こんにちは」 → 済み".to_owned(), 5.),
            (
                "mouse-pointer-click",
                "モックの Senju: 押す (120, 340) → 済み".to_owned(),
                3.
            ),
            ("camera", "モックの Senju: 撮る → 済み".to_owned(), 2.),
        ]
    );
    assert_eq!(listed[1].text(), "見て");
}

// Another session's operation, or an operation that is not on a screen, parts them.
#[test]
fn another_operation_between_parts_the_screen_operations() {
    let operations = [
        screen("screenshot", "s1", 1., "A: 撮る → 済み"),
        screen("click", "s1", 2., "A: 押す (1, 2) → 済み"),
        screen("screenshot", "s2", 3., "A: 撮る → 済み"),
        screen("click", "s1", 4., "A: 押す (3, 4) → 済み"),
        screen("key", "s1", 5., "A: キー ctrl+s → 済み"),
        operation("Gasho:session.input", 6., "続けて"),
        screen("scroll", "s1", 7., "A: スクロール (0, 0) 0, 3 → 済み"),
        screen("drag", "s1", 8., "A: ドラッグ (0, 0) → (9, 9) → 済み"),
    ];
    assert_eq!(
        rows(&operations, true),
        [
            ("画面の操作 2 回・A".to_owned(), 2),
            ("続けて".to_owned(), 1),
            ("画面の操作 2 回・A".to_owned(), 2),
            ("A: 撮る → 済み".to_owned(), 1),
            ("画面の操作 2 回・A".to_owned(), 2),
        ]
    );
}

// One call alone is its own row; a row of calls counts as one of the six.
#[test]
fn one_screen_operation_is_its_own_row() {
    let mut operations = vec![
        operation("Gasho:session.input", 1., "一"),
        screen("wait", "s1", 2., "待つ 5 秒"),
        operation("Gasho:session.input", 3., "二"),
    ];
    assert_eq!(
        rows(&operations, true),
        [("二".to_owned(), 1), ("待つ 5 秒".to_owned(), 1), ("一".to_owned(), 1)]
    );
    let listed = recent_operations(&operations, 6, true);
    assert_eq!(listed[1].icon(), "hourglass");

    operations.extend((0..40).map(|i| screen("click", "s1", 10. + f64::from(i), "A: 押す (1, 2) → 済み")));
    operations.extend((0..5).map(|i| operation("Gasho:session.input", 100. + f64::from(i), "指示")));
    let listed = rows(&operations, true);
    assert_eq!(listed.len(), 6);
    // Every call of the row is in it, however many.
    assert_eq!(listed[5], ("画面の操作 40 回・A".to_owned(), 40));
}

// The latest call's Senju names the row, with 「ほか」 where the calls used another; none where they used none.
#[test]
fn a_row_of_screen_operations_is_named_by_its_senju() {
    let named = |operations: &[MachineHookEvent]| rows(operations, true)[0].0.clone();
    assert_eq!(
        named(&[
            screen("click", "s1", 1., "書斎の PC: 押す (1, 2) → 済み"),
            screen("devices", "s1", 2., "端末の一覧"),
            screen(
                "screenshot",
                "s1",
                3.,
                "モックの Senju: 撮る → 断られた（止まっている）"
            ),
        ]),
        "画面の操作 3 回・モックの Senju ほか"
    );
    assert_eq!(
        named(&[
            screen("devices", "s1", 1., "端末の一覧"),
            screen("screenshot", "s1", 2., "モックの Senju: 撮る → 済み"),
            screen("zoom", "s1", 3., "モックの Senju: 拡大 (0, 0) 100x100 → 済み"),
        ]),
        "画面の操作 3 回・モックの Senju"
    );
    assert_eq!(
        named(&[
            screen("devices", "s1", 1., "端末の一覧"),
            screen("wait", "s1", 2., "待つ 5 秒"),
        ]),
        "画面の操作 2 回"
    );
    // Each command has its icon.
    for (command, icon) in [
        ("screenshot", "camera"),
        ("zoom", "zoom-in"),
        ("click", "mouse-pointer-click"),
        ("type_text", "keyboard"),
        ("key", "command"),
        ("scroll", "mouse"),
        ("move", "mouse-pointer-2"),
        ("drag", "grab"),
        ("devices", "monitor-smartphone"),
        ("wait", "hourglass"),
    ] {
        assert_eq!(operation_icon(&format!("Gasho:screen.{command}")), Some(icon));
    }
}

// While the Beta feature senju is disabled, the screen operations are not listed, and do not part the others.
#[test]
fn the_screen_operations_are_listed_only_with_senju() {
    let operations = [
        operation("Gasho:session.input", 1., "一"),
        screen("screenshot", "s1", 2., "A: 撮る → 済み"),
        screen("click", "s1", 3., "A: 押す (1, 2) → 済み"),
        operation("Gasho:session.input", 4., "二"),
    ];
    assert_eq!(rows(&operations, false), [("二".to_owned(), 1), ("一".to_owned(), 1)]);
    assert_eq!(rows(&operations, true).len(), 3);
}

// Where Codex can be started, the tokens may be Codex's too, which counts none of its subagents'.
#[test]
fn the_tokens_say_whose_they_may_be() {
    let claude_only = vec![machine("m1", true, vec![])];
    assert_eq!(tokens_period(&claude_only), "過去24時間（サブエージェントを含む）");
    assert_eq!(
        heatmap_note(&claude_only),
        "日本時間で1日を区切っています（サブエージェントを含む）。"
    );
    let mut with_codex = claude_only.clone();
    with_codex[0].agents = serde_json::from_value(serde_json::json!({
        "codex": { "status": "available", "canLaunch": true }
    }))
    .unwrap();
    assert_eq!(tokens_period(&with_codex), "過去24時間（Claude Code と Codex）");
    assert_eq!(
        heatmap_note(&with_codex),
        "日本時間で1日を区切っています。Claude Code はサブエージェントを含み、Codex はサブエージェントを除きます。"
    );
    let codex = SessionInfo {
        agent: Some("codex".into()),
        ..session("c", SessionStatus::Idle, 0.)
    };
    assert_eq!(
        session_tokens_title(&codex),
        "このセッションでこれまでに使ったトークン（サブエージェントを除く）"
    );
    assert_eq!(
        session_tokens_title(&session("s", SessionStatus::Idle, 0.)),
        "このセッションでこれまでに使ったトークン（サブエージェントを含む）"
    );
}

#[test]
fn a_session_with_a_profile_is_not_on_the_home_screen() {
    let chat = SessionInfo {
        profile: Some(SessionProfile::Chat),
        ..session("chat", SessionStatus::Waiting, 9.)
    };
    let plain = session("plain", SessionStatus::Idle, 1.);
    let with = vec![machine("m1", true, vec![chat, plain.clone()])];
    let without = vec![machine("m1", true, vec![plain])];
    let ids = |machines: &[MachineInfo]| -> Vec<String> {
        home_sessions(machines)
            .iter()
            .map(|(_, s)| s.session_id.clone())
            .collect()
    };
    assert_eq!(ids(&with), ["plain"]);
    assert_eq!(status_summary(&with), status_summary(&without));
}
