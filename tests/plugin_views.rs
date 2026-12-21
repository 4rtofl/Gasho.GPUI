// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Which part draws a plugin's view (src/plugin_views.rs): 4rtofl/Gasho.GPUI#631's completion conditions 6 (a view of
// parts ["app", "daemon"] whose app part cannot run is drawn by the daemon part) and 9 (without the trial feature wasm-plugins,
// nothing changes).

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui::plugin::{PartKind, PluginInfo};
use gasho_gpui::plugin_views::{Source, ViewParts, contributed, slot, sources};
use gasho_gpui::state::MachineInfo;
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
    // The session's working server is not connected: another that runs the daemon part draws.
    let mut ms = machines();
    ms[0].connected = false;
    assert_eq!(
        sources(&no_app, &c.contribution, c.place_part, true, &ms, Some("m1")),
        vec![Source::Daemon("m2".into())]
    );
    // A daemon part that runs daemon.js (plugin API 1) draws no tree.
    let js: PluginInfo = info(json!({"daemon": {"m1": {"state": "running", "wasm": false}}, "components": []}));
    assert!(sources(&js, &c.contribution, c.place_part, true, &machines(), Some("m1")).is_empty());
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
    // A trial feature: Gasho Canary's alone.
    assert_eq!(gasho_gpui::trial::WASM_PLUGINS, cfg!(feature = "canary"));
}

#[test]
fn a_pick_is_found_in_the_newest_reply_that_has_it() {
    use gasho_gpui::plugin_views::{AnswerPick, answer_pick};
    use gasho_gpui::state::TranscriptEntry;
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
    use gasho_gpui::plugin_views::{AnswerPick, ViewOpen};
    use gasho_gpui::state::SessionInfo;
    let open = ViewOpen {
        slot: "answer-selection".into(),
        id: "meaning".into(),
        session: Some(("m1".into(), "s1".into())),
        pick: Some(AnswerPick {
            selected: "合掌".into(),
            reply: "合掌です".into(),
            before: String::new(),
            after: "です".into(),
        }),
        narrow: false,
    };
    assert_eq!(
        open.to_json(),
        json!({"slot": "answer-selection", "id": "meaning", "sessionId": "s1", "selectedText": "合掌",
            "replyText": "合掌です", "textBefore": "", "textAfter": "です",
            "app": {"kind": "gpui", "revision": 1, "narrow": false, "settings": {}}})
    );
    let mut ms = machines();
    ms[0].sessions = vec![SessionInfo {
        session_id: "s1".into(),
        cwd: "/w".into(),
        ..SessionInfo::default()
    }];
    let c = open.to_context(&ms, &serde_json::Map::new());
    let session = c.session.unwrap();
    assert_eq!((session.machine.as_str(), session.id.as_str()), ("m1", "s1"));
    assert_eq!(c.selected_text.as_deref(), Some("合掌"));
    assert_eq!(c.app.kind, "gpui");
}
