// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is set of orchestration (4rtofl/Gasho.Epic#1736, 4rtofl/Gasho.GPUI#881): laid over what gasho-daemon has built
//! in, changed so that only what differs from it is kept, and why a model set cannot be used.

#![cfg(feature = "canary")]

use std::slice::from_ref;

use gasho_gpui_core::state::{ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, MachineInfo, Machines, ServerInfo};
use gasho_gpui_core::trial::orchestration::settings::{
    Candidate, Defaults, LimitOf, ModelRef, Settings, Standing, defaults, known, name, others, split_tags, standing,
};
use gasho_gpui_core::trial::orchestration::{Picks, commander};
use serde_json::{Value, json};

fn built_in() -> Value {
    json!({
        "models": [
            {"agent": "claude", "model": "opus", "tags": ["複雑なコード"], "note": "長く続くコーディングに向く"},
            {"agent": "codex", "model": "gpt-6.3-astra", "tags": ["調査"], "note": "要求の高い調査に向く"}
        ],
        "roles": [
            {"name": "設計", "recommended": {"effort": "high"}, "candidates": [
                {"agent": "antigravity", "model": "gemini-4-neon"},
                {"agent": "codex", "model": "gpt-6.3-astra"},
                {"agent": "claude", "model": "opus"}
            ]},
            {"name": "実装", "candidates": [{"agent": "claude", "model": "opus"}]}
        ]
    })
}

fn built_in_defaults() -> Defaults {
    serde_json::from_value(built_in()).unwrap()
}

/// A working server whose gasho-daemon says what it has built in, with Claude Code's and Codex's models, and an API
/// connection; the fields of `more` in place of its own.
fn machine(more: Value) -> MachineInfo {
    let mut fields = json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.300.0",
        "canLaunchOrchestration": true, "canLaunchAgentModel": true, "canPickAccount": true,
        "orchestrationDefaults": built_in(),
        "agents": {
            "claude": {"canLaunch": true, "status": "available"},
            "codex": {"canLaunch": true, "status": "available", "models": [
                {"id": "gpt-6.3-astra", "name": "GPT-6.3 Astra", "efforts": ["low", "high"]}
            ]}
        },
        "modelCatalog": [
            {"value": "default", "displayName": "Default (recommended)"},
            {"value": "opus", "displayName": "Opus 5.5", "effortLevels": ["low", "high", "max"]},
            {"value": "haiku", "displayName": "Haiku 5"}
        ],
        "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "api", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
        ]}}
    });
    (fields.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
    serde_json::from_value(fields).expect("a machine")
}

fn of(agent: &str, model: &str) -> ModelRef {
    ModelRef {
        agent: agent.into(),
        account: None,
        model: model.into(),
    }
}

fn candidates(models: &[(&str, &str)]) -> Vec<Candidate> {
    let candidate = |(agent, model): &(&str, &str)| Candidate {
        of: of(agent, model),
        effort: None,
    };
    models.iter().map(candidate).collect()
}

/// What `change` makes of `from`, as it is sent.
fn changed(from: Value, change: impl FnOnce(&mut Settings, &Defaults)) -> Value {
    let mut settings: Settings = serde_json::from_value(from).unwrap();
    change(&mut settings, &built_in_defaults());
    let sent = serde_json::to_value(ClientToHub::OrchestrationSet {
        request_id: "r".into(),
        settings,
    });
    let sent = sent.unwrap();
    assert_eq!(
        (&sent["type"], &sent["requestId"]),
        (&json!("orchestration.set"), &json!("r"))
    );
    sent["settings"].clone()
}

