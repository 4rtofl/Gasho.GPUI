// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::launch::{
    Launch, LaunchFlow, LaunchOutcome, Orchestration, account_choices, agent_choices, form_account, launch_account,
    launch_agent, launch_menu, launch_title, offers_agent_choice,
};
use gasho_gpui_core::state::{
    ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, CommandResult, HubToClient, MachineInfo, Machines, QWEN,
};
use serde_json::{Value, json};

fn web() -> Launch {
    Launch {
        account: None,
        machine: "m1".into(),
        cwd: "/a/web".into(),
        name: Some("web".into()),
        agent: None,
        orchestration: None,
    }
}

fn needs_trust() -> CommandResult {
    CommandResult {
        ok: false,
        error: Some("Claude Code asks whether to trust the folder".into()),
        needs_trust: true,
        trust_warnings: vec!["allows Bash(rm:*)".into()],
        ..CommandResult::default()
    }
}

fn started(session_id: &str) -> CommandResult {
    CommandResult {
        ok: true,
        session_id: Some(session_id.into()),
        ..CommandResult::default()
    }
}

#[test]
fn the_first_launch_carries_no_trust_and_the_agreed_one_trust_true() {
    assert_eq!(
        web().message("r1", false, &Machines::default(), false),
        ClientToHub::SessionLaunch {
            account: None,
            request_id: "r1".into(),
            machine: "m1".into(),
            cwd: "/a/web".into(),
            name: Some("web".into()),
            agent: None,
            trust: None,
            model: None,
            effort: None,
            profile: None,
            tables: false,
            browser: false,
            g2rusl: false,
            orchestration: false,
            gassho_mode: None,
        }
    );
    let ClientToHub::SessionLaunch { trust, .. } = web().message("r2", true, &Machines::default(), false) else {
        panic!()
    };
    assert_eq!(trust, Some(true));
}

#[test]
fn launch_choices_follow_the_working_servers_agents() {
    let mut machines = Machines::default();
    for (id, name, agents) in [
        (
            "both",
            "両方",
            json!({"codex": {"canLaunch": true, "status": "available"}}),
        ),
        (
            "login",
            "未ログイン",
            json!({"codex": {"canLaunch": true, "status": "loginRequired"}}),
        ),
        (
            "unknown",
            "状態不明",
            json!({"codex": {"canLaunch": true, "status": "unknown"}}),
        ),
        ("legacy", "古いサーバー", json!({"codex": {"status": "available"}})),
    ] {
        let message: HubToClient = serde_json::from_value(json!({
            "type": "machine",
            "machine": {"id": id, "name": name, "connected": true, "canLaunch": true, "agents": agents}
        }))
        .unwrap();
        machines.apply(message);
    }
    let machine = |id| machines.list.iter().find(|m| m.id == id).unwrap();
    let choices = |id| agent_choices(machine(id)).collect::<Vec<_>>();
    assert!(offers_agent_choice(machine("both")));
    assert_eq!(choices("both"), [(CLAUDE, None), (CODEX, None)]);
    assert_eq!(
        choices("login"),
        [
            (CLAUDE, None),
            (CODEX, Some("未ログイン で codex login を実行すると使えます。".into()))
        ]
    );
    assert_eq!(
        choices("unknown"),
        [
            (CLAUDE, None),
            (CODEX, Some("状態不明 の Codex の状態を確かめられません。".into()))
        ]
    );
    assert!(!offers_agent_choice(machine("legacy")));
    assert_eq!(choices("legacy"), [(CLAUDE, None)]);
    assert_eq!(launch_agent(machine("login"), Some(CODEX), None), CLAUDE);
    assert_eq!(launch_agent(machine("unknown"), None, Some(CODEX)), CLAUDE);
    assert_eq!(launch_agent(machine("both"), Some(CODEX), None), CODEX);
    // gasho-web's `launchTitle`: the agent a 「＋」 starts, only where another can be picked.
    assert_eq!(
        launch_title(machine("legacy"), None, "app で新しいセッションを起動"),
        "app で新しいセッションを起動"
    );
    assert_eq!(
        launch_title(machine("both"), Some(CODEX), "app で新しいセッションを起動"),
        "app で新しいセッションを起動：Codex（右クリックか長押しで、エージェントを選べます）"
    );
    assert_eq!(
        launch_title(machine("login"), Some(CODEX), "app で新しいセッションを起動"),
        "app で新しいセッションを起動：Claude Code（右クリックか長押しで、エージェントを選べます）",
        "the default agent cannot be used there"
    );
}

