use gasho_gpui::model::{
    Choice, Current, KEEP, Next, OwnSwitch, adjusts_effort, claude_choices, current, next_model, own_choices, switches,
};
use gasho_gpui::state::{AgentModel, ModelOption, SessionInfo};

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
    // From the default to the model of the same name, and back, both switch.
    assert!(switches(&m, Some("Sonnet 5.5 (default)"), "sonnet"));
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
fn an_older_daemon_switches_the_model_but_not_the_effort_or_ultracode() {
    use gasho_gpui::model::supports;
    assert!(supports(&[], "model"));
    assert!(supports(&[], "files"));
    assert!(!supports(&[], "effort"));
    assert!(!supports(&[], "ultracode"));
    let features = vec!["model".to_owned(), "effort".to_owned()];
    assert!(supports(&features, "effort"));
    assert!(!supports(&features, "ultracode"));
}

/// The ids of `choices`, the one marked as used now with a "*".
fn ids(choices: &[Choice]) -> Vec<String> {
    choices
        .iter()
        .map(|c| if c.now { format!("{}*", c.id) } else { c.id.clone() })
        .collect()
}

#[test]
fn claudes_choices_are_the_listed_models_without_the_default_and_the_session_s_first_when_not_among_them() {
    let m = models();
    let opus = Current::Model("opus".into());
    let choices = claude_choices(&m, Some(&opus), Some("Opus 5.5"), true, None);
    assert_eq!(ids(&choices), ["opus*", "sonnet"]);
    assert_eq!(choices[0].name, "Opus 5.5");
    assert_eq!(
        choices[0].description.as_deref(),
        Some("複雑な作業にも、普段の作業にも")
    );
    // The default is none of them: the session's model comes first, named without "(default)".
    let default = Current::Model("default".into());
    let choices = claude_choices(&m, Some(&default), Some("Sonnet 5.5 (default)"), true, None);
    assert_eq!(ids(&choices), [format!("{KEEP}*"), "opus".into(), "sonnet".into()]);
    assert_eq!(choices[0].name, "Sonnet 5.5");
    assert_eq!(
        choices[0].description.as_deref(),
        Some("このセッションがいま使っているモデル")
    );
    // Not known yet.
    assert_eq!(claude_choices(&m, None, None, true, None)[0].name, "いまのモデル");
    // The one picked stays among them, though the working server does not list it.
    assert_eq!(
        ids(&claude_choices(&m, Some(&opus), None, true, Some("haiku"))),
        ["opus*", "sonnet", "haiku"]
    );
}

#[test]
fn without_the_working_server_s_names_all_of_claudes_models_are_offered_and_fable_only_where_it_can_be_picked() {
    let opus = Current::Model("opus".into());
    let all = claude_choices(&[], Some(&opus), Some("Opus 5.5"), true, None);
    assert_eq!(ids(&all), ["opus*", "fable", "sonnet", "haiku"]);
    assert_eq!(all[0].name, "Opus");
    let pro = claude_choices(&[], Some(&opus), Some("Opus 5.5"), false, None);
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
    assert_eq!(choices[0].name, "gemini-3");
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
    assert!(!adjusts_effort("codex"));
}
