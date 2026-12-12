use gasho_gpui::launch::{
    Launch, LaunchFlow, LaunchOutcome, account_choices, agent_choices, ago, launch_account, launch_agent, launch_menu,
    launch_title, offers_agent_choice,
};
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, CommandResult, HubToClient, MachineInfo, Machines};
use serde_json::{Value, json};

fn web() -> Launch {
    Launch {
        account: None,
        machine: "m1".into(),
        cwd: "/a/web".into(),
        name: Some("web".into()),
        agent: None,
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
        web().message("r1", false),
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
        }
    );
    let ClientToHub::SessionLaunch { trust, .. } = web().message("r2", true) else {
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
        serde_json::to_value(launch.message("r1", false)).unwrap()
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
        Some(LaunchOutcome::Failed("理由は不明です".into()))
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

#[test]
fn says_how_long_ago() {
    let now = 1_700_000_000_000.;
    assert_eq!(ago(now + 5_000., now), "たった今");
    assert_eq!(ago(now - 59_000., now), "たった今");
    assert_eq!(ago(now - 60_000., now), "1 分前");
    assert_eq!(ago(now - 59. * 60_000., now), "59 分前");
    assert_eq!(ago(now - 3. * 3_600_000., now), "3 時間前");
    assert_eq!(ago(now - 2. * 86_400_000., now), "2 日前");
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
        serde_json::to_value(launch.message("r1", false)).unwrap(),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a/web","name":"web","agent":"codex","account":"a1"})
    );
    let launch = Launch {
        account: launch_account(&machine, CLAUDE, Some("a1")),
        ..web()
    };
    assert_eq!(
        serde_json::to_value(launch.message("r1", true)).unwrap()["account"],
        "a1"
    );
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
