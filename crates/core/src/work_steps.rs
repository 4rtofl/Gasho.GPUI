// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The steps of an agent's work as it wrote them with Gasho's tool set_steps (4rtofl/Gasho.Epic#702),
//! as gasho-web's `lib/work-steps.ts` puts them together from the calls of a turn:
//! gasho-daemon keeps nothing of them (it only checks a call's input), so the screen reads each call's input, the whole
//! list each time, and puts every other call of the turn into the step that was in progress when it was made.

use crate::markdown::js_space;
use crate::reply_turns::is_wait_input;

/// A step's state, as set_steps takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkStepStatus {
    Pending,
    InProgress,
    Completed,
}

impl WorkStepStatus {
    fn of(word: &str) -> Option<Self> {
        match word {
            "pending" => Some(Self::Pending),
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            _ => None,
        }
    }
}

/// A step of a list set_steps took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub title: String,
    pub status: WorkStepStatus,
}

/// A step with the calls made while it was in progress, oldest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkStep<C> {
    pub title: String,
    pub status: WorkStepStatus,
    pub calls: Vec<C>,
}

/// What the steps read of a tool call.
pub trait StepCall: Clone {
    fn name(&self) -> &str;
    /// Its input, as the records keep it (JSON, cut at 2,000 characters).
    fn input(&self) -> &str;
    /// gasho-daemon refused it: its result is an error.
    fn refused(&self) -> bool;
}

/// Whether a tool of `name` is set_steps: `mcp__gasho__set_steps`, as Claude Code and Codex name it and as gasho-daemon
/// names Antigravity's calls of it too; also any other name that ends in set_steps after a mark (or is set_steps
/// itself), as `gasho/set_steps` does (`/(^|[^A-Za-z0-9])set_steps$/`). The activity neither shows nor counts its calls,
/// whether their input could be read or not.
pub fn is_set_steps(name: &str) -> bool {
    name.strip_suffix("set_steps")
        .is_some_and(|before| before.chars().next_back().is_none_or(|c| !c.is_ascii_alphanumeric()))
}

