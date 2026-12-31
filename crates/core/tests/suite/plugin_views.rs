// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Which part draws a plugin's view (crates/core/src/plugin_views.rs): 4rtofl/Gasho.GPUI#631's completion conditions 6 (a view of
// parts ["app", "daemon"] whose app part cannot run is drawn by the daemon part) and 9 (without the trial feature wasm-plugins,
// nothing changes). And what the screens' host of the views keeps of one with no window: 4rtofl/Gasho.GPUI#846's 5, 6
// and 9.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui_core::plugin::{PartKind, PluginInfo};
use gasho_gpui_core::plugin_host::Ran;
use gasho_gpui_core::plugin_views::{
    AnswerPick, AppTries, DrawnOn, Events, HeaderItem, Moves, Notice, NoticeButton, Renders, ScreenAction, Source,
    Told, Tone, Unanswered, ViewAttachment, ViewFor, ViewKey, ViewOpen, ViewParts, contributed, drawn_on, header_items,
    latest_reply, no_part, no_part_runs, slot, sources, starting,
};
use gasho_gpui_core::state::{MachineInfo, SessionInfo};
use serde_json::{Value, json};

fn info(extra: Value) -> PluginInfo {
    let mut v = json!({
        "id": "word-meaning", "enabled": true,
        "manifest": {
            "id": "word-meaning", "name": "言葉の意味", "version": "1.2.0", "api": "1.21",
            "wasm": {"api": "2.0", "daemon": "daemon.wasm", "app": "app.wasm",
                "contributes": {"answerSelection": [
                    {"id": "meaning", "label": "意味を調べる", "icon": "book-open", "parts": ["app", "daemon"]},
                ]}},
        },
        "components": [
            {"part": "daemon", "sha256": "a".repeat(64), "size": 10},
            {"part": "app", "sha256": "b".repeat(64), "size": 10},
        ],
        "daemon": {"m1": {"state": "running", "wasm": true}, "m2": {"state": "running", "wasm": true}},
    });
    if let (Some(o), Some(extra)) = (v.as_object_mut(), extra.as_object()) {
        for (k, e) in extra {
            o.insert(k.clone(), e.clone());
        }
    }
    serde_json::from_value(v).unwrap()
}

fn machines() -> Vec<MachineInfo> {
    ["m1", "m2"]
        .iter()
        .map(|id| MachineInfo {
            id: id.to_string(),
            name: id.to_string(),
            connected: true,
            ..MachineInfo::default()
        })
        .collect()
}

#[test]
fn the_contributions_of_a_place_are_read_from_the_manifest() {
    let plugins = vec![info(json!({}))];
    let listed = contributed(&plugins, "answerSelection", true);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].plugin, "word-meaning");
    assert_eq!(listed[0].contribution.id, "meaning");
    assert_eq!(listed[0].contribution.label.as_deref(), Some("意味を調べる"));
    assert_eq!(
        listed[0].contribution.parts,
        Some(vec![PartKind::App, PartKind::Daemon])
    );
    assert_eq!(listed[0].place_part, PartKind::Daemon);
    assert_eq!(slot("answerSelection"), Some("answer-selection"));
    // A disabled plugin adds nothing.
    assert!(contributed(&[info(json!({"enabled": false}))], "answerSelection", true).is_empty());
}

/// 4rtofl/Gasho.GPUI#842: the panels beside a session, with a label or without, and the tabs of a worktree.
#[test]
fn the_panels_of_a_session_and_the_tabs_of_a_worktree_are_read_from_the_manifest() {
    let mut plugin = info(json!({}));
    let wasm = plugin.manifest.wasm.as_mut().unwrap();
    wasm.contributes = serde_json::from_value(json!({
        "sessionPanel": [{"id": "runs", "label": "CI", "icon": "list"}, {"id": "run"}],
        "worktreeView": [{"id": "ci", "label": "CI"}],
    }))
    .unwrap();
    let plugins = [plugin];
    let of = |place| -> Vec<(String, Option<String>, PartKind)> {
        contributed(&plugins, place, true)
            .into_iter()
            .map(|item| (item.contribution.id, item.contribution.label, item.place_part))
            .collect()
    };
    let label = Some("CI".to_owned());
    assert_eq!(
        of("sessionPanel"),
        [
            ("runs".to_owned(), label.clone(), PartKind::Daemon),
            ("run".to_owned(), None, PartKind::Daemon)
        ]
    );
    assert_eq!(of("worktreeView"), [("ci".to_owned(), label, PartKind::Daemon)]);
    assert_eq!(slot("sessionPanel"), Some("session-panel"));
    assert_eq!(slot("worktreeView"), Some("worktree-view"));
}

#[test]
fn the_app_part_draws_first_when_it_can_run() {
    let i = info(json!({}));
    let c = &contributed(std::slice::from_ref(&i), "answerSelection", true)[0];
    assert_eq!(
        sources(&i, &c.contribution, c.place_part, true, &machines(), Some("m2")),
        vec![Source::App, Source::Daemon("m2".into())]
    );
}

/// 完了の条件 6：parts が ["app","daemon"] の view で app の part が動かせないとき、daemon の part の木で描く。
#[test]
fn a_view_whose_app_part_cannot_run_is_drawn_by_its_daemon_part() {
    let i = info(json!({}));
    let c = &contributed(std::slice::from_ref(&i), "answerSelection", true)[0];
    // No app component on gasho-hub.
    let mut no_app = i.clone();
    no_app.components.retain(|c| c.part != PartKind::App);
    assert_eq!(
        sources(&no_app, &c.contribution, c.place_part, true, &machines(), Some("m1")),
        vec![Source::Daemon("m1".into())]
    );
    // A newer plugin API than this app serves.
    let mut newer = i.clone();
    newer.manifest.wasm.as_mut().unwrap().api = "2.9".into();
    assert_eq!(
        sources(&newer, &c.contribution, c.place_part, true, &machines(), None),
        vec![Source::Daemon("m1".into())]
    );
    // The app part starts and fails (its component does not run): the next part draws.
    let mut parts = ViewParts::new(sources(
        &i,
        &c.contribution,
        c.place_part,
        true,
        &machines(),
        Some("m1"),
    ));
    assert_eq!(parts.current(), Some(&Source::App));
    assert_eq!(parts.next_source(), Some(&Source::Daemon("m1".into())));
    assert_eq!(parts.next_source(), None);
    // A daemon part that runs daemon.js (plugin API 1) draws no tree.
    let js: PluginInfo = info(json!({"daemon": {"m1": {"state": "running", "wasm": false}}, "components": []}));
    assert!(sources(&js, &c.contribution, c.place_part, true, &machines(), Some("m1")).is_empty());
}

