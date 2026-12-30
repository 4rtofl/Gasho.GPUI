// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::path::Path;
use std::sync::Mutex;

use gasho_gpui_core::auth_session::{SessionGen, accept};
use gasho_gpui_core::config::{self, Device};
use gasho_gpui_core::connection_controller::{
    Attempt, ConnectionController, HubEndpoint, HubEndpointProvider, Link, Phase, Retry, Step, check,
};
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub::{self, Error, Me};
use gasho_gpui_core::session::Connected;
use gasho_gpui_core::ws::Event;
use gasho_gpui_test_support::{Reply, Server, closed_url, health, not_found, temp_dir};

type Controller = ConnectionController<HubEndpoint>;

fn connected() -> Connected {
    Connected {
        server: "http://hub.example".into(),
        me: Me {
            id: "dev1".into(),
            name: "desk".into(),
        },
        device: Device {
            device_id: "dev1".into(),
            token: "tok1".into(),
            name: "desk".into(),
        },
    }
}

fn url(url: &str) -> HubEndpoint {
    HubEndpoint::Url(url.into())
}

fn lost() -> Event {
    Event::Reconnecting { error: "lost".into() }
}

/// What the phase is, in a word.
fn phase<P: HubEndpointProvider>(controller: &ConnectionController<P>) -> &'static str {
    match controller.phase() {
        Phase::SignedOut { why: None } => "signed out",
        Phase::SignedOut {
            why: Some(Error::Unauthorized),
        } => "signed out: 401",
        Phase::SignedOut { why: Some(_) } => "signed out: refused",
        Phase::Registering => "registering",
        Phase::Checking => "checking",
        Phase::Retrying {
            retry: Retry::Waiting, ..
        } => "retrying: waiting",
        Phase::Retrying {
            retry: Retry::Trying, ..
        } => "retrying: trying",
        Phase::Connected {
            link: Link::Connecting, ..
        } => "connected: connecting",
        Phase::Connected { link: Link::Online, .. } => "connected: online",
        Phase::Connected {
            link: Link::Reconnecting,
            ..
        } => "connected: reconnecting",
        Phase::SigningOut { .. } => "signing out",
    }
}

fn started() -> (Controller, Attempt) {
    match ConnectionController::start(HubEndpoint::Saved) {
        (controller, Step::Check(attempt)) => (controller, attempt),
        (_, step) => panic!("not {step:?} first"),
    }
}

/// Waiting to try again, as nothing answered.
fn waiting() -> (Controller, Attempt) {
    let (mut controller, attempt) = started();
    match controller.checked(attempt, Err(Error::Unreachable)) {
        Some(Step::Wait(wait)) => (controller, wait),
        step => panic!("not {step:?} once nothing answered"),
    }
}

/// Trying again by itself.
fn trying() -> (Controller, Attempt) {
    let (mut controller, wait) = waiting();
    match controller.waited(wait) {
        Some(Step::Check(attempt)) => (controller, attempt),
        step => panic!("not {step:?} once the wait is over"),
    }
}

fn signed_out() -> Controller {
    let (mut controller, attempt) = started();
    assert_eq!(controller.checked(attempt, Ok(None)), None);
    controller
}

fn registering() -> (Controller, Attempt) {
    let mut controller = signed_out();
    match controller.register() {
        Some(Step::Register(attempt)) => (controller, attempt),
        step => panic!("not {step:?} to register"),
    }
}

/// Signed in, `/ws/client` being opened.
fn opening() -> (Controller, Attempt) {
    let (mut controller, attempt) = started();
    match controller.checked(attempt, Ok(Some(connected()))) {
        Some(Step::Open(open)) => (controller, open),
        step => panic!("not {step:?} once signed in"),
    }
}

fn online() -> (Controller, Attempt) {
    let (mut controller, open) = opening();
    assert_eq!(controller.event(open, Event::Connected), Some(Event::Connected));
    (controller, open)
}

/// Signing out: the connection it closes, and the logout.
fn signing_out() -> (Controller, Attempt, Attempt) {
    let (mut controller, open) = online();
    match controller.sign_out() {
        Some(Step::SignOut(attempt)) => (controller, open, attempt),
        step => panic!("not {step:?} to sign out"),
    }
}

