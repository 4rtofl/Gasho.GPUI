// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › オーケストレーション (4rtofl/Gasho.Epic#1736, 4rtofl/Gasho.GPUI#881) in each app: Gasho Canary's changes who
//! takes each role, and Gasho's settings are as they were, also with a gasho-hub that keeps them.

use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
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
        root.change_settings(cx, |settings| settings.nav.show(Category::Orchestration));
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
        let rows = super::nav::categories(
            live,
            root.chat_text_size,
            &root.notify,
            root.ctrl_enter_send,
            super::super::trial::language_summary_of(root),
        );
        assert!(rows.iter().all(|row| row.id != Category::Orchestration));
    });
}

#[cfg(feature = "canary")]
mod canary {
    use gasho_gpui::state::MachineInfo;
    use gasho_gpui::trial::orchestration::settings::{Defaults, Settings, known};
    use gpui::{Bounds, EntityInputHandler as _, Focusable as _, Modifiers, MouseButton, Pixels, Point, point};

    use super::super::super::parts::painted_boxes;
    use super::super::super::tab_stops::reveal;
    use super::super::super::tab_stops::session_tests::{at, press_and_let_go, redraw, tab_until};
    use super::super::super::test_hub::ws_hub;
    use super::super::super::tests::{connect_for_test, hub_event};
    use super::super::super::touch::set_for_test;
    use super::super::orchestration::{no_commander, role_effort};
    use super::*;

    const ROLE: &str = "orchestration-role-設計";
    const ASTRA: &str = "codex//gpt-6.3-astra";

    fn place(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
        cx.debug_bounds(selector.to_owned().leak())
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    /// What is in the category is pressed, scrolled to first: the settings are not as high as all it holds.
    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
        let bounds = place(cx, selector);
        root.update(cx, |root, cx| reveal(bounds, [&root.settings_page(cx).scroll]));
        settle(root, cx);
        press_in_view(root, cx, selector);
    }

    fn press_in_view(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
        let at = place(cx, selector).center();
        cx.simulate_click(at, Modifiers::none());
        settle(root, cx);
    }

