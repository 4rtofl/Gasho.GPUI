// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::{HashMap, HashSet};

use gasho_gpui_core::dashboard::{MemoryLevel, StatusSummary, home_sessions, sent_trend, status_summary, token_trend};
use gasho_gpui_core::home_ui_state::{
    CallLine, CardTokens, Chip, ChipKind, Heatmap, HomeFeatures, HomeInput, HomeUiState, Listed, MemoryState, Nothing,
    NotificationKind, OPERATIONS_SHOWN, SESSIONS_SHOWN, SessionCard, SessionPlace, SessionsTile, TILE_IDS,
    arrange_tiles, cards_per_row, collapse_spaces, columns, span,
};
use gasho_gpui_core::i18n;
use gasho_gpui_core::plugin::TileSize;
use gasho_gpui_core::state::{
    GashoNotification, GitHubRepo, LatestVersions, MachineHookEvent, MachineInfo, MachineMemory, Machines, SessionCvp,
    SessionInfo, SessionStatus, TokenDay, TokenUsage, UpdateInfo,
};

const MINUTE: f64 = 60_000.;
const HOUR: f64 = 60. * MINUTE;
const DAY: f64 = 24. * HOUR;
/// 2026-12-08 12:34 in Japan Standard Time.
const NOW: f64 = 1_796_698_800_000. + 34. * MINUTE;
const JST: i64 = 9 * 3600;

/// What the home is worked out from, as the screen would hold it.
#[derive(Default)]
struct Home {
    machines: Machines,
    list_unknown: bool,
    all_sessions: bool,
    open_screens: HashSet<String>,
    features: HomeFeatures,
    /// Seconds east of Japan Standard Time.
    east: i64,
}

impl Home {
    fn of(machines: Vec<MachineInfo>) -> Self {
        let mut home = Self::default();
        home.machines.list = machines.into();
        home.machines.received = true;
        home
    }

    fn read<T>(&self, read: impl FnOnce(HomeUiState) -> T) -> T {
        let sessions = home_sessions(&self.machines.list);
        let summary: StatusSummary = status_summary(&self.machines.list);
        let sent = sent_trend(&self.machines.operations, self.machines.sent.as_deref(), NOW);
        let tokens = token_trend(&sessions, NOW);
        read(HomeUiState::new(HomeInput {
            machines: &self.machines,
            list_unknown: self.list_unknown,
            sessions: sessions.iter().copied(),
            summary: &summary,
            sent: &sent,
            tokens: &tokens,
            now: NOW,
            offset: JST + self.east,
            all_sessions: self.all_sessions,
            open_screens: &self.open_screens,
            features: self.features,
        }))
    }

    /// Reads the card of the only session.
    fn card<T>(&self, read: impl FnOnce(&SessionCard) -> T) -> T {
        self.read(|state| match &state.sessions {
            SessionsTile::Cards { cards, .. } => {
                assert_eq!(cards.len(), 1);
                read(&cards[0])
            }
            nothing => panic!("no cards: {nothing:?}"),
        })
    }
}

fn session(id: &str, status: SessionStatus, at: f64) -> SessionInfo {
    SessionInfo {
        session_id: id.into(),
        cwd: format!("/home/a/{id}"),
        name: Some(format!("{id}-name")),
        status,
        managed: true,
        last_activity_at: Some(at),
        ..SessionInfo::default()
    }
}

fn idle(id: &str) -> SessionInfo {
    session(id, SessionStatus::Idle, NOW - 5. * MINUTE)
}

fn machine(id: &str, sessions: Vec<SessionInfo>) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: format!("{id}-name"),
        connected: true,
        sessions,
        ..MachineInfo::default()
    }
}

fn operation(event: &str, session: &str, at: f64, summary: &str) -> MachineHookEvent {
    MachineHookEvent {
        machine: "m1".into(),
        session_id: session.into(),
        event: event.into(),
        at,
        summary: Some(summary.into()),
        ..MachineHookEvent::default()
    }
}

fn chip(kind: ChipKind, label: &str) -> Chip {
    Chip {
        kind,
        label: label.into(),
        tip: None,
    }
}

