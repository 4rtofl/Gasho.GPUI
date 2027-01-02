// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use super::*;

const SNAPSHOT: &str = r#"{"type":"snapshot","machines":[],"heartbeat":true}"#;

fn options() -> Options {
    Options {
        heartbeat: Duration::from_secs(25),
        pong_timeout: Duration::from_secs(8),
        min_backoff: Duration::from_secs(1),
        max_backoff: Duration::from_secs(15),
        ..Options::default()
    }
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

fn text(text: &str) -> SocketEvent {
    SocketEvent::Text(text.into())
}

fn cut() -> SocketEvent {
    SocketEvent::Closed {
        code: 1006,
        reason: String::new(),
    }
}

fn refused(status: Option<u16>) -> SocketEvent {
    SocketEvent::Failed {
        status,
        message: "refused".into(),
    }
}

/// A link that asks no health, open since `now`, with a snapshot that asks for the heartbeat.
fn open(now: Instant) -> Link {
    let mut link = Link::new(options(), false);
    assert_eq!(link.start(), [Step::Tell(Event::Connecting), Step::Open]);
    opened(&mut link, now);
    assert!(matches!(
        link.socket(link.attempt(), text(SNAPSHOT), now)[..],
        [Step::Tell(Event::Message(HubToClient::Snapshot { .. }))]
    ));
    link
}

fn opened(link: &mut Link, now: Instant) {
    let steps = link.socket(link.attempt(), SocketEvent::Open, now);
    assert_eq!(steps, [Step::Tell(Event::Connected)]);
}

fn is_reconnecting(steps: &[Step]) -> bool {
    matches!(steps, [Step::Tell(Event::Reconnecting { .. })])
}

/// Whether the link connects `wait` after `now`, and not before.
fn connects_after(link: &mut Link, wait: Duration, now: Instant) {
    assert_eq!(link.deadline(), Some(now + wait));
    assert_eq!(link.tick(now + wait - Duration::from_millis(1)), []);
    assert_eq!(link.tick(now + wait), [Step::Open]);
}

#[test]
fn waits_longer_after_each_attempt_that_fails_and_from_the_shortest_after_a_snapshot() {
    let mut now = Instant::now();
    let mut link = open(now);
    assert!(is_reconnecting(&link.socket(link.attempt(), cut(), now)));
    for wait in [1, 2, 4, 8, 15, 15] {
        connects_after(&mut link, secs(wait), now);
        now += secs(wait);
        assert!(is_reconnecting(&link.socket(link.attempt(), refused(None), now)));
    }
    connects_after(&mut link, secs(15), now);
    now += secs(15);
    opened(&mut link, now);
    // Cut before a snapshot: it goes on from where it was.
    assert!(is_reconnecting(&link.socket(link.attempt(), cut(), now)));
    connects_after(&mut link, secs(15), now);
    now += secs(15);
    opened(&mut link, now);
    link.socket(link.attempt(), text(SNAPSHOT), now);
    assert!(is_reconnecting(&link.socket(link.attempt(), cut(), now)));
    connects_after(&mut link, secs(1), now);
}

#[test]
fn stops_at_close_4401_and_at_401_from_the_handshake() {
    let now = Instant::now();
    let mut closed = open(now);
    let mut handshake = Link::new(options(), false);
    handshake.start();
    let unauthorized = SocketEvent::Closed {
        code: CLOSE_UNAUTHORIZED,
        reason: "unauthorized".into(),
    };
    for (link, event) in [(&mut closed, unauthorized), (&mut handshake, refused(Some(401)))] {
        let steps = link.socket(link.attempt(), event, now);
        assert_eq!(steps, [Step::Tell(Event::Unauthorized)]);
        assert_eq!((link.deadline(), link.online()), (None, None));
        assert_eq!(link.check(now), []);
        assert_eq!(link.tick(now + secs(60)), []);
    }
    // Another refusal is tried again.
    let mut link = Link::new(options(), false);
    link.start();
    assert!(is_reconnecting(&link.socket(link.attempt(), refused(Some(502)), now)));
    connects_after(&mut link, secs(1), now);
}

#[test]
fn what_was_queued_for_a_connection_that_ended_is_not_taken_by_the_next() {
    let mut now = Instant::now();
    let mut link = open(now);
    let first = link.online().expect("open");
    assert_eq!(link.takes(first, now), Ok(()));
    link.socket(first, cut(), now);
    // Nothing can be queued while it waits, and what was is dropped.
    assert_eq!(link.online(), None);
    assert_eq!(link.takes(first, now), Err(vec![]));
    now += secs(1);
    assert_eq!(link.tick(now), [Step::Open]);
    assert_eq!(link.takes(first, now), Err(vec![]));
    opened(&mut link, now);
    assert_eq!(link.takes(first, now), Err(vec![]));
    let second = link.online().expect("open again");
    assert_ne!(first, second);
    assert_eq!(link.takes(second, now), Ok(()));
    // Nor does what the first socket still says touch the second.
    assert_eq!(link.socket(first, cut(), now), []);
    assert_eq!(link.online(), Some(second));
}

#[test]
fn a_connection_that_does_not_answer_the_ping_is_lost_with_what_was_queued() {
    let now = Instant::now();
    let mut link = open(now);
    let attempt = link.attempt();
    assert_eq!(link.deadline(), Some(now + secs(25)));
    assert_eq!(link.tick(now + secs(25)), [Step::Send(PING.into())]);
    assert_eq!(link.deadline(), Some(now + secs(33)));
    assert_eq!(link.takes(attempt, now + secs(32)), Ok(()));
    // Queued on time, but looked at once the wait is over: it does not go out.
    let Err(steps) = link.takes(attempt, now + secs(33)) else {
        panic!("taken on a connection lost");
    };
    assert_eq!(
        steps,
        [Step::Close, Step::Tell(Event::Reconnecting { error: silent().told() })]
    );
    assert_eq!(link.takes(attempt, now + secs(33)), Err(vec![]));
    connects_after(&mut link, SILENT_WAIT, now + secs(33));
}

#[test]
fn any_message_answers_the_ping_until_the_wait_is_over() {
    let now = Instant::now();
    let mut link = open(now);
    link.tick(now + secs(25));
    let steps = link.socket(link.attempt(), text("{}"), now + secs(30));
    assert!(matches!(steps[..], [Step::Tell(Event::Unreadable(_))]), "{steps:?}");
    assert_eq!(link.deadline(), Some(now + secs(55)));
    link.tick(now + secs(55));
    let late = link.socket(link.attempt(), text(r#"{"type":"pong"}"#), now + secs(63));
    assert_eq!(late[0], Step::Close);
    assert_eq!(link.online(), None);
}

// 4rtofl/Gasho.Epic#1247.
#[test]
fn a_message_that_cannot_be_read_is_told_and_the_next_is_read_on_the_same_connection() {
    let now = Instant::now();
    let mut link = Link::new(options(), false);
    link.start();
    opened(&mut link, now);
    let unreadable = r#"{"type":"snapshot","machines":[{"id":"m1","name":{"ja":"desk"},"connected":true}]}"#;
    let steps = link.socket(link.attempt(), text(unreadable), now);
    assert!(
        matches!(&steps[..], [Step::Tell(told)] if !matches!(told, Event::Message(_) | Event::Reconnecting { .. })),
        "{steps:?}"
    );
    assert_eq!(link.online(), Some(link.attempt()));
    let removed = HubToClient::MachineRemoved { id: "m1".into() };
    assert_eq!(
        link.socket(link.attempt(), text(r#"{"type":"machine.removed","id":"m1"}"#), now),
        [Step::Tell(Event::Message(removed))]
    );
}

#[test]
fn a_check_connects_at_once_or_pings_at_once() {
    let mut now = Instant::now();
    let mut link = open(now);
    now += secs(3);
    assert_eq!(link.check(now), [Step::Send(PING.into())]);
    // The one sent is waited for, not sent twice.
    assert_eq!(link.check(now + secs(1)), []);
    link.socket(link.attempt(), cut(), now);
    connects_after(&mut link, secs(1), now);
    now += secs(1);
    link.socket(link.attempt(), refused(None), now);
    assert_eq!(link.check(now), [Step::Open]);
    // From the shortest wait on again.
    link.socket(link.attempt(), refused(None), now);
    connects_after(&mut link, secs(1), now);
    // Asked while connecting, and the attempt fails: the next one is at once.
    assert_eq!(link.check(now), []);
    let steps = link.socket(link.attempt(), refused(None), now);
    assert!(matches!(
        steps[..],
        [Step::Tell(Event::Reconnecting { .. }), Step::Open]
    ));
}

#[test]
fn asks_the_health_before_each_connection() {
    let now = Instant::now();
    let mut link = Link::new(options(), true);
    assert_eq!(link.start(), [Step::Tell(Event::Connecting), Step::AskHealth]);
    let first = link.attempt();
    assert!(is_reconnecting(&link.health(first, Err(Lost::app("down".into())), now)));
    assert_eq!(link.tick(now + secs(1)), [Step::AskHealth]);
    // The first's answer, late, is not the second's.
    assert_eq!(link.health(first, Ok(None), now), []);
    assert_eq!(link.health(link.attempt(), Ok(None), now), [Step::Open]);
    assert_eq!(
        link.socket(link.attempt(), SocketEvent::Open, now),
        [Step::Tell(Event::Protocol(None)), Step::Tell(Event::Connected)]
    );
}

#[test]
fn stopped_it_closes_the_socket_and_does_nothing_more() {
    let now = Instant::now();
    let mut link = open(now);
    assert_eq!(link.stop(), [Step::Close]);
    assert_eq!(link.stop(), []);
    assert_eq!(link.socket(link.attempt(), cut(), now), []);
    assert_eq!((link.online(), link.deadline()), (None, None));
    let mut waiting = open(now);
    waiting.socket(waiting.attempt(), cut(), now);
    assert_eq!(waiting.stop(), []);
    assert_eq!(waiting.tick(now + secs(60)), []);
}

// 4rtofl/Gasho.GPUI#1257: what the other side writes may be of a conversation, or a code to register with.
#[test]
fn the_log_has_the_code_and_the_stage_and_of_what_was_said_only_what_gasho_hub_always_says() {
    const SAID: &str = "registration failed: ABCD-1234";
    let closed = |code, reason: &str| Lost::Closed {
        code,
        reason: reason.into(),
    };
    for (lost, opened, logged) in [
        (
            closed(4401, "registration revoked"),
            true,
            "closed (4401: registration revoked)",
        ),
        (closed(4401, "registration revoked: 社外秘"), true, "closed (4401)"),
        (closed(4000, "社外秘"), true, "closed (4000)"),
        (closed(1005, ""), true, "closed"),
        (closed(1006, ""), true, "cut"),
        (
            Lost::Refused {
                status: 503,
                message: "社外秘".into(),
            },
            false,
            "not opened: HTTP 503",
        ),
        // What the page says, which may be anything.
        (Lost::page(SAID.into()), false, "not opened: no answer"),
        (Lost::page(SAID.into()), true, "cut"),
        // What the app always says itself.
        (Lost::app("too large".into()), true, "cut: too large"),
        (Lost::app("too slow".into()), false, "not opened: too slow"),
    ] {
        assert_eq!(lost.logged(opened), logged);
    }
    assert!(
        closed(4000, "社外秘").told().contains("社外秘"),
        "the screen is told it as before"
    );
    assert_eq!(Lost::page(SAID.into()).told(), SAID);
}