// Gasho offers no Qwen Code (the trial feature qwen-code), though gasho-daemon tells of it whenever it finds it.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_offers_no_qwen_code() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "canLaunch": true,
        "agents": {"qwen": {"canLaunch": true, "status": "available"}}
    }))
    .unwrap();
    assert_eq!(agent_choices(&machine).collect::<Vec<_>>(), [(CLAUDE, None)]);
    assert!(launch_menu(&machine).is_empty());
    assert_eq!(launch_agent(&machine, None, Some(QWEN)), CLAUDE);
    assert_eq!(launch_agent(&machine, Some(QWEN), None), CLAUDE);
}

#[cfg(feature = "canary")]
#[test]
fn qwen_code_can_be_picked_only_while_the_daemon_offers_it() {
    let mut machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "canLaunch": true,
        "agents": {"qwen": {"canLaunch": true, "status": "available"}}
    }))
    .unwrap();
    assert_eq!(
        agent_choices(&machine).collect::<Vec<_>>(),
        [(CLAUDE, None), (QWEN, None)]
    );
    assert_eq!(launch_menu(&machine)[1], (QWEN, None, vec![]));
    assert_eq!(launch_agent(&machine, None, Some(QWEN)), QWEN);
    let mut launch = web();
    launch.agent = Some(launch_agent(&machine, Some(QWEN), None).into());
    let message = serde_json::to_value(launch.message("r1", false, &Machines::default(), false)).unwrap();
    assert_eq!(message["agent"], "qwen");

    machine.agents.remove(QWEN);
    assert_eq!(agent_choices(&machine).collect::<Vec<_>>(), [(CLAUDE, None)]);
    assert!(launch_menu(&machine).is_empty());
    assert_eq!(launch_agent(&machine, None, Some(QWEN)), CLAUDE);
    assert_eq!(launch_agent(&machine, Some(QWEN), None), CLAUDE);
}

// Qwen Code is "logged in" once a model is written in its settings (gasho-web's `agentProblem`): not logged in, it
// says where to write them rather than a command to run.
#[cfg(feature = "canary")]
#[test]
fn qwen_code_not_logged_in_says_to_set_its_model() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "canLaunch": true,
        "agents": {"qwen": {"canLaunch": true, "status": "loginRequired"}}
    }))
    .unwrap();
    assert_eq!(
        agent_choices(&machine).collect::<Vec<_>>(),
        [
            (CLAUDE, None),
            (
                QWEN,
                Some("desk の ~/.qwen/ に、使うモデルと API キーを設定すると使えます。".into())
            )
        ]
    );
}

#[test]
fn a_launch_uses_the_shared_default_until_an_agent_is_picked() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "local", "connected": true, "canLaunch": true,
        "agents": {
            "codex": {"canLaunch": true, "status": "available"},
            "antigravity": {"canLaunch": true, "status": "available"}
        }
    }))
    .unwrap();
    assert_eq!(
        agent_choices(&machine).collect::<Vec<_>>(),
        [(CLAUDE, None), (CODEX, None), (ANTIGRAVITY, None)]
    );
    let message = |picked, default| {
        let launch = Launch {
            agent: Some(launch_agent(&machine, picked, default).into()),
            ..web()
        };
        serde_json::to_value(launch.message("r1", false, &Machines::default(), false)).unwrap()
    };
    let claude = json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a/web","name":"web"});
    assert_eq!(message(None, None), claude);
    assert_eq!(message(Some(CLAUDE), Some(CODEX)), claude);
    let mut codex = claude;
    codex["agent"] = json!(CODEX);
    assert_eq!(message(None, Some(CODEX)), codex);
    assert_eq!(message(Some(CODEX), Some(ANTIGRAVITY)), codex);
    assert_eq!(message(Some(ANTIGRAVITY), Some(CODEX))["agent"], ANTIGRAVITY);
}

