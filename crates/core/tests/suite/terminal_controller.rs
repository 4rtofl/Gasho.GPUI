// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::state::{ClientToHub, HubToClient};
use gasho_gpui_core::terminal::{REQUEST_PREFIX, Size, Status};
use gasho_gpui_core::terminal_controller::{Folder, Received, RequestId, TerminalController, TerminalKey};

fn folder(machine: &str) -> Folder {
    Folder {
        machine: machine.into(),
        session_id: "s1".into(),
    }
}

/// Asks for the shell of `key` on m1: the request it is asked for as.
fn ask(controller: &mut TerminalController, key: TerminalKey) -> RequestId {
    controller.open(key, folder("m1")).expect("it waits to be opened").0
}

fn opened(request: &RequestId, terminal: &str) -> HubToClient {
    answer(request.as_str(), "m1", Some(terminal), None)
}

fn answer(request: &str, machine: &str, terminal: Option<&str>, error: Option<&str>) -> HubToClient {
    HubToClient::TerminalOpened {
        request_id: request.into(),
        machine: machine.into(),
        terminal: terminal.map(Into::into),
        error: error.map(Into::into),
    }
}

fn output(terminal: &str, data: &str) -> HubToClient {
    HubToClient::TerminalOutput {
        terminal: terminal.into(),
        data: data.into(),
        reset: false,
    }
}

fn exit(terminal: &str, error: Option<&str>) -> HubToClient {
    HubToClient::TerminalExit {
        terminal: terminal.into(),
        code: None,
        error: error.map(Into::into),
    }
}

/// `terminal` closed, and nothing on the screen changed.
fn only_closes(terminal: &str) -> Received {
    Received {
        replies: vec![ClientToHub::TerminalClose {
            terminal: terminal.into(),
        }],
        ..Received::default()
    }
}

fn status(controller: &TerminalController, key: TerminalKey) -> &Status {
    &controller.terminal(key).expect("it is on the screen").status
}

fn open_as(id: &str) -> Status {
    Status::Open(id.into())
}

#[test]
fn a_terminal_is_asked_for_once_and_takes_the_answer_to_its_request() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let terminal = controller.terminal_mut(key).unwrap();
    assert!(terminal.resize(Size::new(100, 30)).is_none());

    let (request, message) = controller.open(key, folder("m1")).unwrap();
    assert!(request.as_str().starts_with(REQUEST_PREFIX));
    assert_eq!(
        message,
        ClientToHub::TerminalOpen {
            request_id: request.as_str().into(),
            plugin: "p".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            cols: 100,
            rows: 30,
        }
    );
    assert!(controller.open(key, folder("m1")).is_none(), "it is opening");

    // What was typed meanwhile goes to the shell as it opens.
    controller.terminal_mut(key).unwrap().type_keys("ls\r");
    assert_eq!(
        controller.receive(opened(&request, "t1")),
        Received {
            terminal: Some(key),
            shell_ended: false,
            replies: vec![ClientToHub::TerminalInput {
                terminal: "t1".into(),
                data: "ls\r".into(),
            }],
        }
    );
    assert_eq!(status(&controller, key), &open_as("t1"));
    assert!(controller.open(key, folder("m1")).is_none(), "it is open");
}

#[test]
fn an_answer_that_comes_after_it_was_opened_again_is_closed() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let first = ask(&mut controller, key);
    assert_eq!(controller.timed_out(&first), Some(key));
    controller.terminal_mut(key).unwrap().retry();
    let second = ask(&mut controller, key);

    assert_eq!(controller.receive(opened(&first, "late")), only_closes("late"));
    assert!(controller.terminal(key).unwrap().pending(second.as_str()));
    assert_eq!(controller.receive(opened(&second, "t2")).terminal, Some(key));
    assert_eq!(status(&controller, key), &open_as("t2"));
}

#[test]
fn an_answer_that_comes_after_the_one_asked_for_later_leaves_that_one_open() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let first = ask(&mut controller, key);
    controller.timed_out(&first);
    controller.terminal_mut(key).unwrap().retry();
    let second = ask(&mut controller, key);

    controller.receive(opened(&second, "t2"));
    assert_eq!(controller.receive(opened(&first, "late")), only_closes("late"));
    assert_eq!(status(&controller, key), &open_as("t2"));
    // Nor is what the shell of the late one writes, or its end, taken for this one's.
    assert_eq!(controller.receive(output("late", "stale")), Received::default());
    assert_eq!(controller.receive(exit("late", None)), Received::default());
    assert_eq!(controller.terminal(key).unwrap().screen().contents(), "");
    assert_eq!(status(&controller, key), &open_as("t2"));
}

#[test]
fn an_answer_that_comes_after_the_time_for_it_is_closed() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    assert_eq!(controller.timed_out(&request), Some(key));
    let failed = Status::Failed("応答がありませんでした。".into());
    assert_eq!(status(&controller, key), &failed);
    assert_eq!(controller.receive(opened(&request, "late")), only_closes("late"));
    assert_eq!(status(&controller, key), &failed);
}

