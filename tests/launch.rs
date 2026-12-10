use gasho_gpui::launch::{Launch, LaunchFlow, LaunchOutcome, ago};
use gasho_gpui::state::{ClientToHub, CommandResult};

fn web() -> Launch {
    Launch {
        machine: "m1".into(),
        cwd: "/a/web".into(),
        name: Some("web".into()),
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
            request_id: "r1".into(),
            machine: "m1".into(),
            cwd: "/a/web".into(),
            name: Some("web".into()),
            trust: None,
            agent: None,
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
