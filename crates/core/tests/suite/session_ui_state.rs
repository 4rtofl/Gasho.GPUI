// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screen of a session shows (4rtofl/Gasho.Epic#1883), without a window.

use std::borrow::Cow;

use gasho_gpui_core::attachment::MAX_FILES;
use gasho_gpui_core::i18n;
use gasho_gpui_core::session_ui_state::{
    HeaderBranch, HeaderInput, HeaderMeta, HeaderRepo, HeaderUiState, Hints, InPlace, Loading, MAX_INPUT,
    MessageBoxInput, MessageBoxUiState, Outcome, PendingInput, PendingState, PermissionCard, Said, SendState, Source,
    State, TopRow, TranscriptInput, TranscriptTop, UNSENT, UnsentView, WakeError, account_title, asking,
    background_toggle, deny_title, dot_status, hibernation_note, input_len, next_if_refused, offline_said, over_limit,
    page_placeholder, permission_card, permission_heading, question_from, queued_next, said, send_title, shows_status,
    stop_questions_title, terminal_heading, waiting_rows,
};
use gasho_gpui_core::state::{
    ANTIGRAVITY, AgentAccount, CLAUDE, CODEX, MachineInfo, PermissionRequestInfo, SessionInfo, SessionStatus,
    Transcript, TranscriptEntry, WaitingInput, result_lost,
};
use serde_json::{Value, json};

/// `base` with `fields` over it, read as gasho-hub sends it.
fn read<T: serde::de::DeserializeOwned>(mut base: Value, fields: Value) -> T {
    let Value::Object(fields) = fields else {
        panic!("not an object: {fields}");
    };
    base.as_object_mut().expect("an object").extend(fields);
    serde_json::from_value(base).expect("what gasho-hub sends")
}

fn machine(fields: Value) -> MachineInfo {
    read(json!({"id": "m1", "name": "box", "connected": true}), fields)
}

fn offline() -> MachineInfo {
    machine(json!({"connected": false}))
}

/// An idle session Gasho started.
fn session(fields: Value) -> SessionInfo {
    read(
        json!({"sessionId": "s1", "cwd": "/home/me/repo", "managed": true, "status": "idle"}),
        fields,
    )
}

fn request(fields: Value) -> PermissionRequestInfo {
    read(json!({"id": "p1", "toolName": "Bash", "input": "{}"}), fields)
}

fn bash() -> Value {
    json!([{"id": "p1", "toolName": "Bash", "input": "{}"}])
}

// The state.

#[test]
fn a_session_s_dot_tells_its_state_only_while_its_working_server_is_connected() {
    let on = machine(json!({}));
    for (fields, status) in [
        (json!({}), SessionStatus::Idle),
        (json!({"status": "busy"}), SessionStatus::Busy),
        (json!({"status": "waiting"}), SessionStatus::Waiting),
        (json!({"background": [{"id": "b1"}]}), SessionStatus::Busy),
        (json!({"hibernation": "hibernated"}), SessionStatus::Idle),
        (json!({"hibernation": "resuming"}), SessionStatus::Busy),
    ] {
        let session = session(fields.clone());
        assert_eq!(dot_status(&on, &session), status, "{fields}");
        assert_eq!(dot_status(&offline(), &session), SessionStatus::Unknown, "{fields}");
    }
}

#[test]
fn the_header_says_the_state_but_where_something_else_of_the_screen_says_it() {
    let on = machine(json!({}));
    assert!(shows_status(&on, &session(json!({}))));
    assert!(shows_status(&on, &session(json!({"status": "busy"}))));
    assert!(!shows_status(&on, &session(json!({"status": "waiting"}))));
    assert!(!shows_status(&offline(), &session(json!({"status": "busy"}))));
}

// The header.

const NOW: f64 = 1_800_000_000_000.;

fn header<'a>(machine: &'a MachineInfo, session: &'a SessionInfo) -> HeaderUiState<'a> {
    HeaderUiState::new(&HeaderInput {
        machine_id: "m1",
        session_id: "s1",
        open: Some((machine, session)),
        now: NOW,
        offset: 0,
    })
}

fn meta<'a>(machine: &'a MachineInfo, session: &'a SessionInfo) -> HeaderMeta<'a> {
    header(machine, session).meta.expect("the session is listed")
}