#[test]
fn the_time_for_an_answer_that_came_or_is_of_an_earlier_request_does_nothing() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let first = ask(&mut controller, key);
    controller.disconnected();
    let second = ask(&mut controller, key);
    assert_eq!(controller.timed_out(&first), None);
    assert!(controller.terminal(key).unwrap().pending(second.as_str()));

    controller.receive(opened(&second, "t2"));
    assert_eq!(controller.timed_out(&second), None);
    assert_eq!(status(&controller, key), &open_as("t2"));
}

#[test]
fn a_terminal_off_the_screen_is_closed_now_or_as_its_answer_comes() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    controller.receive(opened(&request, "t1"));
    assert_eq!(
        controller.remove(key),
        Some(ClientToHub::TerminalClose { terminal: "t1".into() })
    );
    assert!(controller.terminal(key).is_none());

    // gasho-hub gives its ID only as it answers: there is nothing to close by yet.
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    assert_eq!(controller.remove(key), None);
    // The panel opened again before the answer to the one closed.
    let again = controller.add("p".into());
    assert_ne!(again, key);
    let second = ask(&mut controller, again);
    assert_eq!(controller.receive(opened(&request, "late")), only_closes("late"));
    assert_eq!(controller.receive(opened(&second, "t2")).terminal, Some(again));
}

#[test]
fn an_answer_from_another_working_server_is_closed_and_the_terminal_goes_on_waiting() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    assert_eq!(
        controller.receive(answer(request.as_str(), "m2", Some("elsewhere"), None)),
        only_closes("elsewhere")
    );
    assert!(controller.terminal(key).unwrap().pending(request.as_str()));
}

#[test]
fn a_late_answer_without_a_terminal_and_an_answer_to_others_close_nothing() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    controller.timed_out(&request);
    for message in [
        answer(request.as_str(), "m1", None, Some("上限です")),
        answer(request.as_str(), "m1", Some("t1"), Some("上限です")),
        answer("gpui-7", "m1", Some("t1"), None),
        HubToClient::Unrecognized,
    ] {
        assert_eq!(controller.receive(message), Received::default());
    }
}

#[test]
fn a_refusal_and_a_request_that_could_not_be_sent_are_said_and_it_can_be_opened_again() {
    let mut controller = TerminalController::default();
    let key = controller.add("p".into());
    let request = ask(&mut controller, key);
    let received = controller.receive(answer(request.as_str(), "m1", None, Some("上限です")));
    assert_eq!(received.terminal, Some(key));
    assert_eq!(status(&controller, key), &Status::Failed("上限です".into()));
    assert!(controller.open(key, folder("m1")).is_none(), "not until 開き直す");

    controller.terminal_mut(key).unwrap().retry();
    let request = ask(&mut controller, key);
    assert_eq!(controller.not_sent(&request, "未接続です".into()), Some(key));
    assert_eq!(status(&controller, key), &Status::Failed("未接続です".into()));
}

#[test]
fn after_a_disconnect_those_open_or_opening_wait_to_be_opened_again() {
    let mut controller = TerminalController::default();
    let [open, opening, ended] = [(); 3].map(|()| controller.add("p".into()));
    let request = ask(&mut controller, open);
    controller.receive(opened(&request, "t1"));
    let lost = ask(&mut controller, opening);
    let request = ask(&mut controller, ended);
    controller.receive(opened(&request, "t3"));
    controller.receive(exit("t3", None));

    controller.disconnected();
    assert_eq!(status(&controller, open), &Status::Waiting);
    assert_eq!(status(&controller, opening), &Status::Waiting);
    assert!(matches!(status(&controller, ended), Status::Exited(_)));

    let again = ask(&mut controller, opening);
    assert_eq!(controller.receive(opened(&lost, "late")), only_closes("late"));
    assert_eq!(controller.receive(opened(&again, "t4")).terminal, Some(opening));
}

#[test]
fn each_of_several_terminals_takes_its_own_messages_whatever_their_order() {
    let mut controller = TerminalController::default();
    let [one, two] = [(); 2].map(|()| controller.add("p".into()));
    let first = ask(&mut controller, one);
    let second = ask(&mut controller, two);
    assert_eq!(controller.receive(opened(&second, "t2")).terminal, Some(two));
    assert_eq!(controller.receive(opened(&first, "t1")).terminal, Some(one));

    assert_eq!(controller.receive(output("t2", "two")).terminal, Some(two));
    assert_eq!(controller.terminal(one).unwrap().screen().contents(), "");
    assert_eq!(controller.terminal(two).unwrap().screen().contents(), "two");
}

#[test]
fn a_shell_ends_by_itself_only_without_an_error() {
    for (error, shell_ended) in [(None, true), (Some("切断されました"), false)] {
        let mut controller = TerminalController::default();
        let key = controller.add("p".into());
        let request = ask(&mut controller, key);
        controller.receive(opened(&request, "t1"));
        assert_eq!(
            controller.receive(exit("t1", error)),
            Received {
                terminal: Some(key),
                shell_ended,
                replies: vec![],
            }
        );
        assert!(matches!(status(&controller, key), Status::Exited(_)));
        assert_eq!(controller.remove(key), None, "nothing is left to close");
    }
}