#[test]
fn the_line_under_the_title_counts_the_servers_and_the_sessions_shown() {
    let outside = SessionInfo {
        managed: false,
        ..idle("outside")
    };
    let mut home = Home::of(vec![machine("m1", vec![idle("a"), outside]), machine("m2", vec![])]);
    home.read(|state| {
        assert_eq!(state.counts, "2 台の working server・1 セッション");
        assert!(state.counts_known);
    });
    home.list_unknown = true;
    assert!(!home.read(|state| state.counts_known));
}

#[test]
fn the_number_tiles_tell_each_state_and_only_a_session_waiting_asks_for_attention() {
    let home = Home::of(vec![machine(
        "m1",
        vec![
            session("a", SessionStatus::Busy, NOW),
            session("b", SessionStatus::Waiting, NOW),
            idle("c"),
            idle("d"),
            idle("e"),
        ],
    )]);
    home.read(|state| {
        assert_eq!(state.online, 5);
        let tiles = state
            .states
            .map(|t| (t.id, t.label, t.icon, t.count, t.names.to_owned(), t.asks));
        assert_eq!(
            tiles,
            [
                ("busy", "作業中".into(), "zap", 1, "a-name".to_owned(), false),
                ("waiting", "確認待ち".into(), "hand", 1, "b-name".to_owned(), true),
                (
                    "idle",
                    "待機中".into(),
                    "moon",
                    3,
                    "c-name、d-name ほか 1 件".to_owned(),
                    false
                ),
            ]
        );
    });
    Home::default().read(|state| {
        assert!(
            state
                .states
                .iter()
                .all(|t| t.count == 0 && t.names == "なし" && !t.asks)
        );
    });
}

#[test]
fn the_home_is_told_in_the_language_of_the_screens_and_asks_for_attention_whatever_it_is() {
    let home = Home::of(vec![
        MachineInfo {
            daemon_version: Some("1.2.0".into()),
            ..machine("m1", vec![session("a", SessionStatus::Waiting, NOW), idle("b")])
        },
        MachineInfo {
            connected: false,
            last_seen: Some(NOW - 3. * HOUR),
            ..machine("m2", vec![])
        },
    ]);
    i18n::use_language_on_this_thread(&i18n::ENGLISH);
    home.read(|state| {
        assert_eq!(state.counts, "2 working servers · 2 sessions");
        assert_eq!(state.states.each_ref().map(|t| t.asks), [false, true, false]);
        assert_eq!(state.states[1].label, "Waiting for you");
        let Listed::Lines(servers) = &state.servers else {
            panic!("no lines");
        };
        assert_eq!(servers[0].facts, "Connected · 2 sessions · gasho-daemon 1.2.0");
        assert_eq!(servers[1].facts, "Offline · Last connected 3 hours ago");
    });
    home.read(|state| {
        let Listed::Lines(memory) = &state.memory else {
            panic!("no lines");
        };
        assert_eq!(memory[1].memory, MemoryState::Unknown("Offline".into()));
    });
}

#[test]
fn a_notification_s_title_is_told_in_the_language_of_the_screens() {
    let mut home = Home::of(vec![]);
    home.machines.notifications = vec![GashoNotification {
        id: "n1".into(),
        kind: "done".into(),
        title: "a-name の応答が終わりました".into(),
        at: NOW,
        ..GashoNotification::default()
    }];
    let title = |home: &Home| home.read(|state| state.notifications[0].title.clone());
    assert_eq!(title(&home), "a-name の応答が終わりました");
    i18n::use_language_on_this_thread(&i18n::ENGLISH);
    assert_eq!(title(&home), "a-name has finished");
}