fn one(name: &str, url: Option<&'static str>) -> HeaderRepo<'static> {
    HeaderRepo::One { name: name.into(), url }
}

#[test]
fn the_header_names_the_session_and_where_it_runs() {
    let (on, named) = (machine(json!({})), session(json!({"name": "直す"})));
    let shown = header(&on, &named);
    assert_eq!(
        (shown.name.as_str(), shown.place.as_str()),
        ("直す", "box · /home/me/repo")
    );
}

#[test]
fn a_session_in_no_list_is_named_by_its_ids() {
    let shown = HeaderUiState::new(&HeaderInput {
        machine_id: "m1",
        session_id: "s1",
        open: None,
        now: NOW,
        offset: 0,
    });
    assert_eq!(
        shown,
        HeaderUiState {
            name: "s1".into(),
            place: "m1".into(),
            meta: None
        }
    );
}

#[test]
fn the_header_names_the_repository_as_github_does_or_by_its_folder() {
    let on = machine(json!({}));
    let of = |fields| session(fields);
    assert_eq!(meta(&on, &of(json!({}))).repo, one("repo", None));
    let github = of(json!({"github": {"owner": "o", "name": "r", "url": "https://github.com/o/r"}}));
    assert_eq!(meta(&on, &github).repo, one("o/r", Some("https://github.com/o/r")));
    let no_url = of(json!({"github": {"owner": "o", "name": "r"}}));
    assert_eq!(meta(&on, &no_url).repo, one("o/r", None), "nothing to open");
}

#[test]
fn the_branch_is_not_told_outside_a_repository() {
    let on = machine(json!({}));
    let branch = |fields| meta(&on, &session(fields)).branch.map(|b| b.name.to_owned());
    assert_eq!(branch(json!({})), None);
    assert_eq!(branch(json!({"gitBranch": "main"})).as_deref(), Some("main"));
    assert_eq!(branch(json!({"gitBranch": "HEAD"})), None);
    let github = json!({"owner": "o", "name": "r"});
    assert_eq!(
        branch(json!({"gitBranch": "HEAD", "github": github})).as_deref(),
        Some("HEAD"),
        "a detached one"
    );
}

#[test]
fn the_only_repository_of_a_folder_is_shown_as_the_session_s_own() {
    let on = machine(json!({}));
    let own = json!({"owner": "me", "name": "folder", "url": "https://github.com/me/folder"});
    let of = |repo: Value| session(json!({"github": own, "gitBranch": "own", "repos": [repo]}));

    let only = of(json!({"path": "app", "branch": "dev",
        "github": {"owner": "o", "name": "app", "url": "https://github.com/o/app"}}));
    let shown = meta(&on, &only);
    assert_eq!(shown.repo, one("o/app", Some("https://github.com/o/app")));
    assert_eq!(
        shown.branch,
        Some(HeaderBranch {
            name: "dev",
            repo: Some("app"),
            repo_url: Some("https://github.com/o/app"),
        })
    );

    let local = of(json!({"path": "app", "branch": null, "github": null}));
    let shown = meta(&on, &local);
    assert_eq!(
        (shown.repo, shown.branch),
        (one("app", None), None),
        "nothing of the folder's"
    );
}

#[test]
fn of_a_folder_of_several_repositories_one_is_picked_and_no_branch_told() {
    let on = machine(json!({}));
    let repo = |path| json!({"path": path, "branch": "main", "github": null});
    let several = session(json!({"gitBranch": "main", "repos": [repo("a"), repo("b")]}));
    let shown = meta(&on, &several);
    assert_eq!(shown.repo, HeaderRepo::Several(&several.repos));
    assert_eq!(shown.branch, None);
}

#[test]
fn the_header_tells_when_the_session_was_last_used_what_it_cost_and_offers_its_files() {
    let quiet = session(json!({}));
    let on = machine(json!({}));
    let shown = meta(&on, &quiet);
    assert_eq!((shown.last_activity, shown.cost, shown.files), (None, None, false));

    let used = session(json!({"lastActivityAt": NOW - 5. * 60_000., "costUSD": 1.234}));
    for (version, files) in [("0.10.9", false), ("0.11.0", true), ("1.0.0", true)] {
        let on = machine(json!({"daemonVersion": version}));
        let shown = meta(&on, &used);
        assert_eq!(shown.last_activity.as_deref(), Some("最終更新 5 分前"));
        assert_eq!(shown.cost.as_deref(), Some("費用 $1.23"));
        assert_eq!(shown.files, files, "{version}");
    }
}

#[test]
fn the_days_of_the_last_use_are_those_of_the_local_time() {
    // 2027-01-15 08:00 UTC, and 33 hours before: 23:00 of the 13th, which is the 14th in Japan.
    let used = session(json!({"lastActivityAt": NOW - 33. * 3_600_000.}));
    let on = machine(json!({}));
    let said = |offset| {
        let input = HeaderInput {
            machine_id: "m1",
            session_id: "s1",
            open: Some((&on, &used)),
            now: NOW,
            offset,
        };
        HeaderUiState::new(&input).meta.and_then(|meta| meta.last_activity)
    };
    assert_eq!(said(0).as_deref(), Some("最終更新 一昨日"));
    assert_eq!(said(9 * 3600).as_deref(), Some("最終更新 昨日"));
}

#[test]
fn an_account_is_told_apart_from_an_api_connection() {
    let account = |api: Value| -> AgentAccount {
        serde_json::from_value(
            json!({"id": "a", "status": "available", "email": "a@example.com", "plan": null,
            "default": false, "api": api}),
        )
        .expect("an account")
    };
    assert_eq!(
        account_title(&account(Value::Null)),
        "このセッションのアカウント（既定でないもの）"
    );
    assert_eq!(
        account_title(&account(json!({"name": "社内", "model": "glm-5"}))),
        "このセッションの API 接続（glm-5）"
    );
}

// The conversation.

/// A conversation read from its entry `start` on, of which `entries` are here.
fn transcript(start: u64, entries: usize) -> Transcript {
    let mut transcript = Transcript::new("m1", "s1");
    transcript.entries = vec![TranscriptEntry::default(); entries];
    transcript.start = start;
    transcript.loaded = true;
    transcript
}

fn top_of(transcript: &Transcript) -> TranscriptInput<'_> {
    TranscriptInput {
        transcript,
        loading: None,
        older_error: None,
        error: None,
        online: true,
        pending: false,
    }
}

fn top(input: TranscriptInput<'_>) -> TranscriptTop {
    TranscriptTop::new(&input)
}

