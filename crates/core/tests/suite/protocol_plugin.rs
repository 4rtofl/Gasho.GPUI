// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How the JSON of the plugins and of the automations is read, apart from what the screens make of it
//! (4rtofl/Gasho.GPUI#1096): what is left out, null, empty, not known or of another shape.

use gasho_gpui_core::automation::{
    Automation, AutomationEvent, AutomationFolder, AutomationRun, AutomationTrigger, readable,
};
use gasho_gpui_core::plugin::{
    CatalogPlugin, Contribution, DaemonState, HubState, Layout, OnMachines, PartKind, PluginCatalog, PluginComponent,
    PluginDaemonState, PluginInfo, PluginManifest, PluginSetting, SettingKind, TileSize, WasmSpec, When,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn read<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap()
}

fn refused<T: DeserializeOwned>(json: Value) -> bool {
    serde_json::from_value::<T>(json).is_err()
}

/// `whole` with the field `key` as `value`.
fn with(whole: &Value, key: &str, value: Value) -> Value {
    let mut changed = whole.clone();
    changed[key] = value;
    changed
}

/// `whole` without the field `key`.
fn without(whole: &Value, key: &str) -> Value {
    let mut changed = whole.clone();
    changed.as_object_mut().unwrap().remove(key).unwrap();
    changed
}

#[test]
fn a_plugin_needs_its_id_alone_and_what_it_does_not_know_is_passed_over() {
    let least: PluginInfo = read(json!({"id": "x"}));
    assert_eq!(
        least,
        PluginInfo {
            id: "x".into(),
            ..PluginInfo::default()
        }
    );
    assert_eq!(read::<PluginInfo>(json!({"id": "x", "later": {"a": [1]}})), least);
    assert!(refused::<PluginInfo>(json!({"enabled": true})));
}

#[test]
fn the_lists_of_a_plugin_may_be_null_and_its_other_fields_may_not() {
    let least: PluginInfo = read(json!({"id": "x"}));
    let id = json!({"id": "x"});
    for key in ["values", "shared", "daemon", "components", "error", "hash", "hub"] {
        assert_eq!(read::<PluginInfo>(with(&id, key, Value::Null)), least, "{key}");
    }
    for key in ["dev", "enabled", "manifest"] {
        assert!(refused::<PluginInfo>(with(&id, key, Value::Null)), "{key}");
    }
    // An empty text is not none.
    assert_eq!(
        read::<PluginInfo>(with(&id, "error", json!(""))).error.as_deref(),
        Some("")
    );

    let none = PluginManifest::default();
    for key in [
        "permissions",
        "settings",
        "description",
        "genre",
        "daemon",
        "web",
        "theme",
        "wasm",
    ] {
        assert_eq!(
            read::<PluginManifest>(with(&json!({}), key, Value::Null)),
            none,
            "{key}"
        );
    }
    for key in ["id", "name", "version", "api"] {
        assert!(refused::<PluginManifest>(with(&json!({}), key, Value::Null)), "{key}");
    }

    let least: WasmSpec = read(json!({}));
    assert_eq!(least, WasmSpec::default());
    for key in ["daemon", "hub", "app", "permissions", "commands", "contributes"] {
        assert_eq!(read::<WasmSpec>(with(&json!({}), key, Value::Null)), least, "{key}");
    }
    assert!(refused::<WasmSpec>(json!({"api": null})));
}

#[test]
fn the_state_of_a_part_that_a_newer_gasho_has_is_unknown() {
    for (state, is) in [
        ("running", PluginDaemonState::Running),
        ("stopped", PluginDaemonState::Stopped),
        ("off", PluginDaemonState::Off),
        ("old", PluginDaemonState::Old),
        ("failed", PluginDaemonState::Failed),
        ("offline", PluginDaemonState::Offline),
        ("paused", PluginDaemonState::Unknown),
        ("", PluginDaemonState::Unknown),
        ("Running", PluginDaemonState::Unknown),
    ] {
        let read_as = DaemonState {
            state: is,
            error: None,
            wasm: false,
        };
        assert_eq!(read::<DaemonState>(json!({"state": state})), read_as, "{state}");
        let null = json!({"state": state, "error": null, "wasm": null});
        assert_eq!(read::<DaemonState>(null), read_as, "{state}");
        assert_eq!(read::<HubState>(json!({"state": state})).state, is, "{state}");
    }
    assert!(refused::<DaemonState>(json!({})) && refused::<DaemonState>(json!({"state": null})));
    assert!(refused::<HubState>(json!({})) && refused::<HubState>(json!({"state": 1})));
}