/// 4rtofl/Gasho.GPUI#846 (4): an app part that could not draw a view is passed over as the working servers come and go,
/// until the plugin has other files.
#[test]
fn an_app_part_that_could_not_draw_a_view_is_passed_over_until_its_plugin_changes() {
    let (app, daemon) = (Source::App, Source::Daemon("m1".into()));
    let both = || vec![app.clone(), daemon.clone()];
    let of = |hash: &str| Some(hash.to_owned());
    let mut tries = AppTries::default();
    tries.files(of("h1"));
    assert_eq!(tries.pick(Some("h1"), both(), false), both());
    tries.asked();
    tries.answered(Some(&app), false, false);
    assert_eq!(tries.pick(Some("h1"), both(), false), std::slice::from_ref(&daemon));
    tries.asked();
    tries.answered(Some(&daemon), true, false);
    // The working server goes, and comes back.
    assert_eq!(tries.pick(Some("h1"), vec![app.clone()], true), []);
    assert_eq!(tries.pick(Some("h1"), both(), true), std::slice::from_ref(&daemon));
    assert_eq!(tries.pick(Some("h2"), both(), true), both(), "another version");
    // Its answer is of the files it was asked with.
    tries.files(of("h2"));
    tries.asked();
    tries.files(of("h3"));
    tries.answered(Some(&app), false, false);
    assert_eq!(tries.pick(Some("h3"), both(), false), both());

    // While no other part can draw it and none did, it is asked again.
    let mut alone = AppTries::default();
    alone.files(of("h1"));
    alone.asked();
    alone.answered(Some(&app), false, false);
    assert_eq!(
        alone.pick(Some("h1"), vec![app.clone()], false),
        std::slice::from_ref(&app)
    );
    assert_eq!(alone.pick(Some("h1"), both(), false), std::slice::from_ref(&daemon));
    alone.answered(Some(&app), true, false);
    assert_eq!(alone.pick(Some("h1"), both(), true), both(), "it could, after all");
    // One that drew it and fails later goes on.
    alone.answered(Some(&app), false, true);
    assert_eq!(alone.pick(Some("h1"), both(), true), both());
}

/// 4rtofl/Gasho.GPUI#846 の完了の条件 5：セッションの場所の view は、その working server で部分が動いていないとき、別の
/// working server には頼まず、出せないわけを言う。
#[test]
fn a_session_s_view_is_drawn_on_its_own_working_server_alone() {
    let by_daemon = |daemon: Value| info(json!({"components": [], "daemon": daemon}));
    let running = json!({"state": "running", "wasm": true});
    let i = by_daemon(json!({"m1": running, "m2": running}));
    let c = &contributed(std::slice::from_ref(&i), "answerSelection", true)[0];
    let drawn =
        |i: &PluginInfo, ms: &[MachineInfo], machine| sources(i, &c.contribution, c.place_part, true, ms, machine);
    let why = |i: &PluginInfo, ms: &[MachineInfo], machine| no_part(i, &c.contribution, c.place_part, ms, machine);

    // Not connected, though m2 is, and runs it.
    let mut ms = machines();
    ms[0].connected = false;
    assert!(drawn(&i, &ms, Some("m1")).is_empty());
    assert_eq!(
        why(&i, &ms, Some("m1")),
        "m1 につながっていないので、この画面を出せません。"
    );
    // A view of no working server's is drawn by the first that runs it.
    assert_eq!(drawn(&i, &ms, None), vec![Source::Daemon("m2".into())]);

    // Failed there, with why.
    let failed = by_daemon(json!({"m1": {"state": "failed", "error": "落ちました", "wasm": true}, "m2": running}));
    assert!(drawn(&failed, &machines(), Some("m1")).is_empty());
    assert_eq!(
        why(&failed, &machines(), Some("m1")),
        "m1 で 言葉の意味 を使えないので、この画面を出せません（落ちました）。"
    );
    // Not there.
    let elsewhere = by_daemon(json!({"m2": running}));
    assert!(drawn(&elsewhere, &machines(), Some("m1")).is_empty());
    assert!(why(&elsewhere, &machines(), Some("m1")).starts_with("m1 で"));
    // Of no working server's, none runs it.
    let nowhere = by_daemon(json!({}));
    assert_eq!(why(&nowhere, &machines(), None), no_part_runs());
}

/// 4rtofl/Gasho.Epic#1677：描く部分がまだ動いていない view は、起動しているあいだは「起動しています…」、失敗したときは
/// そのわけを言う（Gasho.Web と同じ順）。
#[test]
fn a_view_with_no_part_running_yet_says_that_one_starts_or_why_it_failed() {
    let why = |extra: Value, parts: Value, machine: Option<&str>| {
        let i = info(extra);
        let mut c = contributed(std::slice::from_ref(&i), "answerSelection", true).remove(0);
        c.contribution.parts = serde_json::from_value(parts).unwrap();
        no_part(&i, &c.contribution, PartKind::Hub, &machines(), machine)
    };
    let hub = |state: Value| json!({"hub": state, "daemon": {}});
    assert_eq!(why(hub(json!({"state": "stopped"})), json!(["hub"]), None), starting());
    assert_eq!(
        why(
            hub(json!({"state": "failed", "error": "落ちました"})),
            json!(["hub"]),
            Some("m1")
        ),
        "落ちました"
    );
    assert_eq!(
        why(hub(json!({"state": "failed"})), json!(["hub"]), None),
        "プラグインを動かせませんでした。"
    );
    assert_eq!(why(hub(json!({"state": "off"})), json!(["hub"]), None), no_part_runs());
    // The hub part's place is its own, whatever the daemon part does.
    let both = json!({"hub": {"state": "failed", "error": "落ちました"}, "daemon": {"m1": {"state": "stopped"}}});
    assert_eq!(why(both.clone(), json!(["hub"]), None), "落ちました");
    assert_eq!(
        why(both, json!(["hub", "daemon"]), None),
        starting(),
        "another part may draw it soon"
    );

    // The daemon part, of no working server's: as it stands on any of them.
    let daemon =
        |m1: &str, m2: &str| json!({"daemon": {"m1": {"state": m1}, "m2": {"state": m2, "error": "m2 で落ちました"}}});
    assert_eq!(why(daemon("stopped", "failed"), json!(["daemon"]), None), starting());
    assert_eq!(why(daemon("old", "failed"), json!(["daemon"]), None), "m2 で落ちました");
    assert_eq!(why(daemon("offline", "old"), json!(["daemon"]), None), OLD_DAEMON);
    assert_eq!(why(daemon("old", "running"), json!(["daemon"]), Some("m1")), OLD_DAEMON);
    assert_eq!(
        why(daemon("offline", "offline"), json!(["daemon"]), None),
        "working server がオフラインです。"
    );
    // For a working server: as it stands there alone, with its name.
    assert_eq!(
        why(daemon("stopped", "failed"), json!(["daemon"]), Some("m1")),
        starting()
    );
    assert_eq!(
        why(daemon("stopped", "failed"), json!(["daemon"]), Some("m2")),
        "m2 で 言葉の意味 を使えないので、この画面を出せません（m2 で落ちました）。"
    );
}

/// 4rtofl/Gasho.GPUI#853 (6): what a view's place says where the gasho-daemon is too old for its plugin.
const OLD_DAEMON: &str =
    "この working server の gasho-daemon は古いので、このプラグインを動かせません。gasho-daemon を更新してください。";

/// 4rtofl/Gasho.GPUI#846 の完了の条件 6：描き直しを待つあいだに何度頼まれても、頼み直しは 1 回だけ。
#[test]
fn a_view_told_to_be_drawn_again_while_it_is_being_is_asked_once_more() {
    let mut renders = Renders::default();
    assert_eq!(renders.ask(), Some(1));
    assert_eq!((renders.ask(), renders.ask(), renders.ask()), (None, None, None));
    assert_eq!(renders.answered(7), None, "an answer not waited for");
    assert_eq!(renders.answered(1), Some(true));
    assert_eq!(renders.ask(), Some(2));
    assert_eq!(renders.answered(1), None, "answered already");
    assert_eq!(renders.answered(2), Some(false));
    // The connection ended: the one on its way gets no answer, and does not hold up the next.
    assert_eq!(renders.ask(), Some(3));
    renders.ask();
    renders.lost();
    assert!(!renders.waiting());
    assert_eq!(renders.ask(), Some(4));
    assert_eq!(renders.answered(3), None);
    assert_eq!(renders.answered(4), Some(false));
}

