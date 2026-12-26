// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › オーケストレーション (4rtofl/Gasho.Epic#1736, 4rtofl/Gasho.GPUI#881) in each app: Gasho Canary's changes who
//! takes each role, and Gasho's settings are as they were, also with a gasho-hub that keeps them.

use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
#[cfg(feature = "canary")]
use gpui::{Modifiers, MouseButton, point};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
#[cfg(feature = "canary")]
use super::super::tab_stops::session_tests::tab_until;
#[cfg(feature = "canary")]
use super::super::test_hub::ws_hub;
#[cfg(feature = "canary")]
use super::super::tests::{connect_for_test, hub_event};
#[cfg(feature = "canary")]
use super::super::touch::set_for_test;
use super::super::{Root, Route, Screen, parts::window_for_test, tests::root_for_test};
use super::Category;

/// A gasho-hub that keeps `orchestration`, and a working server whose gasho-daemon says what it has built in: 設計 is
/// for Gemini 4 Neon (whose Antigravity it does not have), GPT-6.3 Astra and Opus, and 実装 for Opus.
fn window(app: &mut TestAppContext, server: Value, defaults: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.300.0",
        "agents": {
            "claude": {"canLaunch": true, "status": "available"},
            "codex": {"canLaunch": true, "status": "available", "models": [
                {"id": "gpt-6.3-astra", "name": "GPT-6.3 Astra", "efforts": ["low", "high"]}
            ]}
        },
        "modelCatalog": [
            {"value": "opus", "displayName": "Opus 5.5", "effortLevels": ["low", "high"]},
            {"value": "haiku", "displayName": "Haiku 5"}
        ],
        "orchestrationDefaults": if defaults { built_in() } else { Value::Null }
    });
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.server = Some(serde_json::from_value(server).unwrap());
        live.machines.list = serde_json::from_value(json!([machine])).unwrap();
        root.go(Route::Settings, cx);
        root.settings.nav.show(Category::Orchestration);
        root
    });
    cx.update(|_, cx| set_motion_reduced(cx, true));
    cx.simulate_resize(size(px(1280.), px(3000.)));
    settle(&root, cx);
    (root, cx)
}

fn built_in() -> Value {
    json!({
        "models": [
            {"agent": "claude", "model": "fable", "tags": ["深い調査"], "note": "いちばん能力が高い"},
            {"agent": "claude", "model": "opus", "tags": ["複雑なコード"], "note": "コーディングに向く"}
        ],
        "roles": [
            {"name": "設計", "recommended": {"effort": "high"}, "candidates": [
                {"agent": "antigravity", "model": "gemini-4-neon"},
                {"agent": "codex", "model": "gpt-6.3-astra"},
                {"agent": "claude", "model": "opus"}
            ]},
            {
                "name": "実装", "recommended": {"effort": "medium", "hard": "xhigh"},
                "candidates": [{"agent": "claude", "model": "opus"}]
            }
        ]
    })
}

fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

// 完了の条件 8.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_s_settings_have_no_orchestration() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
    // The first category is shown in place of one that is not listed.
    assert!(drawn(cx, "settings-card-0"), "「表示」");
    assert!(!drawn(cx, "settings-card-orchestration-roles"));
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        let rows = super::nav::categories(live, root.chat_text_size, &root.notify, root.ctrl_enter_send);
        assert!(rows.iter().all(|row| row.id != Category::Orchestration));
    });
}

#[cfg(feature = "canary")]
mod canary {
    use gasho_gpui::trial::orchestration::settings::Settings;

    use super::super::orchestration::role_effort;
    use super::*;