// 完了の条件 1.
#[test]
fn with_nothing_set_the_roles_and_the_traits_are_those_built_in_and_the_effort_is_recommended() {
    let (settings, defaults) = (Settings::default(), built_in_defaults());
    let roles = settings.roles_over(&defaults);
    let names: Vec<&str> = roles.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["設計", "実装"]);
    assert!(
        roles
            .iter()
            .all(|r| r.built_in && !r.changed && r.effort == "recommended")
    );
    assert_eq!(
        roles[0].candidates,
        candidates(&[
            ("antigravity", "gemini-4-neon"),
            ("codex", "gpt-6.3-astra"),
            ("claude", "opus")
        ])
    );
    let recommended = roles[0].recommended.as_ref().expect("what 設計 is recommended for");
    assert_eq!(
        (recommended.effort.as_str(), recommended.hard.as_deref()),
        ("high", None)
    );
    assert_eq!(roles[1].recommended, None, "gasho-daemon says none of it");
    let opus = settings.profile(&defaults, &of(CLAUDE, "opus")).unwrap();
    assert_eq!(
        (opus.tags.as_slice(), opus.note.as_str()),
        (["複雑なコード".to_owned()].as_slice(), "長く続くコーディングに向く")
    );
    assert!(settings.profile(&defaults, &of(CLAUDE, "haiku")).is_none());
    assert!(settings.is_empty());
}

// 完了の条件 2: each change has itself in what is sent, and nothing that is as it is built in.
#[test]
fn what_is_sent_has_only_what_was_changed() {
    let order = candidates(&[("claude", "opus"), ("claude", "fable")]);
    let sent = changed(json!({}), |s, d| s.set_candidates(d, "設計", order));
    let order = json!([{"agent": "claude", "model": "opus"}, {"agent": "claude", "model": "fable"}]);
    assert_eq!(sent, json!({"roles": [{"name": "設計", "candidates": order}]}));

    // Beside what was changed before.
    let sent = changed(sent, |s, _| s.set_effort("設計", "xhigh"));
    assert_eq!(
        sent,
        json!({"roles": [{"name": "設計", "effort": "xhigh", "candidates": order}]})
    );
    let sent = changed(json!({}), |s, _| s.set_effort("実装", "low"));
    assert_eq!(sent, json!({"roles": [{"name": "実装", "effort": "low"}]}));

    // An effort level of one candidate's own.
    let mut one = candidates(&[("claude", "opus")]);
    one[0].effort = Some("max".into());
    let sent = changed(json!({}), |s, d| s.set_candidates(d, "実装", one));
    assert_eq!(
        sent,
        json!({"roles": [{"name": "実装", "candidates": [{"agent": "claude", "model": "opus", "effort": "max"}]}]})
    );

    let api = ModelRef {
        account: Some("api".into()),
        ..of(CLAUDE, "qwen3")
    };
    let sent = changed(json!({}), |s, _| s.add_role("翻訳", api));
    let own = json!({"roles": [
        {"name": "翻訳", "candidates": [{"agent": "claude", "account": "api", "model": "qwen3"}]}
    ]});
    assert_eq!(sent, own);
    assert_eq!(changed(own, |s, _| s.forget_role("翻訳")), json!({}));

    let sent = changed(json!({}), |s, d| {
        s.set_profile(d, &of(CLAUDE, "haiku"), vec!["高速".into()], "下調べ".into())
    });
    assert_eq!(
        sent,
        json!({"models": [{"agent": "claude", "model": "haiku", "tags": ["高速"], "note": "下調べ"}]})
    );
}

// Put back as it is built in, it is no longer in what is sent: gasho-daemon's newer built-in one is then used.
#[test]
fn what_is_put_back_as_it_is_built_in_is_not_sent() {
    let set = json!({
        "roles": [{"name": "実装", "effort": "low", "candidates": [{"agent": "codex", "model": "gpt-6.3-astra"}]}],
        "models": [{"agent": "claude", "model": "opus", "tags": [], "note": "自分のメモ"}]
    });
    let sent = changed(set.clone(), |s, d| {
        s.set_effort("実装", "recommended");
        s.set_candidates(d, "実装", candidates(&[("claude", "opus")]));
        let note = "長く続くコーディングに向く";
        s.set_profile(d, &of(CLAUDE, "opus"), vec!["複雑なコード".into()], note.into());
    });
    assert_eq!(sent, json!({}));
    let sent = changed(set, |s, _| {
        s.forget_role("実装");
        s.forget_profile(&of(CLAUDE, "opus"));
    });
    assert_eq!(sent, json!({}));
    // A model that has none built in has none again.
    let haiku = json!({"models": [{"agent": "claude", "model": "haiku", "tags": ["高速"], "note": ""}]});
    let sent = changed(haiku, |s, d| {
        s.set_profile(d, &of(CLAUDE, "haiku"), vec![], String::new())
    });
    assert_eq!(sent, json!({}));
}