/// 4rtofl/Gasho.GPUI#861 (16): the next render to be asked for is told apart from the one on its way.
#[test]
fn the_render_to_come_is_not_the_one_on_its_way() {
    let mut renders = Renders::default();
    assert_eq!(renders.to_come(), 1);
    assert_eq!(renders.ask(), Some(1));
    assert_eq!(renders.to_come(), 2);
    assert_eq!(renders.ask(), None);
    assert_eq!(renders.to_come(), 2);
    renders.lost();
    assert_eq!(renders.to_come(), 2);
    assert_eq!(renders.ask(), Some(2));
}

/// 4rtofl/Gasho.GPUI#846 の完了の条件 9・4rtofl/Gasho.GPUI#851 の完了の条件 12：同じ部品の 1 回めの答えが来るまで、次の
/// 押しは届かない。別の部品の押しと打った字は、順に届く。
#[test]
fn a_part_pressed_again_is_none_until_it_is_answered_and_the_others_wait_their_turn() {
    let press = |key: &str| json!({"action": "press", "key": key});
    let typed = |text: &str| json!({"action": "typed", "key": "f", "value": {"tag": "text", "val": text}});
    let told = |of: &str, press: bool| Some(Told { of: of.into(), press });
    let mut events = Events::default();
    assert!(events.press("a", press("a")));
    assert!(!events.press("a", press("a")), "not sent yet, and pressed again");
    assert_eq!(events.next_to_send(), Some((1, press("a"))));
    assert!(events.pressing() && events.waits("a") && !events.waits("b"));
    assert!(!events.press("a", press("a")));
    // Another part's is taken, and goes after it.
    assert!(events.press("b", press("b")) && !events.press("b", press("b")));
    assert_eq!(events.pressed(), ["a", "b"].map(str::to_owned).into());
    // What is typed meanwhile is kept, the newest of the field's alone.
    events.change("f", typed("あ"));
    events.change("f", typed("ああ"));
    assert_eq!(events.next_to_send(), None, "one at a time");
    assert_eq!(events.answered(9), None);
    assert_eq!(events.answered(1), told("a", true));
    assert!(!events.waits("a") && events.waits("b"));
    assert_eq!(events.next_to_send(), Some((2, press("b"))));
    assert_eq!(events.answered(2), told("b", true));
    assert_eq!(events.next_to_send(), Some((3, typed("ああ"))));
    // A field left by pressing a button says its text first, and the press goes after it.
    assert!(!events.pressing(), "what changed holds no button up");
    assert!(events.press("b", press("b")));
    assert_eq!(events.next_to_send(), None);
    assert_eq!(events.answered(3), told("f", false));
    assert_eq!(events.next_to_send(), Some((4, press("b"))));
    events.lost();
    assert!(!events.pressing());
    assert_eq!(events.next_to_send(), None);
}

/// 4rtofl/Gasho.GPUI#851 の完了の条件 8：view を閉じるときは、待っているものがすべて、番号の順に出る。
#[test]
fn all_that_waits_goes_as_the_view_closes() {
    let mut events = Events::default();
    let event = |of: &str| json!({"action": of});
    assert!(events.press("a", event("a")));
    assert_eq!(events.next_to_send(), Some((1, event("a"))));
    events.change("f", event("f"));
    assert!(events.press("b", event("b")));
    let told = |of: &str, press: bool| Told { of: of.into(), press };
    assert_eq!(
        events.rest_to_send(),
        [(2, event("f"), told("f", false)), (3, event("b"), told("b", true))]
    );
    assert!(events.rest_to_send().is_empty());
    assert_eq!(events.answered(1), Some(told("a", true)));
    assert_eq!(events.next_to_send(), None);
}

#[test]
fn what_a_handler_asks_of_the_screen_is_read() {
    let read = |v: Value| ScreenAction::from_json(&v);
    let params = || [("a".to_owned(), "1".to_owned())].into();
    assert_eq!(
        read(json!({"type": "open-page", "page": "p", "params": {"a": "1"}})),
        Some(ScreenAction::OpenPage {
            page: "p".into(),
            params: params()
        })
    );
    for (kind, replace) in [("open-panel", false), ("replace-panel", true)] {
        assert_eq!(
            read(json!({"type": kind, "panel": "p", "params": {"a": "1"}})),
            Some(ScreenAction::OpenPanel {
                panel: "p".into(),
                params: params(),
                replace
            })
        );
    }
    assert_eq!(read(json!({"type": "close-panel"})), Some(ScreenAction::ClosePanel));
    assert_eq!(
        read(json!({"type": "open-session", "machine": "m1", "sessionId": "s1"})),
        Some(ScreenAction::OpenSession {
            machine: "m1".into(),
            session_id: "s1".into()
        })
    );
    assert_eq!(
        read(json!({"type": "open-worktree-view", "machine": "m1", "path": "/w", "view": "v", "params": {"a": "1"}})),
        Some(ScreenAction::OpenWorktreeView {
            machine: "m1".into(),
            path: "/w".into(),
            view: "v".into(),
            params: params()
        })
    );
    assert_eq!(
        read(json!({"type": "toast", "message": "保存しました"})),
        Some(ScreenAction::Toast("保存しました".into()))
    );
    assert_eq!(
        read(json!({"type": "copy-text", "text": "x"})),
        Some(ScreenAction::CopyText("x".into()))
    );
    assert_eq!(
        read(json!({"type": "open-url", "url": "https://a.example"})),
        Some(ScreenAction::OpenUrl("https://a.example".into()))
    );
    assert_eq!(read(json!({"type": "of-a-newer-api"})), None);
    assert_eq!(read(json!({})), None);
}