#[test]
fn a_conversation_not_read_says_why_in_place_of_its_entries() {
    let unread = Transcript::default();
    let note = |text: &'static str| TranscriptTop::InPlace(InPlace::Note(text.into()));
    let of = top_of(&unread);
    let away = TranscriptInput { online: false, ..of };
    assert_eq!(top(of), note("読み込み中…"));
    assert_eq!(top(away), TranscriptTop::InPlace(InPlace::Offline));
    let asked = TranscriptInput {
        loading: Some(Loading::Last),
        ..away
    };
    assert_eq!(top(asked), note("読み込み中…"), "asked for, offline or not");
    let failed = TranscriptInput {
        error: Some("見つかりません"),
        ..away
    };
    assert_eq!(
        top(failed),
        TranscriptTop::InPlace(InPlace::Failed("会話を読み込めませんでした：見つかりません".into()))
    );
}

#[test]
fn an_empty_conversation_says_so_until_an_input_is_sent() {
    let empty = transcript(0, 0);
    let note = |text: &'static str| TranscriptTop::InPlace(InPlace::Note(text.into()));
    let of = top_of(&empty);
    assert_eq!(top(of), note("まだ会話がありません"));
    assert_eq!(
        top(TranscriptInput { online: false, ..of }),
        note("まだ会話がありません")
    );
    assert_eq!(top(TranscriptInput { pending: true, ..of }), TranscriptTop::Nothing);
    let again = TranscriptInput {
        loading: Some(Loading::Last),
        pending: true,
        ..of
    };
    assert_eq!(top(again), note("読み込み中…"));
}

#[test]
fn nothing_is_over_a_conversation_shown_from_its_start() {
    let whole = transcript(0, 2);
    let of = top_of(&whole);
    assert_eq!(top(of), TranscriptTop::Nothing);
    assert_eq!(top(TranscriptInput { online: false, ..of }), TranscriptTop::Nothing);
    let again = TranscriptInput {
        loading: Some(Loading::Last),
        ..of
    };
    assert_eq!(top(again), TranscriptTop::Nothing);
}

#[test]
fn the_row_over_the_entries_stays_while_there_are_older_ones() {
    let later = transcript(50, 2);
    let of = top_of(&later);
    assert_eq!(top(of), TranscriptTop::Row(TopRow::Blank));
    let loading = |loading| {
        top(TranscriptInput {
            loading: Some(loading),
            ..of
        })
    };
    assert_eq!(loading(Loading::Older), TranscriptTop::Row(TopRow::Reading));
    assert_eq!(loading(Loading::Last), TranscriptTop::Row(TopRow::Blank));
}

#[test]
fn why_a_page_was_not_read_is_said_over_the_entries_and_an_older_one_asked_for_again() {
    let row = |said: &str, again| {
        TranscriptTop::Row(TopRow::Failed {
            said: format!("会話を読み込めませんでした：{said}"),
            again,
        })
    };
    let (later, whole) = (transcript(50, 2), transcript(0, 2));
    let both = TranscriptInput {
        older_error: Some("時間切れ"),
        error: Some("見つかりません"),
        loading: Some(Loading::Older),
        ..top_of(&later)
    };
    assert_eq!(top(both), row("時間切れ", true), "the older page's first");
    let last = TranscriptInput {
        error: Some("見つかりません"),
        ..top_of(&whole)
    };
    assert_eq!(top(last), row("見つかりません", false));
}

#[test]
fn the_conversation_says_which_working_server_is_offline() {
    assert_eq!(
        offline_said("作業機"),
        "working server「作業機」がオフラインです。つながったら、続きを読み込みます。"
    );
}

// The inputs sent.

#[test]
fn an_input_sent_says_how_far_it_has_got() {
    use PendingState::{Queued, Sending, Sent};
    for (state, while_working, shell, text) in [
        (Sending, false, false, "送信中…"),
        (Sending, true, false, "送信待ち（今の手順が終わったら届きます）"),
        (Sending, false, true, "送信中…"),
        (Sending, true, true, "送信中…"),
        (Queued, false, false, "送信待ち（作業が終わったら送ります）"),
        (Queued, true, false, "送信待ち（作業が終わったら送ります）"),
        (Queued, false, true, "送信待ち（作業が終わったら実行します）"),
        (Queued, true, true, "送信待ち（作業が終わったら実行します）"),
        (Sent, false, false, "送信中…"),
        (Sent, true, false, "送信待ち（今の手順が終わったら届きます）"),
        (Sent, false, true, "実行中…"),
        (Sent, true, true, "実行中…"),
    ] {
        assert_eq!(
            state.said(while_working, shell),
            text,
            "{state:?} {while_working} {shell}"
        );
    }
}

fn pending(state: PendingState) -> PendingInput<'static> {
    PendingInput {
        text: "直して",
        files: &[],
        state,
        while_working: false,
        page: false,
    }
}

/// The notes of the rows of `pending`, each with whether it cannot be taken back.
fn notes(pending: PendingInput<'_>, queued: Option<&[WaitingInput]>) -> Vec<(String, bool)> {
    (waiting_rows([pending], queued, CLAUDE, 1, false).into_iter())
        .map(|row| (row.note, row.uncancellable))
        .collect()
}