// 完了の条件 1 of 4rtofl/Gasho.GPUI#898: of the shares of a limit work goes to another model at, only the one changed is
// sent, and none once it is as it is built in.
#[test]
fn a_limit_s_share_is_sent_only_while_it_is_not_the_one_built_in() {
    let mut built_in = built_in_defaults();
    assert_eq!(built_in.limits, None, "a gasho-daemon that does not take them");
    built_in.limits = serde_json::from_value(json!({"worker": 90, "commander": 95})).unwrap();
    let limits = built_in.limits.unwrap();
    let shares = |s: &Settings| [LimitOf::Worker, LimitOf::Commander].map(|of| s.limit(&limits, of));
    let kept = |s: &Settings| serde_json::to_value(s).unwrap();

    let mut settings = Settings::default();
    assert_eq!(shares(&settings), [90, 95]);
    settings.set_limit(&limits, LimitOf::Worker, 60);
    assert_eq!(shares(&settings), [60, 95]);
    assert_eq!(kept(&settings), json!({"limits": {"worker": 60}}));
    settings.set_limit(&limits, LimitOf::Commander, 80);
    settings.set_limit(&limits, LimitOf::Worker, 90);
    assert_eq!(shares(&settings), [90, 80]);
    assert_eq!(kept(&settings), json!({"limits": {"commander": 80}}));
    settings.set_limit(&limits, LimitOf::Commander, 95);
    assert_eq!(kept(&settings), json!({}));
    assert!(settings.is_empty());
}

// 完了の条件 8 of 4rtofl/Gasho.GPUI#1282.
#[test]
fn an_effort_set_of_a_role_takes_the_place_of_those_built_in_of_its_candidates() {
    let at = |model: &str, effort: Option<&str>| Candidate {
        of: of(CLAUDE, model),
        effort: effort.map(str::to_owned),
    };
    let mut defaults = built_in_defaults();
    let built_in = vec![at("opus", Some("high")), at("sonnet", None), at("haiku", Some("xhigh"))];
    let without = vec![at("opus", None), at("sonnet", None), at("haiku", None)];
    defaults.roles[1].candidates = built_in.clone();
    let shown = |s: &Settings| {
        let role = s.roles_over(&defaults).swap_remove(1);
        (role.effort, role.candidates)
    };
    let kept = |s: &Settings| serde_json::to_value(s).unwrap();

    let mut settings = Settings::default();
    assert_eq!(shown(&settings), ("recommended".to_owned(), built_in.clone()));
    settings.set_effort("実装", "low");
    assert_eq!(shown(&settings), ("low".to_owned(), without.clone()));
    let low = json!({"roles": [{"name": "実装", "effort": "low"}]});
    assert_eq!(kept(&settings), low);
    settings.set_effort("実装", "recommended");
    assert_eq!(shown(&settings), ("recommended".to_owned(), built_in.clone()));
    assert!(settings.is_empty());

    // Candidates of one's own keep theirs, also where they are as those built in.
    settings.set_effort("実装", "low");
    for own in [vec![at("opus", Some("max"))], built_in] {
        settings.set_candidates(&defaults, "実装", own.clone());
        assert_eq!(shown(&settings), ("low".to_owned(), own));
    }
    // As they are with none set at that level, they are not sent.
    settings.set_candidates(&defaults, "実装", without);
    assert_eq!(kept(&settings), low);
}