/// 4rtofl/Gasho.GPUI#861 (1): what plugin API 2.2 adds, and which of all of them go to another place: of these, those of
/// the panels are about the panel open too.
#[test]
fn what_a_handler_of_2_2_asks_of_the_screen_is_read() {
    let read = |v: Value| ScreenAction::from_json(&v).unwrap();
    let params = || [("a".to_owned(), "1".to_owned())].into();
    let panel = read(
        json!({"type": "open-session-panel", "machine": "m1", "sessionId": "s1", "panel": "p",
        "params": {"a": "1"}}),
    );
    assert_eq!(
        panel,
        ScreenAction::OpenSessionPanel {
            machine: "m1".into(),
            session_id: "s1".into(),
            panel: "p".into(),
            params: params()
        }
    );
    let page = read(json!({"type": "replace-page", "page": "p", "params": {"a": "1"}}));
    assert_eq!(
        page,
        ScreenAction::ReplacePage {
            page: "p".into(),
            params: params()
        }
    );
    let tab = read(
        json!({"type": "replace-worktree-view", "machine": "m1", "path": "/w", "view": "v",
        "params": {"a": "1"}}),
    );
    assert_eq!(
        tab,
        ScreenAction::ReplaceWorktreeView {
            machine: "m1".into(),
            path: "/w".into(),
            view: "v".into(),
            params: params()
        }
    );
    let gasho = read(json!({"type": "open-gasho", "name": "home"}));
    assert_eq!(gasho, ScreenAction::OpenGasho("home".into()));
    for moving in [panel, page, tab, gasho] {
        assert_eq!(moving.moves(), Some(Moves::Page), "{moving:?}");
    }
    for kind in ["open-panel", "replace-panel", "close-panel"] {
        assert_eq!(
            read(json!({"type": kind, "panel": "p"})).moves(),
            Some(Moves::Panel),
            "{kind}"
        );
    }

    let kept = |value: Option<&str>| ScreenAction::Keep {
        name: "tab".into(),
        value: value.map(str::to_owned),
    };
    let stays = [
        (json!({"type": "keep", "name": "tab", "value": "b"}), kept(Some("b"))),
        (json!({"type": "keep", "name": "tab"}), kept(None)),
        (json!({"type": "keep", "name": "tab", "value": null}), kept(None)),
        (
            json!({"type": "notify", "message": "消しました", "tone": "success", "detail": "feat/x",
                "action": {"label": "元に戻す", "action": "undo"}}),
            ScreenAction::Notify(Notice {
                message: "消しました".into(),
                tone: Tone::Success,
                detail: Some("feat/x".into()),
                button: Some(NoticeButton {
                    label: "元に戻す".into(),
                    action: "undo".into(),
                }),
            }),
        ),
        (
            json!({"type": "notify", "message": "だめでした", "tone": "of-a-newer-api"}),
            ScreenAction::Notify(Notice {
                message: "だめでした".into(),
                tone: Tone::Info,
                detail: None,
                button: None,
            }),
        ),
        (
            json!({"type": "end-terminal", "machine": "m1", "sessionId": "s1"}),
            ScreenAction::EndTerminal {
                machine: "m1".into(),
                session_id: "s1".into(),
            },
        ),
        (
            json!({"type": "send-input", "machine": "m1", "sessionId": "s1", "text": "続けて"}),
            ScreenAction::SendInput {
                machine: "m1".into(),
                session_id: "s1".into(),
                text: "続けて".into(),
            },
        ),
    ];
    for (asked, action) in stays {
        assert_eq!(read(asked), action);
        assert_eq!(action.moves(), None, "{action:?}");
    }
    assert_eq!(
        read(json!({"type": "open-url", "url": "https://a.example"})).moves(),
        None
    );
}

#[test]
fn a_hub_part_draws_only_while_gasho_hub_runs_it() {
    let i = info(json!({}));
    let mut c = contributed(std::slice::from_ref(&i), "answerSelection", true)[0].clone();
    c.contribution.parts = Some(vec![PartKind::Hub, PartKind::Daemon]);
    // gasho-hub runs no hub part yet (4rtofl/Gasho.Epic#1176): the next part.
    assert_eq!(
        sources(&i, &c.contribution, c.place_part, true, &machines(), Some("m1")),
        vec![Source::Daemon("m1".into())]
    );
    let with_hub = info(json!({"hub": {"state": "running"}}));
    assert_eq!(
        sources(&with_hub, &c.contribution, c.place_part, true, &machines(), Some("m1")),
        vec![Source::Hub, Source::Daemon("m1".into())]
    );
    let stopped = info(json!({"hub": {"state": "failed", "error": "x"}}));
    assert_eq!(
        sources(&stopped, &c.contribution, c.place_part, true, &machines(), Some("m1")),
        vec![Source::Daemon("m1".into())]
    );
}

/// 完了の条件 9：wasm-plugins が無いとき（Gasho。trial の機能は Gasho Canary だけ）、GPUI は今と同じに動く（どの場所にも、
/// プラグインの view を足さない）。
#[test]
fn without_the_trial_feature_no_view_is_added() {
    let plugins = vec![info(json!({}))];
    assert!(contributed(&plugins, "answerSelection", false).is_empty());
    let i = &plugins[0];
    let c = &contributed(&plugins, "answerSelection", true)[0];
    assert!(!sources(i, &c.contribution, c.place_part, false, &machines(), Some("m1")).contains(&Source::App));
}

#[test]
fn a_pick_is_found_in_the_newest_reply_that_has_it() {
    use gasho_gpui_core::plugin_views::answer_pick;
    use gasho_gpui_core::state::TranscriptEntry;
    let entries: Vec<TranscriptEntry> = serde_json::from_value(json!([
        {"uuid": "1", "role": "assistant", "blocks": [{"type": "text", "text": "合掌は古い言葉です。"}]},
        {"uuid": "2", "role": "user", "blocks": [{"type": "text", "text": "合掌とは"}]},
        {"uuid": "3", "role": "assistant", "blocks": [{"type": "text", "text": "**合掌**は手を合わせること。"}, {"type": "text", "text": "以上です。"}]},
    ]))
    .unwrap();
    assert_eq!(
        answer_pick(&entries, " 合掌 "),
        AnswerPick {
            selected: "合掌".into(),
            reply: "**合掌**は手を合わせること。\n\n以上です。".into(),
            before: "**".into(),
            after: "**は手を合わせること。\n\n以上です。".into(),
        }
    );
    assert_eq!(answer_pick(&entries, "古い言葉").reply, "合掌は古い言葉です。");
    assert_eq!(answer_pick(&entries, "どこにもない").reply, "どこにもない");
}

/// The view of a selection carries the session its reply is of (the app part's daemons.call goes to its machine).
#[test]
fn a_view_is_opened_with_the_session_and_the_pick() {
    use gasho_gpui_core::state::SessionInfo;
    let open = ViewOpen {
        slot: "answer-selection".into(),
        id: "meaning".into(),
        view_for: ViewFor::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        },
        pick: Some(AnswerPick {
            selected: "合掌".into(),
            reply: "合掌です".into(),
            before: String::new(),
            after: "です".into(),
        }),
        ..ViewOpen::default()
    };
    assert_eq!(
        open.to_json(),
        json!({"slot": "answer-selection", "id": "meaning", "sessionId": "s1", "selectedText": "合掌",
            "replyText": "合掌です", "textBefore": "", "textAfter": "です",
            "app": {"kind": "gpui", "revision": 2, "narrow": false, "settings": {}}})
    );
    let mut ms = machines();
    ms[0].sessions = vec![SessionInfo {
        session_id: "s1".into(),
        cwd: "/w".into(),
        ..SessionInfo::default()
    }];
    let c = open.to_context(&ms);
    let session = c.session.unwrap();
    assert_eq!((session.machine.as_str(), session.id.as_str()), ("m1", "s1"));
    assert_eq!(c.selected_text.as_deref(), Some("合掌"));
    assert_eq!(c.app.kind, "gpui");
}