#[test]
fn the_inputs_sent_from_here_are_listed_until_they_reach_the_agent() {
    let sending = pending(PendingState::Sending);
    assert_eq!(notes(sending, None), [("送っています…".to_owned(), false)]);
    assert_eq!(
        notes(PendingInput { page: true, ..sending }, None),
        [],
        "its page shows it"
    );

    let queued = pending(PendingState::Queued);
    assert_eq!(notes(queued, None), [("作業が終わったら送ります".to_owned(), false)]);
    assert_eq!(notes(queued, Some(&[])), [], "the working server lists it");

    let sent = pending(PendingState::Sent);
    assert_eq!(notes(sent, None), []);
    let typed = PendingInput {
        while_working: true,
        ..sent
    };
    assert_eq!(
        notes(typed, None),
        [("今の手順が終わったら届きます · 取り消せません".to_owned(), true)]
    );
}

fn waiting(id: &str, next: bool) -> WaitingInput {
    WaitingInput {
        id: id.into(),
        text: id.into(),
        files: vec![],
        next,
    }
}

#[test]
fn the_instructions_that_wait_are_numbered_and_the_rest_join_the_work() {
    let queued = [waiting("a", true), waiting("b", false), waiting("c", true)];
    let notes = |agent, asking| -> Vec<String> {
        (waiting_rows([], Some(&queued), agent, 4, asking).into_iter())
            .map(|row| row.note)
            .collect()
    };
    let numbered = |joins: &str| {
        [
            "作業が終わったら送ります · 4 件目になります".to_owned(),
            joins.to_owned(),
            "作業が終わったら送ります · 5 件目になります".to_owned(),
        ]
    };
    assert_eq!(notes(CLAUDE, false), numbered("今の手順が終わったら届きます"));
    assert_eq!(notes(CLAUDE, true), numbered("確認に答えたら届きます"));
    assert_eq!(notes(ANTIGRAVITY, true), numbered("前の指示の作業に加わります"));
}

#[test]
fn an_input_without_a_text_is_listed_by_its_files_and_only_the_working_server_s_can_be_taken_back() {
    let files = ["a.png".to_owned(), "b.txt".to_owned()];
    let from_here = PendingInput {
        text: "",
        files: &files,
        ..pending(PendingState::Sending)
    };
    let queued = [WaitingInput {
        text: String::new(),
        files: files.to_vec(),
        ..waiting("q1", true)
    }];
    let rows = waiting_rows([from_here], Some(&queued), CLAUDE, 1, false);
    let shown: Vec<_> = rows.iter().map(|row| (row.text.as_str(), row.id.as_deref())).collect();
    assert_eq!(shown, [("a.png、b.txt", None), ("a.png、b.txt", Some("q1"))]);
}

#[test]
fn a_session_waits_for_an_answer_by_its_state_or_by_what_it_asks() {
    assert!(!asking(&session(json!({}))));
    assert!(!asking(&session(json!({"status": "busy"}))));
    assert!(asking(&session(json!({"status": "waiting"}))));
    assert!(asking(&session(
        json!({"status": "busy", "permissionRequests": bash()})
    )));
}

#[test]
fn only_the_instructions_of_their_own_are_counted_as_next() {
    let next = |queued: Value| queued_next(&session(json!({"queuedInputs": queued})));
    assert_eq!(next(Value::Null), 0);
    assert_eq!(next(json!([])), 0);
    assert_eq!(
        next(json!([{"id": "a", "next": true}, {"id": "b"}, {"id": "c", "next": true}])),
        2
    );
}

// What is asked over the box.

#[test]
fn a_request_has_the_card_of_what_it_asks() {
    let question = json!([{"question": "どれ？"}]);
    let screen = json!({"device": "d", "deviceName": "画面", "level": "view"});
    let kind = |fields, screens| match permission_card(&request(fields), screens) {
        PermissionCard::Terminal(reason) => format!("terminal {reason}"),
        PermissionCard::Questions(questions) => format!("{} questions", questions.len()),
        PermissionCard::Plan(plan) => format!("plan {plan}"),
        PermissionCard::Screen(ask) => format!("screen {}", ask.device_name),
        PermissionCard::Browser(ask) => format!("site {}", ask.site),
        PermissionCard::Permission => "permission".into(),
    };
    assert_eq!(kind(json!({}), true), "permission");
    assert_eq!(
        kind(json!({"questions": question, "plan": "計画"}), true),
        "1 questions"
    );
    assert_eq!(kind(json!({"questions": []}), true), "permission");
    assert_eq!(kind(json!({"plan": "計画"}), true), "plan 計画");
    assert_eq!(kind(json!({"screen": screen}), true), "screen 画面");
    assert_eq!(kind(json!({"screen": screen}), false), "permission", "without senju");
    let site = json!({"browser": {"site": "https://a.example"}});
    let asked = if cfg!(feature = "canary") {
        "site https://a.example"
    } else {
        "permission"
    };
    assert_eq!(kind(site, false), asked, "integrated-browser is Gasho Canary's");
    assert_eq!(
        kind(json!({"questions": question, "unanswerable": "expired"}), true),
        "terminal expired"
    );
    assert_eq!(kind(json!({"unanswerable": ""}), true), "permission");
}

#[test]
fn a_card_is_headed_by_what_asks() {
    let ask = request(json!({"toolName": "AskUserQuestion"}));
    assert_eq!(permission_heading(&ask, CLAUDE), "Claude からの質問");
    assert_eq!(permission_heading(&ask, CODEX), "Codex からの質問");
    let plan = request(json!({"toolName": "ExitPlanMode"}));
    assert_eq!(permission_heading(&plan, CLAUDE), "計画の承認");
    assert_eq!(permission_heading(&request(json!({})), CLAUDE), "権限の確認");

    assert_eq!(terminal_heading(&ask, CODEX), "Codex からの質問");
    let other = request(json!({"toolName": "mcp__x__ask", "questions": []}));
    assert_eq!(terminal_heading(&other, CLAUDE), "Claude からの質問");
    assert_eq!(terminal_heading(&request(json!({})), CLAUDE), "Bash");
}