#[test]
fn the_steps_of_the_instructions_sent_are_told_to_the_minute() {
    let mut home = Home::of(vec![]);
    home.machines.sent = Some(vec![NOW - 30. * HOUR, NOW - 23. * HOUR, NOW - MINUTE]);
    home.read(|state| {
        assert_eq!((state.sent.total, state.sent.previous), (2, Some(1)));
        assert_eq!(state.sent.period, "過去24時間");
        assert_eq!(state.sent.steps, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(state.sent.labels.len(), 12);
        assert_eq!(state.sent.labels[0], "12:34〜14:34");
        assert_eq!(state.sent.labels[5], "22:34〜00:34", "over midnight");
        assert_eq!(state.sent.labels[11], "10:34〜12:34");
    });
}

#[test]
fn the_steps_of_the_tokens_are_told_by_the_hour_of_the_local_time() {
    let mut home = Home::of(vec![]);
    home.read(|state| {
        assert_eq!(state.tokens.labels.len(), 12);
        assert_eq!(state.tokens.labels[0], "13時〜15時");
        assert_eq!(state.tokens.labels[5], "23時〜1時", "over midnight");
        assert_eq!(state.tokens.labels[11], "11時〜13時");
        assert_eq!(state.tokens.period, "過去24時間（サブエージェントを含む）");
    });
    // UTC.
    home.east = -JST;
    home.read(|state| {
        assert_eq!(state.tokens.labels[0], "4時〜6時");
        assert_eq!(state.sent.labels[0], "03:34〜05:34");
    });
}

#[test]
fn without_sessions_their_tile_says_why() {
    let nothing = |home: &Home| {
        home.read(|state| match state.sessions {
            SessionsTile::Nothing(nothing) => nothing,
            cards => panic!("cards: {cards:?}"),
        })
    };
    let mut home = Home::default();
    assert_eq!(nothing(&home), Nothing::None("一覧を待っています…".into()));
    home.machines.received = true;
    assert_eq!(
        nothing(&home),
        Nothing::None("Gasho から起動したセッションはまだありません。".into())
    );
    home.list_unknown = true;
    assert_eq!(nothing(&home), Nothing::Unread);
}

#[test]
fn the_first_sessions_are_shown_in_the_home_s_order_until_all_are_asked_for() {
    let shown = |home: &Home| {
        home.read(|state| match state.sessions {
            SessionsTile::Cards { cards, toggle } => {
                let ids: Vec<_> = cards.iter().map(|c| c.session.session_id.clone()).collect();
                (ids, toggle)
            }
            nothing => panic!("no cards: {nothing:?}"),
        })
    };
    // As many as are shown: no button.
    let sessions = |n: usize| -> Vec<_> {
        (0..n)
            .map(|i| session(&format!("s{i}"), SessionStatus::Idle, NOW - i as f64 * MINUTE))
            .collect()
    };
    let (ids, toggle) = shown(&Home::of(vec![machine("m1", sessions(SESSIONS_SHOWN))]));
    assert_eq!((ids.len(), toggle), (SESSIONS_SHOWN, None));

    let mut more = sessions(SESSIONS_SHOWN);
    more.push(session("waits", SessionStatus::Waiting, NOW - DAY));
    let mut home = Home::of(vec![machine("m1", more)]);
    let (ids, toggle) = shown(&home);
    assert_eq!(ids.len(), SESSIONS_SHOWN);
    assert_eq!(ids[..3], ["waits", "s0", "s1"]);
    assert_eq!(toggle.as_deref(), Some("すべて表示（10）"));

    home.all_sessions = true;
    let (ids, toggle) = shown(&home);
    assert_eq!(ids.len(), SESSIONS_SHOWN + 1);
    assert_eq!(ids[SESSIONS_SHOWN], "s8");
    assert_eq!(toggle.as_deref(), Some("少なく表示"));
}

#[test]
fn a_card_tells_its_session_its_place_and_when_it_was_active() {
    let of = |session| Home::of(vec![machine("m1", vec![session])]).card(|c| c.place.clone());
    let plain = Home::of(vec![machine("m1", vec![idle("a")])]);
    plain.card(|card| {
        assert_eq!(
            (card.machine.id.as_str(), card.session.session_id.as_str()),
            ("m1", "a")
        );
        assert_eq!(card.label, "a-name");
        assert_eq!(card.active, "5 分前");
        assert_eq!(card.place, "a · m1-name");
        assert_eq!((&card.tokens, &card.cost), (&None, &None));
        assert!(card.chips.is_empty());
    });
    let on = |branch: &str, github: Option<GitHubRepo>| SessionInfo {
        git_branch: Some(branch.into()),
        github,
        ..idle("a")
    };
    let github = Some(GitHubRepo {
        owner: "4rtofl".into(),
        name: "Gasho".into(),
        ..GitHubRepo::default()
    });
    assert_eq!(of(on("main", None)), "a · main · m1-name");
    assert_eq!(of(on("HEAD", None)), "a · m1-name", "no branch outside a repository");
    assert_eq!(of(on("HEAD", github.clone())), "4rtofl/Gasho · HEAD · m1-name");
    assert_eq!(of(on("main", github)), "4rtofl/Gasho · main · m1-name");
    let never = SessionInfo {
        last_activity_at: None,
        ..idle("a")
    };
    assert_eq!(
        Home::of(vec![machine("m1", vec![never])]).card(|c| c.active.clone()),
        "-"
    );
}

#[test]
fn a_card_has_its_chips_in_their_order_and_the_trials_ones_only_with_them() {
    let session = SessionInfo {
        model: Some("Opus 5.5 (default)".into()),
        effort: Some("xhigh".into()),
        ultracode: true,
        fast: true,
        pending_inputs: 2,
        cvp: Some(SessionCvp {
            enabled: true,
            tier: Some("defense".into()),
            source: "refusal".into(),
        }),
        ..idle("a")
    };
    let mut home = Home::of(vec![machine("m1", vec![session])]);
    assert_eq!(
        home.card(|c| c.chips.clone()),
        [
            chip(ChipKind::Model, "Opus 5.5"),
            chip(ChipKind::Effort, "xHigh"),
            chip(ChipKind::Ultracode, "Ultracode"),
            chip(ChipKind::PendingInputs, "送信待ち 2"),
        ]
    );
    home.features = HomeFeatures {
        screens: false,
        fast: true,
        cvp: true,
    };
    assert_eq!(
        home.card(|c| c.chips.clone()),
        [
            Chip {
                tip: Some("CVP（Defense Access）".into()),
                ..chip(ChipKind::Model, "Opus 5.5 CVP")
            },
            chip(ChipKind::Effort, "xHigh"),
            chip(ChipKind::Ultracode, "Ultracode"),
            chip(ChipKind::Fast, "Fast"),
            chip(ChipKind::PendingInputs, "送信待ち 2"),
        ]
    );
    // A model the program does not reach, and a level that is none.
    home.machines.list[0].sessions[0].model = Some("Haiku 5.5".into());
    home.machines.list[0].sessions[0].effort = Some("other".into());
    assert_eq!(
        home.card(|c| c.chips[..2].to_vec()),
        [
            chip(ChipKind::Model, "Haiku 5.5"),
            chip(ChipKind::Ultracode, "Ultracode")
        ]
    );
}

#[test]
fn a_card_names_each_effort_level() {
    for (effort, name) in [
        ("low", "Low"),
        ("medium", "Medium"),
        ("high", "High"),
        ("xhigh", "xHigh"),
        ("max", "Max"),
    ] {
        let session = SessionInfo {
            effort: Some(effort.into()),
            ..idle("a")
        };
        let chips = Home::of(vec![machine("m1", vec![session])]).card(|c| c.chips.clone());
        assert_eq!(chips, [chip(ChipKind::Effort, name)]);
    }
}

#[test]
fn a_card_tells_the_tokens_once_some_were_used_and_the_cost() {
    let used = |input| SessionInfo {
        tokens: Some(TokenUsage {
            input,
            ..TokenUsage::default()
        }),
        cost_usd: Some(1.234),
        ..idle("a")
    };
    let read = |session| Home::of(vec![machine("m1", vec![session])]).card(|c| (c.tokens.clone(), c.cost.clone()));
    assert_eq!(read(used(0)), (None, Some("$1.23".into())));
    let tokens = CardTokens {
        amount: "7.6万 トークン".into(),
        tip: "このセッションでこれまでに使ったトークン（サブエージェントを含む）".into(),
    };
    assert_eq!(read(used(76_000)), (Some(tokens), Some("$1.23".into())));
}

#[cfg(feature = "canary")]
#[test]
fn the_cost_of_a_card_is_written_as_the_language_of_the_screens_writes_it() {
    i18n::use_language_on_this_thread(&i18n::GERMAN);
    let used = SessionInfo {
        cost_usd: Some(1.234),
        ..idle("a")
    };
    let home = Home::of(vec![machine("m1", vec![used])]);
    assert_eq!(home.card(|c| c.cost.clone()).as_deref(), Some("1,23\u{a0}$"));
}

#[test]
fn the_notifications_not_read_are_told_with_their_kind_and_as_one_paragraph() {
    let mut home = Home::of(vec![]);
    let notification = |id: &str, kind: &str, read| GashoNotification {
        id: id.into(),
        kind: kind.into(),
        title: format!("{id}-title"),
        at: NOW - 2. * HOUR,
        read,
        ..GashoNotification::default()
    };
    home.machines.notifications = vec![
        GashoNotification {
            body: Some("返事です。\n\n  - 許可".into()),
            ..notification("n1", "done", false)
        },
        notification("read", "done", true),
        notification("n2", "permission", false),
        notification("n3", "error", false),
        notification("n4", "idle", false),
    ];
    home.read(|state| {
        let first = &state.notifications[0];
        assert_eq!(
            (first.title.as_str(), first.body.as_str(), first.time.as_str()),
            ("n1-title", "返事です。 - 許可", "2 時間前")
        );
        assert_eq!(state.notifications[1].body, "");
        let kinds: Vec<_> = state.notifications.iter().map(|n| (n.id, n.kind)).collect();
        assert_eq!(
            kinds,
            [
                ("n1", NotificationKind::Done),
                ("n2", NotificationKind::Attention),
                ("n3", NotificationKind::Attention),
                ("n4", NotificationKind::Info),
            ]
        );
    });
}

#[test]
fn a_run_of_white_space_is_one_space() {
    assert_eq!(collapse_spaces("  a \n\t b\u{3000}c "), "a b c");
    assert_eq!(collapse_spaces(" \n"), "");
}

#[test]
fn the_tokens_are_broken_down_by_kind_and_by_the_five_sessions_that_used_the_most() {
    let used = |id: &str, input, output| SessionInfo {
        token_hours: vec![(
            NOW - HOUR,
            TokenUsage {
                input,
                output,
                ..TokenUsage::default()
            },
        )],
        ..idle(id)
    };
    assert!(Home::of(vec![machine("m1", vec![idle("a")])]).read(|state| state.breakdown.is_none()));

    let sessions = vec![
        used("a", 1, 0),
        used("b", 600, 0),
        used("c", 100, 0),
        used("d", 200, 0),
        used("e", 0, 300),
        used("f", 0, 799),
    ];
    Home::of(vec![machine("m1", sessions)]).read(|state| {
        assert_eq!(state.tokens.total, 2000);
        let breakdown = state.breakdown.expect("tokens were used");
        let kinds = breakdown.kinds.map(|k| (k.name, k.part, k.amount, k.share));
        assert_eq!(
            kinds,
            [
                ("入力".into(), 901. / 2000., "901".into(), "45.1%".into()),
                ("出力".into(), 1099. / 2000., "1,099".into(), "55%".into()),
                ("キャッシュへの書き込み".into(), 0., "0".into(), "0%".into()),
                ("キャッシュからの読み込み".into(), 0., "0".into(), "0%".into()),
            ]
        );
        let bars: Vec<_> = breakdown
            .sessions
            .iter()
            .map(|b| (b.label, b.amount.as_str(), b.fill))
            .collect();
        assert_eq!(
            bars,
            [
                ("f-name", "799", 1.),
                ("b-name", "600", 600. / 799.),
                ("e-name", "300", 300. / 799.),
                ("d-name", "200", 200. / 799.),
                ("c-name", "100", 100. / 799.),
            ]
        );
    });
}

#[test]
fn a_session_that_used_next_to_nothing_still_has_a_bar() {
    let used = |id: &str, input| SessionInfo {
        token_hours: vec![(
            NOW - HOUR,
            TokenUsage {
                input,
                ..TokenUsage::default()
            },
        )],
        ..idle(id)
    };
    Home::of(vec![machine("m1", vec![used("a", 1), used("b", 1_000_000)])]).read(|state| {
        let fills = state.breakdown.map(|b| b.sessions.iter().map(|s| s.fill).collect());
        assert_eq!(fills, Some(vec![1., 0.02]));
    });
}

#[test]
fn the_heatmap_says_why_there_is_none_until_a_day_has_tokens() {
    let mut home = Home::of(vec![machine("m1", vec![])]);
    let none = |home: &Home| {
        home.read(|state| match state.heatmap {
            Heatmap::None(why) => why,
            days => panic!("days: {days:?}"),
        })
    };
    assert_eq!(none(&home), "読み込んでいます…");
    let days = |tokens| HashMap::from([("m1".to_owned(), vec![TokenDay("2026-12-07".into(), tokens)])]);
    home.machines.token_days = Some(days(0));
    assert!(none(&home).starts_with("日ごとのトークン数を送る gasho-daemon がありません。"));
    home.machines.token_days_reported = true;
    assert!(none(&home).starts_with("まだトークンの使用量はありません。"));

    home.machines.token_days = Some(days(3));
    home.read(|state| {
        let Heatmap::Days { days: shown, end, note } = state.heatmap else {
            panic!("no days");
        };
        assert_eq!(*shown, days(3));
        assert_eq!(end, "2026-12-08");
        assert_eq!(note, "日本時間で1日を区切っています（サブエージェントを含む）。");
    });
}

#[test]
fn an_operation_tells_where_it_was_asked_for_and_opens_only_a_session_still_listed() {
    let mut home = Home::of(vec![machine("m1", vec![idle("a")])]);
    let place = |home: &mut Home, e: MachineHookEvent| {
        home.machines.operations = vec![e];
        home.read(|mut state| {
            let line = state.operations.remove(0);
            assert_eq!(line.calls, None);
            (line.under, line.opens)
        })
    };
    let at = NOW - 3. * MINUTE;
    let opens = SessionPlace {
        machine: "m1".into(),
        session_id: "a".into(),
    };
    let input = "Gasho:session.input";
    assert_eq!(
        place(&mut home, operation(input, "a", at, "続けて")),
        ("a-name · 3 分前".into(), Some(opens))
    );
    assert_eq!(
        place(&mut home, operation(input, "gone", at, "続けて")),
        ("終了したセッション · 3 分前".into(), None)
    );
    for (event, session) in [("Gasho:session.remove", "gone"), ("Gasho:folder.create", "")] {
        assert_eq!(
            place(&mut home, operation(event, session, at, "x")),
            ("m1-name · 3 分前".into(), None)
        );
    }
    // Of no working server listed.
    let elsewhere = |event| MachineHookEvent {
        machine: String::new(),
        ..operation(event, "", at, "x")
    };
    assert_eq!(
        place(&mut home, elsewhere("Gasho:plugin.install")).0,
        "プラグイン · 3 分前"
    );
    assert_eq!(place(&mut home, elsewhere("Gasho:repo.clone")).0, " · 3 分前");
}

#[test]
fn the_latest_operations_are_listed_the_latest_first() {
    let mut home = Home::of(vec![machine("m1", vec![idle("a")])]);
    assert!(home.read(|state| state.operations.is_empty()));
    home.machines.operations = (0..=OPERATIONS_SHOWN)
        .map(|i| {
            operation(
                "Gasho:session.input",
                "a",
                NOW - (60 - i) as f64 * MINUTE,
                &format!("指示{i}"),
            )
        })
        .collect();
    home.read(|state| {
        assert_eq!(state.operations.len(), OPERATIONS_SHOWN);
        assert_eq!(
            (state.operations[0].icon, state.operations[0].text.as_str()),
            ("send", "指示6")
        );
        assert_eq!(state.operations[OPERATIONS_SHOWN - 1].text, "指示1");
    });
}

#[test]
fn a_row_of_screen_operations_lists_its_calls_while_it_is_open() {
    let mut home = Home::of(vec![machine("m1", vec![idle("a")])]);
    let first = NOW - 9. * MINUTE;
    home.machines.operations = vec![
        operation("Gasho:screen.click", "a", first, "iPhone: 押した"),
        operation("Gasho:screen.screenshot", "a", NOW - 4. * MINUTE, "iPhone: 撮った"),
    ];
    assert!(home.read(|state| state.operations.is_empty()), "without the trial");

    home.features.screens = true;
    let key = home.read(|mut state| {
        assert_eq!(state.operations.len(), 1);
        let row = state.operations.remove(0);
        assert_eq!(
            (row.icon, row.text.as_str(), row.under.as_str()),
            ("monitor", "画面の操作 2 回・iPhone", "a-name · 4 分前")
        );
        assert!(row.opens.is_some());
        let calls = row.calls.expect("a row of calls");
        assert_eq!(calls.open, None);
        calls.key
    });
    assert_eq!(key, format!("m1/a/{first}"));

    home.open_screens.insert(key.clone());
    // One more joins the row, which stays open.
    home.machines
        .operations
        .push(operation("Gasho:screen.wait", "a", NOW, ""));
    home.read(|mut state| {
        let calls = state.operations.remove(0).calls.expect("a row of calls");
        assert_eq!(calls.key, key);
        let line = |icon, text: &str, time: &str| CallLine {
            icon,
            text: text.into(),
            time: time.into(),
        };
        assert_eq!(
            calls.open,
            Some(vec![
                line("hourglass", "画面の操作", "たった今"),
                line("camera", "iPhone: 撮った", "4 分前"),
                line("mouse-pointer-click", "iPhone: 押した", "9 分前"),
            ])
        );
    });
}

#[test]
fn a_working_server_tells_its_sessions_its_version_and_an_update_or_when_it_was_last_seen() {
    let outside = SessionInfo {
        managed: false,
        ..idle("outside")
    };
    let current = MachineInfo {
        daemon_version: Some("1.2.0".into()),
        ..machine("m2", vec![idle("a"), outside])
    };
    let old = MachineInfo {
        daemon_version: Some("1.1.0".into()),
        update: Some(UpdateInfo {
            can_update: true,
            ..UpdateInfo::default()
        }),
        ..machine("m3", vec![])
    };
    let offline = |id, last_seen| MachineInfo {
        connected: false,
        last_seen,
        ..machine(id, vec![idle("b")])
    };
    let mut home = Home::of(vec![
        machine("m1", vec![]),
        current,
        old,
        offline("m4", Some(NOW - 3. * HOUR)),
        offline("m5", None),
    ]);
    home.machines.latest = Some(LatestVersions {
        daemon: Some("1.2.0".into()),
        ..LatestVersions::default()
    });
    home.read(|state| {
        let Listed::Lines(lines) = state.servers else {
            panic!("no lines");
        };
        let lines: Vec<_> = lines.iter().map(|l| (l.name, l.connected, l.facts.as_str())).collect();
        assert_eq!(
            lines,
            [
                ("m1-name", true, "接続中・セッション 0"),
                ("m2-name", true, "接続中・セッション 1・gasho-daemon 1.2.0"),
                (
                    "m3-name",
                    true,
                    "接続中・セッション 0・gasho-daemon 1.1.0（更新できます）"
                ),
                ("m4-name", false, "オフライン・最後の接続 3 時間前"),
                ("m5-name", false, "オフライン・最後の接続 -"),
            ]
        );
    });
}

#[test]
fn the_memory_of_a_working_server_is_told_while_it_is_connected_and_tells_it() {
    let offline = MachineInfo {
        connected: false,
        ..machine("m2", vec![])
    };
    let mut home = Home::of(vec![machine("m1", vec![]), offline, machine("m3", vec![])]);
    let gb = 1024. * 1024. * 1024.;
    for id in ["m1", "m2"] {
        let memory = MachineMemory {
            total: 16. * gb,
            used: 14. * gb,
        };
        home.machines.memory.insert(id.into(), memory);
    }
    home.read(|state| {
        let Listed::Lines(lines) = state.memory else {
            panic!("no lines");
        };
        assert_eq!((lines[0].machine, lines[0].name), ("m1", "m1-name"));
        let MemoryState::Known(meter) = &lines[0].memory else {
            panic!("no meter");
        };
        assert_eq!(
            (meter.percent, meter.level, meter.amount.as_str()),
            (88, MemoryLevel::Caution, "14.0 / 16.0 GB")
        );
        assert_eq!(
            lines[1].memory,
            MemoryState::Unknown("オフライン".into()),
            "what it told before"
        );
        assert_eq!(lines[2].memory, MemoryState::Unknown("未対応".into()));
    });
}

#[test]
fn without_working_servers_their_tiles_say_why() {
    let mut home = Home::of(vec![]);
    for (unknown, why) in [
        (false, Nothing::None("登録された working server はありません。".into())),
        (true, Nothing::Unread),
    ] {
        home.list_unknown = unknown;
        home.read(|state| {
            assert_eq!(state.servers, Listed::Nothing(why.clone()));
            assert_eq!(state.memory, Listed::Nothing(why));
        });
    }
}

#[test]
fn the_tiles_are_in_the_order_saved_and_a_new_one_follows_the_one_before_it() {
    assert_eq!(arrange_tiles(&TILE_IDS, &[]), TILE_IDS);
    let saved = ["memory", "gone", "busy", "memory"].map(str::to_owned);
    assert_eq!(
        arrange_tiles(&["new", "busy", "after-busy", "memory"], &saved),
        ["new", "memory", "busy", "after-busy"]
    );
}

#[test]
fn the_grid_has_as_many_columns_as_fit_and_no_tile_takes_more() {
    let widths = [0., 661., 662., 887., 888., 1113., 1114., 1280.];
    assert_eq!(widths.map(columns), [2, 2, 3, 3, 4, 4, 5, 5]);
    let spans = |size| [2, 3, 4, 5].map(|columns| span(size, columns));
    assert_eq!(spans(TileSize::Stat), [1, 1, 1, 1]);
    assert_eq!(spans(TileSize::Small), [2, 1, 1, 1]);
    assert_eq!(spans(TileSize::Medium), [2, 2, 2, 2]);
    assert_eq!(spans(TileSize::Large), [2, 2, 3, 4]);
    assert_eq!([511., 512., 895., 896.].map(cards_per_row), [1, 2, 2, 3]);
}

#[test]
fn redraw_at_is_the_earliest_relative_time_change_or_infinity_without_any() {
    use gasho_gpui_core::usage::relative_time_changes_in;

    // No sessions, notifications, operations, or offline machines with last_seen.
    Home::of(vec![machine("m1", vec![])]).read(|state| {
        assert_eq!(state.redraw_at, f64::INFINITY);
    });

    let soon = NOW - 40_000.;
    let later = NOW - 5. * 60_000.;
    let expected_soon = relative_time_changes_in(soon, NOW, JST);

    // 1. Session card alone drives redraw_at.
    let mut s = idle("a");
    s.last_activity_at = Some(soon);
    Home::of(vec![machine("m1", vec![s])]).read(|state| {
        assert_eq!(state.redraw_at, expected_soon);
    });

    // 2. Notification alone drives redraw_at.
    let mut home = Home::of(vec![machine("m1", vec![])]);
    home.machines.notifications.push(GashoNotification {
        id: "n1".into(),
        kind: "done".into(),
        title: "完了".into(),
        at: soon,
        machine: "m1".into(),
        session_id: "a".into(),
        ..GashoNotification::default()
    });
    home.read(|state| {
        assert_eq!(state.redraw_at, expected_soon);
    });

    // 3. Operation alone drives redraw_at.
    let mut home = Home::of(vec![machine("m1", vec![])]);
    home.machines.operations.push(MachineHookEvent {
        machine: "m1".into(),
        session_id: "a".into(),
        event: "Gasho:session.launch".into(),
        at: soon,
        ..Default::default()
    });
    home.read(|state| {
        assert_eq!(state.redraw_at, expected_soon);
    });

    // 4. Offline server alone drives redraw_at, and minimum across all four wins.
    let mut offline = machine("m2", vec![]);
    offline.connected = false;
    offline.last_seen = Some(soon);
    let mut s_later = idle("a");
    s_later.last_activity_at = Some(later);
    let mut home = Home::of(vec![machine("m1", vec![s_later]), offline]);
    home.machines.notifications.push(GashoNotification {
        id: "n2".into(),
        kind: "done".into(),
        title: "完了".into(),
        at: later,
        machine: "m1".into(),
        session_id: "a".into(),
        ..GashoNotification::default()
    });
    home.machines.operations.push(MachineHookEvent {
        machine: "m1".into(),
        session_id: "a".into(),
        event: "Gasho:session.launch".into(),
        at: later,
        ..Default::default()
    });
    home.read(|state| {
        assert_eq!(state.redraw_at, expected_soon);
    });
}
