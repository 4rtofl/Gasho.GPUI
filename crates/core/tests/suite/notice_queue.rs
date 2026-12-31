// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use gasho_gpui_core::notice_queue::{NoticeId, NoticeQueue};
use web_time::Instant;

const SECOND: Duration = Duration::from_secs(1);

fn shown<T: Copy>(queue: &NoticeQueue<T>) -> Vec<T> {
    queue.iter().map(|(_, notice)| *notice).collect()
}

#[test]
fn notices_are_shown_in_the_order_they_were_pushed() {
    let mut queue = NoticeQueue::new(4);
    assert_eq!((shown(&queue), queue.next_deadline()), (vec![], None));

    let first = queue.push("a", None);
    let second = queue.push("b", None);
    assert_eq!((first.dropped, second.dropped), (None, None));
    assert_eq!(queue.iter().collect::<Vec<_>>(), [(first.id, &"a"), (second.id, &"b")]);
}

#[test]
fn past_the_most_the_oldest_is_dropped_and_handed_back() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(2);
    // One with no deadline, as an error's, goes as any other.
    let first = queue.push("a", None).id;
    queue.push("b", Some(start + SECOND));

    assert_eq!(queue.push("c", None).dropped, Some("a"));
    assert_eq!(shown(&queue), ["b", "c"]);
    assert_eq!(queue.cancel(first), None);

    assert_eq!(queue.push("d", None).dropped, Some("b"));
    assert_eq!(queue.next_deadline(), None, "the deadline went with its notice");
}

#[test]
fn a_notice_ends_at_its_own_deadline_and_not_before() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(4);
    // One with a button is there longer than one pushed after it; one of an error stays.
    queue.push("button", Some(start + 12 * SECOND));
    queue.push("error", None);
    queue.push("info", Some(start + 6 * SECOND));

    assert_eq!(queue.next_deadline(), Some(start + 6 * SECOND));
    assert!(queue.expire(start + 6 * SECOND - Duration::from_nanos(1)).is_empty());
    assert_eq!(queue.expire(start + 6 * SECOND), ["info"]);
    assert!(queue.expire(start + 6 * SECOND).is_empty(), "handed over once");

    assert_eq!(queue.next_deadline(), Some(start + 12 * SECOND));
    assert_eq!(queue.expire(start + 60 * SECOND), ["button"]);
    assert_eq!((shown(&queue), queue.next_deadline()), (vec!["error"], None));
}

#[test]
fn notices_whose_deadlines_passed_together_end_in_the_order_they_were_pushed() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(4);
    queue.push("a", Some(start + 2 * SECOND));
    queue.push("b", Some(start + SECOND));
    assert_eq!(queue.expire(start + 3 * SECOND), ["a", "b"]);
}

#[test]
fn a_cancelled_notice_is_handed_back_and_never_ends() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(4);
    let first = queue.push("a", Some(start + SECOND)).id;
    queue.push("b", Some(start + 2 * SECOND));

    assert_eq!(queue.cancel(first), Some("a"));
    assert_eq!(queue.cancel(first), None, "it is gone already");
    assert_eq!(
        (shown(&queue), queue.next_deadline()),
        (vec!["b"], Some(start + 2 * SECOND))
    );
    assert_eq!(queue.expire(start + 2 * SECOND), ["b"]);
}

#[test]
fn a_notice_that_ended_cannot_be_cancelled_nor_another_in_its_place() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(1);
    let ended = queue.push("a", Some(start)).id;
    assert_eq!(queue.expire(start), ["a"]);

    let next = queue.push("b", None).id;
    assert_ne!(ended, next);
    assert_eq!(queue.cancel(ended), None);
    assert_eq!(shown(&queue), ["b"]);
}

#[test]
fn a_deadline_can_be_put_off_and_taken_away() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(4);
    let id = queue.push("a", Some(start + 6 * SECOND)).id;

    // Pointed at, it stays for as long as it is.
    assert!(queue.set_deadline(id, None));
    assert_eq!(queue.next_deadline(), None);
    assert!(queue.expire(start + 60 * SECOND).is_empty());

    // Let go, it has its whole time again.
    assert!(queue.set_deadline(id, Some(start + 66 * SECOND)));
    assert_eq!(queue.next_deadline(), Some(start + 66 * SECOND));
    assert_eq!(queue.expire(start + 66 * SECOND), ["a"]);
    assert!(!queue.set_deadline(id, None), "it is gone");
}