#[test]
fn a_launch_that_needs_trust_waits_for_the_person_and_is_sent_again_only_when_agreed() {
    let mut flow = LaunchFlow::default();
    flow.sent(web(), "r1".into(), false);
    assert!(flow.is_sending());
    assert_eq!(flow.to_trust(), None);
    assert_eq!(flow.result("r1", &needs_trust()), Some(LaunchOutcome::NeedsTrust));
    assert_eq!(
        flow,
        LaunchFlow::NeedsTrust {
            launch: web(),
            warnings: vec!["allows Bash(rm:*)".into()],
        }
    );
    // Agreed: the same launch, sent again with trust.
    let launch = flow.to_trust().cloned().unwrap();
    assert_eq!(launch, web());
    flow.sent(launch, "r2".into(), true);
    assert_eq!(
        flow.result("r2", &started("s9")),
        Some(LaunchOutcome::Started {
            machine: "m1".into(),
            session_id: Some("s9".into()),
        })
    );
    assert_eq!(flow, LaunchFlow::Idle);
}

#[test]
fn declining_to_trust_sends_nothing_again() {
    let mut flow = LaunchFlow::default();
    flow.sent(web(), "r1".into(), false);
    flow.result("r1", &needs_trust());
    flow.cancel();
    assert_eq!(flow, LaunchFlow::Idle);
    assert_eq!(flow.to_trust(), None);
}

#[test]
fn a_trusted_launch_that_still_needs_trust_fails_instead_of_asking_again() {
    let mut flow = LaunchFlow::default();
    flow.sent(web(), "r2".into(), true);
    assert_eq!(
        flow.result("r2", &needs_trust()),
        Some(LaunchOutcome::Failed(
            "Claude Code asks whether to trust the folder".into()
        ))
    );
    assert_eq!(flow, LaunchFlow::Idle);
}

#[test]
fn takes_only_the_result_of_its_own_request() {
    let mut flow = LaunchFlow::default();
    assert_eq!(flow.result("r1", &started("s1")), None);
    flow.sent(web(), "r1".into(), false);
    assert_eq!(flow.result("other", &started("s1")), None);
    assert!(flow.is_sending());
    assert_eq!(
        flow.result("r1", &CommandResult::default()),
        Some(LaunchOutcome::Failed("起動できませんでした。".into()))
    );
    // Cancel does nothing while sending.
    flow.sent(web(), "r3".into(), false);
    flow.cancel();
    assert!(flow.is_sending());
    assert_eq!(
        flow.result(
            "r3",
            &CommandResult {
                ok: true,
                ..CommandResult::default()
            }
        ),
        Some(LaunchOutcome::Started {
            machine: "m1".into(),
            session_id: None,
        })
    );
}

#[test]
fn a_lost_connection_forgets_the_launch_sent_but_not_the_question_to_trust() {
    let mut flow = LaunchFlow::default();
    assert!(!flow.connection_lost());
    flow.sent(web(), "r1".into(), false);
    assert!(flow.connection_lost());
    assert_eq!(flow, LaunchFlow::Idle);
    flow.sent(web(), "r2".into(), false);
    flow.result("r2", &needs_trust());
    assert!(!flow.connection_lost());
    assert!(flow.to_trust().is_some());
}

fn with_accounts(can_pick: bool, accounts: Value) -> MachineInfo {
    serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "canPickAccount": can_pick,
        "accounts": {"claude": {"accounts": accounts}, "codex": {"accounts": accounts}},
    }))
    .unwrap()
}

fn account(id: &str, status: &str, default: bool) -> Value {
    json!({"id": id, "status": status, "default": default})
}

#[test]
fn accounts_are_offered_where_one_can_be_picked_among_several() {
    let two = json!([account("a1", "available", false), account("home", "available", true)]);
    let ids = |machine: &MachineInfo, agent| {
        account_choices(machine, agent)
            .into_iter()
            .map(|a| a.id.clone())
            .collect::<Vec<_>>()
    };
    let machine = with_accounts(true, two.clone());
    assert_eq!(ids(&machine, CLAUDE), ["home", "a1"]);
    // Codex has a capability of its own.
    assert!(ids(&machine, CODEX).is_empty());
    let mut codex = machine.clone();
    codex.can_pick_codex_account = true;
    assert_eq!(ids(&codex, CODEX), ["home", "a1"]);
    codex.can_pick_account = false;
    assert!(ids(&codex, CLAUDE).is_empty());
    assert_eq!(ids(&codex, CODEX), ["home", "a1"]);
    assert!(ids(&with_accounts(false, two), CLAUDE).is_empty());
    let one_usable = json!([
        account("a1", "loginRequired", false),
        account("home", "available", true)
    ]);
    assert!(ids(&with_accounts(true, one_usable), CLAUDE).is_empty());
}