// 4rtofl/Gasho.GPUI#1282: as with the rest, a newer gasho-daemon's is used once it is the one built in.
#[test]
fn the_orchestrator_is_sent_only_while_it_is_not_the_one_built_in() {
    let mut defaults = built_in_defaults();
    let commander = |model: &str| serde_json::from_value(json!({"agent": "codex", "model": model})).unwrap();
    let kept = |s: &Settings| serde_json::to_value(s).unwrap();
    let mut settings = Settings::default();
    // None is built in.
    settings.set_commander(&defaults, Some(commander("gpt-6.3-astra")));
    assert_eq!(
        kept(&settings),
        json!({"commander": {"agent": "codex", "model": "gpt-6.3-astra"}})
    );
    settings.set_commander(&defaults, None);
    assert!(settings.is_empty());

    defaults.commander = Some(commander("gpt-6.3-astra"));
    settings.set_commander(&defaults, Some(commander("gpt-6.2-sol")));
    assert_eq!(
        kept(&settings),
        json!({"commander": {"agent": "codex", "model": "gpt-6.2-sol"}})
    );
    settings.set_commander(&defaults, Some(commander("gpt-6.3-astra")));
    assert!(settings.is_empty());
}

// The whole is replaced as one part of it is changed: what a newer gasho-hub keeps beside it goes back with it.
#[test]
fn what_this_app_does_not_know_of_goes_back_as_it_came() {
    let sent = changed(json!({"later": {"claude": 80}}), |s, _| s.set_effort("実装", "low"));
    assert_eq!(
        sent,
        json!({"later": {"claude": 80}, "roles": [{"name": "実装", "effort": "low"}]})
    );
}

#[test]
fn a_role_of_one_s_own_is_after_those_built_in() {
    let settings: Settings = serde_json::from_value(json!({"roles": [
        {"name": "翻訳", "effort": "low", "candidates": [{"agent": "claude", "model": "haiku"}]},
        {"name": "実装", "effort": "high"},
        // One a gasho-daemon had built in before, of which nothing says who takes it.
        {"name": "前の役割", "effort": "high"}
    ]}))
    .unwrap();
    let roles = settings.roles_over(&built_in_defaults());
    let shown: Vec<_> = (roles.iter())
        .map(|r| (r.name.as_str(), r.built_in, r.changed, r.effort.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("設計", true, false, "recommended"),
            ("実装", true, true, "high"),
            ("翻訳", false, true, "low")
        ]
    );
    assert_eq!(roles[1].candidates, candidates(&[("claude", "opus")]));
}

// 完了の条件 1 and 7: those of the newest gasho-daemon, and none where no working server says any.
#[test]
fn what_is_built_in_is_that_of_the_newest_gasho_daemon() {
    let says = |version: &str, role: &str| {
        machine(json!({
            "daemonVersion": version,
            "orchestrationDefaults": {"models": [], "roles": [{"name": role, "candidates": []}]}
        }))
    };
    let older = machine(json!({"daemonVersion": "1.999.0", "orchestrationDefaults": null}));
    let machines = [older.clone(), says("1.99.0", "古い"), says("1.100.0", "新しい")];
    assert_eq!(defaults(&machines).unwrap().roles[0].name, "新しい");
    assert!(defaults(&[older]).is_none());
}

#[test]
fn the_models_offered_are_those_the_working_servers_can_use_by_their_names() {
    let machines = [machine(json!({})), machine(json!({"id": "m2"}))];
    let known = known(&machines);
    let shown: Vec<_> = (known.iter())
        .map(|k| (k.of.key(), k.name.as_str(), k.efforts.as_deref().map(<[String]>::len)))
        .collect();
    assert_eq!(
        shown,
        [
            ("claude//opus".to_owned(), "Opus 5.5", Some(3)),
            ("claude//haiku".to_owned(), "Haiku 5", Some(0)),
            ("claude/api/qwen3".to_owned(), "社内", Some(0)),
            ("codex//gpt-6.3-astra".to_owned(), "GPT-6.3 Astra", Some(2)),
        ]
    );
    // One that none lists by Claude Code's name for its alias, else by its id.
    assert_eq!(name(&known, &of(CLAUDE, "opus")), "Opus 5.5");
    assert_eq!(name(&known, &of(CLAUDE, "fable")), "Fable");
    assert_eq!(name(&known, &of(CODEX, "gpt-5")), "gpt-5");
}