    /// The option `at` of the select `id` is picked.
    fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str, at: usize) {
        press(root, cx, &format!("{id}-field"));
        press_in_view(root, cx, &format!("{id}-option-{at}"));
    }

    /// Whether `a` is where `b` is, but for what is lost as the window paints on whole pixels.
    fn near(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
        [
            (a.left(), b.left()),
            (a.top(), b.top()),
            (a.right(), b.right()),
            (a.bottom(), b.bottom()),
        ]
        .into_iter()
        .all(|(a, b)| (a - b).abs() < px(1.))
    }

    /// The box painted on the ground of `selector`: how many were painted before it, and its color.
    fn painted(cx: &mut VisualTestContext, selector: &str) -> (usize, u32) {
        let bounds = place(cx, selector);
        let boxes = painted_boxes(cx);
        let found = (boxes.iter().enumerate()).find(|(_, b)| b.ground & 0xff == 0xff && near(b.bounds, bounds));
        let (before, there) = found.unwrap_or_else(|| panic!("{selector} has a ground at {bounds:?}: {boxes:?}"));
        (before, there.ground)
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
            let field = (root.settings_page(cx).orchestration.fields().nth(field)).expect("a field to type in");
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

    // 完了の条件 8 of 4rtofl/Gasho.GPUI#1282.
    #[test]
    fn an_effort_picked_for_a_role_shows_over_that_built_in_of_the_model_that_takes_it() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        change_machine(&root, cx, |machine| {
            let roles = &mut machine.orchestration_defaults.as_mut().unwrap().roles;
            // GPT-6.3 Astra, which takes 設計.
            roles[0].candidates[1].effort = Some("high".to_owned());
        });
        let (built_in, picked) = (
            "orchestration-role-effort-設計-high",
            "orchestration-role-effort-設計-low",
        );
        assert!(drawn(cx, built_in));
        press(&root, cx, ROLE);
        // 推奨, none, low.
        pick(&root, cx, "orchestration-effort", 2);
        let sent = next();
        assert_eq!(sent["settings"], json!({"roles": [{"name": "設計", "effort": "low"}]}));
        keep(&root, cx, &sent);
        assert!(drawn(cx, picked) && !drawn(cx, built_in));
        pick(&root, cx, "orchestration-effort", 0);
        let sent = next();
        assert_eq!(sent["settings"], json!({}));
        keep(&root, cx, &sent);
        assert!(drawn(cx, built_in) && !drawn(cx, picked));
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
        settle(&root, cx);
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

    // 完了の条件 3 of 4rtofl/Gasho.GPUI#1282.
    #[test]
    fn with_no_orchestrator_set_it_says_the_one_built_in() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            let known = known(&live.machines.list);
            let says = |commander: Value| {
                let defaults: Defaults = serde_json::from_value(json!({"commander": commander})).unwrap();
                no_commander(&defaults, &known)
            };
            let one = |agent: &str, model: &str| json!({"agent": agent, "model": model});
            assert_eq!(says(one("codex", "gpt-6.3-astra")), "既定（GPT-6.3 Astra）");
            assert_eq!(
                says(one("antigravity", "gemini-4-neon")),
                "既定（gemini-4-neon）",
                "listed nowhere"
            );
            assert_eq!(says(Value::Null), "決めない（開始画面で選ぶ）");
        });
    }

    fn with_commander(root: &Entity<Root>, cx: &mut VisualTestContext, agent: &str, model: &str) {
        let commander = serde_json::from_value(json!({"agent": agent, "model": model})).unwrap();
        change_machine(root, cx, |machine| {
            machine.orchestration_defaults.as_mut().unwrap().commander = Some(commander);
        });
    }

    // 4rtofl/Gasho.GPUI#1282: as with the roles, what is picked as it is built in is not kept.
    #[test]
    fn the_orchestrator_built_in_is_not_kept_as_it_is_picked() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        with_commander(&root, cx, "claude", "opus");
        // The one built in, Claude Code's default, Opus, Haiku.
        pick(&root, cx, "orchestration-commander", 3);
        let sent = next();
        let haiku = json!({"agent": "claude", "model": "haiku"});
        assert_eq!(sent["settings"], json!({"commander": haiku}));
        keep(&root, cx, &sent);
        pick(&root, cx, "orchestration-commander", 2);
        let sent = next();
        assert_eq!(sent["settings"], json!({}));
        keep(&root, cx, &sent);
        pick(&root, cx, "orchestration-commander", 3);
        keep(&root, cx, &next());
        pick(&root, cx, "orchestration-commander", 0);
        assert_eq!(next()["settings"], json!({}));
    }

    // The form does not pick one that cannot be used: it says why, as one that is set does.
    #[test]
    fn the_orchestrator_built_in_says_why_it_cannot_be_used() {
        const WHY: &str = "orchestration-commander-why";
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        assert!(!drawn(cx, WHY), "none is built in");
        with_commander(&root, cx, "codex", "gpt-6.3-astra");
        assert!(!drawn(cx, WHY));
        with_commander(&root, cx, "antigravity", "gemini-4-neon");
        assert!(drawn(cx, WHY));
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
        press_in_view(&root, cx, "orchestration-commander-option-0");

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
        let place = |cx: &mut VisualTestContext, id: &str| place(cx, &format!("orchestration-candidate-{id}")).center();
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
        let (row, settings) = (
            painted(cx, "orchestration-candidate-claude//opus"),
            painted(cx, "settings-modal"),
        );
        assert!(row.0 > settings.0, "over the settings, not behind them");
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
            root.read_with(cx, |root, cx| {
                root.settings_page(cx)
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
            root.change_settings(cx, |settings| settings.connection_lost());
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

    const OTHERS: &str = "orchestration-other-models";

    fn change_machine(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut MachineInfo)) {
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            change(&mut live.machines.list[0]);
        });
        settle(root, cx);
    }

    /// Claude Code lists `more` too, by their ids and names, among its other models.
    fn with_others(root: &Entity<Root>, cx: &mut VisualTestContext, more: &[(&str, &str)]) {
        let more = more.iter().map(|(id, name)| {
            let model = json!({"value": id, "displayName": name, "overflow": true});
            serde_json::from_value(model).unwrap()
        });
        change_machine(root, cx, |machine| {
            machine.model_catalog.get_or_insert_default().extend(more);
        });
    }

    /// Whether the model `id` of Claude Code is in the list of what the models are good at.
    fn listed(cx: &mut VisualTestContext, id: &str) -> bool {
        drawn(cx, format!("orchestration-model-claude//{id}").leak())
    }

    /// How many models 「その他のモデル」 says it has: none where it is not there.
    fn others(cx: &mut VisualTestContext) -> Option<usize> {
        (1..10).find(|count| drawn(cx, format!("{OTHERS}-{count}").leak()))
    }

    // 完了の条件 1 and 2 of 4rtofl/Gasho.GPUI#1219.
    #[test]
    fn the_other_models_are_folded_and_come_and_go_by_a_click_and_by_the_keys() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let folded = ["claude-opus-5", "claude-opus-4-8", "fable"];
        with_others(&root, cx, &[(folded[0], "Opus 5"), (folded[1], "Opus 4.8")]);
        let open = |cx: &mut VisualTestContext| {
            assert!(listed(cx, "opus") && listed(cx, "haiku"), "these always are");
            assert_eq!(others(cx), Some(3), "Fable, which is not listed, among them");
            let shown = folded.map(|id| listed(cx, id));
            assert!(shown.iter().all(|one| *one == shown[0]), "all or none: {shown:?}");
            shown[0]
        };
        assert!(!open(cx));
        press(&root, cx, OTHERS);
        assert!(open(cx));
        assert!(
            place(cx, OTHERS).bottom() <= place(cx, "orchestration-model-claude//claude-opus-5").top(),
            "under it"
        );
        press(&root, cx, OTHERS);
        assert!(!open(cx));

        cx.update(|window, cx| {
            let stops = &root.read(cx).settings_page(cx).stops;
            let before = stops.get("orchestration-edit-codex//gpt-6.3-astra", cx);
            window.focus(&before, cx);
        });
        tab_until(&root, cx, |at| at == format!("settings:{OTHERS}"));
        for (key, opens) in [("enter", true), ("enter", false), ("space", true), ("space", false)] {
            press_and_let_go(&root, cx, key);
            settle(&root, cx);
            assert_eq!(open(cx), opens, "{key}");
            assert_eq!(at(&root, cx), format!("settings:{OTHERS}"), "the keys stay on it");
        }
    }

    // 完了の条件 3 of 4rtofl/Gasho.GPUI#1219: the roles as they are now, what is set over what is built in.
    #[test]
    fn another_model_that_was_written_of_or_takes_a_role_is_not_folded() {
        let one = |model: &str| json!({"agent": "claude", "model": model});
        let set = json!({
            "models": [{"agent": "claude", "model": "claude-opus-5", "tags": ["高速"], "note": ""}],
            "roles": [{"name": "実装", "candidates": [one("claude-opus-4-8")]}]
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": set}), true);
        change_machine(&root, cx, |machine| {
            let roles = &mut machine.orchestration_defaults.as_mut().unwrap().roles;
            for (role, model) in roles.iter_mut().zip(["claude-opus-4-7", "claude-opus-4-6"]) {
                role.candidates.push(serde_json::from_value(one(model)).unwrap());
            }
        });
        let more = [
            ("claude-opus-5", "Opus 5"),
            ("claude-opus-4-8", "Opus 4.8"),
            ("claude-opus-4-7", "Opus 4.7"),
            ("claude-opus-4-6", "Opus 4.6"),
        ];
        with_others(&root, cx, &more);
        assert!(listed(cx, "claude-opus-5"), "written of");
        assert!(listed(cx, "claude-opus-4-8"), "set to take 実装");
        assert!(listed(cx, "claude-opus-4-7"), "built in to take 設計");
        assert!(!listed(cx, "claude-opus-4-6"), "no longer to take 実装");
        assert_eq!(others(cx), Some(2), "with Fable");
    }

    // 完了の条件 6 of 4rtofl/Gasho.GPUI#1282, with 4 and 5 as they show.
    #[test]
    fn the_older_models_of_codex_and_antigravity_are_folded_unless_written_of_or_taking_a_role() {
        let one = |agent: &str, model: &str| json!({"agent": agent, "model": model});
        let written = |agent: &str, model: &str| json!({"agent": agent, "model": model, "tags": ["高速"], "note": ""});
        let set = json!({
            "models": [written("codex", "gpt-6-sol"), written("antigravity", "claude-opus-5-5")],
            "roles": [{"name": "実装", "candidates": [
                one("codex", "gpt-5.6-luna"), one("antigravity", "gemini-pro-orchestrator")
            ]}]
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": set}), true);
        let agent = |ids: &[&str]| {
            let models: Vec<Value> = (ids.iter())
                .map(|id| json!({"id": id, "name": id, "efforts": []}))
                .collect();
            serde_json::from_value(json!({"canLaunch": true, "status": "available", "models": models})).unwrap()
        };
        let codex = agent(&[
            "gpt-6.3-astra",
            "gpt-6.2-astra",
            "gpt-6.2-sol",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-5.6-luna",
        ]);
        let antigravity = agent(&[
            "gemini-4-neon",
            "gemini-helium",
            "gemini-pro-orchestrator-neon",
            "gemini-pro-orchestrator",
            "claude-opus-5-5",
            "claude-sonnet-5-5",
        ]);
        change_machine(&root, cx, |machine| {
            machine.agents.insert("codex".to_owned(), codex);
            machine.agents.insert("antigravity".to_owned(), antigravity);
        });
        let shown = |cx: &mut VisualTestContext, of: &str| drawn(cx, format!("orchestration-model-{of}").leak());
        let always = [
            "codex//gpt-6.3-astra",
            "codex//gpt-6.2-sol",
            "codex//gpt-6-luna",
            "antigravity//gemini-4-neon",
            "antigravity//gemini-helium",
            // Written of, then taking a role.
            "codex//gpt-6-sol",
            "antigravity//claude-opus-5-5",
            "codex//gpt-5.6-luna",
            "antigravity//gemini-pro-orchestrator",
        ];
        let folded = [
            "codex//gpt-6.2-astra",
            "antigravity//gemini-pro-orchestrator-neon",
            "antigravity//claude-sonnet-5-5",
        ];
        assert_eq!(others(cx), Some(folded.len() + 1), "with Fable");
        for of in always {
            assert!(shown(cx, of), "{of}");
        }
        for of in folded {
            assert!(!shown(cx, of), "{of}");
        }
        press(&root, cx, OTHERS);
        for of in always.into_iter().chain(folded) {
            assert!(shown(cx, of), "{of}, unfolded");
        }
    }

    // 完了の条件 4 of 4rtofl/Gasho.GPUI#1219.
    #[test]
    fn the_newest_of_a_family_of_other_models_alone_is_not_folded() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let mythos = [("claude-mythos-5-1", "Mythos 5.1"), ("claude-mythos-5-2", "Mythos 5.2")];
        with_others(&root, cx, &mythos);
        assert!(listed(cx, "claude-mythos-5-2") && !listed(cx, "claude-mythos-5-1"));
        assert_eq!(others(cx), Some(2), "with Fable");
    }

    // 完了の条件 5 of 4rtofl/Gasho.GPUI#1219.
    #[test]
    fn a_model_that_cannot_be_used_is_folded_with_the_others_unless_it_was_written_of() {
        let set = json!({
            "models": [{"agent": "claude", "model": "claude-opus-3", "tags": ["高速"], "note": ""}],
            // Which does not keep one that cannot be used out of them.
            "roles": [{"name": "実装", "candidates": [{"agent": "claude", "model": "fable"}]}]
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": set}), true);
        with_others(&root, cx, &[("claude-opus-5", "Opus 5")]);
        let why =
            |cx: &mut VisualTestContext, id: &str| drawn(cx, format!("orchestration-model-why-claude//{id}").leak());
        assert!(listed(cx, "claude-opus-3") && why(cx, "claude-opus-3"));
        assert!(!listed(cx, "fable") && !listed(cx, "claude-opus-5"));
        assert_eq!(others(cx), Some(2), "both in the one fold");
        press(&root, cx, OTHERS);
        assert!(listed(cx, "fable") && why(cx, "fable"));
        assert!(listed(cx, "claude-opus-5") && !why(cx, "claude-opus-5"));
    }

    // 完了の条件 6 of 4rtofl/Gasho.GPUI#1219.
    #[test]
    fn with_no_model_to_fold_there_is_no_row_of_the_others() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        assert_eq!(others(cx), Some(1), "Fable");
        change_machine(&root, cx, |machine| {
            let fable = json!({"value": "fable", "displayName": "Fable 5.2"});
            let catalog = machine.model_catalog.as_mut().expect("Claude Code's models");
            catalog.push(serde_json::from_value(fable).unwrap());
            let older = json!({"id": "gpt-5", "name": "GPT-5", "efforts": []});
            let codex = machine.agents.get_mut("codex").expect("Codex");
            codex.models.push(serde_json::from_value(older).unwrap());
        });
        assert!(!drawn(cx, OTHERS) && others(cx).is_none());
        assert!(["opus", "haiku", "fable"].into_iter().all(|id| listed(cx, id)));
        assert!(drawn(cx, "orchestration-model-codex//gpt-6.3-astra"));
        assert!(drawn(cx, "orchestration-model-codex//gpt-5"));
    }

    // 完了の条件 7 of 4rtofl/Gasho.GPUI#1219.
    #[test]
    fn what_a_folded_model_is_good_at_is_written_and_kept() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        with_others(&root, cx, &[("claude-opus-4-8", "Opus 4.8")]);
        press(&root, cx, OTHERS);
        press(&root, cx, "orchestration-edit-claude//claude-opus-4-8");
        type_in(&root, cx, 0, "高速");
        type_in(&root, cx, 1, "下調べに");
        press(&root, cx, "orchestration-model-save");
        let sent = next();
        let opus = json!({"agent": "claude", "model": "claude-opus-4-8", "tags": ["高速"], "note": "下調べに"});
        assert_eq!(sent["settings"], json!({"models": [opus]}));
        keep(&root, cx, &sent);
        press(&root, cx, OTHERS);
        assert!(!listed(cx, "fable"), "folded again");
        assert!(listed(cx, "claude-opus-4-8"), "written of");
    }

    // What is being written of a model is not lost from sight as its row comes to be folded: no role is its any more, or
    // the others are folded.
    #[test]
    fn the_fields_of_a_model_stay_while_it_comes_to_be_folded() {
        let one = |model: &str| json!({"agent": "claude", "model": model});
        let set = json!({"roles": [{"name": "実装", "candidates": [one("opus"), one("claude-opus-4-8")]}]});
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, set);
        with_others(
            &root,
            cx,
            &[("claude-opus-4-8", "Opus 4.8"), ("claude-opus-5", "Opus 5")],
        );
        let edits = "orchestration-edit-claude//claude-opus-4-8";
        let written = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            assert!(drawn(cx, "orchestration-model-save"));
            root.read_with(cx, |root, cx| {
                let tags = root.settings_page(cx).orchestration.fields().next();
                tags.expect("its fields").read(cx).text().to_owned()
            })
        };
        press(&root, cx, edits);
        type_in(&root, cx, 0, "書きかけ");
        press(&root, cx, "orchestration-role-実装");
        press(&root, cx, "orchestration-remove-claude//claude-opus-4-8");
        next();
        assert_eq!(written(&root, cx), "書きかけ");
        for shows_others in [true, false] {
            press(&root, cx, OTHERS);
            assert_eq!(listed(cx, "claude-opus-5"), shows_others);
            assert_eq!(written(&root, cx), "書きかけ");
        }
        press(&root, cx, "orchestration-model-dismiss");
        assert!(!listed(cx, "claude-opus-4-8"), "then it is folded");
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

    // The settings are in a dialog, with the categories beside what the one picked holds (4rtofl/Gasho.Epic#1143).
    #[test]
    fn the_category_is_with_the_defaults_of_the_agents() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let [defaults, own, next] =
            ["既定", "オーケストレーション", "サイドバー"].map(|name| place(cx, &format!("settings-category:{name}")));
        assert!(defaults.bottom() < own.top() && own.bottom() < next.top());
        assert!(
            own.top() - defaults.bottom() < next.top() - own.bottom(),
            "in one group"
        );
    }

    // The room there is for the columns is what the categories leave, not what the sidebar behind the settings does.
    #[test]
    fn the_columns_are_there_only_where_the_dialog_has_room_for_them() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        let model = "orchestration-takes-設計-codex//gpt-6.3-astra";
        for collapsed in [false, true] {
            root.update(cx, |root, _| root.sidebar.collapsed = collapsed);
            for (width, columns) in [(1400., true), (900., true), (850., false), (768., false), (480., false)] {
                cx.simulate_resize(size(px(width), px(900.)));
                settle(&root, cx);
                let at = format!("{width}px wide, the sidebar collapsed: {collapsed}");
                let name = place(cx, "orchestration-role-name-設計");
                assert_eq!(place(cx, model).left() > name.right(), columns, "{at}");
                let page = place(cx, "settings-modal-page");
                for part in [
                    model,
                    "orchestration-role-effort-設計-recommended",
                    "orchestration-commander-field",
                ] {
                    let part_at = place(cx, part);
                    assert!(
                        part_at.left() >= page.left() && part_at.right() <= page.right(),
                        "{part}, {at}: {part_at:?} in {page:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn what_was_not_kept_is_said_on_a_ground_the_settings_do_not_have() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        pick(&root, cx, "orchestration-commander", 1);
        let sent = next();
        answer(&root, cx, &sent, json!({"ok": false, "error": "書けません。"}));
        assert_ne!(painted(cx, "orchestration-unkept").1, painted(cx, "settings-modal").1);
    }

    // As with the name of a heading: Esc gives up what is converted, then the form, and closes the settings last.
    #[test]
    fn esc_leaves_a_form_before_it_closes_the_settings() {
        let mut app = TestAppContext::single();
        let set = json!({"roles": [{"name": "実装", "effort": "low"}]});
        let (root, cx) = window(&mut app, json!({"orchestration": set}), true);
        let esc = |cx: &mut VisualTestContext| {
            press_and_let_go(&root, cx, "escape");
            settle(&root, cx);
        };
        let focused = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                root.read(cx)
                    .settings_page(cx)
                    .stops
                    .focused_id(window)
                    .map(String::from)
            })
        };
        for (opens, form) in [
            ("orchestration-new-role", "orchestration-new-role-add"),
            ("orchestration-edit-claude//opus", "orchestration-model-save"),
        ] {
            press(&root, cx, opens);
            let field = root.read_with(cx, |root, cx| {
                root.settings_page(cx).orchestration.fields().next().cloned()
            });
            let field = field.expect("a field");
            cx.update(|window, cx| {
                field.update(cx, |field, cx| {
                    field.replace_and_mark_text_in_range(None, "ほんやく", None, window, cx)
                })
            });
            settle(&root, cx);
            esc(cx);
            assert!(drawn(cx, "settings-modal") && drawn(cx, form), "{opens}: the IME's own");
            cx.update(|window, cx| field.update(cx, |field, cx| field.replace_text_in_range(None, "翻訳", window, cx)));
            settle(&root, cx);
            esc(cx);
            assert!(drawn(cx, "settings-modal") && !drawn(cx, form), "{opens}: the form");
            assert_eq!(
                focused(cx).as_deref(),
                Some(opens),
                "the keys go back to what opened it"
            );
        }
        press(&root, cx, "orchestration-reset");
        assert!(drawn(cx, "orchestration-reset-confirm"));
        esc(cx);
        assert!(
            drawn(cx, "settings-modal") && !drawn(cx, "orchestration-reset-confirm"),
            "the question"
        );
        esc(cx);
        assert!(!drawn(cx, "settings-modal"));
    }

    #[test]
    fn tab_comes_to_the_fields_of_the_forms_too() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        press(&root, cx, "orchestration-new-role");
        press(&root, cx, "orchestration-edit-claude//opus");
        // From the role's name, not round to it: the search field on the way says its Tab as an event, which the tests'
        // window does not hear.
        cx.update(|window, cx| {
            let name = (root.read(cx).settings_page(cx).orchestration.fields().next())
                .map(|name| name.read(cx).focus_handle(cx));
            window.focus(&name.expect("the role's name"), cx);
        });
        redraw(&root, cx);
        let mut next = || {
            (0..40).find_map(|_| {
                cx.simulate_keystrokes("tab");
                redraw(&root, cx);
                cx.update(|window, cx| {
                    let mut fields = root.read(cx).settings_page(cx).orchestration.fields();
                    fields.position(|field| field.read(cx).focus_handle(cx).is_focused(window))
                })
            })
        };
        assert_eq!([next(), next()], [Some(1), Some(2)], "the model's two");
    }

    // 4rtofl/Gasho.Epic#1260: as opened from the command palette, over a file that is there again once they close.
    #[test]
    fn a_form_is_typed_in_over_a_file_open_in_the_viewer() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        root.update(cx, |root, cx| {
            root.close_settings(cx);
            // Too large to be read, which no gasho-hub is asked for.
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx);
        });
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        cx.update(|window, cx| {
            let detail = root.read(cx).detail_ref().expect("the session is open");
            let close = detail.viewer_stops.get("close", cx);
            window.focus(&close, cx);
        });
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.change_settings(cx, |settings| settings.nav.show(Category::Orchestration));
        });
        settle(&root, cx);
        press(&root, cx, "orchestration-new-role");
        press(&root, cx, "orchestration-new-role-name");
        cx.simulate_input("翻訳");
        settle(&root, cx);
        let written = root.read_with(cx, |root, cx| {
            let name = root
                .settings_page(cx)
                .orchestration
                .fields()
                .next()
                .expect("the role's name");
            name.read(cx).text().to_owned()
        });
        assert_eq!(written, "翻訳");
        root.update(cx, |root, cx| root.close_settings(cx));
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), "viewer:close", "the keys are back where they were in it");
    }

    // The settings are lower than all the category holds.
    #[test]
    fn tab_brings_what_it_comes_to_into_view() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"orchestration": {}}), true);
        with_limits(&root, cx);
        cx.simulate_resize(size(px(1280.), px(480.)));
        settle(&root, cx);
        for opens in [ROLE, "orchestration-new-role", "orchestration-edit-claude//opus"] {
            press(&root, cx, opens);
        }
        cx.update(|window, cx| {
            let settings = root.read(cx).settings_page(cx);
            settings.scroll.set_offset(Point::default());
            let first = settings.stops.get("orchestration-commander", cx);
            window.focus(&first, cx);
        });
        settle(&root, cx);
        let page = place(cx, "settings-modal-page");
        let fields = [
            "orchestration-new-role-name",
            "orchestration-model-tags",
            "orchestration-model-note",
        ];
        let mut gone = Vec::new();
        for _ in 0..60 {
            cx.simulate_keystrokes("tab");
            redraw(&root, cx);
            redraw(&root, cx);
            let at = cx.update(|window, cx| {
                let settings = root.read(cx).settings_page(cx);
                let field = (settings.orchestration.fields())
                    .position(|field| field.read(cx).focus_handle(cx).is_focused(window));
                (field.map(|i| fields[i].to_owned())).or_else(|| settings.stops.focused_id(window).map(String::from))
            });
            // Then the search field, over the categories.
            let Some(at) = at else { break };
            // But the dialog's own button, which does not scroll.
            if at.contains("orchestration-") {
                let shown = cx
                    .debug_bounds(at.clone().leak())
                    .or_else(|| cx.debug_bounds(format!("{at}-field").leak()));
                let shown = shown.unwrap_or_else(|| panic!("{at} is drawn"));
                assert!(
                    shown.top() > page.top() - px(1.) && shown.bottom() < page.bottom() + px(1.),
                    "{at} at {shown:?} in {page:?}"
                );
            }
            gone.push(at);
        }
        let last = "orchestration-edit-codex//gpt-6.3-astra";
        for there in fields.into_iter().chain([WORKER_LIMIT, last]) {
            assert!(gone.iter().any(|at| at == there), "{there} in {gone:?}");
        }
    }

    // A control that goes as it is pressed leaves the keys to the settings, not to nothing.
    #[test]
    fn esc_closes_the_settings_once_the_control_that_had_the_keys_is_gone() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = connected(&mut app, json!({}));
        let esc_closes = |cx: &mut VisualTestContext, after: &str| {
            press_and_let_go(&root, cx, "escape");
            settle(&root, cx);
            assert!(!drawn(cx, "settings-modal"), "after {after}");
            root.update(cx, |root, cx| {
                root.go(Route::Settings, cx);
                root.change_settings(cx, |settings| settings.nav.show(Category::Orchestration));
            });
            settle(&root, cx);
        };
        press(&root, cx, "orchestration-new-role");
        press(&root, cx, "orchestration-new-role-dismiss");
        esc_closes(cx, "a form given up");

        pick(&root, cx, "orchestration-commander", 1);
        let sent = next();
        answer(&root, cx, &sent, json!({"ok": false, "error": "書けません。"}));
        press(&root, cx, "orchestration-discard");
        esc_closes(cx, "a change dropped");

        press(&root, cx, "orchestration-edit-claude//opus");
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(!drawn(cx, "orchestration-model-save"));
        esc_closes(cx, "Enter in a field");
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