#[test]
fn a_launch_carries_the_account_picked_while_it_is_offered() {
    let machine = with_accounts(
        true,
        json!([account("home", "available", true), account("a1", "available", false)]),
    );
    assert_eq!(launch_account(&machine, CLAUDE, None), None);
    assert_eq!(launch_account(&machine, CLAUDE, Some("a1")).as_deref(), Some("a1"));
    assert_eq!(launch_account(&machine, CLAUDE, Some("gone")), None);
    assert_eq!(launch_account(&machine, CODEX, Some("a1")), None);
    let mut codex = machine.clone();
    codex.can_pick_codex_account = true;
    let launch = Launch {
        agent: Some(CODEX.into()),
        account: launch_account(&codex, CODEX, Some("a1")),
        ..web()
    };
    assert_eq!(
        serde_json::to_value(launch.message("r1", false, &Machines::default(), false)).unwrap(),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a/web","name":"web","agent":"codex","account":"a1"})
    );
    let launch = Launch {
        account: launch_account(&machine, CLAUDE, Some("a1")),
        ..web()
    };
    assert_eq!(
        serde_json::to_value(launch.message("r1", true, &Machines::default(), false)).unwrap()["account"],
        "a1"
    );
}

fn api(id: &str, name: &str, model: &str) -> Value {
    json!({"id": id, "status": "available", "default": false, "api": {"name": name, "model": model}})
}

// 「使えるアカウントが API 接続 1 件だけのとき、4 箇所でそのアカウントを選べ、送るペイロードが Web と同じになる」:
// gasho-web's `pickableAccounts` offers an API connection even alone (it is never the default), the launch form starts
// with it, and the 「＋」's menu, the past conversations and the fork send it as picked.
#[test]
fn an_api_connection_alone_is_offered_and_a_session_is_started_with_it() {
    let alone = with_accounts(
        true,
        json!([account("home", "loginRequired", true), api("q1", "社内", "qwen3")]),
    );
    let ids: Vec<String> = account_choices(&alone, CLAUDE)
        .into_iter()
        .map(|a| a.id.clone())
        .collect();
    assert_eq!(ids, ["q1"]);
    let menu: Vec<_> = launch_menu(&alone)
        .into_iter()
        .map(|(agent, problem, accounts)| {
            (
                agent,
                problem,
                accounts.iter().map(|a| a.id.clone()).collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(menu, [(CLAUDE, None, vec!["q1".to_owned()])]);
    // Nothing picked in the launch form: the first offered, as there is no default among them, is sent.
    let launch = Launch {
        account: form_account(&alone, CLAUDE, None),
        ..web()
    };
    assert_eq!(
        serde_json::to_value(launch.message("r1", false, &Machines::default(), false)).unwrap()["account"],
        "q1"
    );
    // The 「＋」's menu and the past conversations send the one picked.
    assert_eq!(launch_account(&alone, CLAUDE, Some("q1")).as_deref(), Some("q1"));
    // Where it cannot be picked, it is not offered.
    let unpickable = with_accounts(
        false,
        json!([account("home", "loginRequired", true), api("q1", "社内", "qwen3")]),
    );
    assert!(account_choices(&unpickable, CLAUDE).is_empty());
    assert_eq!(form_account(&unpickable, CLAUDE, None), None);
}

// gasho-web's `accountField` of the launch form: the account picked, else the default, else the first offered, is sent
// only when it is not the default.
#[test]
fn the_launch_form_sends_the_account_only_when_it_is_not_the_default() {
    let two = with_accounts(
        true,
        json!([account("home", "available", true), account("a1", "available", false)]),
    );
    assert_eq!(form_account(&two, CLAUDE, None), None);
    assert_eq!(
        form_account(&two, CLAUDE, Some("home")),
        None,
        "the default picked back"
    );
    assert_eq!(form_account(&two, CLAUDE, Some("a1")).as_deref(), Some("a1"));
    assert_eq!(form_account(&two, CLAUDE, Some("gone")), None);
    // No default among those offered: the first is sent even when none is picked.
    let no_default = with_accounts(
        true,
        json!([
            account("home", "loginRequired", true),
            account("a1", "available", false),
            account("a2", "available", false)
        ]),
    );
    assert_eq!(form_account(&no_default, CLAUDE, None).as_deref(), Some("a1"));
    assert_eq!(form_account(&no_default, CLAUDE, Some("a2")).as_deref(), Some("a2"));
}

/// gasho-web's `LaunchMenu`: what a 「＋」's right-click offers, by agent, its problem, and its accounts besides the default.
#[test]
fn a_plus_has_a_menu_only_where_another_agent_or_account_can_be_picked() {
    let menu = |machine: &MachineInfo| {
        launch_menu(machine)
            .into_iter()
            .map(|(agent, problem, accounts)| {
                let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
                (agent, problem, ids)
            })
            .collect::<Vec<_>>()
    };
    let two = json!([account("home", "available", true), account("a1", "available", false)]);
    assert!(
        menu(&with_accounts(false, two.clone())).is_empty(),
        "Claude Code alone, with its default"
    );
    assert_eq!(
        menu(&with_accounts(true, two.clone())),
        [(CLAUDE, None, vec!["a1".to_owned()])]
    );
    let with_codex = |status: &str| -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "desk", "connected": true, "canLaunch": true,
            "canPickAccount": true, "canPickCodexAccount": true,
            "agents": {"codex": {"canLaunch": true, "status": status}},
            "accounts": {"claude": {"accounts": two}, "codex": {"accounts": two}},
        }))
        .unwrap()
    };
    assert_eq!(
        menu(&with_codex("available")),
        [
            (CLAUDE, None, vec!["a1".to_owned()]),
            (CODEX, None, vec!["a1".to_owned()])
        ]
    );
    assert_eq!(
        menu(&with_codex("loginRequired")),
        [
            (CLAUDE, None, vec!["a1".to_owned()]),
            (
                CODEX,
                Some("desk で codex login を実行すると使えます。".to_owned()),
                vec![]
            )
        ],
        "an agent that cannot start offers no account"
    );
}