#[test]
fn refusing_says_what_the_agent_does_then() {
    assert_eq!(deny_title(CLAUDE), "Claude は作業を止めて、次の指示を待ちます");
    assert_eq!(
        deny_title(CODEX),
        "Codex に拒否を伝えます。Codex は、拒否されたことを受けて応答します"
    );
    assert_eq!(
        stop_questions_title(CLAUDE),
        "質問に答えずに、Claude の作業を止めます。Claude は次の指示を待ちます"
    );
    assert_eq!(stop_questions_title(CODEX), "質問に答えずに、Codex に返します");
}

#[test]
fn what_refusing_does_of_the_instructions_that_wait_is_said_where_there_are_some() {
    let refused = |queued: Value, asked: Value| {
        next_if_refused(&session(json!({"queuedInputs": queued, "permissionRequests": asked})))
    };
    let queued = json!([{"id": "q1"}]);
    let questions = json!([{"id": "p1", "toolName": "AskUserQuestion", "input": "{}",
        "questions": [{"question": "どれ？"}]}]);
    assert_eq!(
        refused(queued.clone(), bash()).as_deref(),
        Some("拒否すると、送った指示の 1 件目が次の指示になります")
    );
    assert_eq!(
        refused(queued.clone(), questions).as_deref(),
        Some("答えずに止めると、送った指示の 1 件目が次の指示になります")
    );
    assert_eq!(refused(queued, json!([])), None, "nothing is asked");
    for none in [Value::Null, json!([])] {
        assert_eq!(refused(none, bash()), None);
    }
}

// What is said over the box.

#[test]
fn a_hibernated_session_says_that_it_comes_back_or_why_it_could_not() {
    let on = machine(json!({}));
    let note = |fields| hibernation_note(&on, &session(fields), None);
    assert_eq!(note(json!({})), None);
    assert_eq!(note(json!({"hibernation": "hibernated"})), None, "asleep");
    let resuming = json!({"hibernation": "resuming", "resumeError": "前の失敗"});
    assert_eq!(
        note(resuming.clone()),
        Some(("Claude Code を再開しています。".into(), false))
    );
    let failed = json!({"hibernation": "hibernated", "resumeError": "起動できません"});
    assert_eq!(
        note(failed),
        Some(("再開できませんでした：起動できません".into(), true))
    );
    assert_eq!(hibernation_note(&offline(), &session(resuming), None), None);
}

#[test]
fn why_a_wake_asked_here_failed_is_said_while_the_session_is_as_it_was_then() {
    let on = machine(json!({}));
    let failed = |error| session(json!({"hibernation": "hibernated", "resumeError": error}));
    let asked = WakeError::new("フォルダーがありません".into(), &failed("起動できません"));
    let note = |session: &SessionInfo| hibernation_note(&on, session, Some(&asked));
    assert_eq!(
        note(&failed("起動できません")),
        Some(("フォルダーがありません".into(), true))
    );
    assert_eq!(
        note(&failed("別の理由")),
        Some(("再開できませんでした：別の理由".into(), true)),
        "it failed again since"
    );
    assert_eq!(note(&session(json!({}))), None, "it came back");
}

const LOST: UnsentView = UnsentView {
    count: 1,
    can_put_back: true,
};

#[test]
fn the_state_of_a_session_is_told_where_nothing_else_tells_it() {
    let on = machine(json!({}));
    let of = |fields, paged| State::of(&on, &session(fields), paged);
    assert_eq!(of(json!({}), false), None);
    assert_eq!(of(json!({"status": "busy"}), false), None);
    assert_eq!(of(json!({"status": "waiting"}), false), Some(State::Unanswerable));
    assert_eq!(
        of(json!({"status": "waiting", "permissionRequests": bash()}), false),
        None,
        "its card says it"
    );
    let inputs = json!({"status": "waiting", "pendingInputs": 2});
    assert_eq!(of(inputs.clone(), false), Some(State::Waiting));
    assert_eq!(
        of(inputs.clone(), true),
        Some(State::Waiting),
        "an older gasho-daemon lists none"
    );
    let listed = json!({"status": "waiting", "pendingInputs": 2, "queuedInputs": []});
    assert_eq!(
        of(listed.clone(), true),
        Some(State::Unanswerable),
        "the pages list them"
    );
    assert_eq!(of(listed, false), Some(State::Waiting));
    assert_eq!(of(json!({"status": "waiting", "hibernation": "resuming"}), false), None);
    assert_eq!(
        of(json!({"status": "waiting", "hibernation": ""}), false),
        Some(State::Unanswerable)
    );
    assert_eq!(of(json!({"status": "waiting", "managed": false}), false), None);
    assert_eq!(State::of(&offline(), &session(inputs), false), None);
}

