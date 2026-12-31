// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::model::{
    Choice, Current, KEEP, Next, OwnSwitch, adjusts_effort, api_choices, claude_choices, current, next_model,
    own_choices, session_choices, switches,
};
use gasho_gpui_core::state::{AgentModel, ModelOption, SessionInfo};

fn models() -> Vec<ModelOption> {
    [
        ("default", "Sonnet 5.5"),
        ("sonnet", "Sonnet 5.5"),
        ("opus", "Opus 5.5"),
    ]
    .into_iter()
    .map(|(id, name)| ModelOption {
        id: id.into(),
        name: name.into(),
    })
    .collect()
}

#[test]
fn the_default_is_told_apart_from_the_model_of_the_same_name() {
    let m = models();
    assert_eq!(
        current(&m, Some("Sonnet 5.5 (default)")),
        Some(Current::Model("default".into()))
    );
    assert_eq!(current(&m, Some("Sonnet 5.5")), Some(Current::Model("sonnet".into())));
    assert_eq!(current(&m, Some("Opus 5.5")), Some(Current::Model("opus".into())));
    // From the default to the model it stands for is no switch (4rtofl/Gasho.Epic#1444); back to the default is.
    assert!(!switches(&m, Some("Sonnet 5.5 (default)"), "sonnet"));
    assert!(switches(&m, Some("Sonnet 5.5"), "default"));
    assert!(!switches(&m, Some("Sonnet 5.5"), "sonnet"));
}

#[test]
fn a_model_the_picker_does_not_list_is_kept_and_an_unknown_one_switches() {
    let m = models();
    assert_eq!(current(&m, Some("Opus 4.6")), Some(Current::Keep));
    assert_eq!(current(&m, None), None);
    assert!(switches(&m, None, "opus"));
    // Without the picker's names, the family is the best guess.
    assert_eq!(current(&[], Some("Opus 5.5")), Some(Current::Model("opus".into())));
}

#[test]
fn an_older_daemon_switches_the_model_but_not_the_effort_ultracode_or_fast() {
    use gasho_gpui_core::model::supports;
    assert!(supports(&[], "model"));
    assert!(supports(&[], "files"));
    assert!(!supports(&[], "effort"));
    assert!(!supports(&[], "ultracode"));
    assert!(!supports(&[], "fast"));
    let features = vec!["model".to_owned(), "effort".to_owned()];
    assert!(supports(&features, "effort"));
    assert!(!supports(&features, "ultracode"));
}

// Fast is Fable 5.2's, Opus 5.5's and Opus 5's: not Sonnet's or Haiku's, the default by the model it stands for.
#[test]
fn fast_works_on_neither_sonnet_nor_haiku() {
    use gasho_gpui_core::model::fast_works;
    let m = models();
    assert!(fast_works(&m, "opus", None));
    assert!(fast_works(&m, "fable", Some("Opus 5.5")));
    assert!(!fast_works(&m, "sonnet", Some("Opus 5.5")));
    assert!(!fast_works(&m, "haiku", None));
    // The default: the session's own name for it, else the picker's.
    assert!(!fast_works(&m, "default", Some("Opus 5.5")));
    assert!(fast_works(&m, "default", Some("Opus 5.5 (default)")));
    assert!(!fast_works(&m, "default", Some("Sonnet 5.5 (default)")));
    assert!(fast_works(&[], "default", None));
    // A model the list does not have: by the session's name.
    assert!(fast_works(&m, KEEP, Some("Opus 4.6")));
    assert!(!fast_works(&m, KEEP, Some("Sonnet 4.6")));
}

/// The ids of `choices`, the one the session uses now with a "*".
fn ids(choices: &[Choice]) -> Vec<String> {
    choices
        .iter()
        .map(|c| if c.now { format!("{}*", c.id) } else { c.id.clone() })
        .collect()
}

/// The ids of those of `choices` with the badge 「既定」.
fn badged(choices: &[Choice]) -> Vec<&str> {
    choices.iter().filter(|c| c.default).map(|c| c.id.as_str()).collect()
}

/// When a working server that never said when it read the picker did.
const UNREAD: Option<f64> = None;