/// Each place gives its views what is its own: the arguments, the worktree, a file, the app's settings and its width.
#[test]
fn a_view_is_opened_with_what_its_place_gives() {
    let open = ViewOpen {
        slot: "worktree-view".into(),
        id: "ci".into(),
        view_for: ViewFor::Worktree {
            machine: "m1".into(),
            path: "/w".into(),
        },
        params: [("run".to_owned(), "7".to_owned())].into(),
        file_path: Some("/w/a.csv".into()),
        attachment: Some(ViewAttachment {
            name: "a.csv".into(),
            url: "https://hub/a.csv".into(),
            media_type: Some("text/csv".into()),
        }),
        narrow: true,
        settings: json!({"dense": true}).as_object().unwrap().clone(),
        ..ViewOpen::default()
    };
    assert_eq!(
        open.to_json(),
        json!({"slot": "worktree-view", "id": "ci", "worktree": "/w", "params": {"run": "7"},
            "filePath": "/w/a.csv",
            "attachment": {"name": "a.csv", "url": "https://hub/a.csv", "mediaType": "text/csv"},
            "app": {"kind": "gpui", "revision": 2, "narrow": true, "settings": {"dense": true}}})
    );
    let c = open.to_context(&machines());
    assert_eq!(c.params, [("run".to_owned(), "7".to_owned())]);
    assert_eq!(c.file_path.as_deref(), Some("/w/a.csv"));
    assert!(c.app.narrow && c.app.settings.contains("dense"));

    // One view for the same thing and arguments, whatever its width; another for others.
    let key = ViewKey::new("p", &open);
    let mut wide = open.clone();
    wide.narrow = false;
    assert_eq!(ViewKey::new("p", &wide), key);
    let mut other = open.clone();
    other.params.insert("run".into(), "8".into());
    assert_ne!(ViewKey::new("p", &other), key);
    assert_ne!(ViewKey::new("q", &open), key);
}

/// A plugin whose page has `more`, with the parts `wasm`; its daemon part runs on m1 and m2.
fn with_page(more: Value, wasm: Value) -> PluginInfo {
    let mut page = json!({"id": "board", "label": "かんばん"});
    page.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let mut parts = json!({"api": "2.0", "contributes": {"page": [page]}});
    parts.as_object_mut().unwrap().extend(wasm.as_object().unwrap().clone());
    info(json!({
        "hub": {"state": "running"},
        "manifest": {"id": "kanban", "name": "かんばん", "version": "1.0.0", "api": "1.21", "wasm": parts},
    }))
}

/// Where a plugin's page is drawn.
fn page_on(info: &PluginInfo, machines: &[MachineInfo]) -> DrawnOn {
    let c = &contributed(std::slice::from_ref(info), "page", true)[0];
    drawn_on(info, &c.contribution, c.place_part, machines, &Ran::default())
}

/// 4rtofl/Gasho.GPUI#843 (7): a page belongs to the hub part, which draws it with no working server; of a plugin with
/// none, to the daemon part.
#[test]
fn a_page_is_the_hub_part_s_or_the_daemon_part_s_of_a_plugin_with_no_hub_part() {
    let both = json!({"hub": "hub.wasm", "daemon": "daemon.wasm"});
    let hub = with_page(json!({}), both.clone());
    assert_eq!(page_on(&hub, &machines()), DrawnOn::Once);
    assert_eq!(page_on(&hub, &[]), DrawnOn::Once);
    let c = &contributed(std::slice::from_ref(&hub), "page", true)[0];
    assert_eq!(
        sources(&hub, &c.contribution, c.place_part, true, &[], None),
        [Source::Hub]
    );

    let on_both = DrawnOn::Machines {
        machines: vec!["m1".into(), "m2".into()],
        each: false,
    };
    let daemon = with_page(json!({}), json!({"daemon": "daemon.wasm"}));
    assert_eq!(page_on(&daemon, &machines()), on_both);
    // So is one whose hub part does not run, of those its parts name.
    let mut fallen = with_page(json!({"parts": ["hub", "daemon"]}), both);
    fallen.hub = None;
    assert_eq!(page_on(&fallen, &machines()), on_both);
}

/// 4rtofl/Gasho.GPUI#843 (8): the daemon part's page is drawn on the working server picked, or on each, of those
/// connected that run it.
#[test]
fn a_daemon_part_s_page_is_drawn_on_the_working_servers_that_run_it() {
    let daemon = json!({"daemon": "daemon.wasm"});
    for (machines_of, each) in [
        (json!({"machines": "pick"}), false),
        (json!({"machines": "each"}), true),
    ] {
        let i = with_page(machines_of, daemon.clone());
        let mut on = machines();
        assert_eq!(
            page_on(&i, &on),
            DrawnOn::Machines {
                machines: vec!["m1".into(), "m2".into()],
                each
            }
        );
        on[0].connected = false;
        assert_eq!(
            page_on(&i, &on),
            DrawnOn::Machines {
                machines: vec!["m2".into()],
                each
            }
        );
        on[1].connected = false;
        assert_eq!(page_on(&i, &on), DrawnOn::Once, "none runs it: its view says so");
    }
    // The view of one working server is asked of it alone, and told apart from another's.
    let i = with_page(json!({}), daemon);
    let c = &contributed(std::slice::from_ref(&i), "page", true)[0];
    let on = |machine: &str| ViewOpen {
        slot: "page".into(),
        view_for: ViewFor::On {
            machine: machine.into(),
        },
        ..ViewOpen::default()
    };
    let machine = on("m2").view_for.machine().map(str::to_owned);
    assert_eq!(
        sources(&i, &c.contribution, c.place_part, true, &machines(), machine.as_deref()),
        [Source::Daemon("m2".into())]
    );
    assert_ne!(ViewKey::new("kanban", &on("m1")), ViewKey::new("kanban", &on("m2")));
    let wire = on("m2").to_json();
    assert!(wire.get("sessionId").is_none() && wire.get("worktree").is_none());
}

/// 4rtofl/Gasho.GPUI#844 (1), (2): what a tile of the home says of its place and its size; left out, it is a small one
/// at the end, as is one of a size this app does not know.
#[test]
fn a_tile_says_its_place_and_its_size() {
    use gasho_gpui_core::plugin::TileSize;
    let tiles = json!([{"id": "a", "after": "operations", "size": "medium", "tall": true}, {"id": "b"},
        {"id": "c", "size": "huge"}, {"id": "d", "size": "large"}, {"id": "e", "size": "stat"}]);
    let git = info(
        json!({"manifest": {"id": "git", "name": "Git", "version": "1.0.0", "api": "1.21",
        "wasm": {"api": "2.2", "hub": "hub.wasm", "contributes": {"homeTile": tiles}}}}),
    );
    let said: Vec<_> = (contributed(&[git], "homeTile", true).into_iter())
        .map(|item| {
            let c = item.contribution;
            (c.after, c.size, c.tall)
        })
        .collect();
    assert_eq!(
        said,
        [
            (Some("operations".to_owned()), TileSize::Medium, true),
            (None, TileSize::Small, false),
            (None, TileSize::Small, false),
            (None, TileSize::Large, false),
            (None, TileSize::Stat, false),
        ]
    );
}

/// 4rtofl/Gasho.GPUI#844 (6): the latest reply is that of the last message the person sent, and another once they send
/// another; its view is another too.
#[test]
fn the_latest_reply_is_of_the_last_message() {
    use gasho_gpui_core::state::TranscriptEntry;
    let entry = |uuid: &str, role: &str, text: &str| {
        serde_json::from_value::<TranscriptEntry>(
            json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]}),
        )
        .unwrap()
    };
    let mut entries = vec![
        entry("u1", "user", "一つめ"),
        entry("a1", "assistant", "はい。"),
        entry("u2", "user", "二つめ"),
        entry("a2", "assistant", "調べます。"),
        entry("a3", "assistant", "できました。"),
    ];
    let of = |entries: &[TranscriptEntry]| latest_reply(entries, None);
    assert_eq!(of(&entries).as_deref(), Some("u2"));
    entries.push(entry("u3", "user", "三つめ"));
    assert_eq!(of(&entries), Some("u3".to_owned()));
    assert_eq!(of(&[]), None);

    // Of a turn whose message is not read yet, by the list of the turns.
    let turns = serde_json::from_value::<Vec<_>>(json!([{"index": 0, "uuid": "u0"}, {"index": 4, "uuid": "u1"}]));
    let read = latest_reply(&[entry("a1", "assistant", "はい。")], Some(&turns.unwrap()));
    assert_eq!(read.as_deref(), Some("u1"));

    let open = |turn: &str| ViewOpen {
        slot: "reply-card-end".into(),
        turn: Some(turn.into()),
        ..ViewOpen::default()
    };
    assert_ne!(ViewKey::new("ok", &open("u1")), ViewKey::new("ok", &open("u2")));
    assert_eq!(ViewKey::new("ok", &open("u1")), ViewKey::new("ok", &open("u1")));
}