#[test]
fn a_component_is_of_a_part_and_a_hash() {
    let whole = json!({"part": "hub", "sha256": "ab"});
    let component: PluginComponent = read(whole.clone());
    assert_eq!((component.part, component.size), (PartKind::Hub, 0));
    assert_eq!(
        read::<PluginComponent>(with(&whole, "part", json!("phone"))).part,
        PartKind::Unknown
    );
    for key in ["part", "sha256"] {
        assert!(refused::<PluginComponent>(without(&whole, key)), "{key}");
    }
    assert!(refused::<PluginComponent>(with(&whole, "size", Value::Null)));
}

#[test]
fn what_a_contribution_has_in_another_shape_is_as_if_it_was_not_written() {
    let least: Contribution = read(json!({"id": "a"}));
    assert_eq!(
        (least.size, least.tall, least.hide_session_tabs),
        (TileSize::Small, false, false)
    );
    assert!(least.label.is_none() && least.parts.is_none() && least.machines.is_none() && least.order.is_none());
    let id = json!({"id": "a"});
    for key in [
        "label",
        "icon",
        "parts",
        "machines",
        "hideSessionTabs",
        "after",
        "size",
        "tall",
        "order",
        "title",
        "when",
        "agents",
        "opens",
        "layout",
        "group",
    ] {
        for value in [Value::Null, json!({"of": "another shape"})] {
            assert_eq!(read::<Contribution>(with(&id, key, value)), least, "{key}");
        }
    }
    assert!(refused::<Contribution>(json!({})) && refused::<Contribution>(json!({"id": null})));

    // A word this app does not know: of some it is another, and of the others none.
    let words: Contribution = read(json!({
        "id": "a", "size": "huge", "machines": "some", "parts": ["app", "phone"], "when": "gitlab", "layout": "half",
    }));
    assert_eq!((words.size, words.machines), (TileSize::Small, Some(OnMachines::Pick)));
    assert_eq!(words.parts, Some(vec![PartKind::App, PartKind::Unknown]));
    assert!(words.when.is_none() && words.layout.is_none());
    let known: Contribution = read(json!({
        "id": "a", "size": "stat", "machines": "each", "when": "github", "layout": "full", "label": "",
    }));
    assert_eq!((known.size, known.machines), (TileSize::Stat, Some(OnMachines::Each)));
    assert_eq!((known.when, known.layout), (Some(When::Github), Some(Layout::Full)));
    assert_eq!(known.label.as_deref(), Some(""));
}

#[test]
fn only_the_contributions_of_their_shape_are_taken() {
    let wasm: WasmSpec = read(json!({"contributes": {
        "page": [{"id": "a"}, {"label": "no id"}, "b", null, {"id": "c", "label": 1}],
        "homeTile": {"id": "d"},
    }}));
    let ids: Vec<&str> = wasm.contributes["page"].iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["a", "c"]);
    assert!(wasm.contributes["homeTile"].is_empty());
    assert!(
        read::<WasmSpec>(json!({"contributes": ["page"]}))
            .contributes
            .is_empty()
    );
}