// reply-data-table: Gasho Canary starts its sessions asking gasho-daemon to have tables written as `data-table` blocks
// (`tables`), on a working server whose gasho-daemon says it takes it (`canLaunchTables`, 4rtofl/Gasho.Daemon#352): an
// older one refuses the launch. Gasho asks nothing, and the message is as before.
#[test]
fn a_launch_asks_for_tables_in_gasho_canary_only_where_gasho_daemon_takes_them() {
    let on = |can: Value| {
        let mut machines = Machines::default();
        machines.list = vec![
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "canLaunchTables": can}))
                .unwrap(),
        ]
        .into();
        serde_json::to_value(web().message("r1", false, &machines, false)).unwrap()
    };
    let takes = on(json!(true));
    if cfg!(feature = "canary") {
        assert_eq!(takes["tables"], true);
    } else {
        assert!(takes.get("tables").is_none());
    }
    for older in [json!(false), Value::Null] {
        assert!(on(older.clone()).get("tables").is_none(), "{older}");
    }
    // A working server not known.
    assert!(
        serde_json::to_value(web().message("r1", false, &Machines::default(), false))
            .unwrap()
            .get("tables")
            .is_none()
    );
}

// integrated-browser (4rtofl/Gasho.GPUI#818's conditions 7, 9): Gasho Canary starts its sessions asking gasho-daemon for
// the tools of the session's browser (`browser`), on a working server whose gasho-daemon says it takes it
// (`canLaunchBrowser`): an older one refuses the launch. Gasho asks nothing, and the message is as before.
#[test]
fn a_launch_asks_for_the_browser_s_tools_in_gasho_canary_only_where_gasho_daemon_takes_them() {
    let on = |more: Value| {
        let mut machine = json!({"id": "m1", "name": "box", "connected": true, "canBrowser": true});
        (machine.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        let mut machines = Machines::default();
        machines.list = vec![serde_json::from_value(machine).unwrap()].into();
        serde_json::to_value(web().message("r1", false, &machines, false)).unwrap()
    };
    let takes = on(json!({"canLaunchBrowser": true}));
    if cfg!(feature = "canary") {
        assert_eq!(takes["browser"], true);
    } else {
        assert!(takes.get("browser").is_none());
    }
    for older in [
        json!({}),
        json!({"canLaunchBrowser": false}),
        json!({"canLaunchBrowser": null}),
    ] {
        assert_eq!(
            on(older.clone()),
            serde_json::to_value(web().message("r1", false, &Machines::default(), false)).unwrap(),
            "{older}: as on a working server not known, which is asked for nothing"
        );
    }
    // Whichever way it is started: an orchestrator is given them, and refused them, as any other session.
    let mut machines = Machines::default();
    let machine = json!({"id": "m1", "name": "box", "connected": true, "canBrowser": true, "canLaunchBrowser": true,
        "canLaunchOrchestration": true, "canLaunchAgentModel": true});
    machines.list = vec![serde_json::from_value(machine).unwrap()].into();
    let sent = serde_json::to_value(orchestrator(CLAUDE, Some("opus")).message("r1", false, &machines, false)).unwrap();
    assert_eq!(sent["orchestration"], true);
    assert_eq!(sent.get("browser").is_some(), cfg!(feature = "canary"));
}

// g2rusl (4rtofl/Gasho.GPUI#785, 完了の条件 1 と 14): Gasho Canary asks gasho-daemon to tell the agent of the cards
// (`g2rusl`), where the working server's gasho-daemon says it takes it (`canLaunchG2rusl`, 4rtofl/Gasho.Daemon#410): an
// older one refuses the launch. Gasho asks nothing.
#[test]
fn a_launch_asks_for_cards_in_gasho_canary_only_where_gasho_daemon_takes_them() {
    let on = |can: Value| {
        let mut machines = Machines::default();
        machines.list = vec![
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "canLaunchG2rusl": can}))
                .unwrap(),
        ]
        .into();
        serde_json::to_value(web().message("r1", false, &machines, false)).unwrap()
    };
    let takes = on(json!(true));
    if cfg!(feature = "canary") {
        assert_eq!(takes["g2rusl"], true);
    } else {
        assert!(takes.get("g2rusl").is_none());
    }
    // Tables are asked for on their own.
    assert!(takes.get("tables").is_none());
    for older in [json!(false), Value::Null] {
        assert!(on(older.clone()).get("g2rusl").is_none(), "{older}");
    }
    assert!(
        serde_json::to_value(web().message("r1", false, &Machines::default(), false))
            .unwrap()
            .get("g2rusl")
            .is_none()
    );
}