/// The plugin kit for the plugin API 2 `api`, with `contributes`.
fn kit(api: &str, contributes: Value) -> PluginInfo {
    info(
        json!({"id": "kit", "manifest": {"id": "kit", "name": "見本", "version": "1.0.0", "api": "1.21",
        "wasm": {"api": api, "daemon": "daemon.wasm", "contributes": contributes}}}),
    )
}

/// 4rtofl/Gasho.GPUI#852 (3), (4), (5): what a button of a panel and a page say of themselves is read; a value of another
/// shape is as if it was not written, and what has no id is nothing.
#[test]
fn what_plugin_api_2_2_adds_to_a_contribution_is_read_where_it_is_of_its_shape() {
    use gasho_gpui_core::plugin::{Layout, When};
    let plugins = [kit(
        "2.2",
        json!({
            "sessionPanel": [
                {"id": "list", "label": "PR", "order": 100, "title": "一覧", "when": "github", "opens": "item",
                    "agents": ["claude", "codex"]},
                {"id": "plain", "label": "なか"},
                {"id": "odd", "label": "変", "icon": 7, "order": "100", "title": 5, "when": "elsewhere",
                    "opens": ["item"], "agents": ["codex", 5], "parts": "daemon"},
                null, "text", {"label": "名無し"},
            ],
            "page": [{"id": "wide", "layout": "full"}, {"id": "odd", "layout": 1}],
            "pagePanel": {},
        }),
    )];
    let panels = contributed(&plugins, "sessionPanel", true);
    let ids: Vec<_> = panels.iter().map(|item| item.contribution.id.as_str()).collect();
    assert_eq!(ids, ["list", "plain", "odd"]);
    let list = &panels[0].contribution;
    assert_eq!((list.order, list.title.as_deref()), (Some(100.), Some("一覧")));
    assert_eq!((list.when, list.opens.as_deref()), (Some(When::Github), Some("item")));
    assert_eq!(list.agents, Some(vec!["claude".to_owned(), "codex".to_owned()]));
    for item in &panels[1..] {
        let c = &item.contribution;
        assert_eq!(c.order, Some(500.), "{}", c.id);
        assert!(c.title.is_none() && c.when.is_none() && c.opens.is_none() && c.agents.is_none());
        assert!(c.icon.is_none() && c.parts.is_none());
    }
    let pages: Vec<_> = (contributed(&plugins, "page", true).into_iter())
        .map(|item| item.contribution.layout)
        .collect();
    assert_eq!(pages, [Some(Layout::Full), None]);
    assert!(contributed(&plugins, "pagePanel", true).is_empty());
}

/// 4rtofl/Gasho.GPUI#852 (8): a plugin for a plugin API before 2.2 has none of what came with that, whatever it writes;
/// one for a later one has.
#[test]
fn a_plugin_for_plugin_api_2_1_has_nothing_of_2_2() {
    use gasho_gpui_core::plugin::TileSize;
    let of = |api: &str| {
        kit(
            api,
            json!({
                "sessionPanel": [{"id": "a", "label": "なか", "order": 100, "title": "x", "when": "github",
                    "opens": "b", "agents": ["codex"]}],
                "homeTile": [{"id": "n", "after": "busy", "size": "large", "tall": true}],
                "page": [{"id": "p", "layout": "full"}],
                "sessionHeader": [{"id": "session-header"}, {"id": "twice"}],
                "worktreeTabs": [{"id": "worktree-tabs", "parts": ["app"]}],
            }),
        )
    };
    for api in ["2.0", "2.1"] {
        let plugins = [of(api)];
        let first = |place: &str| contributed(&plugins, place, true)[0].contribution.clone();
        let panel = first("sessionPanel");
        assert_eq!(panel.label.as_deref(), Some("なか"));
        assert!(panel.order.is_none() && panel.title.is_none() && panel.when.is_none());
        assert!(panel.opens.is_none() && panel.agents.is_none());
        let tile = first("homeTile");
        assert_eq!((tile.after, tile.size, tile.tall), (None, TileSize::Small, false));
        assert_eq!(first("page").layout, None);
        for place in ["sessionHeader", "worktreeTabs"] {
            assert!(contributed(&plugins, place, true).is_empty(), "{place} of {api}");
        }
    }
    for api in ["2.2", "2.10", "3.0"] {
        let plugins = [of(api)];
        assert_eq!(
            contributed(&plugins, "sessionPanel", true)[0].contribution.order,
            Some(100.)
        );
        // Each once, by the daemon part.
        for place in ["sessionHeader", "worktreeTabs"] {
            let items = contributed(&plugins, place, true);
            assert_eq!(items.len(), 1, "{place} of {api}");
            assert_eq!(
                (items[0].place_part, &items[0].contribution.parts),
                (PartKind::Daemon, &None)
            );
        }
    }
    assert_eq!(slot("sessionHeader"), Some("session-header"));
    assert_eq!(slot("worktreeTabs"), Some("worktree-tabs"));
}

/// The plugin `id`, shown as `name`, for the plugin API 2 `api`, with `contributes`; its daemon part runs on m1.
fn grouping(id: &str, name: &str, api: &str, contributes: Value) -> PluginInfo {
    info(json!({"id": id, "daemon": {"m1": {"state": "running", "wasm": true}},
        "manifest": {"id": id, "name": name, "version": "1.0.0", "api": api,
            "wasm": {"api": api, "daemon": "daemon.wasm", "contributes": contributes}}}))
}

/// What the header over a session of m1, of which `more`, has of `plugins`: a panel as "plugin/id", a group as
/// "id:label[its panels]", each with its order.
fn header_of(plugins: &[PluginInfo], more: Value) -> Vec<String> {
    let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true, "startedAt": 1});
    session
        .as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    let session: SessionInfo = serde_json::from_value(session).unwrap();
    header_items(plugins, &machines(), &Ran::default(), "m1", &session)
        .into_iter()
        .map(|item| {
            let order = item.order();
            match item {
                HeaderItem::Panel(of) => format!("{}/{} {order}", of.plugin, of.contribution.id),
                HeaderItem::Group(group) => {
                    let panels: Vec<_> = (group.panels.iter())
                        .map(|of| format!("{}/{}", of.plugin, of.contribution.id))
                        .collect();
                    format!("{}:{}[{}] {order}", group.id, group.label, panels.join(" "))
                }
            }
        })
        .collect()
}