#[test]
fn claudes_choices_are_the_listed_models_without_the_default_and_the_session_s_first_when_not_among_them() {
    let m = models();
    let opus = Current::Model("opus".into());
    let choices = claude_choices(&m, UNREAD, 0., Some(&opus), Some("Opus 5.5"), true, None);
    assert_eq!(ids(&choices), ["opus*", "sonnet"]);
    assert_eq!(choices[0].name, "Opus 5.5");
    assert_eq!(choices[0].note, None);
    // On a default that none of them is: the session's model comes first, named without "(default)", and no row 「既定」.
    let default = Current::Model("default".into());
    let choices = claude_choices(&m, UNREAD, 0., Some(&default), Some("Haiku 4.5 (default)"), true, None);
    assert_eq!(ids(&choices), [format!("{KEEP}*"), "opus".into(), "sonnet".into()]);
    assert_eq!((choices[0].name.as_str(), &choices[0].note), ("Haiku 4.5", &None));
    assert!(badged(&choices).is_empty());
    // Not known yet.
    assert_eq!(
        claude_choices(&m, UNREAD, 0., None, None, true, None)[0].name,
        "いまのモデル"
    );
    // The one picked stays among them, though the working server does not list it.
    assert_eq!(
        ids(&claude_choices(&m, UNREAD, 0., Some(&opus), None, true, Some("haiku"))),
        ["opus*", "sonnet", "haiku"]
    );
}

// 4rtofl/Gasho.GPUI#769's 1 and 2 in a chat: the model the default stands for has the badge, and is the session's while
// it runs on its default, with no other row for it.
#[test]
fn a_chat_s_list_marks_the_model_the_default_stands_for() {
    let m = models();
    let now = 100. * HOUR;
    let opus = Current::Model("opus".into());
    let choices = claude_choices(&m, Some(now - HOUR), now, Some(&opus), Some("Opus 5.5"), true, None);
    assert_eq!(ids(&choices), ["opus*", "sonnet"]);
    assert_eq!(badged(&choices), ["sonnet"]);
    // Read more than a day ago: not known.
    let choices = claude_choices(
        &m,
        Some(now - 25. * HOUR),
        now,
        Some(&opus),
        Some("Opus 5.5"),
        true,
        None,
    );
    assert!(badged(&choices).is_empty());
    // On its default, by its own name for it.
    let default = Current::Model("default".into());
    let choices = claude_choices(
        &m,
        UNREAD,
        now,
        Some(&default),
        Some("Sonnet 5.5 (default)"),
        true,
        None,
    );
    assert_eq!(ids(&choices), ["opus", "sonnet*"]);
    assert_eq!(badged(&choices), ["sonnet"]);
}

#[test]
fn without_the_working_server_s_names_all_of_claudes_models_are_offered_and_fable_only_where_it_can_be_picked() {
    let opus = Current::Model("opus".into());
    let all = claude_choices(&[], UNREAD, 0., Some(&opus), Some("Opus 5.5"), true, None);
    assert_eq!(ids(&all), ["opus*", "fable", "sonnet", "haiku"]);
    assert_eq!(all[0].name, "Opus");
    let pro = claude_choices(&[], UNREAD, 0., Some(&opus), Some("Opus 5.5"), false, None);
    assert_eq!(ids(&pro), ["opus*", "sonnet", "haiku"]);
}

fn agy_models() -> Vec<AgentModel> {
    serde_json::from_value(serde_json::json!([
        {"id": "gemini-4-neon", "name": "Gemini 4 Neon", "efforts": ["low", "medium", "high", "xhigh"], "defaultEffort": "high"},
        {"id": "claude-sonnet-5-5", "name": "Claude Sonnet 5.5", "efforts": ["low", "medium", "high"]},
        {"id": "gemini-pro-orchestrator", "name": "Gemini Pro Orchestrator", "efforts": []},
    ]))
    .unwrap()
}

fn on(agent: &str, model: &str, effort: Option<&str>) -> SessionInfo {
    SessionInfo {
        agent: Some(agent.into()),
        model: Some(model.into()),
        agent_effort: effort.map(Into::into),
        ..SessionInfo::default()
    }
}

#[test]
fn an_agent_s_own_models_have_the_session_s_first_when_the_list_does_not_have_it() {
    let m = agy_models();
    let choices = own_choices(&m, Some("claude-sonnet-5-5"));
    assert_eq!(
        ids(&choices),
        ["gemini-4-neon", "claude-sonnet-5-5*", "gemini-pro-orchestrator"]
    );
    assert_eq!(choices[1].name, "Claude Sonnet 5.5");
    let choices = own_choices(&m, Some("gemini-3"));
    assert_eq!((choices[0].name.as_str(), &choices[0].note), ("gemini-3", &None));
    assert_eq!(ids(&choices)[0], "gemini-3*");
    assert_eq!(ids(&own_choices(&m, None)).len(), 3);
}