/// The models in 「その他のモデル」, in the order they are offered.
fn of_others(machines: &[MachineInfo]) -> Vec<String> {
    let others = others(machines);
    (known(machines).into_iter().map(|k| k.of))
        .filter(|of| others.contains(of))
        .map(|of| of.key())
        .collect()
}

// 完了の条件 1, 4 and 6 of 4rtofl/Gasho.GPUI#1219: as the lists of Claude Code's models have them, and so only where no
// working server has one over 「その他のモデル」.
#[test]
fn the_other_models_are_those_that_no_working_server_has_over_them() {
    let other = |id: &str, name: &str| json!({"value": id, "displayName": name, "overflow": true});
    let opus = json!({"value": "opus", "displayName": "Opus 5.5"});
    let old = json!({"value": "claude-opus-4-8", "displayName": "Opus 4.8"});
    let listing = |models: Value| machine(json!({"modelCatalog": models}));

    let folds = listing(json!([
        opus,
        other("claude-opus-4-8", "Opus 4.8"),
        other("claude-mythos-5-1", "Mythos 5.1"),
        other("claude-mythos-5-2", "Mythos 5.2"),
    ]));
    // Not the newest of a family that has none over them, nor what has no such mark: an API connection.
    let both = ["claude//claude-opus-4-8", "claude//claude-mythos-5-1"];
    assert_eq!(of_others(from_ref(&folds)), both);
    assert!(others(&[machine(json!({}))]).is_empty());

    for lists in [json!([opus, old]), json!([old])] {
        assert_eq!(of_others(&[folds.clone(), listing(lists.clone())]), &both[1..]);
        assert_eq!(of_others(&[listing(lists), folds.clone()]), &both[1..]);
    }
    // One that cannot use it, does not list it or did not read its list yet says nothing of it.
    let logged_out = machine(json!({
        "agents": {"claude": {"canLaunch": true, "status": "loginRequired"}}, "modelCatalog": [opus, old]
    }));
    let unread = machine(json!({
        "modelCatalog": null,
        "orchestrationDefaults": {"models": [{"agent": "claude", "model": "claude-opus-4-8"}], "roles": []}
    }));
    for says_nothing in [logged_out, listing(json!([opus])), unread] {
        assert_eq!(of_others(&[folds.clone(), says_nothing.clone()]), both);
        assert_eq!(of_others(&[says_nothing, folds.clone()]), both);
    }
}

/// A working server whose `agent` lists the models `ids`.
fn lists(agent: &str, ids: &[&str]) -> MachineInfo {
    let models: Vec<Value> = (ids.iter())
        .map(|id| json!({"id": id, "name": id, "efforts": []}))
        .collect();
    machine(json!({"agents": {agent: {"canLaunch": true, "status": "available", "models": models}}}))
}

// 完了の条件 4 of 4rtofl/Gasho.GPUI#1282: those a newer one of their family is listed beside.
#[test]
fn the_models_of_codex_that_a_newer_one_follows_are_among_the_others() {
    let now = lists(
        CODEX,
        &[
            "gpt-6.3-astra",
            "gpt-6.2-astra",
            "gpt-6.2-sol",
            "gpt-6.1-terra",
            "gpt-6.1-sol",
            "gpt-6-astra",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-5.6-luna",
        ],
    );
    let old = [
        "codex//gpt-6.2-astra",
        "codex//gpt-6.1-sol",
        "codex//gpt-6-astra",
        "codex//gpt-6-sol",
        "codex//gpt-5.6-luna",
    ];
    assert_eq!(of_others(from_ref(&now)), old);

    // Not where a working server has none newer, whichever is first.
    let behind = lists(CODEX, &["gpt-6.2-astra", "gpt-6-astra"]);
    assert_eq!(of_others(&[now.clone(), behind.clone()]), &old[1..]);
    assert_eq!(of_others(&[behind, now]).len(), old.len() - 1);

    // By their numbers, and in any order; one with no version is not told to be older.
    let told = lists(CODEX, &["gpt-6.9-sol", "gpt-6.10-sol", "gpt-sol", "gpt-7"]);
    assert_eq!(of_others(&[told]), ["codex//gpt-6.9-sol"]);
}