#[test]
fn those_due_are_told_and_stay_until_they_are_taken_out() {
    let start = Instant::now();
    let mut queue = NoticeQueue::new(4);
    let last = queue.push("a", Some(start + 2 * SECOND)).id;
    let first = queue.push("b", Some(start + SECOND)).id;
    queue.push("error", None);
    let due = |queue: &NoticeQueue<_>, now| queue.due(now).collect::<Vec<_>>();

    assert_eq!(due(&queue, start + SECOND - Duration::from_nanos(1)), []);
    assert_eq!(due(&queue, start + SECOND), [first]);
    assert_eq!(due(&queue, start + 60 * SECOND), [last, first], "as they were pushed");
    assert_eq!(shown(&queue), ["a", "b", "error"], "none is taken out");

    // Put off as it is due, one is not taken out with the others.
    assert!(queue.set_deadline(first, Some(start + 4 * SECOND)));
    assert_eq!(due(&queue, start + 3 * SECOND), [last]);
    assert_eq!(queue.expire(start + 3 * SECOND), ["a"]);
    assert_eq!(due(&queue, start + 4 * SECOND), [first]);
}

/// What can happen to a queue in [`every_notice_leaves_once`].
#[derive(Debug, Clone, Copy)]
enum Act {
    Push(Option<u32>),
    CancelOldest,
    CancelNewest,
    /// The first pushed of all, which may be gone.
    CancelFirst,
    Hold,
    LetGo,
    Pass,
}

const ACTS: [Act; 9] = [
    Act::Push(None),
    Act::Push(Some(1)),
    Act::Push(Some(2)),
    Act::CancelOldest,
    Act::CancelNewest,
    Act::CancelFirst,
    Act::Hold,
    Act::LetGo,
    Act::Pass,
];

/// Every run of 5 acts, for each number of notices shown at most from 0 to 3: the queue answers as a plain list of what
/// is shown does, and each notice pushed leaves it once, whichever way, or is still shown.
#[test]
fn every_notice_leaves_once() {
    const ACTS_IN_A_RUN: u32 = 5;
    let start = Instant::now();
    for most in 0..=3 {
        for run in 0..ACTS.len().pow(ACTS_IN_A_RUN) {
            let acts: Vec<Act> = (0..ACTS_IN_A_RUN)
                .map(|i| ACTS[run / ACTS.len().pow(i) % ACTS.len()])
                .collect();
            let mut queue = NoticeQueue::new(most);
            // The notices are the numbers from 0, in the order pushed.
            let mut ids: Vec<NoticeId> = Vec::new();
            let mut model: Vec<(usize, Option<Instant>)> = Vec::new();
            let mut left: Vec<usize> = Vec::new();
            let mut now = start;
            for act in &acts {
                match *act {
                    Act::Push(lasts) => {
                        let n = ids.len();
                        let until = lasts.map(|seconds| now + seconds * SECOND);
                        model.push((n, until));
                        let dropped = (model.len() > most).then(|| model.remove(0).0);
                        let pushed = queue.push(n, until);
                        assert_eq!(pushed.dropped, dropped, "{most} {acts:?}");
                        ids.push(pushed.id);
                        left.extend(dropped);
                    }
                    Act::CancelOldest | Act::CancelNewest | Act::CancelFirst => {
                        let of = match act {
                            Act::CancelOldest => model.first().map(|(n, _)| *n),
                            Act::CancelNewest => model.last().map(|(n, _)| *n),
                            _ => (!ids.is_empty()).then_some(0),
                        };
                        let Some(n) = of else { continue };
                        let at = model.iter().position(|(m, _)| *m == n);
                        let cancelled = at.map(|at| model.remove(at).0);
                        assert_eq!(queue.cancel(ids[n]), cancelled, "{most} {acts:?}");
                        left.extend(cancelled);
                    }
                    Act::Hold | Act::LetGo => {
                        let until = matches!(act, Act::LetGo).then(|| now + SECOND);
                        let Some((n, deadline)) = model.first_mut() else {
                            continue;
                        };
                        *deadline = until;
                        assert!(queue.set_deadline(ids[*n], until), "{most} {acts:?}");
                    }
                    Act::Pass => {
                        now += SECOND;
                        let over = |until: Option<Instant>| until.is_some_and(|until| until <= now);
                        let ended: Vec<usize> = (model.iter().filter(|(_, until)| over(*until)))
                            .map(|(n, _)| *n)
                            .collect();
                        let due: Vec<NoticeId> = ended.iter().map(|n| ids[*n]).collect();
                        assert_eq!(queue.due(now).collect::<Vec<_>>(), due, "{most} {acts:?}");
                        model.retain(|(_, until)| !over(*until));
                        assert_eq!(queue.expire(now), ended, "{most} {acts:?}");
                        left.extend(ended);
                    }
                }
                let expected: Vec<usize> = model.iter().map(|(n, _)| *n).collect();
                assert_eq!(shown(&queue), expected, "{most} {acts:?}");
                assert_eq!(
                    queue.next_deadline(),
                    model.iter().filter_map(|(_, until)| *until).min()
                );
            }
            left.extend(shown(&queue));
            left.sort_unstable();
            assert_eq!(left, (0..ids.len()).collect::<Vec<_>>(), "{most} {acts:?}");
        }
    }
}