#[test]
fn the_bubble_says_the_most_pressing_first() {
    let on = machine(json!({}));
    let asks = session(json!({"status": "waiting"}));
    let mut outcome = Outcome {
        attach_error: Some("大きすぎます"),
        error: Some("止められませんでした。"),
        unsent: Some(LOST),
        sent_unknown: true,
        notice: Some("警告"),
        closed_state: None,
    };
    let of = |outcome: &Outcome<'_>| said(&on, &asks, outcome, false).map(|said| (said.source, said.text.into_owned()));
    let says = |source, text: &str| Some((source, text.to_owned()));
    assert_eq!(of(&outcome), says(Source::Failed, "大きすぎます"));
    outcome.attach_error = None;
    assert_eq!(of(&outcome), says(Source::Failed, "止められませんでした。"));
    outcome.error = None;
    assert_eq!(of(&outcome), says(Source::Unsent, &i18n::text(UNSENT)));
    outcome.unsent = None;
    assert_eq!(of(&outcome), says(Source::Unsent, &i18n::text(UNSENT)), "a chat's");
    outcome.sent_unknown = false;
    assert_eq!(
        of(&outcome),
        says(
            Source::State(State::Unanswerable),
            "この確認は Gasho から答えられません。ターミナルか公式アプリで答えてください。"
        )
    );
    outcome.closed_state = Some(State::Unanswerable);
    assert_eq!(of(&outcome), says(Source::Notice, "警告"));
    outcome.notice = None;
    assert_eq!(of(&outcome), None);
}

#[test]
fn what_the_last_input_comes_with_is_said_before_the_inputs_that_wait() {
    let on = machine(json!({}));
    let queued = session(json!({"status": "busy", "pendingInputs": 2}));
    let notice = Outcome {
        notice: Some("警告"),
        ..Outcome::default()
    };
    let of = |outcome: &Outcome<'_>| said(&on, &queued, outcome, false).map(|said| said.text.into_owned());
    assert_eq!(of(&notice).as_deref(), Some("警告"));
    assert_eq!(
        of(&Outcome::default()).as_deref(),
        Some("送信待ち 2 件。作業が終わったら順に送ります。")
    );
    let closed = Outcome {
        closed_state: Some(State::Waiting),
        ..Outcome::default()
    };
    assert_eq!(of(&closed), None);
}

#[test]
fn a_lost_result_hides_no_input_that_may_not_have_been_sent() {
    let (on, idle) = (machine(json!({})), session(json!({})));
    let result_lost = result_lost();
    let source = |outcome: Outcome<'_>| said(&on, &idle, &outcome, false).map(|said| said.source);
    let lost = Outcome {
        error: Some(&result_lost),
        ..Outcome::default()
    };
    assert_eq!(source(lost), Some(Source::Failed));
    let kept = Outcome {
        unsent: Some(LOST),
        ..lost
    };
    assert_eq!(source(kept), Some(Source::Unsent));
    let chat = Outcome {
        sent_unknown: true,
        ..lost
    };
    assert_eq!(source(chat), Some(Source::Unsent));
}

#[test]
fn an_input_that_may_not_have_been_sent_is_put_back_by_its_button() {
    let put_back = |count, can_put_back| Said::unsent(UnsentView { count, can_put_back }).put_back;
    assert_eq!(put_back(1, true), Some(("入力欄に戻す".into(), true)));
    assert_eq!(put_back(3, false), Some(("入力欄に戻す（残り 3 件）".into(), false)));
}

// The message box.

fn empty_box<'a>(machine: &'a MachineInfo, session: &'a SessionInfo) -> MessageBoxInput<'a> {
    MessageBoxInput {
        machine,
        session,
        text: "",
        attachments: 0,
        narrow: false,
        scheduled: false,
        offers_background: true,
        subtasks: 0,
    }
}

fn shown(input: MessageBoxInput<'_>) -> MessageBoxUiState {
    MessageBoxUiState::new(&input)
}

#[test]
fn the_box_takes_what_is_written_only_in_gasho_s_sessions_and_connected() {
    for (managed, connected) in [(true, true), (true, false), (false, true), (false, false)] {
        let on = machine(json!({"connected": connected}));
        let busy = session(json!({"managed": managed, "status": "busy"}));
        let written = shown(MessageBoxInput {
            text: "直して",
            ..empty_box(&on, &busy)
        });
        let both = managed && connected;
        assert_eq!(written.writable, managed);
        assert_eq!(written.streaming, managed, "nothing of the work of one not Gasho's");
        assert_eq!(
            [
                written.enabled,
                written.send.ready,
                written.droppable,
                written.can_attach
            ],
            [both; 4],
            "{managed} {connected}"
        );
    }
}

#[test]
fn the_box_takes_as_many_files_as_an_input_has_and_none_for_a_shell_command() {
    let (on, idle) = (machine(json!({})), session(json!({})));
    let with = |text, attachments| {
        let shown = shown(MessageBoxInput {
            text,
            attachments,
            ..empty_box(&on, &idle)
        });
        (shown.attaches, shown.droppable, shown.can_attach)
    };
    assert_eq!(with("", MAX_FILES - 1), (true, true, true));
    assert_eq!(
        with("", MAX_FILES),
        (true, true, false),
        "dropped ones are told that they are too many"
    );
    assert_eq!(with("!ls", 0), (true, false, false));

    let none = machine(json!({"agents": {"claude": {"status": "available", "operations": ["model"]}}}));
    let shown = shown(empty_box(&none, &idle));
    assert_eq!(
        (shown.attaches, shown.droppable, shown.can_attach),
        (false, false, false)
    );
}