// 完了の条件 5 of 4rtofl/Gasho.GPUI#1282.
#[test]
fn the_orchestrators_and_claude_s_models_of_antigravity_are_among_the_others() {
    let now = lists(
        ANTIGRAVITY,
        &[
            "gemini-4-neon",
            "gemini-4-carbon",
            "gemini-helium",
            "gemini-4-hydrogen",
            "gemini-pro-orchestrator-neon",
            "gemini-pro-orchestrator",
            "claude-opus-5-5",
            "claude-sonnet-5-5",
        ],
    );
    assert_eq!(
        of_others(&[now]),
        [
            "antigravity//gemini-pro-orchestrator-neon",
            "antigravity//gemini-pro-orchestrator",
            "antigravity//claude-opus-5-5",
            "antigravity//claude-sonnet-5-5",
        ]
    );
    let older = lists(ANTIGRAVITY, &["gemini-3.5-neon", "gemini-4-neon"]);
    assert_eq!(of_others(&[older]), ["antigravity//gemini-3.5-neon"]);
}

/// Codex on a working server, how it is and the models it lists.
fn codex(status: &str, models: Value) -> Value {
    json!({"agents": {"codex": {"canLaunch": true, "status": status, "models": models}}})
}

// 完了の条件 5.
#[test]
fn a_model_that_no_working_server_can_use_says_why() {
    let astra = of(CODEX, "gpt-6.3-astra");
    let good = machine(json!({}));
    let logged_out = machine(codex("loginRequired", json!([])));
    let without = machine(json!({"agents": {}}));
    let other = json!([{"id": "gpt-6", "name": "GPT-6", "efforts": []}]);
    let unlisted = machine(codex("available", other));

    assert_eq!(standing(from_ref(&good), &astra), Standing::Usable);
    assert_eq!(standing(from_ref(&logged_out), &astra), Standing::LoggedOut);
    assert_eq!(standing(from_ref(&without), &astra), Standing::NotInstalled);
    assert_eq!(standing(from_ref(&unlisted), &astra), Standing::NotListed);
    // Only where none can use it, and then what is nearest to its use.
    let one_can = [without.clone(), logged_out.clone(), good.clone()];
    assert_eq!(standing(&one_can, &astra), Standing::Usable);
    let none_can = [without.clone(), logged_out.clone()];
    assert_eq!(standing(&none_can, &astra), Standing::LoggedOut);
    assert_eq!(standing(&[unlisted, logged_out], &astra), Standing::NotListed);
    // A working server whose gasho-daemon cannot give work to it is none of them.
    let older = machine(json!({"orchestrationDefaults": null}));
    assert_eq!(standing(&[older, without], &astra), Standing::NotInstalled);

    assert_eq!(standing(from_ref(&good), &of(CLAUDE, "opus")), Standing::Usable);
    assert_eq!(standing(from_ref(&good), &of(CLAUDE, "fable")), Standing::NotListed);
    let claude_out = json!({"agents": {"claude": {"canLaunch": true, "status": "loginRequired"}}});
    let claude_out = machine(claude_out);
    assert_eq!(
        standing(from_ref(&claude_out), &of(CLAUDE, "opus")),
        Standing::LoggedOut
    );
    // An API connection has a key of its own.
    let api = |id: &str| ModelRef {
        account: Some(id.into()),
        ..of(CLAUDE, "qwen3")
    };
    assert_eq!(standing(&[claude_out], &api("api")), Standing::Usable);
    assert_eq!(standing(&[good], &api("gone")), Standing::NoAccount);
    for (standing, says) in [
        (Standing::NotInstalled, Some("Codex が入っていません")),
        (Standing::LoggedOut, Some("Codex にログインしていません")),
        (Standing::NotListed, Some("どの working server の一覧にもありません")),
        (Standing::Unread, None),
        (Standing::Usable, None),
    ] {
        assert_eq!(standing.why(&astra).as_deref(), says);
    }
}