#[test]
fn a_setting_of_a_kind_not_known_is_read_and_one_of_none_is_not() {
    let setting: PluginSetting = read(json!({"type": "colorPicker", "default": "#fff"}));
    assert_eq!(setting.kind, SettingKind::Unknown);
    assert_eq!((setting.label.as_str(), setting.scope.as_str()), ("", ""));
    assert!(refused::<PluginSetting>(json!({"label": "x"})));
    assert!(refused::<PluginSetting>(json!({"type": null})));
    // One that cannot be read takes the plugin with it, and so does a list of them.
    for settings in [json!({"a": {"label": "x"}}), json!([]), json!("x")] {
        assert!(refused::<PluginInfo>(
            json!({"id": "x", "manifest": {"settings": settings}})
        ));
    }

    let select = |options: Value| read::<PluginSetting>(json!({"type": "select", "options": options})).kind;
    let none = SettingKind::Select {
        default: None,
        options: vec![],
    };
    assert_eq!(select(Value::Null), none);
    assert_eq!(read::<PluginSetting>(json!({"type": "select"})).kind, none);
    assert!(
        matches!(select(json!([{"value": "a"}])), SettingKind::Select { options, .. } if options[0].label.is_empty())
    );
    assert!(refused::<PluginSetting>(json!({"type": "boolean", "default": "yes"})));
    assert_eq!(
        read::<PluginSetting>(json!({"type": "number", "default": null, "step": 0.5})).kind,
        SettingKind::Number {
            default: None,
            min: None,
            max: None,
            step: Some(0.5)
        }
    );
}

#[test]
fn the_catalog_may_be_empty_and_its_plugins_need_their_id_alone() {
    let none: PluginCatalog = read(json!({}));
    assert_eq!(none, PluginCatalog::default());
    for key in ["checkedAt", "plugins", "genres", "error"] {
        assert_eq!(read::<PluginCatalog>(with(&json!({}), key, Value::Null)), none, "{key}");
    }
    for key in ["repo", "loading"] {
        assert!(refused::<PluginCatalog>(with(&json!({}), key, Value::Null)), "{key}");
    }
    let told: PluginCatalog = read(json!({"checkedAt": 5, "checked_at": 6, "genres": [], "plugins": [{"id": "x"}]}));
    assert_eq!((told.checked_at, told.genres), (Some(5.), Some(vec![])));

    let least = &told.plugins[0];
    let id = json!({"id": "x"});
    for key in ["description", "genre", "permissions", "wasm"] {
        assert_eq!(&read::<CatalogPlugin>(with(&id, key, Value::Null)), least, "{key}");
    }
    for key in ["name", "version", "api", "daemon"] {
        assert!(refused::<CatalogPlugin>(with(&id, key, Value::Null)), "{key}");
    }
    // One that cannot be read takes the catalog with it.
    assert!(refused::<PluginCatalog>(
        json!({"plugins": [{"id": "x"}, {"name": "no id"}]})
    ));
}

#[test]
fn a_trigger_of_a_later_gasho_daemon_is_unknown_and_what_a_condition_leaves_out_is_none() {
    let some = |text: &str| Some(text.to_owned());
    for (json, trigger) in [
        (
            json!({"type": "review", "repo": "o/r", "author": null, "state": "approved"}),
            AutomationTrigger::Review {
                repo: "o/r".into(),
                author: None,
                state: some("approved"),
                body: None,
            },
        ),
        (
            json!({"type": "checks", "repo": "o/r", "conclusion": ""}),
            AutomationTrigger::Checks {
                repo: "o/r".into(),
                conclusion: some(""),
            },
        ),
        (
            json!({"type": "comment", "repo": "o/r", "on": "pr"}),
            AutomationTrigger::Comment {
                repo: "o/r".into(),
                on: some("pr"),
                author: None,
                body: None,
            },
        ),
        (
            json!({"type": "schedule", "at": "09:00", "days": null}),
            AutomationTrigger::Schedule {
                at: "09:00".into(),
                days: None,
            },
        ),
        (
            json!({"type": "schedule", "at": "09:00", "days": []}),
            AutomationTrigger::Schedule {
                at: "09:00".into(),
                days: Some(vec![]),
            },
        ),
        (
            json!({"type": "reviewRequest", "repo": "o/r", "reviewer": "@me"}),
            AutomationTrigger::ReviewRequest {
                repo: "o/r".into(),
                reviewer: some("@me"),
                author: None,
            },
        ),
        (
            json!({"type": "session", "in": "/w", "state": "ended"}),
            AutomationTrigger::Session {
                folder: "/w".into(),
                state: some("ended"),
                body: None,
            },
        ),
        (json!({"type": "deploy", "repo": 1}), AutomationTrigger::Unknown),
        (json!({"type": ""}), AutomationTrigger::Unknown),
    ] {
        assert_eq!(read::<AutomationTrigger>(json.clone()), trigger, "{json}");
    }
    for json in [
        json!({}),
        json!({"type": null}),
        json!({"type": "review"}),
        json!({"type": "session", "folder": "/w"}),
    ] {
        assert!(refused::<AutomationTrigger>(json.clone()), "{json}");
    }
    assert_eq!(
        read::<AutomationFolder>(json!({"type": "worktree"})),
        AutomationFolder::Worktree
    );
    assert_eq!(
        read::<AutomationFolder>(json!({"type": "cloud"})),
        AutomationFolder::Unknown
    );
    assert!(refused::<AutomationFolder>(json!({"type": "path"})));
}