#[test]
fn a_shell_command_is_told_only_where_the_agent_runs_them() {
    let on = machine(json!({}));
    let shell = |fields, text| {
        let session = session(fields);
        let shown = shown(MessageBoxInput {
            text,
            ..empty_box(&on, &session)
        });
        (shown.shell, shown.send_title.into_owned())
    };
    assert_eq!(shell(json!({}), " !ls"), (true, "実行".to_owned()));
    assert_eq!(shell(json!({}), "ls"), (false, "送信".to_owned()));
    assert_eq!(shell(json!({"agent": "codex"}), "!ls"), (false, "送信".to_owned()));
    assert_eq!(shell(json!({"profile": "chat"}), "!ls"), (false, "送信".to_owned()));
}

#[test]
fn the_send_button_stops_the_work_until_something_is_written() {
    let on = machine(json!({}));
    let of = |status: &str, text: &str, attachments| {
        SendState::of(&on, &session(json!({"status": status})), attachments, text)
    };
    let state = |stop, ready| SendState { stop, ready };
    assert_eq!(of("idle", "", 0), state(false, false));
    assert_eq!(of("idle", "直して", 0), state(false, true));
    assert_eq!(of("idle", "", 1), state(false, true));
    assert_eq!(of("busy", " \n", 0), state(true, false));
    assert_eq!(of("busy", "直して", 0), state(false, true));
    assert_eq!(of("busy", "", 1), state(false, true));
    assert_eq!(of("idle", "!", 0), state(false, false), "a command without a word");
    assert_eq!(of("idle", &"あ".repeat(MAX_INPUT), 0), state(false, true));
    assert_eq!(of("idle", &"あ".repeat(MAX_INPUT + 1), 0), state(false, false));

    // The working server that takes no files keeps those already attached from being sent.
    let none = machine(json!({"agents": {"claude": {"status": "available", "operations": ["model"]}}}));
    let idle = session(json!({}));
    assert_eq!(SendState::of(&none, &idle, 1, "直して"), state(false, false));
    assert_eq!(SendState::of(&none, &idle, 0, "直して"), state(false, true));

    // Of a session Gasho did not start, there is nothing to stop.
    let others = session(json!({"managed": false, "status": "busy"}));
    assert_eq!(SendState::of(&on, &others, 0, ""), state(false, false));
    assert_eq!(
        SendState::of(&offline(), &session(json!({"status": "busy"})), 0, ""),
        state(true, false)
    );
}

#[test]
fn the_send_button_says_what_it_does() {
    for (stop, scheduled, shell, title) in [
        (false, false, false, "送信"),
        (false, false, true, "実行"),
        (false, true, false, "予約"),
        (false, true, true, "予約"),
        (true, false, false, "停止（Esc）"),
        (true, true, true, "停止（Esc）"),
    ] {
        assert_eq!(send_title(stop, scheduled, shell), title, "{stop} {scheduled} {shell}");
    }
    let (on, idle) = (machine(json!({})), session(json!({})));
    let later = MessageBoxInput {
        scheduled: true,
        ..empty_box(&on, &idle)
    };
    assert_eq!(shown(later).send_title, "予約");
}

#[test]
fn the_length_is_counted_in_utf_16_and_said_beside_the_button_near_the_limit_without_a_line_under_the_box() {
    assert_eq!((input_len("a"), input_len("あ"), input_len("😀")), (1, 1, 2));
    assert!(!over_limit(&"😀".repeat(MAX_INPUT / 2)));
    assert!(over_limit(&"😀".repeat(MAX_INPUT / 2 + 1)));

    let on = machine(json!({}));
    let count = |len, profile: Value, narrow| {
        let session = session(json!({"profile": profile}));
        let text = "a".repeat(len);
        let count = shown(MessageBoxInput {
            text: &text,
            narrow,
            ..empty_box(&on, &session)
        })
        .count;
        assert_eq!(count.len, len);
        (count.beside_send, count.over)
    };
    let near = MAX_INPUT * 85 / 100;
    assert_eq!(count(near, json!("chat"), true), (false, false));
    assert_eq!(count(near + 1, json!("chat"), false), (true, false));
    assert_eq!(count(near + 1, Value::Null, true), (true, false));
    assert_eq!(
        count(near + 1, Value::Null, false),
        (false, false),
        "said under the box"
    );
    assert_eq!(count(MAX_INPUT, Value::Null, true), (true, false));
    assert_eq!(count(MAX_INPUT + 1, Value::Null, true), (true, true));
    assert_eq!(count(MAX_INPUT + 1, Value::Null, false), (false, true));
}

#[test]
fn the_button_of_the_work_in_the_background_is_there_while_there_is_some_to_offer() {
    let on = machine(json!({}));
    let two = json!([{"id": "b1"}, {"id": "b2"}]);
    let works = session(json!({"background": two}));
    assert_eq!(shown(empty_box(&on, &works)).background, Some(2));
    let said_elsewhere = MessageBoxInput {
        offers_background: false,
        ..empty_box(&on, &works)
    };
    assert_eq!(shown(said_elsewhere).background, None);
    assert!(!background_toggle(&on, &session(json!({})), 0, true));
    assert!(!background_toggle(
        &on,
        &session(json!({"background": two, "managed": false})),
        2,
        true
    ));
    assert!(!background_toggle(
        &on,
        &session(json!({"background": two, "agent": "codex"})),
        0,
        true
    ));
}