// gasho-daemon reads the list of an agent besides Claude Code as work is first given (4rtofl/Gasho.Daemon#503): until
// then its models are not said to be unusable, and those built in are offered.
#[test]
fn the_models_of_an_agent_whose_list_is_not_read_yet_are_not_known_to_be_usable_or_not() {
    let astra = of(CODEX, "gpt-6.3-astra");
    let unread = machine(codex("available", json!([])));
    assert_eq!(standing(from_ref(&unread), &astra), Standing::Unread);
    assert_eq!(standing(from_ref(&unread), &of(CODEX, "gpt-7")), Standing::Unread);
    // One that says it cannot be used elsewhere is still not known here, and one that can use it settles it.
    let logged_out = machine(codex("loginRequired", json!([])));
    assert_eq!(standing(&[logged_out, unread.clone()], &astra), Standing::Unread);
    assert_eq!(
        standing(&[unread.clone(), machine(json!({}))], &astra),
        Standing::Usable
    );

    let offered = |machines: &[MachineInfo]| -> Vec<(String, bool)> {
        let of_codex = known(machines).into_iter().filter(|k| k.of.agent == CODEX);
        of_codex.map(|k| (k.name, k.efforts.is_some())).collect()
    };
    assert_eq!(offered(from_ref(&unread)), [("gpt-6.3-astra".to_owned(), false)]);
    assert_eq!(
        offered(&[unread, machine(json!({}))]),
        [("GPT-6.3 Astra".to_owned(), true)],
        "once, as it is listed"
    );
}

// 完了の条件 6: the form starts the orchestrator set as it is switched on, where it can start there.
#[test]
fn switched_on_the_form_picks_the_orchestrator_set_and_switched_off_what_it_had() {
    let set = |commander: Value| {
        let mut machines = Machines::default();
        let server: ServerInfo = serde_json::from_value(json!({"orchestration": {"commander": commander}})).unwrap();
        machines.server = Some(server);
        machines
    };
    let m1 = machine(json!({}));
    let codex = set(json!({"agent": "codex", "model": "gpt-6.3-astra"}));
    let picked = commander(&codex, &m1);
    assert_eq!(picked, Some(((Some(CODEX), None), Some("gpt-6.3-astra".to_owned()))));
    let mut picks = Picks::default();
    let before = (Some(CLAUDE), None);
    assert_eq!(picks.switch(before.clone(), picked.clone()), (Some(CODEX), None));
    assert!(picks.on);
    let asked = picks.launch(&codex, &m1, CODEX, None, 0.).unwrap();
    assert_eq!(asked.model.as_deref(), Some("gpt-6.3-astra"));
    assert_eq!(picks.switch((Some(CODEX), None), None), before);
    assert!(!picks.on);

    // Another agent picked meanwhile stays.
    picks.switch(before.clone(), picked);
    let other = (Some("antigravity"), None);
    assert_eq!(picks.switch(other.clone(), None), other);

    // An API connection where the working server has it; none set, or one that cannot start there, changes nothing.
    let api = set(json!({"agent": "claude", "account": "api"}));
    assert_eq!(
        commander(&api, &m1),
        Some(((Some(CLAUDE), Some("api".to_owned())), None))
    );
    let without = machine(json!({"agents": {}, "accounts": null}));
    assert_eq!(commander(&api, &without), None);
    assert_eq!(commander(&codex, &without), None);
    let qwen = json!({"qwen": {"canLaunch": true, "status": "available", "models": []}});
    let with_qwen = machine(json!({"agents": qwen}));
    assert_eq!(commander(&set(json!({"agent": "qwen"})), &with_qwen), None);
    assert_eq!(commander(&Machines::default(), &m1), None);
    assert_eq!(picks.switch(before.clone(), None), before);
}