/// Which sign-in lasts, to ask something in.
fn generation(controller: &Controller) -> SessionGen {
    controller.session().expect("signed in").generation()
}

#[test]
fn starts_by_checking_the_saved_registration_and_opens_the_connection() {
    let (mut controller, attempt) = started();
    assert_eq!(phase(&controller), "checking");
    let step = controller.checked(attempt, Ok(Some(connected())));
    assert!(matches!(step, Some(Step::Open(_))), "{step:?}");
    assert_eq!(phase(&controller), "connected: connecting");
    assert_eq!(controller.connected(), Some(&connected()));
}

#[test]
fn a_device_with_no_registration_or_one_refused_is_to_register() {
    assert_eq!(phase(&signed_out()), "signed out");

    let (mut controller, attempt) = started();
    assert_eq!(controller.checked(attempt, Err(Error::Unauthorized)), None);
    assert_eq!(phase(&controller), "signed out: 401");
    assert_eq!(controller.connected(), None);
}

#[test]
fn a_server_that_does_not_answer_is_tried_after_each_wait_until_it_does() {
    let (mut controller, mut wait) = waiting();
    for _ in 0..3 {
        assert_eq!(phase(&controller), "retrying: waiting");
        let Some(Step::Check(attempt)) = controller.waited(wait) else {
            panic!("the wait is over")
        };
        assert_eq!(phase(&controller), "retrying: trying");
        let Some(Step::Wait(next)) = controller.checked(attempt, Err(Error::Other("503".into()))) else {
            panic!("still down")
        };
        wait = next;
    }
    assert!(matches!(controller.phase(), Phase::Retrying { why: Error::Other(why), .. } if why == "503"));
    let Some(Step::Check(attempt)) = controller.waited(wait) else {
        panic!("the wait is over")
    };
    let step = controller.checked(attempt, Ok(Some(connected())));
    assert!(matches!(step, Some(Step::Open(_))), "{step:?}");
}

#[test]
fn why_nothing_answered_stays_told_while_it_is_tried_again() {
    let (controller, _) = trying();
    assert!(matches!(
        controller.phase(),
        Phase::Retrying {
            why: Error::Unreachable,
            ..
        }
    ));
}

/// The URL is being written: neither tried, nor taken away by what came of the one before.
#[test]
fn a_try_put_off_waits_again() {
    for (mut controller, attempt) in [waiting(), trying()] {
        let Some(Step::Wait(wait)) = controller.put_off(attempt) else {
            panic!("it is waited for again")
        };
        assert_eq!(phase(&controller), "retrying: waiting");
        assert_eq!(controller.checked(attempt, Ok(Some(connected()))), None);
        assert_eq!(controller.waited(attempt), None);
        assert_eq!(phase(&controller), "retrying: waiting");
        assert!(matches!(controller.waited(wait), Some(Step::Check(_))));
    }
}

#[test]
fn a_retry_asked_for_takes_the_place_of_the_wait_and_of_the_try() {
    for (mut controller, before) in [waiting(), trying()] {
        let Some(Step::Check(attempt)) = controller.retry(url("http://other.example")) else {
            panic!("it is checked at once")
        };
        assert_eq!(phase(&controller), "checking");
        assert_eq!(controller.provider(), &url("http://other.example"));
        // The server before answers after all, or its wait ends.
        assert_eq!(controller.checked(before, Ok(Some(connected()))), None);
        assert_eq!(controller.waited(before), None);
        assert_eq!(phase(&controller), "checking");
        assert!(matches!(
            controller.checked(attempt, Ok(Some(connected()))),
            Some(Step::Open(_))
        ));
    }
}

#[test]
fn a_retry_while_checking_leaves_the_endpoint_being_checked() {
    let (mut controller, attempt) = started();
    assert_eq!(controller.retry(url("http://other.example")), None);
    assert_eq!(controller.provider(), &HubEndpoint::Saved);
    assert!(controller.checked(attempt, Ok(Some(connected()))).is_some());
}