#[test]
fn a_session_of_codex_keeps_its_effort_level_while_its_model_stays_and_a_model_switched_to_without_it_takes_its_default()
 {
    let models: Vec<AgentModel> = serde_json::from_value(serde_json::json!([
        {"id": "a", "name": "A", "efforts": ["low"], "defaultEffort": "low"},
        {"id": "b", "name": "B", "efforts": ["medium"], "defaultEffort": "medium"},
    ]))
    .unwrap();
    let s = on("codex", "a", Some("xhigh"));
    let next = next_model(&models, &s, None, None);
    assert_eq!(
        next,
        Next {
            model: Some("a".into()),
            effort: Some("xhigh".into()),
            efforts: Some(vec!["low".into()]),
        }
    );
    assert!(OwnSwitch::of(&next, &s).is_empty());
    let to_b = OwnSwitch::of(&next_model(&models, &s, Some("b"), None), &s);
    assert_eq!(
        to_b,
        OwnSwitch {
            model: Some("b".into()),
            effort: Some("medium".into()),
        }
    );
    // An effort level picked for another model is not sent with this one.
    assert!(OwnSwitch::of(&next_model(&models, &s, None, Some("medium")), &s).is_empty());
    // A model the list does not have: what is picked, or the session's.
    let unknown = next_model(&models, &on("codex", "z", Some("high")), None, Some("low"));
    assert_eq!(unknown.effort.as_deref(), Some("low"));
    assert_eq!(unknown.efforts, None);
}

#[test]
fn switching_antigravity_s_model_leaves_an_effort_level_it_has_not_to_gasho_daemon() {
    let m = agy_models();
    let s = on("antigravity", "gemini-4-neon", Some("xhigh"));
    let switch =
        |model: &str, effort: Option<&str>, s: &SessionInfo| OwnSwitch::of(&next_model(&m, s, Some(model), effort), s);
    let sonnet = next_model(&m, &s, Some("claude-sonnet-5-5"), None);
    assert_eq!(sonnet.effort.as_deref(), Some("xhigh"));
    assert_eq!(switch("claude-sonnet-5-5", None, &s).effort, None);
    assert_eq!(
        switch("claude-sonnet-5-5", Some("low"), &s),
        OwnSwitch {
            model: Some("claude-sonnet-5-5".into()),
            effort: Some("low".into()),
        }
    );
    // An Orchestrator model has none: none is sent, and none picked with it either.
    assert_eq!(switch("gemini-pro-orchestrator", Some("low"), &s).effort, None);
    let o = on("antigravity", "gemini-pro-orchestrator", None);
    assert_eq!(
        switch("gemini-4-neon", None, &o),
        OwnSwitch {
            model: Some("gemini-4-neon".into()),
            effort: None,
        }
    );
    assert!(adjusts_effort("antigravity"));
    // Qwen Code's gasho-daemon moves it too (gasho-web's `adjustsEffort`).
    assert!(adjusts_effort("qwen"));
    assert!(!adjusts_effort("codex"));
}

const HOUR: f64 = 3_600_000.;

/// The names of `choices`, with 「[既定]」 after the one with the badge and a "*" after the one the session uses now.
fn names(choices: &[Choice]) -> Vec<String> {
    choices
        .iter()
        .map(|c| {
            let badge = if c.default { "[既定]" } else { "" };
            format!("{}{badge}{}", c.name, if c.now { "*" } else { "" })
        })
        .collect()
}

// 4rtofl/Gasho.GPUI#769's 1 and 4: no row 「既定」 while the model it stands for is known, whose row has the badge; and
// nothing under the names.
#[test]
fn the_session_screen_marks_the_model_the_default_stands_for_and_has_no_row_of_the_default() {
    let m = models();
    let now = 100. * HOUR;
    let current = current(&m, Some("Opus 5.5"));
    let at = Some(now - 1000.);
    let choices = session_choices(&m, at, now, current.as_ref(), Some("Opus 5.5"), true, None);
    assert_eq!(names(&choices), ["Opus 5.5*", "Sonnet 5.5[既定]"]);
    assert_eq!(ids(&choices), ["opus*", "sonnet"]);
    assert!(choices.iter().all(|c| c.note.is_none()));
    // Hours later too, with nothing that says when it was read.
    let choices = session_choices(&m, Some(now - 23. * HOUR), now, None, None, true, None);
    assert_eq!(names(&choices), ["Opus 5.5", "Sonnet 5.5[既定]"]);
    assert!(choices.iter().all(|c| c.note.is_none()));
}

