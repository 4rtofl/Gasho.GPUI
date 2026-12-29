// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::auth_session::{AuthenticatedSession, accept};
use gasho_gpui_core::config::Device;
use gasho_gpui_core::http::{Agent, block_on};
use gasho_gpui_core::hub::{self, Error, Me};
use gasho_gpui_core::session::{self, Connected};
use gasho_gpui_test_support::{Reply, Server, health, not_found, temp_dir};

fn connected(server: &str) -> Connected {
    Connected {
        server: server.into(),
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

fn signed_in() -> AuthenticatedSession {
    AuthenticatedSession::new(connected("http://hub.example"))
}

#[test]
fn an_answer_is_taken_while_the_session_it_was_asked_in_lasts() {
    let now = Some(signed_in());
    let generation = now.as_ref().unwrap().generation();
    // What was asked last is answered first: both are of this session.
    let (first, last) = (generation.stamp("first"), generation.stamp("last"));
    assert_eq!(accept(now.as_ref(), last), Some("last"));
    assert_eq!(accept(now.as_ref(), first), Some("first"));
}

#[test]
fn an_answer_that_comes_after_the_session_ended_is_dropped() {
    let mut now = Some(signed_in());
    let late = now.as_ref().unwrap().generation().stamp("late");
    // A logout, or a 401 or 4401: no one is signed in.
    now = None;
    assert_eq!(accept(now.as_ref(), late), None);
}

#[test]
fn an_answer_of_the_session_before_is_dropped_though_the_same_device_is_at_the_same_server_again() {
    let before = signed_in();
    let late = before.generation().stamp("late");
    let now = signed_in();
    assert_eq!(before.connected(), now.connected());
    drop(before);
    assert_eq!(accept(Some(&now), late), None);
    assert_eq!(accept(Some(&now), now.generation().stamp("its own")), Some("its own"));
}

#[test]
fn an_answer_of_another_server_is_dropped() {
    let late = signed_in().generation().stamp("late");
    let now = AuthenticatedSession::new(connected("http://other.example"));
    assert_eq!(accept(Some(&now), late), None);
}

/// Each answer coming at each moment after it was asked, over logouts and over sessions that follow at once: it is
/// taken only in the session it was asked in.
#[test]
fn an_answer_is_taken_in_its_own_session_alone_whenever_it_comes() {
    let moments = [
        Some(signed_in()),
        None,
        Some(signed_in()),
        Some(AuthenticatedSession::new(connected("http://other.example"))),
        None,
        None,
        Some(signed_in()),
    ];
    for (asked, session) in moments.iter().enumerate() {
        let Some(session) = session else { continue };
        for (came, now) in moments.iter().enumerate().skip(asked) {
            let taken = accept(now.as_ref(), session.generation().stamp(asked));
            assert_eq!(
                taken,
                (came == asked).then_some(asked),
                "asked at {asked}, came at {came}"
            );
        }
    }
}

#[test]
fn the_token_is_not_told_with_the_session() {
    let told = format!("{:?}", signed_in());
    assert!(told.contains("http://hub.example"), "{told}");
    assert!(!told.contains("tok1"), "{told}");
}

/// A gasho-hub that gives a new token at each pairing, and knows the last one alone, until it logs out.
fn hub_server() -> Server {
    let state = std::sync::Mutex::new((0, false));
    Server::start(move |r| {
        let mut state = state.lock().unwrap();
        let (paired, valid) = &mut *state;
        let known = *valid && r.header("cookie") == Some(format!("gasho_device=dev1.tok{paired}").as_str());
        match r.route().as_str() {
            "GET /api/health" => health(1),
            "POST /api/pair" => {
                *paired += 1;
                *valid = true;
                Reply::json(201, r#"{"deviceId":"dev1","name":"desk"}"#).header(
                    "set-cookie",
                    &format!("gasho_device=dev1.tok{paired}; Path=/; HttpOnly"),
                )
            }
            "GET /api/me" if known => Reply::json(200, r#"{"id":"dev1","kind":"browser","name":"desk"}"#),
            "POST /api/logout" if known => {
                *valid = false;
                Reply::json(200, r#"{"ok":true}"#)
            }
            "GET /api/me" | "POST /api/logout" => Reply::json(401, r#"{"error":"this browser is not registered"}"#),
            _ => not_found(),
        }
    })
}

/// Else a 401 of the token given up would sign the device out as soon as it has paired again.
#[test]
fn a_401_for_the_token_before_a_logout_is_not_the_next_session_s() {
    let hub = hub_server();
    let path = temp_dir("auth-session").join("gpui.json");
    let agent = hub::agent();
    let pair = |agent: &Agent| {
        let paired = block_on(session::pair(agent, &path, &hub.url, "desk", "ABCD")).unwrap();
        AuthenticatedSession::new(paired)
    };
    let me = |session: &AuthenticatedSession| {
        let Connected { server, device, .. } = session.connected();
        block_on(hub::me(&agent, server, device))
    };

    let before = pair(&agent);
    assert!(me(&before).is_ok());
    block_on(session::logout(&agent, &path)).unwrap();
    let now = pair(&agent);

    let late = me(&before);
    assert_eq!(late, Err(Error::Unauthorized));
    assert_eq!(accept(Some(&now), before.generation().stamp(late)), None);

    let own = me(&now);
    assert!(own.is_ok());
    assert_eq!(accept(Some(&now), now.generation().stamp(own)), Some(me(&now)));

    // Its own 401 is told, for the screen to end it.
    block_on(session::logout(&agent, &path)).unwrap();
    let refused = now.generation().stamp(me(&now));
    assert_eq!(accept(Some(&now), refused), Some(Err(Error::Unauthorized)));
}