/// The steps a call of set_steps sent, as gasho-daemon takes them (`planOf`); none for any other call, and for an input
/// it refuses or that cannot be read (cut short), which change nothing.
pub fn plan_of(name: &str, input: &str) -> Option<Vec<PlanStep>> {
    if !is_set_steps(name) {
        return None;
    }
    let input: serde_json::Value = serde_json::from_str(input).ok()?;
    let steps = input.get("steps")?.as_array().filter(|steps| !steps.is_empty())?;
    let plan = steps
        .iter()
        .map(|step| {
            let title = step.get("title")?.as_str()?.trim_matches(js_space);
            let status = WorkStepStatus::of(step.get("status")?.as_str()?)?;
            (!title.is_empty()).then(|| PlanStep {
                title: title.to_owned(),
                status,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let in_progress = plan
        .iter()
        .filter(|step| step.status == WorkStepStatus::InProgress)
        .count();
    (in_progress <= 1).then_some(plan)
}

/// A step put together, its calls with their order in the turn (those it was carried with first).
struct Building<C> {
    title: String,
    status: WorkStepStatus,
    calls: Vec<(isize, C)>,
}

/// Where a call goes: the step in progress; with none, the first not done; all done, the last.
fn at<C>(steps: &[Building<C>]) -> usize {
    (steps.iter().position(|s| s.status == WorkStepStatus::InProgress))
        .or_else(|| steps.iter().position(|s| s.status != WorkStepStatus::Completed))
        .unwrap_or(steps.len() - 1)
}

/// A new list over the steps before: each keeps the calls of the step before of the same title (the first not taken),
/// else of the one at its place; the calls of a step before that went nowhere go to the new step nearest its place.
fn replan<C>(before: Vec<Building<C>>, plan: Vec<PlanStep>) -> Vec<Building<C>> {
    let mut taken = vec![false; before.len()];
    let mut from: Vec<Option<usize>> = (plan.iter())
        .map(|p| {
            let i = (before.iter().enumerate()).position(|(j, b)| !taken[j] && b.title == p.title);
            if let Some(i) = i {
                taken[i] = true;
            }
            i
        })
        .collect();
    for k in 0..plan.len() {
        if from[k].is_none() && k < before.len() && !taken[k] && !plan.iter().any(|p| p.title == before[k].title) {
            from[k] = Some(k);
            taken[k] = true;
        }
    }
    let mut before: Vec<Option<Building<C>>> = before.into_iter().map(Some).collect();
    let mut next: Vec<Building<C>> = (plan.into_iter().zip(&from))
        .map(|(p, from)| Building {
            title: p.title,
            status: p.status,
            calls: from.and_then(|j| before[j].take()).map(|b| b.calls).unwrap_or_default(),
        })
        .collect();
    let last = next.len() - 1;
    for (j, b) in before.into_iter().enumerate() {
        if let Some(b) = b.filter(|_| !taken[j]) {
            next[j.min(last)].calls.extend(b.calls);
        }
    }
    for step in &mut next {
        step.calls.sort_by_key(|(order, _)| *order);
    }
    next
}

/// The steps of a turn from its calls, oldest first (those of `gasho-daemon session wait` left out by the caller,
/// `workSteps`): none while there is no list, none set in the turn nor `carried`. `carried`: the steps of the turn
/// before, which this one goes on with ([`carried_steps`]). A list gasho-daemon refused changes nothing. The calls
/// before the first list go to its first step (to the step in progress of `carried`).
pub fn work_steps<C: StepCall>(calls: &[C], carried: Option<&[WorkStep<C>]>) -> Option<Vec<WorkStep<C>>> {
    let mut steps: Option<Vec<Building<C>>> = carried.filter(|carried| !carried.is_empty()).map(|carried| {
        (carried.iter())
            .map(|s| Building {
                title: s.title.clone(),
                status: s.status,
                calls: s.calls.iter().map(|c| (-1, c.clone())).collect(),
            })
            .collect()
    });
    let mut before = Vec::new();
    for (i, call) in calls.iter().enumerate() {
        let order = i as isize;
        if is_set_steps(call.name()) {
            let Some(plan) = plan_of(call.name(), call.input()).filter(|_| !call.refused()) else {
                continue;
            };
            steps = Some(match steps.take() {
                Some(steps) => replan(steps, plan),
                None => {
                    let mut steps: Vec<Building<C>> = (plan.into_iter())
                        .map(|p| Building {
                            title: p.title,
                            status: p.status,
                            calls: Vec::new(),
                        })
                        .collect();
                    steps[0].calls.append(&mut before);
                    steps
                }
            });
        } else if let Some(steps) = &mut steps {
            let to = at(steps);
            steps[to].calls.push((order, call.clone()));
        } else {
            before.push((order, call.clone()));
        }
    }
    steps.map(|steps| {
        (steps.into_iter())
            .map(|s| WorkStep {
                title: s.title,
                status: s.status,
                calls: s.calls.into_iter().map(|(_, c)| c).collect(),
            })
            .collect()
    })
}

/// The steps a turn goes on with from the turn before (`before`: its steps, put together the same way), when it ended
/// waiting to go on (`waited`, a call of `gasho-daemon session wait`) with steps not done (`carriedSteps`).
pub fn carried_steps<C>(before: Option<Vec<WorkStep<C>>>, waited: bool) -> Option<Vec<WorkStep<C>>> {
    before.filter(|steps| waited && steps.iter().any(|s| s.status != WorkStepStatus::Completed))
}

/// The steps the next turn goes on with, from the calls of the turns before it, oldest first (`carriedInto`): each
/// turn's steps go on from those it was carried, and the last one's are carried when it waited with steps not done.
pub fn carried_into<'a, C: StepCall + 'a>(turns: impl IntoIterator<Item = &'a [C]>) -> Option<Vec<WorkStep<C>>> {
    let mut carry = None;
    for calls in turns {
        let own: Vec<C> = calls.iter().filter(|c| !is_wait_input(c.input())).cloned().collect();
        let waited = own.len() < calls.len();
        carry = carried_steps(work_steps(&own, carry.as_deref()), waited);
    }
    carry
}

/// The steps a turn's card shows beside it once the turn is over while the agent waits to go on (`waitingSteps`,
/// 4rtofl/Gasho.Epic#734): those of its own calls (its calls of `gasho-daemon session wait` among them, left out here)
/// over `carried`, put together as [`work_steps`] does, when some are not done; none otherwise, and the turn shows as
/// it did before.
pub fn waiting_steps<C: StepCall>(calls: &[C], carried: Option<&[WorkStep<C>]>) -> Option<Vec<WorkStep<C>>> {
    let own: Vec<C> = calls.iter().filter(|c| !is_wait_input(c.input())).cloned().collect();
    work_steps(&own, carried).filter(|steps| steps.iter().any(|s| s.status != WorkStepStatus::Completed))
}

/// How far the steps are, as their heading says it (「4 / 6」): the step now, counted from 1, of all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepsProgress {
    pub at: usize,
    pub of: usize,
}

/// How far `steps` are (`stepsProgress`): at the step in progress; with none, the first not done; all done, the last.
pub fn steps_progress<C>(steps: &[WorkStep<C>]) -> StepsProgress {
    let at = (steps.iter().position(|s| s.status == WorkStepStatus::InProgress))
        .or_else(|| steps.iter().position(|s| s.status != WorkStepStatus::Completed))
        .map_or(steps.len(), |i| i + 1);
    StepsProgress { at, of: steps.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Clone, Debug, PartialEq)]
    struct Use {
        id: &'static str,
        name: String,
        input: String,
        refused: bool,
    }

    impl StepCall for Use {
        fn name(&self) -> &str {
            &self.name
        }
        fn input(&self) -> &str {
            &self.input
        }
        fn refused(&self) -> bool {
            self.refused
        }
    }

    fn set_steps_named(id: &'static str, steps: &[(&str, &str)], name: &str) -> Use {
        let steps: Vec<_> = steps
            .iter()
            .map(|(title, status)| json!({"title": title, "status": status}))
            .collect();
        Use {
            id,
            name: name.into(),
            input: json!({ "steps": steps }).to_string(),
            refused: false,
        }
    }

    fn set_steps(id: &'static str, steps: &[(&str, &str)]) -> Use {
        set_steps_named(id, steps, "mcp__gasho__set_steps")
    }

    fn bash(id: &'static str, command: &str) -> Use {
        Use {
            id,
            name: "Bash".into(),
            input: json!({ "command": command }).to_string(),
            refused: false,
        }
    }

    /// A command as Antigravity's `run_command` takes it.
    fn run_command(id: &'static str, command: &str) -> Use {
        Use {
            id,
            name: "run_command".into(),
            input: json!({ "CommandLine": command }).to_string(),
            refused: false,
        }
    }

    fn plan(call: &Use) -> Option<Vec<PlanStep>> {
        plan_of(&call.name, &call.input)
    }

    fn titles(steps: Option<Vec<WorkStep<Use>>>) -> Option<Vec<(String, WorkStepStatus, Vec<&'static str>)>> {
        steps.map(|steps| {
            (steps.into_iter())
                .map(|s| (s.title, s.status, s.calls.iter().map(|c| c.id).collect()))
                .collect()
        })
    }

    fn step(
        title: &str,
        status: WorkStepStatus,
        calls: &[&'static str],
    ) -> (String, WorkStepStatus, Vec<&'static str>) {
        (title.into(), status, calls.to_vec())
    }

    use WorkStepStatus::{Completed, InProgress, Pending};

    #[test]
    fn set_steps_is_told_by_its_name_whichever_agent_s_record_it_is_in() {
        for name in [
            "mcp__gasho__set_steps",
            "set_steps",
            "gasho/set_steps",
            "gasho_set_steps",
        ] {
            assert!(is_set_steps(name), "{name}");
        }
        for name in ["Bash", "reset_steps", "mcp__gasho__set_steps_old"] {
            assert!(!is_set_steps(name), "{name}");
        }
    }

    #[test]
    fn a_list_is_taken_as_gasho_daemon_takes_it() {
        assert_eq!(
            plan(&set_steps("a", &[(" 読む ", "completed"), ("書く", "in_progress")])),
            Some(vec![
                PlanStep {
                    title: "読む".into(),
                    status: Completed
                },
                PlanStep {
                    title: "書く".into(),
                    status: InProgress
                },
            ])
        );
        // An empty title, two steps in progress, a state it does not know, and an input cut short change nothing.
        assert_eq!(plan(&set_steps("a", &[(" ", "pending")])), None);
        assert_eq!(
            plan(&set_steps("a", &[("a", "in_progress"), ("b", "in_progress")])),
            None
        );
        assert_eq!(plan(&set_steps("a", &[("a", "done")])), None);
        let cut = set_steps("a", &[("a", "pending")]);
        assert_eq!(plan_of(&cut.name, &cut.input[..20]), None);
        assert_eq!(plan(&set_steps("a", &[])), None);
        assert_eq!(plan(&bash("b", "ls")), None);
    }

    #[test]
    fn each_call_goes_to_the_step_in_progress_when_it_was_made() {
        let calls = [
            bash("c0", "git fetch"),
            set_steps("s1", &[("読む", "in_progress"), ("書く", "pending")]),
            bash("c1", "cat a"),
            set_steps("s2", &[("読む", "completed"), ("書く", "in_progress")]),
            bash("c2", "vim a"),
        ];
        // Those before the first list go to its first step.
        assert_eq!(
            titles(work_steps(&calls, None)),
            Some(vec![
                step("読む", Completed, &["c0", "c1"]),
                step("書く", InProgress, &["c2"])
            ])
        );
        // No list, no steps.
        assert_eq!(work_steps(&[bash("c0", "ls")], None), None);
    }

    #[test]
    fn a_list_refused_changes_nothing_and_a_new_list_keeps_each_step_s_calls_by_its_title() {
        let refused = Use {
            refused: true,
            ..set_steps("s2", &[("全部", "in_progress")])
        };
        let calls = [
            set_steps("s1", &[("読む", "in_progress"), ("書く", "pending")]),
            bash("c1", "cat a"),
            refused,
            bash("c2", "cat b"),
            set_steps(
                "s3",
                &[("調べる", "completed"), ("読む", "completed"), ("書く", "in_progress")],
            ),
            bash("c3", "vim a"),
        ];
        assert_eq!(
            titles(work_steps(&calls, None)),
            Some(vec![
                step("調べる", Completed, &[]),
                step("読む", Completed, &["c1", "c2"]),
                step("書く", InProgress, &["c3"]),
            ])
        );
    }

    // gasho-web's `replan`: a step renamed in its place keeps its calls; those of a step dropped go to the nearest.
    #[test]
    fn a_step_renamed_keeps_its_calls_and_those_of_a_step_dropped_go_to_the_nearest() {
        let calls = [
            set_steps("s1", &[("a", "completed"), ("b", "completed"), ("c", "in_progress")]),
            bash("c1", "1"),
            set_steps("s2", &[("A", "completed"), ("c", "in_progress")]),
            bash("c2", "2"),
        ];
        // `a` is renamed `A` in its place; `b`, with no call, is dropped.
        assert_eq!(
            titles(work_steps(&calls, None)),
            Some(vec![step("A", Completed, &[]), step("c", InProgress, &["c1", "c2"])])
        );
        let calls = [
            set_steps("s1", &[("a", "in_progress"), ("b", "pending"), ("c", "pending")]),
            bash("c1", "1"),
            set_steps("s2", &[("a", "completed"), ("b", "pending"), ("c", "in_progress")]),
            bash("c2", "2"),
            set_steps("s3", &[("x", "in_progress")]),
        ];
        // `a` and `c` dropped for `x`: `a`'s calls are its place's, `c`'s go to the last there is.
        assert_eq!(
            titles(work_steps(&calls, None)),
            Some(vec![step("x", InProgress, &["c1", "c2"])])
        );
    }

    #[test]
    fn a_turn_goes_on_with_the_steps_of_the_turn_before_when_it_waited_with_steps_not_done() {
        let plan = set_steps(
            "s1",
            &[
                ("出す", "completed"),
                ("CI を待つ", "in_progress"),
                ("報告する", "pending"),
            ],
        );
        let wait = bash("w1", "gasho-daemon session wait --for CI --then 報告");
        let turn = [plan.clone(), bash("c1", "gh pr create"), wait.clone()];
        let carried = carried_into([&turn[..]]);
        assert_eq!(
            titles(carried.clone()),
            Some(vec![
                step("出す", Completed, &[]),
                step("CI を待つ", InProgress, &["c1"]),
                step("報告する", Pending, &[]),
            ])
        );
        // The next turn's calls go to the step in progress of the carried ones.
        assert_eq!(
            titles(work_steps(&[bash("c2", "gh run view")], carried.as_deref())).map(|s| s[1].clone()),
            Some(step("CI を待つ", InProgress, &["c1", "c2"]))
        );
        // Not when it did not wait, nor when every step was done.
        assert_eq!(carried_into([&[plan.clone(), bash("c1", "gh pr create")][..]]), None);
        let done = set_steps("s2", &[("出す", "completed")]);
        assert_eq!(carried_into([&[done, wait.clone()][..]]), None);
        // A chain of waits: the turn between, with no list, carries them on.
        let between = [bash("c3", "gh run view"), wait.clone()];
        assert_eq!(
            titles(carried_into([&[plan, wait][..], &between[..]])).map(|s| s[1].clone()),
            Some(step("CI を待つ", InProgress, &["c3"]))
        );
    }

    // gasho-web's `waitingSteps` (4rtofl/Gasho.Epic#734).
    #[test]
    fn the_steps_beside_a_card_while_the_agent_waits_are_there_only_with_a_step_not_done() {
        let wait = bash("w", "gasho-daemon session wait --for CI --then 報告");
        let plan = set_steps(
            "s",
            &[
                ("PR を出す", "completed"),
                ("CI を待つ", "in_progress"),
                ("報告する", "pending"),
            ],
        );
        // Its calls of wait left out.
        assert_eq!(
            titles(waiting_steps(
                &[plan.clone(), bash("a", "gh pr create"), wait.clone()],
                None
            )),
            Some(vec![
                step("PR を出す", Completed, &[]),
                step("CI を待つ", InProgress, &["a"]),
                step("報告する", Pending, &[]),
            ])
        );
        // Every step done, no list, or a refused one: none.
        let done = set_steps("s", &[("PR を出す", "completed")]);
        assert_eq!(waiting_steps(&[done, wait.clone()], None), None);
        assert_eq!(waiting_steps(&[bash("a", "ls"), wait.clone()], None), None);
        let refused = Use {
            refused: true,
            ..plan.clone()
        };
        assert_eq!(waiting_steps(&[refused, wait.clone()], None), None);
        // A turn with no list of its own goes on with those carried.
        let carried = work_steps(&[plan], None);
        assert_eq!(
            titles(waiting_steps(&[bash("b", "gh run view"), wait], carried.as_deref())).map(|s| s[1].clone()),
            Some(step("CI を待つ", InProgress, &["b"]))
        );
    }

    // Antigravity's calls (4rtofl/Gasho.GPUI#1289).
    #[test]
    fn a_turn_of_antigravity_that_waits_shows_its_steps_and_carries_them_into_the_next() {
        let turn = [
            set_steps(
                "s",
                &[
                    ("PR を出す", "completed"),
                    ("CI を待つ", "in_progress"),
                    ("報告する", "pending"),
                ],
            ),
            run_command("a", "gh pr create"),
            run_command("w", "gasho-daemon session wait --for CI --then 報告"),
        ];
        // Its call of wait is in no step.
        let steps = Some(vec![
            step("PR を出す", Completed, &[]),
            step("CI を待つ", InProgress, &["a"]),
            step("報告する", Pending, &[]),
        ]);
        assert_eq!(titles(waiting_steps(&turn, None)), steps);
        let carried = carried_into([&turn[..]]);
        assert_eq!(titles(carried.clone()), steps);
        // The next turn's calls go to the step in progress of the carried ones.
        assert_eq!(
            titles(work_steps(&[run_command("b", "gh run view")], carried.as_deref())).map(|s| s[1].clone()),
            Some(step("CI を待つ", InProgress, &["a", "b"]))
        );
        // Not when it did not wait.
        assert_eq!(carried_into([&turn[..2]]), None);
    }

    #[test]
    fn a_refused_list_of_antigravity_leaves_the_steps_before_it_to_show_and_to_carry() {
        let refused = Use {
            refused: true,
            ..set_steps("s2", &[("CI を待つ", "completed"), ("報告する", "completed")])
        };
        let turn = [
            set_steps("s1", &[("CI を待つ", "in_progress"), ("報告する", "pending")]),
            run_command("a", "gh pr create"),
            refused,
            run_command("b", "gh run view"),
            run_command("w", "gasho-daemon session wait --for CI --then 報告"),
        ];
        let steps = Some(vec![
            step("CI を待つ", InProgress, &["a", "b"]),
            step("報告する", Pending, &[]),
        ]);
        assert_eq!(titles(waiting_steps(&turn, None)), steps);
        assert_eq!(titles(carried_into([&turn[..]])), steps);
    }

    // gasho-web's `stepsProgress`.
    #[test]
    fn how_far_the_steps_are_is_the_step_now_else_the_first_not_done_else_the_last() {
        let progress = |statuses: &[WorkStepStatus]| {
            let steps: Vec<WorkStep<Use>> = (statuses.iter().enumerate())
                .map(|(i, &status)| WorkStep {
                    title: i.to_string(),
                    status,
                    calls: Vec::new(),
                })
                .collect();
            steps_progress(&steps)
        };
        assert_eq!(
            progress(&[Completed, Completed, InProgress, Pending]),
            StepsProgress { at: 3, of: 4 }
        );
        assert_eq!(progress(&[Completed, Pending, Pending]), StepsProgress { at: 2, of: 3 });
        assert_eq!(progress(&[Completed, Completed]), StepsProgress { at: 2, of: 2 });
    }
}
