// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

mod common;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use common::{Reply, Server, closed_url, health, not_found};
use gasho_gpui::config::{self, Config, Device};
use gasho_gpui::hub::{self, Error};
use gasho_gpui::session;

const COOKIE: &str = "gasho_device=dev1.tok1";

fn device() -> Device {
    Device {
        device_id: "dev1".into(),
        token: "tok1".into(),
        name: "desk".into(),
    }
}

/// A gasho-hub with one pairing code, `ABCD`, that knows the device it pairs until it logs out.
fn hub_server() -> Server {
    let paired = Mutex::new(false);
    Server::start(move |r| {
        let mut paired = paired.lock().unwrap();
        let known = *paired && r.header("cookie") == Some(COOKIE);
        match r.route().as_str() {
            "GET /api/health" => health(1),
            "POST /api/pair" if r.body.contains(r#""code":"ABCD""#) => {
                *paired = true;
                Reply::json(201, r#"{"deviceId":"dev1","name":"desk"}"#)
                    .header("set-cookie", &format!("{COOKIE}; Path=/; HttpOnly; SameSite=Strict"))
            }
            "POST /api/pair" => Reply::json(400, r#"{"error":"the code is wrong, used or expired"}"#),
            "GET /api/me" if known => Reply::json(200, r#"{"id":"dev1","kind":"browser","name":"desk"}"#),
            "POST /api/logout" if known && r.header("content-type") == Some("application/json") => {
                *paired = false;
                Reply::json(200, r#"{"ok":true}"#)
            }
            "GET /api/me" | "POST /api/logout" => Reply::json(401, r#"{"error":"this browser is not registered"}"#),
            _ => not_found(),
        }
    })
}

/// How the sidebar was left: pairing and logging out keep it, as they keep the text size.
fn sidebar() -> config::Sidebar {
    config::Sidebar {
        width: Some(300),
        order: vec!["m\u{1f}/a".into()],
        ..Default::default()
    }
}

fn tab_order() -> BTreeMap<String, Vec<String>> {
    BTreeMap::from([("m\u{1f}/a".to_owned(), vec!["s2".to_owned(), "s1".to_owned()])])
}

/// The banner of the conversations outside Gasho closed over s1 in a worktree: kept through pairing and a logout.
fn outside_dismissed() -> gasho_gpui::outside::OutsideDismissed {
    let mut dismissed = gasho_gpui::outside::OutsideDismissed::default();
    dismissed.dismiss("m1\u{0}/repo", vec!["s1".into()]);
    dismissed
}

/// The colors of ayu-dark, kept by the last start: kept through pairing and a logout, as gasho-web's localStorage.
fn theme() -> BTreeMap<String, String> {
    BTreeMap::from([("background".to_owned(), "#10141c".to_owned())])
}

#[test]
fn pairs_connects_and_logs_out() {
    let hub = hub_server();
    let path = common::temp_dir("flow").join("gasho").join("gpui.json");
    let agent = hub::agent();

    assert_eq!(session::connect(&agent, &path).unwrap(), None);
    config::save(
        &path,
        &Config {
            server: hub.url.clone(),
            device: None,
            chat_text_size: Some(18),
            sidebar: sidebar(),
            home_tile_order: vec!["sessions".into(), "busy".into()],
            tab_order: tab_order(),
            panel_width: Some(500),
            settings_open: vec!["chat-text".into(), "versions".into()],
            background_hidden: true,
            outside_dismissed: outside_dismissed(),
            theme: theme(),
            picked_theme: Some("ayu-dark".into()),
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: true,
            ctrl_enter_send: true,
            notify: None,
            panel_flags: Default::default(),
        },
    )
    .unwrap();
    let paired = session::pair(&agent, &path, &hub.url, "desk", "ABCD").unwrap();
    assert_eq!(paired.server, hub.url);
    assert_eq!(paired.device, device());
    assert_eq!(
        config::load(&path).unwrap(),
        Some(Config {
            chat_text_size: Some(18),
            sidebar: sidebar(),
            home_tile_order: vec!["sessions".into(), "busy".into()],
            tab_order: tab_order(),
            panel_width: Some(500),
            settings_open: vec!["chat-text".into(), "versions".into()],
            background_hidden: true,
            outside_dismissed: outside_dismissed(),
            theme: theme(),
            picked_theme: Some("ayu-dark".into()),
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: true,
            ctrl_enter_send: true,
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: Some(device())
        })
    );

    let connected = session::connect(&agent, &path).unwrap().unwrap();
    assert_eq!(connected.server, hub.url);
    assert_eq!(connected.me.name, "desk");

    session::logout(&agent, &path).unwrap();
    assert_eq!(
        config::load(&path).unwrap(),
        Some(Config {
            chat_text_size: Some(18),
            sidebar: sidebar(),
            home_tile_order: vec!["sessions".into(), "busy".into()],
            tab_order: tab_order(),
            panel_width: Some(500),
            settings_open: vec!["chat-text".into(), "versions".into()],
            background_hidden: true,
            outside_dismissed: outside_dismissed(),
            theme: theme(),
            picked_theme: Some("ayu-dark".into()),
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: true,
            ctrl_enter_send: true,
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: None
        })
    );
    assert_eq!(session::connect(&agent, &path).unwrap(), None);
    assert_eq!(
        hub.routes(),
        [
            "GET /api/health",
            "POST /api/pair",
            "GET /api/health",
            "GET /api/me",
            "POST /api/logout"
        ]
    );
}

#[test]
fn a_wrong_code_saves_nothing() {
    let hub = hub_server();
    let path = common::temp_dir("wrong-code").join("gpui.json");
    let err = session::pair(&hub::agent(), &path, &hub.url, "desk", "WXYZ").unwrap_err();
    assert!(err.to_string().contains("the code is wrong"), "{err}");
    assert_eq!(config::load(&path).unwrap(), None);
}

// The token is the hub's, not the URL's: moving to the hub gasho-web names keeps it.
#[test]
fn saves_the_hub_gasho_web_names_and_keeps_the_token() {
    let hub = hub_server();
    let hub_url = hub.url.clone();
    let web = Server::start(move |r| match r.path.as_str() {
        "/.well-known/gasho-hub" => Reply::json(200, &format!(r#"{{"hub":"{hub_url}"}}"#)),
        _ => not_found(),
    });
    let path = common::temp_dir("rewrite").join("gpui.json");
    let agent = hub::agent();
    session::pair(&agent, &path, &hub.url, "desk", "ABCD").unwrap();
    config::save(
        &path,
        &Config {
            chat_text_size: None,
            sidebar: Default::default(),
            home_tile_order: vec![],
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            notify: None,
            panel_flags: Default::default(),
            server: web.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();

    let connected = session::connect(&agent, &path).unwrap().unwrap();
    assert_eq!(connected.server, hub.url);
    assert_eq!(
        config::load(&path).unwrap(),
        Some(Config {
            chat_text_size: None,
            sidebar: Default::default(),
            home_tile_order: vec![],
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: Some(device())
        })
    );
}

#[test]
fn a_revoked_token_is_unauthorized() {
    let hub = hub_server();
    let path = common::temp_dir("revoked").join("gpui.json");
    let saved = Config {
        chat_text_size: None,
        sidebar: Default::default(),
        home_tile_order: vec![],
        tab_order: Default::default(),
        panel_width: None,
        settings_open: Vec::new(),
        background_hidden: false,
        outside_dismissed: Default::default(),
        theme: Default::default(),
        picked_theme: None,
        reactions_opened: Default::default(),
        reactions_last: None,
        session_header_hidden: false,
        ctrl_enter_send: false,
        notify: None,
        panel_flags: Default::default(),
        server: hub.url.clone(),
        device: Some(device()),
    };
    config::save(&path, &saved).unwrap();
    assert_eq!(session::connect(&hub::agent(), &path), Err(Error::Unauthorized));
    assert_eq!(config::load(&path).unwrap(), Some(saved));
}

#[test]
fn reconnects_at_another_url_and_saves_it_once_it_answers() {
    let hub = hub_server();
    let path = common::temp_dir("reconnect").join("gpui.json");
    let agent = hub::agent();
    session::pair(&agent, &path, &hub.url, "desk", "ABCD").unwrap();
    let moved = Config {
        chat_text_size: None,
        sidebar: Default::default(),
        home_tile_order: vec![],
        tab_order: Default::default(),
        panel_width: None,
        settings_open: Vec::new(),
        background_hidden: false,
        outside_dismissed: Default::default(),
        theme: Default::default(),
        picked_theme: None,
        reactions_opened: Default::default(),
        reactions_last: None,
        session_header_hidden: false,
        ctrl_enter_send: false,
        notify: None,
        panel_flags: Default::default(),
        server: closed_url(),
        device: Some(device()),
    };
    config::save(&path, &moved).unwrap();

    assert!(matches!(session::connect(&agent, &path), Err(Error::Other(_))));
    assert_eq!(config::load(&path).unwrap(), Some(moved));

    let connected = session::reconnect(&agent, &path, &hub.url).unwrap().unwrap();
    assert_eq!(connected.server, hub.url);
    assert_eq!(config::load(&path).unwrap().unwrap().server, hub.url);
}

#[test]
fn logging_out_a_token_the_hub_forgot_forgets_it_too() {
    let hub = hub_server();
    let path = common::temp_dir("logout-revoked").join("gpui.json");
    config::save(
        &path,
        &Config {
            chat_text_size: None,
            sidebar: Default::default(),
            home_tile_order: vec![],
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();
    session::logout(&hub::agent(), &path).unwrap();
    assert_eq!(config::load(&path).unwrap().unwrap().device, None);
}

#[test]
fn logging_out_where_nothing_answers_keeps_the_token() {
    let path = common::temp_dir("logout-closed").join("gpui.json");
    let saved = Config {
        chat_text_size: None,
        sidebar: Default::default(),
        home_tile_order: vec![],
        tab_order: Default::default(),
        panel_width: None,
        settings_open: Vec::new(),
        background_hidden: false,
        outside_dismissed: Default::default(),
        theme: Default::default(),
        picked_theme: None,
        reactions_opened: Default::default(),
        reactions_last: None,
        session_header_hidden: false,
        ctrl_enter_send: false,
        notify: None,
        panel_flags: Default::default(),
        server: closed_url(),
        device: Some(device()),
    };
    config::save(&path, &saved).unwrap();
    assert!(session::logout(&hub::agent(), &path).is_err());
    assert_eq!(config::load(&path).unwrap(), Some(saved));
}

#[test]
fn logs_out_with_json_and_the_cookie() {
    let seen = Arc::new(Mutex::new(None));
    let record = seen.clone();
    let server = Server::start(move |r| {
        *record.lock().unwrap() = Some((
            r.header("content-type").map(str::to_owned),
            r.header("cookie").map(str::to_owned),
        ));
        Reply::json(200, r#"{"ok":true}"#)
    });
    let path = common::temp_dir("logout").join("gpui.json");
    config::save(
        &path,
        &Config {
            chat_text_size: None,
            sidebar: Default::default(),
            home_tile_order: vec![],
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            notify: None,
            panel_flags: Default::default(),
            server: server.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();
    session::logout(&hub::agent(), &path).unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        Some((Some("application/json".into()), Some(COOKIE.into())))
    );
    assert_eq!(config::load(&path).unwrap().unwrap().device, None);
}

// Another hub that answers while ours is down does not take the saved URL when it does not know the token.
#[test]
fn reconnecting_to_a_hub_that_refuses_the_token_keeps_the_saved_url() {
    let ours = hub_server();
    let other = hub_server();
    let path = common::temp_dir("reconnect-refused").join("gpui.json");
    let agent = hub::agent();
    session::pair(&agent, &path, &ours.url, "desk", "ABCD").unwrap();
    let saved = config::load(&path).unwrap();

    assert_eq!(session::reconnect(&agent, &path, &other.url), Err(Error::Unauthorized));
    assert_eq!(config::load(&path).unwrap(), saved);
    assert_eq!(saved.unwrap().server, ours.url);
}