/// 4rtofl/Gasho.GPUI#1069 (2): a group two plugins declare is one, with the panels of both, and is as the first of them by
/// name says, however gasho-hub lists them.
#[test]
fn a_group_two_plugins_declare_is_one_as_the_first_by_name_says() {
    let of = |id: &str, name: &str, order: u32| {
        let declared = json!({"id": "github", "label": format!("{name} の"), "icon": format!("{id}-icon"),
            "title": format!("{name} を開く"), "order": order});
        grouping(
            id,
            name,
            "2.3",
            json!({"sessionPanelGroups": [declared], "sessionPanel": [{"id": "list", "label": "一覧", "group": "github"}]}),
        )
    };
    // By their names, not by their ids: in lower case, as their buttons go.
    let (first, second) = (of("z", "alpha", 700), of("a", "Bravo", 100));
    for plugins in [[first.clone(), second.clone()], [second, first]] {
        assert_eq!(header_of(&plugins, json!({})), ["github:alpha の[z/list a/list] 700"]);
        let session: SessionInfo =
            serde_json::from_value(json!({"sessionId": "s1", "cwd": "/repo", "status": "idle"})).unwrap();
        let items = header_items(&plugins, &machines(), &Ran::default(), "m1", &session);
        let [HeaderItem::Group(group)] = items.as_slice() else {
            panic!("{items:?}")
        };
        assert_eq!(
            (group.icon.as_deref(), group.title.as_deref()),
            (Some("z-icon"), Some("alpha を開く"))
        );
    }
}

/// 4rtofl/Gasho.GPUI#1069 (3): a panel of a group no plugin declares is on its own; so is one of a group whose
/// declaration is not of its shape, or whose plugin is turned off.
#[test]
fn a_panel_of_a_group_not_declared_is_on_its_own() {
    let of = |groups: Value| {
        grouping(
            "kit",
            "Kit",
            "2.3",
            json!({"sessionPanelGroups": groups, "sessionPanel": [
                {"id": "a", "label": "A", "group": "github"}, {"id": "b", "label": "B", "group": "github"},
                {"id": "c", "label": "C", "group": 5}]}),
        )
    };
    let alone = ["kit/a 500", "kit/b 500", "kit/c 500"];
    for groups in [
        json!([]),
        json!({"id": "github", "label": "GitHub"}),
        json!([{"id": "other", "label": "GitHub"}]),
        json!([{"id": "github"}, {"id": "github", "label": 5}, {"label": "GitHub"}, null]),
    ] {
        assert_eq!(header_of(&[of(groups.clone())], json!({})), alone, "{groups}");
    }
    let declared = json!([{"id": "github", "label": "GitHub", "icon": 5, "title": [], "order": "1"}]);
    assert_eq!(
        header_of(&[of(declared.clone())], json!({})),
        ["github:GitHub[kit/a kit/b] 500", "kit/c 500"]
    );
    let mut off = grouping("off", "Off", "2.3", json!({"sessionPanelGroups": declared}));
    off.enabled = false;
    assert_eq!(header_of(&[of(json!([])), off], json!({})), alone);
}

/// 4rtofl/Gasho.GPUI#1069 (4): a group with one panel over the session is that panel, at its own order; with none, it is
/// nothing. Those left out are the panels for another repository or agent, with no label, or not on the working server.
#[test]
fn a_group_of_one_panel_over_the_session_is_that_panel() {
    let github = json!({"owner": "4rtofl", "repo": "demo", "name": "demo", "url": "https://github.com/4rtofl/demo"});
    let git = grouping(
        "git",
        "Git",
        "2.3",
        json!({"sessionPanelGroups": [{"id": "github", "label": "GitHub", "order": 50}], "sessionPanel": [
            {"id": "issues", "label": "Issues", "order": 300, "when": "github", "group": "github"},
            {"id": "claude", "label": "Claude", "order": 310, "agents": ["claude"], "group": "github"},
            {"id": "item", "group": "github"}]}),
    );
    let mut elsewhere = grouping(
        "elsewhere",
        "Elsewhere",
        "2.3",
        json!({"sessionPanel": [{"id": "away", "label": "Away", "group": "github"}]}),
    );
    elsewhere.daemon = serde_json::from_value(json!({"m2": {"state": "running", "wasm": true}})).unwrap();
    let plugins = [git, elsewhere];
    for (more, expected) in [
        (
            json!({"github": github}),
            vec!["github:GitHub[git/issues git/claude] 50"],
        ),
        (json!({}), vec!["git/claude 310"]),
        (json!({"github": github, "agent": "codex"}), vec!["git/issues 300"]),
        (json!({"agent": "codex"}), vec![]),
    ] {
        assert_eq!(header_of(&plugins, more.clone()), expected, "{more}");
    }
}

/// 4rtofl/Gasho.GPUI#1069 (5): the panels of a group go by their order, then by their plugins' names; the group is at its
/// order, or, with none, at the least of those of its panels over the session.
#[test]
fn a_group_is_at_its_order_and_its_panels_go_by_theirs() {
    let of = |groups: Value| {
        [
            grouping(
                "github",
                "GitHub",
                "2.3",
                json!({"sessionPanel": [
                    {"id": "projects", "label": "Projects", "order": 340, "group": "github"},
                    {"id": "actions", "label": "Actions", "order": 320, "group": "github"},
                    {"id": "gone", "label": "Gone", "order": 1, "agents": ["codex"], "group": "github"},
                    {"id": "early", "label": "Early", "order": 100},
                    {"id": "late", "label": "Late", "order": 330}]}),
            ),
            grouping(
                "git",
                "Git",
                "2.3",
                json!({"sessionPanelGroups": groups, "sessionPanel": [
                    {"id": "pulls", "label": "Pull requests", "order": 320, "group": "github"},
                    {"id": "plain", "label": "Plain"}]}),
            ),
        ]
    };
    let group = "github:GitHub[git/pulls github/actions github/projects]";
    assert_eq!(
        header_of(&of(json!([{"id": "github", "label": "GitHub"}])), json!({})),
        [
            "github/early 100".to_owned(),
            format!("{group} 320"),
            "github/late 330".to_owned(),
            "git/plain 500".to_owned()
        ]
    );
    for (order, at) in [(50, 0), (400, 2), (900, 3)] {
        let groups = json!([{"id": "github", "label": "GitHub", "order": order}]);
        let items = header_of(&of(groups), json!({}));
        assert_eq!(items.len(), 4);
        assert_eq!(items[at], format!("{group} {order}"));
    }
}

/// 4rtofl/Gasho.GPUI#1069 (6): what a plugin for a plugin API before 2.3 writes of groups is as if it was not written: it
/// puts no panel of its own in one, nor declares one for the others.
#[test]
fn a_plugin_before_plugin_api_2_3_has_no_groups() {
    let of = |id: &str, api: &str, groups: Value| {
        grouping(
            id,
            id,
            api,
            json!({"sessionPanelGroups": groups, "sessionPanel": [
                {"id": "a", "label": "A", "order": 1, "group": "github"},
                {"id": "b", "label": "B", "order": 2, "group": "github"}]}),
        )
    };
    let declared = || json!([{"id": "github", "label": "GitHub"}]);
    let old = of("old", "2.2", declared());
    assert_eq!(
        contributed(std::slice::from_ref(&old), "sessionPanel", true)[0]
            .contribution
            .group,
        None
    );
    assert_eq!(
        header_of(&[old.clone(), of("p", "2.3", json!([]))], json!({})),
        ["old/a 1", "p/a 1", "old/b 2", "p/b 2"]
    );
    // One another plugin declares takes none of them in either.
    assert_eq!(
        header_of(&[old, of("p", "2.3", declared())], json!({})),
        ["old/a 1", "github:GitHub[p/a p/b] 1", "old/b 2"]
    );
    // Before 2.2 there is no order: they are at the end.
    assert_eq!(
        header_of(&[of("older", "2.1", declared())], json!({})),
        ["older/a inf", "older/b inf"]
    );
    for api in ["2.3", "2.10"] {
        assert_eq!(
            header_of(&[of("new", api, declared())], json!({})),
            ["github:GitHub[new/a new/b] 1"],
            "{api}"
        );
    }
}