#[test]
fn an_automation_needs_its_id_its_name_and_whether_it_is_on() {
    let whole = json!({"id": "a", "name": "n", "enabled": true});
    let least: Automation = read(whole.clone());
    assert!(least.enabled && !least.draft && !least.chrome && least.emoji.is_none());
    assert!(least.trigger.is_none() && least.folder.is_none() && least.prompt.is_none());
    for key in ["id", "name", "enabled"] {
        assert!(refused::<Automation>(without(&whole, key)), "{key}");
    }
    for key in [
        "emoji",
        "draft",
        "trigger",
        "folder",
        "prompt",
        "lastRunAt",
        "error",
        "chatSessionId",
    ] {
        assert_eq!(read::<Automation>(with(&whole, key, Value::Null)), least, "{key}");
    }
    assert!(refused::<Automation>(with(&whole, "chrome", Value::Null)));
    // An empty emoji is none, and an empty prompt or error is not.
    assert_eq!(read::<Automation>(with(&whole, "emoji", json!(""))), least);
    let empty: Automation = read(with(&with(&whole, "prompt", json!("")), "error", json!("")));
    assert_eq!((empty.prompt.as_deref(), empty.error.as_deref()), (Some(""), Some("")));
    let told: Automation = read(json!({
        "id": "a", "name": "n", "enabled": true, "lastRunAt": 3, "chatSessionId": "s", "createdAt": 1,
    }));
    assert_eq!(
        (told.last_run_at, told.chat_session_id.as_deref()),
        (Some(3.), Some("s"))
    );
}

#[test]
fn a_run_needs_its_id_its_name_its_time_and_its_event() {
    let whole = json!({"id": "r", "name": "n", "at": 1, "event": {}});
    let least: AutomationRun = read(whole.clone());
    assert_eq!(
        (least.automation_id.as_str(), &least.event),
        ("", &AutomationEvent::default())
    );
    for key in ["id", "name", "at", "event"] {
        assert!(refused::<AutomationRun>(without(&whole, key)), "{key}");
    }
    for key in ["sessionId", "skipped", "error", "summary", "finishedAt"] {
        assert_eq!(read::<AutomationRun>(with(&whole, key, Value::Null)), least, "{key}");
    }
    assert!(refused::<AutomationRun>(with(&whole, "automationId", Value::Null)));
    assert_eq!(read::<AutomationRun>(with(&whole, "summary", json!(""))), least);
    assert_eq!(
        read::<AutomationRun>(with(&whole, "skipped", json!("later")))
            .skipped
            .as_deref(),
        Some("later")
    );
    // The kind of an event may be left out, or one not known, but not null.
    assert_eq!(
        read::<AutomationEvent>(json!({"kind": "deploy", "number": null})).kind,
        "deploy"
    );
    assert!(refused::<AutomationEvent>(json!({"kind": null})));
}

#[test]
fn a_list_is_read_without_the_items_that_cannot_be() {
    #[derive(Deserialize)]
    struct Told {
        #[serde(default, deserialize_with = "readable")]
        list: Option<Vec<AutomationFolder>>,
    }
    let list = |json: Value| read::<Told>(json).list;
    assert_eq!(
        list(json!({"list": [{"type": "worktree"}, {"type": "path"}, null, {"type": "cloud"}]})),
        Some(vec![AutomationFolder::Worktree, AutomationFolder::Unknown])
    );
    assert_eq!(list(json!({"list": []})), Some(vec![]));
    // What is not a list is none, as one left out.
    for json in [
        json!({}),
        json!({"list": null}),
        json!({"list": "x"}),
        json!({"list": {}}),
    ] {
        assert_eq!(list(json.clone()), None, "{json}");
    }
}
