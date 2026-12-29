// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The model list from what gasho-daemon read of Claude Code's initialize reply (`modelCatalog`,
//! 4rtofl/Gasho.Epic#1159): its upper rows and 「その他のモデル」, the effort levels and Fast of each model, and whose
//! list a session uses.

use gasho_gpui_core::model::{
    Choice, Current, KEEP, arrange, catalog_choices, catalog_default, catalog_description, catalog_efforts,
    catalog_fast, catalog_options, current, switches,
};
use gasho_gpui_core::state::{CatalogModel, MachineInfo, SessionInfo};
use serde_json::json;

const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// What Claude Code 2.1.353 returned for an account of the CVP on 2026-12-20: the five aliases, then the ten of
/// `overflow`, Mythos among them.
fn catalog() -> Vec<CatalogModel> {
    serde_json::from_value(json!([
        {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)",
         "description": "Opus 5.5 · Most capable for complex work", "effortLevels": EFFORTS, "fast": true},
        {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5",
         "description": "Most capable for complex work", "effortLevels": EFFORTS, "fast": true},
        {"value": "fable", "resolvedModel": "claude-fable-5-2", "displayName": "Fable 5.2",
         "description": "For the hardest problems", "effortLevels": EFFORTS, "fast": true},
        {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5",
         "description": "Best for everyday tasks", "effortLevels": ["low", "medium", "high"], "fast": false},
        {"value": "haiku", "resolvedModel": "claude-haiku-5-5", "displayName": "Haiku 5.5",
         "description": "Fastest for quick answers"},
        {"value": "claude-fable-5-1", "displayName": "Fable 5.1", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-haiku-4-5", "displayName": "Haiku 4.5", "overflow": true},
        {"value": "claude-sonnet-5", "displayName": "Sonnet 5", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-opus-5", "displayName": "Opus 5", "overflow": true, "effortLevels": EFFORTS, "fast": true},
        {"value": "claude-fable-5", "displayName": "Fable 5", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-opus-4-8", "displayName": "Opus 4.8", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-opus-4-7", "displayName": "Opus 4.7", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-opus-4-6", "displayName": "Opus 4.6", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-mythos-5-2", "resolvedModel": "claude-mythos-5-2", "displayName": "Mythos 5.2",
         "description": "For verified cyber defense work", "overflow": true, "effortLevels": EFFORTS},
        {"value": "claude-mythos-5-1", "displayName": "Mythos 5.1", "overflow": true, "effortLevels": EFFORTS}
    ]))
    .expect("the catalog")
}

fn values(models: &[&CatalogModel]) -> Vec<String> {
    models.iter().map(|m| m.value.clone()).collect()
}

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

// 「上の段：overflow でないモデル（Claude Code の順）。上の段に 1 つも無い系統は、その系統のいちばん新しい版を上の段に
// 足す。今の一覧では Mythos 5.2 が上がる」「残りは「その他のモデル」の中に、Claude Code の順で並べる」
#[test]
fn mythos_5_2_comes_up_among_the_upper_rows_and_the_rest_are_in_the_other_models_in_claude_code_s_order() {
    let catalog = catalog();
    let (top, more) = arrange(&catalog);
    assert_eq!(
        values(&top),
        ["default", "opus", "fable", "sonnet", "haiku", "claude-mythos-5-2"]
    );
    assert_eq!(
        values(&more),
        [
            "claude-fable-5-1",
            "claude-haiku-4-5",
            "claude-sonnet-5",
            "claude-opus-5",
            "claude-fable-5",
            "claude-opus-4-8",
            "claude-opus-4-7",
            "claude-opus-4-6",
            "claude-mythos-5-1"
        ]
    );
}

// 「モデルの名前・系統・並びを、コードに書き込まない（試験で、知らない系統の ID が入った一覧でも出ることを確かめる）」:
// the newest of a family by its version's numbers (1.10 after 1.9), whatever their order in the list; a family the
// upper rows already have stays below.
#[test]
fn a_family_unknown_to_gasho_comes_up_by_its_newest_version_and_one_already_above_stays_below() {
    let catalog: Vec<CatalogModel> = serde_json::from_value(json!([
        {"value": "default", "displayName": "Default (recommended)"},
        {"value": "quill", "displayName": "Quill 3"},
        {"value": "claude-zephyr-1-9", "displayName": "Zephyr 1.9", "overflow": true},
        {"value": "claude-zephyr-1-10", "displayName": "Zephyr 1.10", "overflow": true},
        {"value": "claude-quill-4", "displayName": "Quill 4", "overflow": true},
        {"value": "claude-zephyr-1-2", "displayName": "Zephyr 1.2", "overflow": true},
        {"value": "claude-lark-2", "displayName": "Lark 2", "overflow": true}
    ]))
    .unwrap();
    let (top, more) = arrange(&catalog);
    assert_eq!(
        values(&top),
        ["default", "quill", "claude-zephyr-1-10", "claude-lark-2"]
    );
    assert_eq!(
        values(&more),
        ["claude-zephyr-1-9", "claude-quill-4", "claude-zephyr-1-2"]
    );
    // All in the upper rows: nothing in 「その他のモデル」.
    let (top, more) = arrange(&catalog[..2]);
    assert_eq!((values(&top), more.len()), (vec!["default".into(), "quill".into()], 0));
}

// 4rtofl/Gasho.GPUI#769's 1 and 4: the model the default runs on (`resolvedModel`) has the badge, with no row 「既定」 and
// nothing under the names; the one the session uses is told also among 「その他のモデル」.
#[test]
fn the_session_screen_lists_the_catalog_with_the_default_marked_on_its_model() {
    let catalog = catalog();
    let options = catalog_options(&catalog);
    let label = Some("Opus 4.8");
    let now = current(&options, label);
    assert_eq!(now, Some(Current::Model("claude-opus-4-8".into())));
    let listed = catalog_choices(&catalog, now.as_ref(), label, true);
    assert_eq!(
        names(&listed.top),
        ["Opus 5.5[既定]", "Fable 5.2", "Sonnet 5.5", "Haiku 5.5", "Mythos 5.2"]
    );
    assert_eq!(listed.top[0].id, "opus");
    assert_eq!(listed.top[4].id, "claude-mythos-5-2");
    assert_eq!(listed.more[5].id, "claude-opus-4-8");
    assert_eq!(names(&listed.more)[5], "Opus 4.8*");
    assert!(listed.top.iter().chain(&listed.more).all(|c| c.note.is_none()));
    // A session on Mythos: the model is told by Claude Code's name.
    assert_eq!(
        current(&options, Some("Mythos 5.2")),
        Some(Current::Model("claude-mythos-5-2".into()))
    );
    assert!(!switches(&options, Some("Mythos 5.2"), "claude-mythos-5-2"));
    assert!(switches(&options, Some("Opus 5.5"), "claude-mythos-5-2"));
}

// 1 and 2: a session on its default uses the row of the model it names, also among 「その他のモデル」 and where the list's
// default has moved to another since; picking it switches nothing.
#[test]
fn a_session_on_its_default_uses_the_row_of_the_model_it_names_also_among_the_other_models() {
    let catalog = catalog();
    let options = catalog_options(&catalog);
    for in_session in [true, false] {
        let label = Some("Opus 5.5 (default)");
        let listed = catalog_choices(&catalog, current(&options, label).as_ref(), label, in_session);
        assert_eq!(names(&listed.top)[0], "Opus 5.5[既定]*");
        assert_eq!(listed.top.len(), 5);
        assert!(!switches(&options, label, "opus"));

        let label = Some("Opus 4.8 (default)");
        let listed = catalog_choices(&catalog, current(&options, label).as_ref(), label, in_session);
        assert_eq!(names(&listed.top)[0], "Opus 5.5");
        assert_eq!(listed.top.len(), 5);
        assert_eq!(names(&listed.more)[5], "Opus 4.8[既定]*");
        assert!(!switches(&options, label, "claude-opus-4-8"));
        assert!(switches(&options, label, "opus"));
        assert_eq!(catalog_default(&catalog, label), Some("claude-opus-4-8"));
    }
    assert_eq!(catalog_default(&catalog, Some("Sonnet 5.5")), Some("opus"));
}

// 3: the row 「既定」 stays on the session screen where no row is of its model.
#[test]
fn the_row_of_the_default_stays_where_no_row_is_of_its_model() {
    let known = catalog();
    let options = catalog_options(&known);
    let label = Some("Opus 3 (default)");
    let listed = catalog_choices(&known, current(&options, label).as_ref(), label, true);
    assert_eq!(names(&listed.top)[..2], ["既定（Opus 3）*", "Opus 5.5"]);
    assert_eq!((listed.top[0].id.as_str(), &listed.top[0].note), ("default", &None));
    // A chat has the session's model first instead, as before.
    let listed = catalog_choices(&known, current(&options, label).as_ref(), label, false);
    assert_eq!(names(&listed.top)[..2], ["Opus 3*", "Opus 5.5"]);
    assert_eq!(listed.top[0].id, KEEP);

    // Claude Code does not say what its default runs on, or no other model runs on that.
    for resolved in [None, Some("claude-lark-1")] {
        let mut catalog = catalog();
        catalog[0].resolved_model = resolved.map(Into::into);
        let listed = catalog_choices(&catalog, None, None, true);
        assert_eq!(names(&listed.top)[..2], ["既定", "Opus 5.5"], "{resolved:?}");
        assert_eq!(listed.top.len(), 6);
        let listed = catalog_choices(&catalog, None, None, false);
        assert_eq!(names(&listed.top)[..2], ["いまのモデル*", "Opus 5.5"], "{resolved:?}");
    }
}

// gasho-web's `catalogDescription`, which the settings' default model says: one of /model's aliases is told of in
// Gasho's Japanese, and so is a model Claude Code tells of in an alias's words; the others are told of as Claude Code
// does, or not at all where it does not.
#[test]
fn an_alias_and_a_model_told_of_in_its_words_are_told_of_in_japanese_and_the_others_as_claude_code_does() {
    let mut catalog = catalog();
    let mut describe = |id: &str, description: &str| {
        let model = catalog.iter_mut().find(|m| m.value == id).expect("listed");
        model.description = Some(description.into());
    };
    describe("claude-opus-4-8", "Most capable for complex work");
    // The default's words are not an alias's.
    describe("claude-opus-4-7", "Opus 5.5 · Most capable for complex work");
    let told = |id: &str| catalog_description(catalog.iter().find(|m| m.value == id).expect("listed"), &catalog);
    assert_eq!(told("opus").as_deref(), Some("複雑な作業にも、普段の作業にも"));
    assert_eq!(told("haiku").as_deref(), Some("短い質問に、いちばん速く答える"));
    assert_eq!(told("claude-opus-4-8"), told("opus"));
    assert_eq!(
        told("claude-opus-4-7").as_deref(),
        Some("Opus 5.5 · Most capable for complex work")
    );
    assert_eq!(
        told("claude-mythos-5-2").as_deref(),
        Some("For verified cyber defense work")
    );
    assert_eq!(told("claude-opus-4-6"), None);
}

// A chat's list has no default; what the session uses comes first as KEEP when the list does not have it.
#[test]
fn a_chat_lists_the_catalog_without_the_default_and_keeps_a_model_it_does_not_have() {
    let catalog = catalog();
    let options = catalog_options(&catalog);
    let label = Some("Opus 5.5");
    let listed = catalog_choices(&catalog, current(&options, label).as_ref(), label, false);
    assert_eq!(
        names(&listed.top),
        ["Opus 5.5[既定]*", "Fable 5.2", "Sonnet 5.5", "Haiku 5.5", "Mythos 5.2"]
    );
    assert_eq!(listed.more.len(), 9);
    let label = Some("Opus 3");
    let now = current(&options, label);
    assert_eq!(now, Some(Current::Keep));
    let listed = catalog_choices(&catalog, now.as_ref(), label, false);
    assert_eq!(listed.top[0].id, KEEP);
    assert_eq!(names(&listed.top)[0], "Opus 3*");
    assert_eq!(listed.top[0].note, None);
}

// 「Effort の段階と Fast の出し方は、選んだモデルの effortLevels・fast に従う（無いモデルでは出さない）」
#[test]
fn the_effort_levels_and_fast_are_those_of_the_model() {
    let catalog = catalog();
    assert_eq!(catalog_efforts(&catalog, "opus"), Some(&EFFORTS.map(String::from)[..]));
    assert_eq!(
        catalog_efforts(&catalog, "sonnet"),
        Some(&["low".to_owned(), "medium".into(), "high".into()][..])
    );
    // A model that takes no effort level: none.
    assert_eq!(catalog_efforts(&catalog, "haiku"), Some(&[][..]));
    assert_eq!(catalog_efforts(&catalog, "claude-haiku-4-5"), Some(&[][..]));
    // A model the list does not have: not known, all of them.
    assert_eq!(catalog_efforts(&catalog, KEEP), None);
    assert!(catalog_fast(&catalog, "opus", None));
    assert!(catalog_fast(&catalog, "default", None));
    assert!(catalog_fast(&catalog, "claude-opus-5", None));
    assert!(!catalog_fast(&catalog, "sonnet", None));
    assert!(!catalog_fast(&catalog, "haiku", None));
    assert!(!catalog_fast(&catalog, "claude-mythos-5-2", None));
    // A model the list does not have: by the session's name, as without the list.
    assert!(catalog_fast(&catalog, KEEP, Some("Opus 3")));
    assert!(!catalog_fast(&catalog, KEEP, Some("Sonnet 4")));
}

fn machine(accounts: serde_json::Value) -> MachineInfo {
    serde_json::from_value(json!({
        "id": "m1", "name": "box", "connected": true,
        "modelCatalog": [{"value": "opus", "displayName": "Opus 5.5"},
                         {"value": "claude-mythos-5-2", "displayName": "Mythos 5.2", "overflow": true}],
        "accounts": {"claude": {"accounts": accounts, "login": null}}
    }))
    .expect("the machine")
}

// 「アカウントを選べる所では、そのアカウントの AgentAccount.modelCatalog を使う（Mythos を使えないアカウントでは出ない）」
#[test]
fn a_session_of_another_account_uses_that_account_s_list_and_none_where_it_was_not_read() {
    let m = machine(json!([
        {"id": "main", "status": "available", "default": true},
        {"id": "work", "status": "available", "default": false,
         "modelCatalog": [{"value": "opus", "displayName": "Opus 5.5"}]},
        {"id": "unread", "status": "available", "default": false}
    ]));
    let on = |account: Option<&str>| SessionInfo {
        account: account.map(Into::into),
        ..SessionInfo::default()
    };
    let values =
        |catalog: Option<&[CatalogModel]>| catalog.map(|c| c.iter().map(|m| m.value.clone()).collect::<Vec<_>>());
    assert_eq!(
        values(m.model_catalog_for(&on(None))),
        Some(vec!["opus".into(), "claude-mythos-5-2".into()])
    );
    assert_eq!(
        values(m.model_catalog_for(&on(Some("main")))),
        Some(vec!["opus".into(), "claude-mythos-5-2".into()])
    );
    assert_eq!(
        values(m.model_catalog_for(&on(Some("work")))),
        Some(vec!["opus".into()])
    );
    // Not read for that account: not the default account's, which may have models it cannot use.
    assert_eq!(values(m.model_catalog_for(&on(Some("unread")))), None);
    // An older gasho-daemon sends none.
    let old: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap();
    assert_eq!(values(old.model_catalog_for(&on(None))), None);
}