/// 4rtofl/Gasho.GPUI#852 (2): the tabs of a worktree in a plugin's tree, whatever holds them.
#[test]
fn the_tabs_of_a_worktree_are_read_from_a_tree() {
    use gasho_gpui_core::plugin_tree::Tone;
    use gasho_gpui_core::plugin_views::{AddedTab, added_tabs};
    let tree = json!({"fill": false, "nodes": [
        {"part": {"tag": "worktree-tab", "val": {"view": "board", "params": [["tab", "a"]], "label": "カンバン",
            "icon": {"name": "list", "tone": "merged"}, "badge": "3", "tooltip": "3 件"}}},
        {"part": {"tag": "worktree-tab", "val": {"view": "board", "params": [], "label": "一覧"}}},
        {"part": {"tag": "worktree-tab", "val": {"view": "board"}}},
        {"part": {"tag": "text", "val": {"text": "文"}}},
        {"part": {"tag": "stack", "val": {"children": [0, 1, 2, 3]}}},
    ]});
    assert_eq!(
        added_tabs(&tree),
        [
            AddedTab {
                view: "board".into(),
                params: [("tab".to_owned(), "a".to_owned())].into(),
                label: "カンバン".into(),
                icon: Some("list".into()),
                tone: Tone::Merged,
                badge: Some("3".into()),
                tooltip: Some("3 件".into()),
            },
            AddedTab {
                view: "board".into(),
                label: "一覧".into(),
                ..AddedTab::default()
            },
        ]
    );
    assert!(added_tabs(&json!({"nodes": []})).is_empty());
}

/// 4rtofl/Gasho.GPUI#861 (7): what changed while the part was away is sent once it is back, and what was pressed is not.
#[test]
fn what_changed_waits_for_a_part_that_is_away() {
    let mut events = Events::default();
    events.change("f", json!({"action": "typed", "key": "f", "value": 1}));
    assert!(events.press("go", json!({"action": "go"})));
    assert_eq!(
        events.next_to_send(),
        Some((1, json!({"action": "typed", "key": "f", "value": 1})))
    );
    events.interrupted();
    assert!(!events.pressing());
    events.change("f", json!({"action": "typed", "key": "f", "value": 2}));
    assert_eq!(
        events.next_to_send(),
        Some((2, json!({"action": "typed", "key": "f", "value": 2})))
    );
    assert_eq!(events.next_to_send(), None);
}

/// 4rtofl/Gasho.GPUI#861 (7): what changed and has no answer as the part goes is sent again once it is back, as it is by
/// then; what was pressed is not. While the connection is lost, what is pressed goes alone, to be said why it is not done.
#[test]
fn what_changed_and_was_not_answered_is_sent_again() {
    let typed = |value: u32| json!({"action": "typed", "key": "f", "value": value});
    let mut events = Events::default();
    events.change("f", typed(1));
    assert_eq!(events.next_to_send(), Some((1, typed(1))));
    events.interrupted();
    assert_eq!(events.answered(1), None);
    assert_eq!(events.next_to_send(), Some((2, typed(1))));
    events.change("f", typed(2));
    events.interrupted();
    assert_eq!(events.next_to_send(), Some((3, typed(2))));
    assert!(events.answered(3).is_some());
    assert_eq!(events.next_to_send(), None);

    let go = json!({"action": "go"});
    assert!(events.press("go", go.clone()));
    assert_eq!(events.next_to_send(), Some((4, go.clone())));
    events.interrupted();
    assert_eq!(events.next_to_send(), None);

    events.change("f", typed(3));
    assert!(events.press("go", go.clone()));
    assert_eq!(events.press_to_send(), Some((5, go)));
    assert_eq!(events.press_to_send(), None, "one at a time");
    assert!(events.answered(5).is_some());
    assert_eq!(events.press_to_send(), None);
    assert_eq!(events.next_to_send(), Some((6, typed(3))));
}

/// 4rtofl/Gasho.GPUI#861 (7): what was pressed and has no answer to come is told apart by whether it was sent, in turn.
#[test]
fn what_was_pressed_is_told_as_the_part_goes() {
    let go = |of: &str| json!({"action": of});
    let mut events = Events::default();
    assert!(events.press("a", go("a")) && events.press("b", go("b")));
    events.change("f", go("f"));
    assert_eq!(events.next_to_send(), Some((1, go("a"))));
    let gone = |of: &str, sent: bool| Unanswered { of: of.into(), sent };
    assert_eq!(events.interrupted(), [gone("a", true), gone("b", false)]);
    assert!(events.interrupted().is_empty());
    assert_eq!(events.next_to_send(), Some((2, go("f"))), "it waits on");
    assert!(events.interrupted().is_empty());
}

/// 4rtofl/Gasho.GPUI#861 (3): each thing done keeps which it was, sent again too; one that takes the place of another is
/// a new one.
#[test]
fn what_was_done_keeps_which_it_was() {
    let event = |of: &str| json!({"action": of});
    let mut events = Events::default();
    assert!(events.press("a", event("a")));
    events.change("f", event("f"));
    let first: Vec<u64> = events.pending().collect();
    assert_eq!(first.len(), 2);
    events.change("f", event("f"));
    let now: Vec<u64> = events.pending().collect();
    assert_eq!(now[0], first[0]);
    assert!(!first.contains(&now[1]));
    assert_eq!(events.next_to_send(), Some((1, event("a"))));
    assert_eq!(events.done_as(1), Some(now[0]));
    events.answered(1);
    assert_eq!(events.next_to_send(), Some((2, event("f"))));
    events.interrupted();
    assert_eq!(events.next_to_send(), Some((3, event("f"))));
    assert_eq!(events.done_as(3), Some(now[1]));
    assert!(events.press("b", event("b")));
    let last = events.pending().last();
    assert_eq!(events.rest_to_send().len(), 1);
    assert_eq!(events.done_as(4), last);
}

/// 4rtofl/Gasho.GPUI#861 (13): what a part that is back is told first takes the place of what waited of the same nodes,
/// before what was pressed since.
#[test]
fn what_a_part_that_is_back_is_told_goes_first() {
    let event = |of: &str, value: u32| json!({"action": of, "value": value});
    let mut events = Events::default();
    events.change("f", event("f", 1));
    events.change("g", event("g", 1));
    events.change("list", event("list", 1));
    assert!(events.press("go", event("go", 1)));
    let told = vec![("e".to_owned(), event("e", 2)), ("f".to_owned(), event("f", 2))];
    events.tell_first(&["e", "f", "g"], told);
    let mut sent = Vec::new();
    while let Some((n, event)) = events.next_to_send() {
        events.answered(n);
        sent.push(event);
    }
    assert_eq!(sent, [event("e", 2), event("f", 2), event("list", 1), event("go", 1)]);
}