#[test]
fn registering_in_place_of_retrying_ends_the_tries() {
    for (mut controller, before) in [waiting(), trying()] {
        controller.back_to_register();
        assert_eq!(phase(&controller), "signed out");
        assert_eq!(controller.waited(before), None);
        assert_eq!(controller.checked(before, Ok(Some(connected()))), None);
        assert_eq!(phase(&controller), "signed out");
        assert!(matches!(controller.register(), Some(Step::Register(_))));
    }
}

#[test]
fn a_registration_opens_the_connection_and_one_refused_says_why() {
    let (mut controller, attempt) = registering();
    assert_eq!(phase(&controller), "registering");
    assert_eq!(controller.register(), None, "one at a time");
    assert_eq!(
        controller.registered(attempt, Err(Error::Refused("the code is used".into()))),
        None
    );
    assert_eq!(phase(&controller), "signed out: refused");

    let Some(Step::Register(attempt)) = controller.register() else {
        panic!("it can be tried again")
    };
    let step = controller.registered(attempt, Ok(connected()));
    assert!(matches!(step, Some(Step::Open(_))), "{step:?}");
    assert_eq!(phase(&controller), "connected: connecting");
}

#[test]
fn the_link_follows_the_connection_and_the_sign_in_outlives_it() {
    let (mut controller, open) = opening();
    for (event, now) in [
        (Event::Connecting, "connected: connecting"),
        (lost(), "connected: reconnecting"),
        (Event::Protocol(None), "connected: reconnecting"),
        (Event::Connected, "connected: online"),
        (Event::Protocol(None), "connected: online"),
        (lost(), "connected: reconnecting"),
        (Event::Connected, "connected: online"),
    ] {
        assert_eq!(controller.event(open, event.clone()), Some(event));
        assert_eq!(phase(&controller), now);
        assert_eq!(controller.connected(), Some(&connected()));
    }
}

#[test]
fn a_connection_that_could_not_be_started_is_not_online() {
    let (mut controller, open) = opening();
    controller.not_opened(open);
    assert_eq!(phase(&controller), "connected: reconnecting");
}

#[test]
fn a_token_refused_on_the_connection_signs_out_and_nothing_of_it_is_taken_after() {
    let (mut controller, open) = online();
    assert_eq!(
        controller.event(open, Event::Unauthorized),
        Some(Event::Unauthorized),
        "told, for the screen to put away what was of the sign-in"
    );
    assert_eq!(phase(&controller), "signed out: 401");
    assert_eq!(controller.event(open, Event::Connected), None);
    assert_eq!(phase(&controller), "signed out: 401");
}

#[test]
fn signing_out_takes_nothing_more_of_the_connection_it_closes() {
    let (mut controller, open, attempt) = signing_out();
    // gasho-hub may take the logout before the close, and cut the connection with 4401.
    for event in [lost(), Event::Connected, Event::Unauthorized] {
        assert_eq!(controller.event(open, event), None);
        assert_eq!(phase(&controller), "signing out");
    }
    assert_eq!(controller.sign_out(), None, "one at a time");
    assert_eq!(controller.signed_out(attempt, &Ok(())), None);
    assert_eq!(phase(&controller), "signed out");
}

#[test]
fn a_logout_that_failed_opens_another_connection_of_the_same_sign_in() {
    let (mut controller, before, attempt) = signing_out();
    let Some(Step::Open(open)) = controller.signed_out(attempt, &Err(Error::Unreachable)) else {
        panic!("still signed in")
    };
    assert_eq!(phase(&controller), "connected: connecting");
    assert_eq!(controller.connected(), Some(&connected()));
    // What the one closed still had to tell is not of this one.
    assert_eq!(controller.event(before, Event::Unauthorized), None);
    assert_eq!(phase(&controller), "connected: connecting");
    assert_eq!(controller.event(open, Event::Connected), Some(Event::Connected));
    assert_eq!(phase(&controller), "connected: online");
}

#[test]
fn an_answer_asked_for_before_a_logout_that_failed_is_still_taken() {
    let (mut controller, open) = online();
    let before = generation(&controller).stamp("before the logout");
    let Some(Step::SignOut(attempt)) = controller.sign_out() else {
        panic!("it signs out")
    };
    let during = generation(&controller).stamp("during the logout");
    assert_eq!(accept(controller.session(), during), Some("during the logout"));
    let late = generation(&controller).stamp("late");
    let reopened = controller.signed_out(attempt, &Err(Error::Unreachable));
    assert!(
        matches!(reopened, Some(Step::Open(again)) if again != open),
        "{reopened:?}"
    );
    assert_eq!(accept(controller.session(), before), Some("before the logout"));
    assert_eq!(accept(controller.session(), late), Some("late"));
}