#[test]
fn the_line_under_the_box_says_the_keys_or_why_it_takes_nothing() {
    let on = machine(json!({}));
    let hints = |fields, text, narrow| {
        let session = session(fields);
        shown(MessageBoxInput {
            text,
            narrow,
            ..empty_box(&on, &session)
        })
        .hints
    };
    let nothing = Some(Hints::TakesNothing(
        "Gasho から起動したセッションではないため、入力を送信できません".into(),
    ));
    let keys = |after: &str| {
        Some(Hints::Keys {
            before: String::new(),
            after: after.into(),
        })
    };
    assert_eq!(hints(json!({}), "", false), keys(" で送信"));
    assert_eq!(hints(json!({}), "!ls", false), keys(" でシェルのコマンドを実行"));
    assert_eq!(hints(json!({}), "", true), None);
    assert_eq!(hints(json!({"managed": false}), "", false), nothing.clone());
    assert_eq!(hints(json!({"managed": false}), "", true), nothing);
    assert_eq!(hints(json!({"profile": "chat"}), "", false), None);
    assert_eq!(hints(json!({"profile": "chat", "managed": false}), "", false), None);
}

#[test]
fn on_the_pages_the_empty_box_says_what_sending_does() {
    for (latest, working, after_work, says) in [
        (true, true, None, "割り込んで指示する"),
        (false, true, None, "送ると 3 件目の作業に届きます"),
        (true, true, Some(1), "作業のあとに送る指示"),
        (false, true, Some(1), "送ると作業のあとに 6 件目になります"),
        (true, false, None, "続けて指示する"),
        (true, false, Some(1), "続けて指示する"),
        (false, false, None, "送ると 5 件目になり、最新へ移ります"),
        (false, false, Some(1), "送ると 5 件目になり、最新へ移ります"),
    ] {
        assert_eq!(page_placeholder(4, 3, latest, working, after_work), says);
    }
}

#[test]
fn the_sessions_it_handed_work_to_are_counted_with_the_work_in_the_background() {
    let on = machine(json!({}));
    let count = |fields, subtasks| {
        let session = session(fields);
        shown(MessageBoxInput {
            subtasks,
            ..empty_box(&on, &session)
        })
        .background
    };
    assert_eq!(count(json!({}), 2), Some(2));
    assert_eq!(count(json!({"background": [{"id": "b1"}]}), 2), Some(3));
    assert_eq!(count(json!({"agent": "codex"}), 1), Some(1), "of any agent");
    assert_eq!(count(json!({"managed": false}), 1), None);
}

#[cfg(feature = "canary")]
#[test]
fn the_cost_in_the_header_is_written_as_the_language_of_the_screens_writes_it() {
    let used = session(json!({"costUSD": 1.234}));
    let on = machine(json!({}));
    for (lang, bare, labeled) in [
        (&i18n::GERMAN, "1,23\u{00A0}$", "Kosten: 1,23\u{00A0}$"),
        (&i18n::FRENCH, "1,23\u{00A0}$", "Coût\u{00A0}: 1,23\u{00A0}$"),
        (&i18n::BRAZILIAN_PORTUGUESE, "US$\u{00A0}1,23", "Custo: US$\u{00A0}1,23"),
        (&i18n::ENGLISH, "$1.23", "Cost $1.23"),
        (
            &i18n::ARABIC,
            "\u{200F}\u{2066}$\u{2068}1.23\u{2069}\u{2069}",
            "التكلفة \u{200F}\u{2066}$\u{2068}1.23\u{2069}\u{2069}",
        ),
        (
            &i18n::HEBREW,
            "\u{200F}\u{2066}$\u{2068}1.23\u{2069}\u{2069}",
            "עלות: \u{200F}\u{2066}$\u{2068}1.23\u{2069}\u{2069}",
        ),
    ] {
        i18n::use_language_on_this_thread(lang);
        assert_eq!(i18n::cost_usd(1.234), bare, "{}", lang.tag);
        assert_eq!(i18n::cost_label(1.234), labeled, "{}", lang.tag);
        assert_eq!(meta(&on, &used).cost.as_deref(), Some(labeled), "{}", lang.tag);
    }
    i18n::use_language_on_this_thread(&i18n::JAPANESE);
}

#[test]
fn the_words_are_in_the_language_of_the_screens() {
    i18n::use_language_on_this_thread(&i18n::ENGLISH);
    let on = machine(json!({"daemonVersion": "0.11.0"}));
    let used = session(json!({"lastActivityAt": NOW - 5. * 60_000., "costUSD": 1.234}));
    let told = meta(&on, &used);
    assert_eq!(told.last_activity.as_deref(), Some("Last active 5 minutes ago"));
    assert_eq!(told.cost.as_deref(), Some("Cost $1.23"));
    let unread = Transcript::default();
    let note: Cow<'static, str> = "Loading…".into();
    assert_eq!(top(top_of(&unread)), TranscriptTop::InPlace(InPlace::Note(note)));
    assert_eq!(question_from(CLAUDE), "Question from Claude");
    assert_eq!(
        said(&on, &session(json!({"pendingInputs": 2})), &Outcome::default(), false).map(|said| said.text),
        Some(i18n::text_with("composer-waiting-to-send", [("count", i18n::plain(2))]).into())
    );
    let boxed = shown(MessageBoxInput {
        scheduled: true,
        ..empty_box(&on, &used)
    });
    assert_eq!(boxed.send_title, "Schedule");
    assert_eq!(
        boxed.hints,
        Some(Hints::Keys {
            before: String::new(),
            after: " to send".into()
        })
    );
    assert_eq!(
        page_placeholder(4, 3, true, true, None),
        i18n::text("turns-placeholder-interrupt")
    );
}