// 完了の条件 1 and 2 of 4rtofl/Gasho.GPUI#1282.
#[test]
fn with_none_set_the_form_picks_the_orchestrator_built_in() {
    let mut with = built_in();
    with["commander"] = json!({"agent": "codex", "model": "gpt-6.3-astra"});
    let m1 = machine(json!({"orchestrationDefaults": with}));
    let older = machine(json!({"id": "m2", "daemonVersion": "1.299.0"}));
    let hub = |orchestration: Value, list: &[&MachineInfo]| {
        let mut machines = Machines::default();
        machines.server = Some(serde_json::from_value(json!({"orchestration": orchestration})).unwrap());
        machines.list = (list.iter().map(|m| (*m).clone()).collect::<Vec<_>>()).into();
        machines
    };
    let none_set = hub(json!({}), &[&older, &m1]);
    let built_in_one = Some(((Some(CODEX), None), Some("gpt-6.3-astra".to_owned())));
    assert_eq!(commander(&none_set, &m1), built_in_one);
    // As the settings say it, also on a working server whose gasho-daemon has none built in.
    assert_eq!(commander(&none_set, &older), built_in_one);
    assert_eq!(commander(&hub(json!({}), &[&older]), &older), None);
    // It cannot start there.
    assert_eq!(commander(&none_set, &machine(json!({"agents": {}}))), None);

    let opus = hub(json!({"commander": {"agent": "claude", "model": "opus"}}), &[&m1]);
    let opus_set = Some(((Some(CLAUDE), None), Some("opus".to_owned())));
    assert_eq!(commander(&opus, &m1), opus_set);
    // One set that cannot start there is not replaced by it.
    let neon = json!({"commander": {"agent": "antigravity", "model": "gemini-4-neon"}});
    assert_eq!(commander(&hub(neon, &[&m1]), &m1), None);
    // What is set is not known yet.
    let mut untold = none_set;
    untold.server = None;
    assert_eq!(commander(&untold, &m1), None);
}

// gasho-daemon looks the model up in the agent's list as it starts, and says why where it has none such: the one set is
// not left out because the list was not read yet.
#[test]
fn the_orchestrator_set_starts_with_its_model_also_before_its_agent_s_list_is_read() {
    let mut machines = Machines::default();
    let set = json!({"orchestration": {"commander": {"agent": "codex", "model": "gpt-6.3-astra"}}});
    machines.server = Some(serde_json::from_value(set).unwrap());
    let unread = machine(codex("available", json!([])));
    let mut picks = Picks::default();
    let names = |picks: &Picks, agent: &str| -> Vec<String> {
        let choices = picks.choices(&machines, &unread, agent, None, 0.);
        choices.into_iter().map(|c| c.name).collect()
    };
    let asked = |picks: &Picks| picks.launch(&machines, &unread, CODEX, None, 0.).unwrap().model;
    assert!(names(&picks, CODEX).is_empty());
    picks.switch((None, None), commander(&machines, &unread));
    assert_eq!(names(&picks, CODEX), ["既定", "gpt-6.3-astra"]);
    assert_eq!(asked(&picks).as_deref(), Some("gpt-6.3-astra"));
    // Its default can be picked, and the one set again.
    picks.pick_model(CODEX, None);
    assert_eq!(names(&picks, CODEX), ["既定", "gpt-6.3-astra"]);
    assert_eq!(asked(&picks), None);
    // It is Codex's alone, and is not sent where gasho-daemon does not take it.
    assert!(!names(&picks, CLAUDE).contains(&"gpt-6.3-astra".to_owned()));
    let mut older = unread.clone();
    older.can_launch_agent_model = false;
    assert!(picks.choices(&machines, &older, CODEX, None, 0.).is_empty());
}

#[test]
fn the_tags_typed_are_split_and_each_kept_once() {
    assert_eq!(
        split_tags(" 高速、 調査,高速 ，、\u{3000}計画"),
        ["高速", "調査", "計画"]
    );
    // The Arabic comma, which the field is filled in with where that is the language.
    assert_eq!(split_tags("بحث، مراجعة ،"), ["بحث", "مراجعة"]);
    assert!(split_tags(" 、").is_empty());
}