    const ROLE: &str = "orchestration-role-設計";
    const ASTRA: &str = "codex//gpt-6.3-astra";

    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
        let selector: &'static str = selector.to_owned().leak();
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
            .center();
        cx.simulate_click(at, Modifiers::none());
        settle(root, cx);
    }

    /// The option `at` of the select `id` is picked.
    fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str, at: usize) {
        press(root, cx, &format!("{id}-field"));
        press(root, cx, &format!("{id}-option-{at}"));
    }

    /// The settings with nothing set, on a hub that tells what it is sent.
    fn connected(
        app: &mut TestAppContext,
        kept: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
        let (url, next) = ws_hub(&["orchestration.set"]);
        let (root, cx) = window(app, json!({"orchestration": kept}), true);
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        settle(&root, cx);
        (root, cx, next)
    }

    /// gasho-hub keeps what was sent: it tells every client, then answers.
    fn keep(root: &Entity<Root>, cx: &mut VisualTestContext, sent: &Value) {
        let server = json!({"type": "server", "server": {"orchestration": sent["settings"]}});
        root.update(cx, |root, cx| root.ws_event(hub_event(server), cx));
        answer(root, cx, sent, json!({"ok": true}));
    }

    fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, sent: &Value, result: Value) {
        let event = json!({"type": "server.result", "requestId": sent["requestId"], "result": result});
        root.update(cx, |root, cx| root.ws_event(hub_event(event), cx));
        settle(root, cx);
    }

    fn type_in(root: &Entity<Root>, cx: &mut VisualTestContext, field: usize, text: &str) {
        root.update(cx, |root, cx| {
            let field = (root.settings.orchestration.fields().nth(field)).expect("a field to type in");
            field.clone().update(cx, |field, cx| field.set_text(text, cx));
        });
        settle(root, cx);
    }

    // 完了の条件 1.
    #[test]
    fn with_nothing_set_the_roles_and_the_models_traits_built_in_are_shown() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        for shown in [
            "settings-card-orchestration-roles",
            "orchestration-commander-field",
            ROLE,
            "orchestration-role-実装",
            "orchestration-role-effort-設計-recommended",
            "orchestration-role-effort-実装-recommended",
            // Folded, who takes it now shows.
            "orchestration-takes-設計-codex//gpt-6.3-astra",
            "settings-card-orchestration-models",
            "orchestration-model-claude//opus",
            "orchestration-model-claude//haiku",
        ] {
            assert!(drawn(cx, shown), "{shown}");
        }
        assert!(!drawn(cx, "orchestration-reset"), "there is nothing to put back");
        // What the cards are is told by the 「i」 beside their titles.
        for id in ["orchestration-roles", "orchestration-models"] {
            let title = cx.debug_bounds(format!("settings-title-{id}").leak()).unwrap();
            let tip = cx.debug_bounds(format!("info-tip-settings-{id}").leak()).unwrap();
            assert!(title.right() < tip.left() && title.top() < tip.bottom(), "{id}");
        }
        // The roles come first.
        let top = |cx: &mut VisualTestContext, id| cx.debug_bounds(id).unwrap().top();
        assert!(top(cx, ROLE) < top(cx, "settings-card-orchestration-models"));
        press(&root, cx, ROLE);
        assert!(drawn(cx, "orchestration-candidate-codex//gpt-6.3-astra"));
    }

    // Folded, a role says at which level it is worked on, also while that is left to the orchestrator, and whether the
    // level was set.
    #[test]
    fn a_role_says_the_effort_it_is_worked_on_at_and_whether_it_was_set() {
        let label = |recommended: Value, set: Value| {
            let role = json!({"name": "実装", "recommended": recommended, "candidates": []});
            let defaults = serde_json::from_value(json!({"roles": [role]})).unwrap();
            let set: Settings = serde_json::from_value(set).unwrap();
            let role = &set.roles_over(&defaults)[0];
            role_effort(role, &role.effort)
        };
        let hard = json!({"effort": "medium", "hard": "xhigh"});
        assert_eq!(label(json!({"effort": "low"}), json!({})), "Low");
        assert_eq!(label(hard.clone(), json!({})), "Medium〜xHigh");
        let fixed = json!({"roles": [{"name": "実装", "effort": "high"}]});
        assert_eq!(label(hard, fixed), "High", "a level set is that alone");
        // A role gasho-daemon recommends none for.
        assert_eq!(label(Value::Null, json!({})), "推奨");

        let mut app = TestAppContext::single();
        let high = json!({"roles": [{"name": "実装", "effort": "high"}]});
        let (_, cx) = window(&mut app, json!({"orchestration": high}), true);
        assert!(drawn(cx, "orchestration-role-effort-set-実装"));
        assert!(!drawn(cx, "orchestration-role-effort-set-設計"));
    }

    // Read down, the names, the models that take the roles and the levels are each in a column, the orchestrator's too;
    // in a window too narrow for them, a role's model is under its name.
    #[test]
    fn the_roles_are_in_columns() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let at = |cx: &mut VisualTestContext, id: &'static str| cx.debug_bounds(id).expect(id);
        let (design, build) = (
            "orchestration-takes-設計-codex//gpt-6.3-astra",
            "orchestration-takes-実装-claude//opus",
        );
        let levels = [
            "orchestration-role-effort-設計-recommended",
            "orchestration-role-effort-実装-recommended",
        ];
        let model = at(cx, design);
        assert_eq!(model.left(), at(cx, build).left());
        assert_eq!(model.left(), at(cx, "orchestration-commander-field").left());
        assert_eq!(at(cx, levels[0]).left(), at(cx, levels[1]).left());
        assert!(model.right() <= at(cx, levels[0]).left());
        let row = |cx: &mut VisualTestContext, id| at(cx, id).size.height;
        assert_eq!(row(cx, ROLE), row(cx, "orchestration-role-実装"));
        assert!(model.left() > at(cx, "orchestration-role-name-設計").right());

        cx.simulate_resize(size(px(480.), px(3000.)));
        settle(&root, cx);
        let (name, model) = (at(cx, "orchestration-role-name-設計"), at(cx, design));
        assert_eq!(model.left(), name.left());
        assert!(model.top() >= name.bottom());
        assert!(model.right() <= at(cx, levels[0]).left());
    }

    // What changes a candidate shows under the pointer, and also where there is none: as Tab comes to it, and by touch.
    #[test]
    fn what_changes_a_candidate_is_there_for_the_keys_and_for_touch() {
        let shown = |cx: &mut VisualTestContext, key: &str| {
            let id: &'static str = format!("orchestration-controls-shown-{key}").leak();
            drawn(cx, id)
        };
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        press(&root, cx, ROLE);
        assert!(!shown(cx, ASTRA));
        tab_until(&root, cx, |at| at == format!("settings:orchestration-up-{ASTRA}"));
        settle(&root, cx);
        assert!(shown(cx, ASTRA));
        assert!(!shown(cx, "claude//opus"), "the others stay quiet");
        cx.simulate_keystrokes("enter");
        assert_eq!(
            next()["settings"]["roles"][0]["candidates"][0]["model"],
            json!("gpt-6.3-astra")
        );

        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        set_for_test(true);
        press(&root, cx, ROLE);
        assert!(shown(cx, ASTRA) && shown(cx, "claude//opus"));
        set_for_test(false);
    }

    // 完了の条件 2.
    #[test]
    fn each_change_is_sent_at_once_with_all_that_is_set_and_nothing_else() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        let sends = |root: &Entity<Root>, cx: &mut VisualTestContext, settings: Value| {
            let sent = next();
            assert_eq!(sent["settings"], settings);
            keep(root, cx, &sent);
        };
        let one = |agent: &str, model: &str| json!({"agent": agent, "model": model});
        let (neon, astra, opus) = (
            one("antigravity", "gemini-4-neon"),
            one("codex", "gpt-6.3-astra"),
            one("claude", "opus"),
        );
        let role = |candidates: Value| json!({"name": "設計", "candidates": candidates});
        press(&root, cx, ROLE);
        press(&root, cx, &format!("orchestration-up-{ASTRA}"));
        sends(&root, cx, json!({"roles": [role(json!([astra, neon, opus]))]}));
        press(&root, cx, "orchestration-remove-antigravity//gemini-4-neon");
        sends(&root, cx, json!({"roles": [role(json!([astra, opus]))]}));
        // 「モデルを足す…」, then those not there yet: Haiku.
        pick(&root, cx, "orchestration-add-model", 1);
        let haiku = one("claude", "haiku");
        sends(&root, cx, json!({"roles": [role(json!([astra, opus, haiku]))]}));
        // 推奨, none, low.
        pick(&root, cx, "orchestration-effort", 2);
        let mut low = role(json!([astra, opus, haiku]));
        low["effort"] = json!("low");
        sends(&root, cx, json!({"roles": [low]}));
        press(&root, cx, "orchestration-forget-role");
        sends(&root, cx, json!({}));

        press(&root, cx, "orchestration-new-role");
        type_in(&root, cx, 0, "翻訳");
        pick(&root, cx, "orchestration-new-role-model", 1);
        press(&root, cx, "orchestration-new-role-add");
        let own = json!({"name": "翻訳", "candidates": [one("claude", "opus")]});
        sends(&root, cx, json!({"roles": [own]}));

        press(&root, cx, "orchestration-edit-claude//opus");
        type_in(&root, cx, 0, "設計、レビュー");
        // The note is one line, as gasho-hub keeps it.
        type_in(&root, cx, 1, "大事な\n変更に");
        press(&root, cx, "orchestration-model-save");
        let opus_is =
            json!({"agent": "claude", "model": "opus", "tags": ["設計", "レビュー"], "note": "大事な 変更に"});
        sends(&root, cx, json!({"models": [opus_is], "roles": [own]}));

        // The role of one's own was opened as it was made.
        press(&root, cx, "orchestration-forget-role");
        sends(&root, cx, json!({"models": [opus_is]}));

        pick(&root, cx, "orchestration-commander", 2);
        sends(
            &root,
            cx,
            json!({"commander": {"agent": "claude", "model": "opus"}, "models": [opus_is]}),
        );
    }

    // gasho-daemon starts no orchestrator of Qwen Code, and gives it work.
    #[test]
    fn qwen_code_is_offered_for_a_role_and_not_as_the_orchestrator() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let models = json!([{"id": "qwen4-coder", "name": "Qwen4 Coder", "efforts": []}]);
            let qwen = json!({"canLaunch": true, "status": "available", "models": models});
            let agents = &mut live.machines.list[0].agents;
            agents.insert("qwen".to_owned(), serde_json::from_value(qwen).unwrap());
        });
        settle(&root, cx);
        // None set, then Claude Code's default, Opus and Haiku, and Codex's default and Astra.
        press(&root, cx, "orchestration-commander-field");
        assert!(drawn(cx, "orchestration-commander-option-5"));
        assert!(!drawn(cx, "orchestration-commander-option-6"));
        press(&root, cx, "orchestration-commander-option-0");

        press(&root, cx, ROLE);
        press(&root, cx, "orchestration-add-model-field");
        assert!(
            drawn(cx, "orchestration-add-model-option-2"),
            "after Haiku, which the role does not have either"
        );
    }

    // The candidates are also put in order by dragging them, as the sidebar's items are; Esc puts them back.
    #[test]
    fn a_candidate_dragged_over_another_goes_before_it() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        press(&root, cx, ROLE);
        let place = |cx: &mut VisualTestContext, id: &str| {
            let id: &'static str = format!("orchestration-candidate-{id}").leak();
            cx.debug_bounds(id).expect("a candidate").center()
        };
        let drag = |cx: &mut VisualTestContext| {
            let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
            let (from, to) = (place(cx, "claude//opus"), place(cx, "antigravity//gemini-4-neon"));
            // On its name, beside its buttons.
            let from = point(from.x - px(200.), from.y);
            cx.simulate_mouse_down(from, MouseButton::Left, none);
            cx.simulate_mouse_move(from - point(px(0.), px(10.)), held, none);
            settle(&root, cx);
            for _ in 0..4 {
                cx.simulate_mouse_move(point(from.x, to.y - px(20.)), held, none);
                settle(&root, cx);
            }
        };
        let drop_it = |cx: &mut VisualTestContext| {
            let at = place(cx, "antigravity//gemini-4-neon");
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            settle(&root, cx);
        };
        drag(cx);
        root.update(cx, |root, cx| assert!(root.cancel_candidate_drag(cx)));
        drop_it(cx);
        assert!(place(cx, "antigravity//gemini-4-neon").y < place(cx, "claude//opus").y);

        drag(cx);
        drop_it(cx);
        let candidates = json!([
            {"agent": "claude", "model": "opus"},
            {"agent": "antigravity", "model": "gemini-4-neon"},
            {"agent": "codex", "model": "gpt-6.3-astra"}
        ]);
        let want = json!({"roles": [{"name": "設計", "candidates": candidates}]});
        assert_eq!(next()["settings"], want, "the first sent: Esc sent nothing");
    }

    // 完了の条件 3.
    #[test]
    fn put_back_as_at_first_once_asked_nothing_is_kept() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({"roles": [{"name": "実装", "effort": "low"}]}));
        assert!(drawn(cx, "orchestration-role-effort-実装-low"));
        press(&root, cx, "orchestration-reset");
        press(&root, cx, "orchestration-reset-dismiss");
        assert!(!drawn(cx, "orchestration-reset-confirm"));
        press(&root, cx, "orchestration-reset");
        press(&root, cx, "orchestration-reset-confirm");
        let sent = next();
        assert_eq!(sent["settings"], json!({}));
        keep(&root, cx, &sent);
        assert!(drawn(cx, "orchestration-role-effort-実装-recommended"));
        assert!(!drawn(cx, "orchestration-reset"));
    }

    // 完了の条件 4.
    #[test]
    fn what_was_not_kept_stays_with_why_and_is_sent_again() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        press(&root, cx, ROLE);
        pick(&root, cx, "orchestration-effort", 2);
        let sent = next();
        answer(&root, cx, &sent, json!({"ok": false, "error": "役割が多すぎます。"}));
        let error = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                root.settings
                    .orchestration
                    .error
                    .clone()
                    .unwrap_or_default()
                    .to_string()
            })
        };
        assert_eq!(error(&root, cx), "保存できませんでした：役割が多すぎます。");
        assert!(drawn(cx, "orchestration-unkept"));
        assert!(drawn(cx, "orchestration-role-effort-設計-low"), "as it was picked");
        press(&root, cx, "orchestration-retry");
        let again = next();
        assert_eq!(again["settings"], sent["settings"]);
        assert!(!drawn(cx, "orchestration-unkept"));

        // The connection goes before the answer, and what is changed without one is not sent.
        root.update(cx, |root, cx| {
            root.settings.connection_lost();
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.ws = None;
            cx.notify();
        });
        settle(&root, cx);
        assert!(drawn(cx, "orchestration-unkept"));
        press(&root, cx, "orchestration-remove-antigravity//gemini-4-neon");
        assert_eq!(
            error(&root, cx),
            "保存できませんでした：Gasho サーバーにつながっていません。"
        );
        assert!(
            !drawn(cx, "orchestration-candidate-antigravity//gemini-4-neon"),
            "as it was changed"
        );
        press(&root, cx, "orchestration-discard");
        assert!(!drawn(cx, "orchestration-unkept"));
        assert!(drawn(cx, "orchestration-candidate-antigravity//gemini-4-neon"));
        assert!(drawn(cx, "orchestration-role-effort-設計-recommended"));
    }

    // The row of a role of one's own goes with it: why its removal was not kept is said over the roles.
    #[test]
    fn a_role_of_one_s_own_removed_while_open_says_it_was_not_kept() {
        let own = json!({"roles": [
            {"name": "翻訳", "candidates": [{"agent": "claude", "model": "haiku"}]}
        ]});
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, own);
        press(&root, cx, "orchestration-role-翻訳");
        press(&root, cx, "orchestration-forget-role");
        let sent = next();
        assert_eq!(sent["settings"], json!({}));
        answer(&root, cx, &sent, json!({"ok": false, "error": "書けません。"}));
        assert!(!drawn(cx, "orchestration-role-翻訳"));
        assert!(drawn(cx, "orchestration-unkept"));
        press(&root, cx, "orchestration-retry");
        let again = next();
        assert_eq!(again["settings"], json!({}));
        answer(&root, cx, &again, json!({"ok": false, "error": "書けません。"}));
        press(&root, cx, "orchestration-discard");
        assert!(!drawn(cx, "orchestration-unkept"));
        assert!(drawn(cx, "orchestration-role-翻訳"));
    }

    // 完了の条件 5.
    #[test]
    fn a_candidate_that_no_working_server_can_use_says_why() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        press(&root, cx, ROLE);
        assert!(drawn(cx, "orchestration-why-antigravity//gemini-4-neon"));
        assert!(!drawn(cx, "orchestration-why-codex//gpt-6.3-astra"));
        assert!(!drawn(cx, "orchestration-why-claude//opus"));
    }

    // Folded, a role says so only where none of its candidates can be used: with another to take it, it goes on.
    #[test]
    fn only_a_role_no_model_can_take_warns() {
        let neon = json!([{"agent": "antigravity", "model": "gemini-4-neon"}]);
        let set = json!({"roles": [{"name": "実装", "candidates": neon}]});
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, json!({"orchestration": set}), true);
        assert!(drawn(cx, "orchestration-none-実装"));
        assert!(!drawn(cx, "orchestration-none-設計"));
        assert!(drawn(cx, "orchestration-takes-設計-codex//gpt-6.3-astra"));
    }

    // Logged in and its list not read yet, an agent's models are not said to be unusable: it is said that it is not
    // known yet, and they are not among those folded away.
    #[test]
    fn a_candidate_whose_agent_s_models_are_not_read_yet_says_so() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let unread = "orchestration-unread-codex//gpt-6.3-astra";
        press(&root, cx, ROLE);
        assert!(!drawn(cx, unread));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let codex = live.machines.list[0].agents.get_mut("codex");
            codex.expect("Codex").models.clear();
        });
        settle(&root, cx);
        assert!(drawn(cx, unread));
        assert!(!drawn(cx, "orchestration-why-codex//gpt-6.3-astra"));
        // Folded, it still takes the role.
        press(&root, cx, ROLE);
        assert!(drawn(cx, "orchestration-takes-設計-codex//gpt-6.3-astra"));
    }

    const WORKER_LIMIT: &str = "orchestration-limit-worker";

    /// What is built in, with the shares of a limit work goes to another model at, as a newer gasho-daemon says it.
    fn with_limits(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let defaults = live.machines.list[0].orchestration_defaults.as_mut().unwrap();
            defaults.limits = serde_json::from_value(json!({"worker": 90, "commander": 95})).unwrap();
        });
        settle(root, cx);
    }

    // 完了の条件 1 of 4rtofl/Gasho.GPUI#898.
    #[test]
    fn the_shares_of_a_limit_are_set_only_where_gasho_daemon_takes_them() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        assert!(!drawn(cx, "settings-card-orchestration-limits"));
        with_limits(&root, cx);
        assert!(drawn(cx, "settings-card-orchestration-limits"));
        assert!(drawn(cx, "orchestration-limit-worker-90"));
        assert!(drawn(cx, "orchestration-limit-commander-95"));
        // In the column of the models that take the roles, over what each model is good at.
        let at = |cx: &mut VisualTestContext, id: &'static str| cx.debug_bounds(id).expect(id);
        let field = at(cx, "orchestration-limit-worker-field");
        assert_eq!(field.left(), at(cx, "orchestration-commander-field").left());
        assert!(field.top() > at(cx, "orchestration-role-実装").bottom());
        assert!(field.bottom() < at(cx, "settings-card-orchestration-models").top());

        // 100%, 95%, 90%, 85%; the one built in is said to be on one line as the others are.
        press(&root, cx, "orchestration-limit-worker-field");
        let high = |cx: &mut VisualTestContext, id| at(cx, id).size.height;
        assert_eq!(
            high(cx, "orchestration-limit-worker-option-2"),
            high(cx, "orchestration-limit-worker-option-0")
        );
        press(&root, cx, "orchestration-limit-worker-option-3");
        let sent = next();
        assert_eq!(sent["settings"], json!({"limits": {"worker": 85}}));
        assert!(drawn(cx, "orchestration-limit-worker-85"), "shown so at once");
        keep(&root, cx, &sent);
        assert!(drawn(cx, "orchestration-limit-worker-85"));

        press(&root, cx, "orchestration-reset");
        press(&root, cx, "orchestration-reset-confirm");
        let sent = next();
        assert_eq!(sent["settings"], json!({}));
        keep(&root, cx, &sent);
        assert!(drawn(cx, "orchestration-limit-worker-90"));
    }

    // A share set elsewhere that is not among those offered is offered too, and one not kept says why there.
    #[test]
    fn a_share_of_its_own_is_shown_as_it_is_and_one_not_kept_says_why() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({"limits": {"worker": 87}}));
        with_limits(&root, cx);
        assert!(drawn(cx, "orchestration-limit-worker-87"));
        // 100%, 95%, 90%, 87%, 85%.
        pick(&root, cx, WORKER_LIMIT, 4);
        let sent = next();
        assert_eq!(sent["settings"], json!({"limits": {"worker": 85}}));
        answer(&root, cx, &sent, json!({"ok": false, "error": "書き込めません。"}));
        let (why, card) = (
            cx.debug_bounds("orchestration-unkept").expect("why it is not kept"),
            cx.debug_bounds("settings-card-orchestration-limits").unwrap(),
        );
        assert!(card.contains(&why.center()), "{why:?} in {card:?}");
        assert!(drawn(cx, "orchestration-limit-worker-85"), "as it was picked");
    }

    // 完了の条件 7.
    #[test]
    fn where_it_cannot_be_set_what_to_update_is_said_instead() {
        for (server, defaults) in [(json!({}), true), (json!({"orchestration": {}}), false)] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, server, defaults);
            assert!(drawn(cx, "settings-card-orchestration-update"));
            assert!(drawn(cx, "settings-notes"), "on the screen, not behind an 「i」");
            assert!(!drawn(cx, "info-tip-settings-orchestration-update"));
            assert!(!drawn(cx, "settings-card-orchestration-roles"));
            assert!(!drawn(cx, "settings-card-orchestration-models"));
        }
    }
}