/// [`web`] of `agent` as an orchestrator on `model`.
fn orchestrator(agent: &str, model: Option<&str>) -> Launch {
    Launch {
        agent: Some(agent.into()),
        orchestration: Some(Orchestration {
            model: model.map(Into::into),
        }),
        ..web()
    }
}

// orchestration (4rtofl/Gasho.Epic#1735): `orchestration` and the model go with a launch that asks for them alone; one
// that does not is as before, also on a working server whose gasho-daemon takes both.
#[test]
fn a_launch_says_orchestration_and_its_model_only_when_it_asks_for_them() {
    let mut machines = Machines::default();
    machines.list = vec![
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "canLaunchOrchestration": true, "canLaunchAgentModel": true
        }))
        .unwrap(),
    ]
    .into();
    let sent = |launch: Launch| serde_json::to_value(launch.message("r1", false, &machines, false)).unwrap();
    let before = json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a/web","name":"web"});
    assert_eq!(sent(web()), before);

    let mut on = before;
    on["orchestration"] = json!(true);
    assert_eq!(sent(orchestrator(CLAUDE, None)), on);
    on["model"] = json!("opus");
    assert_eq!(sent(orchestrator(CLAUDE, Some("opus"))), on);
    for (agent, model) in [(CODEX, "gpt-6"), (ANTIGRAVITY, "gemini-4-pro")] {
        on["agent"] = json!(agent);
        on["model"] = json!(model);
        assert_eq!(sent(orchestrator(agent, Some(model))), on);
    }
}

#[test]
fn a_launch_sent_again_once_trusted_keeps_orchestration_and_its_model() {
    let mut flow = LaunchFlow::default();
    flow.sent(orchestrator(CLAUDE, Some("opus")), "r1".into(), false);
    assert_eq!(flow.result("r1", &needs_trust()), Some(LaunchOutcome::NeedsTrust));
    let again = flow.to_trust().expect("asked whether to trust the folder");
    let sent = serde_json::to_value(again.message("r2", true, &Machines::default(), false)).unwrap();
    assert_eq!(
        (&sent["trust"], &sent["orchestration"], &sent["model"]),
        (&json!(true), &json!(true), &json!("opus"))
    );
}