// 2: a session on its default uses that model's row, by its own name for the default whatever the picker's is and
// whenever that was read; picking the row switches nothing.
#[test]
fn a_session_on_its_default_uses_the_row_of_the_model_it_stands_for_and_picking_it_switches_nothing() {
    let m = models();
    let now = 100. * HOUR;
    for (label, id, listed) in [
        ("Sonnet 5.5 (default)", "sonnet", ["Opus 5.5", "Sonnet 5.5[既定]*"]),
        ("Opus 5.5 (default)", "opus", ["Opus 5.5[既定]*", "Sonnet 5.5"]),
    ] {
        let used = current(&m, Some(label));
        assert_eq!(used, Some(Current::Model("default".into())));
        for at in [Some(now - 1000.), Some(now - 30. * HOUR), None] {
            let choices = session_choices(&m, at, now, used.as_ref(), Some(label), true, None);
            assert_eq!(names(&choices), listed, "{label}");
        }
        assert!(!switches(&m, Some(label), id), "{label}");
        assert!(!switches(&m, Some(label), "default"), "{label}");
    }
    assert!(switches(&m, Some("Opus 5.5 (default)"), "sonnet"));
    // On another model, the row with the badge switches to its model.
    assert!(switches(&m, Some("Opus 5.5"), "sonnet"));
}

// 3: the row 「既定」 stays while the model it stands for is not known, or has no row; no row has the badge.
#[test]
fn the_row_of_the_default_stays_while_its_model_is_not_known() {
    let m = models();
    let now = 100. * HOUR;
    // While the working server has read none, all five, named by the family.
    let choices = session_choices(&[], None, now, None, None, true, None);
    assert_eq!(names(&choices), ["既定", "Opus", "Fable", "Sonnet", "Haiku"]);
    assert!(choices.iter().all(|c| c.note.is_none()));
    // On Pro, no Fable.
    let choices = session_choices(&[], None, now, None, None, false, None);
    assert_eq!(names(&choices), ["既定", "Opus", "Sonnet", "Haiku"]);
    // Read a day ago or more, or it never said when.
    for at in [Some(now - 24. * HOUR), Some(now - 25. * HOUR), None] {
        let choices = session_choices(&m, at, now, None, None, true, None);
        assert_eq!(names(&choices), ["既定", "Opus 5.5", "Sonnet 5.5"], "{at:?}");
    }
    // No row of the model the session names: not the picker's default instead.
    let label = Some("Haiku 4.5 (default)");
    let used = current(&m, label);
    let choices = session_choices(&m, Some(now - 1000.), now, used.as_ref(), label, true, None);
    assert_eq!(names(&choices), ["既定（Haiku 4.5）*", "Opus 5.5", "Sonnet 5.5"]);
    // Nor of the picker's: Fable, which cannot be picked on Pro.
    let fable: Vec<ModelOption> = [("default", "Fable 5.2"), ("fable", "Fable 5.2"), ("opus", "Opus 5.5")]
        .into_iter()
        .map(|(id, name)| ModelOption {
            id: id.into(),
            name: name.into(),
        })
        .collect();
    let choices = session_choices(&fable, Some(now), now, None, None, false, None);
    assert_eq!(names(&choices), ["既定（Fable 5.2）", "Opus 5.5"]);
    let choices = session_choices(&fable, Some(now), now, None, None, true, None);
    assert_eq!(names(&choices), ["Opus 5.5", "Fable 5.2[既定]"]);
}

#[test]
fn a_model_the_picker_does_not_list_comes_first_and_the_one_picked_or_used_is_always_listed() {
    let m = models();
    let now = 100. * HOUR;
    let current = current(&m, Some("Opus 4.6"));
    let choices = session_choices(&m, Some(now), now, current.as_ref(), Some("Opus 4.6"), true, None);
    assert_eq!(names(&choices), ["Opus 4.6*", "Opus 5.5", "Sonnet 5.5[既定]"]);
    assert_eq!(choices[0].id, KEEP);
    assert_eq!(choices[0].note, None);
    // Haiku is not among those read, but is picked.
    let choices = session_choices(&m, Some(now), now, None, None, true, Some("haiku"));
    assert_eq!(names(&choices), ["Opus 5.5", "Sonnet 5.5[既定]", "Haiku"]);
}

// 「API 接続のセッションのモデルピッカーに通常の Claude のモデルが出ず、切り替えられない」: gasho-web's
// `apiModelOptions`, the connection's model alone, which picking switches nothing.
#[test]
fn a_session_of_an_api_connection_offers_its_model_alone() {
    assert_eq!(
        api_choices("qwen3"),
        [Choice {
            id: KEEP.into(),
            name: "qwen3".into(),
            default_on: None,
            note: Some("API 接続のモデル（切り替えられません）".into()),
            now: true,
            default: false,
        }]
    );
}