#[test]
fn an_answer_asked_for_before_a_logout_is_dropped_after_it() {
    let (mut controller, _, attempt) = signing_out();
    let late = generation(&controller).stamp("late");
    assert_eq!(controller.signed_out(attempt, &Ok(())), None);
    assert_eq!(accept(controller.session(), late), None);
}

#[test]
fn an_answer_asked_for_before_a_4401_is_dropped_though_the_same_device_registers_again() {
    let (mut controller, open) = online();
    let [at_once, later] = ["at once", "later"].map(|answer| generation(&controller).stamp(answer));
    assert_eq!(controller.event(open, Event::Unauthorized), Some(Event::Unauthorized));
    assert_eq!(accept(controller.session(), at_once), None);

    let Some(Step::Register(attempt)) = controller.register() else {
        panic!("it can register again")
    };
    assert!(controller.registered(attempt, Ok(connected())).is_some());
    assert_eq!(controller.connected(), Some(&connected()), "the same device");
    assert_eq!(accept(controller.session(), later), None);
    let own = generation(&controller).stamp("its own");
    assert_eq!(accept(controller.session(), own), Some("its own"));
}

#[test]
fn a_connection_cut_and_opened_again_is_of_the_same_sign_in() {
    let (mut controller, open) = online();
    let asked_in = generation(&controller);
    for event in [lost(), Event::Connecting, Event::Connected] {
        assert_eq!(controller.event(open, event.clone()), Some(event));
        assert_eq!(generation(&controller), asked_in);
    }
    assert_eq!(phase(&controller), "connected: online");
}

#[test]
fn the_token_is_not_told_with_the_phase() {
    for controller in [online().0, signing_out().0] {
        let told = format!("{:?}", controller.phase());
        assert!(told.contains("http://hub.example"), "{told}");
        assert!(!told.contains("tok1"), "{told}");
    }
}

#[test]
fn coming_back_to_the_window_ends_the_wait_or_probes_the_connection() {
    let (mut controller, wait) = waiting();
    let Some(Step::Check(attempt)) = controller.wake() else {
        panic!("tried at once")
    };
    assert_eq!(phase(&controller), "retrying: trying");
    assert_eq!(controller.wake(), None, "being tried");
    assert_eq!(controller.waited(wait), None, "not tried twice");
    assert!(controller.checked(attempt, Ok(Some(connected()))).is_some());
    assert_eq!(controller.wake(), Some(Step::Probe));

    assert_eq!(started().0.wake(), None);
    assert_eq!(signed_out().wake(), None);
    assert_eq!(registering().0.wake(), None);
    assert_eq!(signing_out().0.wake(), None);
}

/// Whatever is answered late, in whatever phase, to an attempt before: nothing is done, and the phase stays.
#[test]
fn what_an_attempt_that_is_over_brings_changes_no_phase() {
    let (mut reopened, _, attempt) = signing_out();
    assert!(reopened.signed_out(attempt, &Err(Error::Unreachable)).is_some());
    let (first, over) = started();
    let phases = [
        waiting().0,
        trying().0,
        signed_out(),
        registering().0,
        opening().0,
        online().0,
        signing_out().0,
        reopened,
    ];
    drop(first);
    // `over` is the first attempt of each of them, answered already.
    for mut controller in phases {
        let before = phase(&controller);
        for answer in [
            Ok(Some(connected())),
            Ok(None),
            Err(Error::Unauthorized),
            Err(Error::Unreachable),
        ] {
            assert_eq!(controller.checked(over, answer), None, "{before}");
        }
        assert_eq!(controller.waited(over), None, "{before}");
        assert_eq!(controller.put_off(over), None, "{before}");
        assert_eq!(controller.registered(over, Ok(connected())), None, "{before}");
        assert_eq!(controller.registered(over, Err(Error::Unauthorized)), None, "{before}");
        assert_eq!(controller.signed_out(over, &Ok(())), None, "{before}");
        assert_eq!(controller.signed_out(over, &Err(Error::Unreachable)), None, "{before}");
        for event in [Event::Connecting, Event::Connected, lost(), Event::Unauthorized] {
            assert_eq!(controller.event(over, event), None, "{before}");
        }
        controller.not_opened(over);
        assert_eq!(phase(&controller), before);
    }
}

/// What is asked for where it has no place, as a button pressed twice.
#[test]
fn what_is_asked_for_out_of_place_does_nothing() {
    for mut controller in [opening().0, online().0, signing_out().0, registering().0, started().0] {
        let before = phase(&controller);
        assert_eq!(controller.register(), None, "{before}");
        assert_eq!(controller.retry(url("http://other.example")), None, "{before}");
        controller.back_to_register();
        assert_eq!(phase(&controller), before);
    }
    for mut controller in [signed_out(), registering().0, started().0, waiting().0, trying().0] {
        let before = phase(&controller);
        assert_eq!(controller.sign_out(), None, "{before}");
        assert_eq!(phase(&controller), before);
    }
}

/// A gasho-hub that knows the device [`save`] saves.
fn hub_server() -> Server {
    Server::start(|r| match r.route().as_str() {
        "GET /api/health" => health(1),
        "GET /api/me" if r.header("cookie") == Some("gasho_device=dev1.tok1") => {
            Reply::json(200, r#"{"id":"dev1","kind":"browser","name":"desk"}"#)
        }
        _ => not_found(),
    })
}

fn save(path: &Path, server: &str) {
    let saved = serde_json::json!({"server": server, "deviceId": "dev1", "token": "tok1", "name": "desk"});
    std::fs::write(path, saved.to_string()).unwrap();
}

#[test]
fn the_saved_endpoint_and_a_url_written_are_checked_with_the_saved_registration() {
    let path = temp_dir("connection-endpoint").join("gpui.json");
    let agent = hub::agent();
    assert_eq!(block_on(check(&agent, &path, &HubEndpoint::Saved)), Ok(None));

    let [saved, other] = [hub_server(), hub_server()];
    save(&path, &saved.url);
    let found = block_on(check(&agent, &path, &HubEndpoint::Saved)).unwrap().unwrap();
    assert_eq!(found.server, saved.url);
    assert!(other.routes().is_empty());

    let found = block_on(check(&agent, &path, &url(&other.url))).unwrap().unwrap();
    assert_eq!(found.server, other.url);
    assert_eq!(config::load(&path).unwrap().unwrap().server, other.url);
}

/// As a gasho-hub started on this machine would be: not there at first, then elsewhere at each start.
struct Starts(Mutex<Vec<Result<HubEndpoint, Error>>>);

impl HubEndpointProvider for Starts {
    async fn endpoint(&self) -> Result<HubEndpoint, Error> {
        self.0.lock().unwrap().remove(0)
    }
}

#[test]
fn a_provider_is_asked_at_each_try_where_the_server_is_now() {
    let path = temp_dir("connection-provider").join("gpui.json");
    let hub = hub_server();
    let gone = closed_url();
    save(&path, &gone);
    let provider = Starts(Mutex::new(vec![
        Err(Error::Other("not started".into())),
        Ok(url(&gone)),
        Ok(url(&hub.url)),
    ]));
    let agent = hub::agent();

    let (mut controller, mut step) = ConnectionController::start(provider);
    let mut told = vec![];
    let open = loop {
        step = match step {
            Step::Check(attempt) => {
                let answer = block_on(check(&agent, &path, controller.provider()));
                controller.checked(attempt, answer).unwrap()
            }
            Step::Wait(attempt) => {
                if let Phase::Retrying { why, .. } = controller.phase() {
                    told.push(why.to_string());
                }
                controller.waited(attempt).unwrap()
            }
            Step::Open(attempt) => break attempt,
            step => panic!("not {step:?}"),
        };
    };
    assert_eq!(told, ["not started".to_owned(), Error::Unreachable.to_string()]);
    assert_eq!(controller.connected().unwrap().server, hub.url);
    assert_eq!(controller.event(open, Event::Connected), Some(Event::Connected));
}
