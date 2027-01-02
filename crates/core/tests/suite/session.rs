// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_test_support as common;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gasho_gpui_core::config::{self, Config, Device};
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub::{self, Error};
use gasho_gpui_core::session;
use gasho_gpui_test_support::{Reply, Server, closed_url, health, not_found};
use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{Buffers, ConnectionDetails, Connector, NextTimeout, TcpConnector, Transport};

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
fn outside_dismissed() -> gasho_gpui_core::outside::OutsideDismissed {
    let mut dismissed = gasho_gpui_core::outside::OutsideDismissed::default();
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

    assert_eq!(block_on(session::connect(&agent, &path)).unwrap(), None);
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
            sent_cards: Vec::new(),
            island_header: true,
            gassho_mode: true,
            language: Some("en".into()),
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
        },
    )
    .unwrap();
    let paired = block_on(session::pair(&agent, &path, &hub.url, "desk", "ABCD")).unwrap();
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
            sent_cards: Vec::new(),
            island_header: true,
            gassho_mode: true,
            language: Some("en".into()),
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: Some(device())
        })
    );

    let connected = block_on(session::connect(&agent, &path)).unwrap().unwrap();
    assert_eq!(connected.server, hub.url);
    assert_eq!(connected.me.name, "desk");

    block_on(session::logout(&agent, &path)).unwrap();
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
            sent_cards: Vec::new(),
            island_header: true,
            gassho_mode: true,
            language: Some("en".into()),
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: None
        })
    );
    assert_eq!(block_on(session::connect(&agent, &path)).unwrap(), None);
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
    let err = block_on(session::pair(&hub::agent(), &path, &hub.url, "desk", "WXYZ")).unwrap_err();
    assert!(matches!(err, Error::Refused(_)), "{err:?}");
    assert_eq!(config::load(&path).unwrap(), None);
}

#[test]
fn a_registration_not_allowed_is_taken_back_and_saves_nothing() {
    let hub = hub_server();
    let path = common::temp_dir("not-allowed").join("gpui.json");
    let refuses = |id: &str| {
        assert_eq!(id, "dev1");
        assert_eq!(config::load(&path).unwrap(), None, "asked before it is saved");
        Err(Error::Other("another".into()))
    };
    let agent = hub::agent();
    let paired = session::pair_if(&agent, &path, &hub.url, "desk", "ABCD", refuses);
    assert!(matches!(block_on(paired), Err(Error::Other(why)) if why == "another"));
    assert_eq!(config::load(&path).unwrap(), None);
    assert_eq!(hub.routes(), ["GET /api/health", "POST /api/pair", "POST /api/logout"]);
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
    block_on(session::pair(&agent, &path, &hub.url, "desk", "ABCD")).unwrap();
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
            sent_cards: Vec::new(),
            island_header: false,
            gassho_mode: false,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
            server: web.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();

    let connected = block_on(session::connect(&agent, &path)).unwrap().unwrap();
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
            sent_cards: Vec::new(),
            island_header: false,
            gassho_mode: false,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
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
        sent_cards: Vec::new(),
        island_header: false,
        gassho_mode: false,
        language: None,
        plugin_kept: Default::default(),
        #[cfg(feature = "canary")]
        plugin_views: Default::default(),
        notify: None,
        panel_flags: Default::default(),
        server: hub.url.clone(),
        device: Some(device()),
    };
    config::save(&path, &saved).unwrap();
    assert_eq!(
        block_on(session::connect(&hub::agent(), &path)),
        Err(Error::Unauthorized)
    );
    assert_eq!(config::load(&path).unwrap(), Some(saved));
}

#[test]
fn reconnects_at_another_url_and_saves_it_once_it_answers() {
    let hub = hub_server();
    let path = common::temp_dir("reconnect").join("gpui.json");
    let agent = hub::agent();
    block_on(session::pair(&agent, &path, &hub.url, "desk", "ABCD")).unwrap();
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
        sent_cards: Vec::new(),
        island_header: false,
        gassho_mode: false,
        language: None,
        plugin_kept: Default::default(),
        #[cfg(feature = "canary")]
        plugin_views: Default::default(),
        notify: None,
        panel_flags: Default::default(),
        server: closed_url(),
        device: Some(device()),
    };
    config::save(&path, &moved).unwrap();

    assert_eq!(block_on(session::connect(&agent, &path)), Err(Error::Unreachable));
    assert_eq!(config::load(&path).unwrap(), Some(moved));

    let connected = block_on(session::reconnect(&agent, &path, &hub.url)).unwrap().unwrap();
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
            sent_cards: Vec::new(),
            island_header: false,
            gassho_mode: false,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
            server: hub.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();
    block_on(session::logout(&hub::agent(), &path)).unwrap();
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
        sent_cards: Vec::new(),
        island_header: false,
        gassho_mode: false,
        language: None,
        plugin_kept: Default::default(),
        #[cfg(feature = "canary")]
        plugin_views: Default::default(),
        notify: None,
        panel_flags: Default::default(),
        server: closed_url(),
        device: Some(device()),
    };
    config::save(&path, &saved).unwrap();
    assert!(block_on(session::logout(&hub::agent(), &path)).is_err());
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
            sent_cards: Vec::new(),
            island_header: false,
            gassho_mode: false,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
            notify: None,
            panel_flags: Default::default(),
            server: server.url.clone(),
            device: Some(device()),
        },
    )
    .unwrap();
    block_on(session::logout(&hub::agent(), &path)).unwrap();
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
    block_on(session::pair(&agent, &path, &ours.url, "desk", "ABCD")).unwrap();
    let saved = config::load(&path).unwrap();

    assert_eq!(
        block_on(session::reconnect(&agent, &path, &other.url)),
        Err(Error::Unauthorized)
    );
    assert_eq!(config::load(&path).unwrap(), saved);
    assert_eq!(saved.unwrap().server, ours.url);
}

/// Every name is this machine's: a stand-in answers as the host its URL is given.
#[derive(Debug)]
struct ThisMachine;

impl Resolver for ThisMachine {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        _: &ureq::config::Config,
        _: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut found = self.empty();
        found.push(SocketAddr::from(([127, 0, 0, 1], uri.port_u16().expect("a port"))));
        Ok(found)
    }
}

/// `https://` without its TLS, which the stand-ins do not speak.
#[derive(Debug)]
struct PlainHttps;

#[derive(Debug)]
struct Plain<T>(T);

impl<In: Transport> Connector<In> for PlainHttps {
    type Out = Plain<In>;

    fn connect(&self, _: &ConnectionDetails, chained: Option<In>) -> Result<Option<Self::Out>, ureq::Error> {
        Ok(chained.map(Plain))
    }
}

impl<T: Transport> Transport for Plain<T> {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.0.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        self.0.transmit_output(amount, timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        self.0.await_input(timeout)
    }

    fn is_open(&mut self) -> bool {
        self.0.is_open()
    }

    fn is_tls(&self) -> bool {
        true
    }
}

/// [`hub::agent`], reaching the stand-ins by the URLs [`at`] gives them.
fn agent_of_names() -> hub::Agent {
    let connector = ().chain(TcpConnector::default()).chain(PlainHttps);
    ureq::Agent::with_parts(hub::agent().config().clone(), connector, ThisMachine).into()
}

/// `server` as `host`, a scheme and a name such as `https://hub.test`.
fn at(host: &str, server: &Server) -> String {
    format!("{host}:{}", server.url.rsplit(':').next().unwrap())
}

const WELL_KNOWN: &str = "/.well-known/gasho-hub";

fn names(hub: &str) -> Reply {
    Reply::json(200, &format!(r#"{{"hub":"{hub}"}}"#))
}

fn redirect(to: &str) -> Reply {
    Reply::json(302, "{}").header("location", to)
}

/// What is left where gasho-hub was: it answers at the well-known only, with `answer`.
fn moved(answer: impl Fn() -> Reply + Send + 'static) -> Server {
    Server::start(move |r| if r.path == WELL_KNOWN { answer() } else { not_found() })
}

/// A gasho-hub that knows [`device`].
fn knows_the_device() -> Server {
    Server::start(|r| match r.path.as_str() {
        "/api/health" => health(1),
        "/api/me" if r.header("cookie") == Some(COOKIE) => Reply::json(200, r#"{"id":"dev1","name":"desk"}"#),
        "/api/me" => Reply::json(401, r#"{"error":"this browser is not registered"}"#),
        _ => not_found(),
    })
}

/// The config file of [`device`], registered at `server`.
fn registered_at(server: &str) -> PathBuf {
    let path = common::temp_dir("registered").join("gpui.json");
    let saved = serde_json::json!({"server": server, "deviceId": "dev1", "token": "tok1", "name": "desk"});
    std::fs::write(&path, saved.to_string()).unwrap();
    path
}

/// Tries the registration at `saved` as the app does, as it starts and again by itself: neither connects, and the
/// file stays as it was. What the first says.
fn keeps(saved: &str) -> String {
    let (agent, path) = (agent_of_names(), registered_at(saved));
    let before = std::fs::read(&path).unwrap();
    let said = [
        block_on(session::connect(&agent, &path)),
        block_on(session::reconnect(&agent, &path, saved)),
    ]
    .map(|tried| match tried {
        Err(Error::Other(said)) => said,
        tried => panic!("{saved}: {tried:?}"),
    });
    assert_eq!(std::fs::read(&path).unwrap(), before, "{saved}");
    let [said, again] = said;
    assert_eq!(said, again);
    said
}

const REGISTER_AGAIN: &str = "新しい URL で登録し直してください。";

#[test]
fn keeps_the_saved_url_when_the_hub_named_is_on_another_host_or_back_on_http() {
    for (saved, named) in [
        ("https://hub.test", "http://hub.test"),
        ("http://hub.test", "http://other.test"),
        ("http://hub.test", "https://other.test"),
        ("https://hub.test", "https://other.test"),
        ("http://hub.test", "http://hub.test.other.test"),
        ("http://hub.test", "http://desk@hub.test"),
        ("http://hub.test", "https://desk:secret@hub.test"),
        ("http://hub.test", "http://hub.test@other.test"),
    ] {
        let hub = knows_the_device();
        let hub_url = at(named, &hub);
        let old = moved(move || names(&hub_url));
        let said = keeps(&at(saved, &old));
        assert!(said.ends_with(REGISTER_AGAIN), "{named}: {said}");
        assert_eq!(hub.routes(), [""; 0], "{named} is not asked");
    }
}

#[test]
fn keeps_the_saved_url_when_the_well_known_redirects_to_another_host_or_back_to_http() {
    for (saved, to) in [
        ("https://hub.test", "http://hub.test"),
        ("http://hub.test", "http://other.test"),
        ("http://hub.test", "https://other.test"),
        ("http://hub.test", "//other.test"),
        ("http://hub.test", "http://desk@hub.test"),
    ] {
        let hub = knows_the_device();
        // One the saved URL would be changed to, were it named without the redirect.
        let hub_url = at("https://hub.test", &hub);
        let elsewhere = moved(move || names(&hub_url));
        let location = format!("{}{WELL_KNOWN}", at(to, &elsewhere));
        let old = moved(move || redirect(&location));
        let said = keeps(&at(saved, &old));
        assert!(said.ends_with(REGISTER_AGAIN), "{to}: {said}");
        assert_eq!(elsewhere.routes(), [""; 0], "{to} is not asked");
        assert_eq!(hub.routes(), [""; 0], "{to}");
    }
}

// The hub named is on the same host, and it is another that would answer for it.
#[test]
fn keeps_the_saved_url_when_the_hub_named_redirects_to_another_host() {
    for redirected in ["/api/health", "/api/me"] {
        let other = Server::start(|r| match r.path.as_str() {
            "/api/health" => health(1),
            _ => Reply::json(200, r#"{"id":"dev1","name":"desk"}"#),
        });
        let location = format!("{}{redirected}", at("http://other.test", &other));
        let hub = Server::start(move |r| match r.path.as_str() {
            path if path == redirected => redirect(&location),
            "/api/health" => health(1),
            _ => Reply::json(200, r#"{"id":"dev1","name":"desk"}"#),
        });
        let hub_url = at("http://hub.test", &hub);
        let old = moved(move || names(&hub_url));
        keeps(&at("http://hub.test", &old));
        assert_eq!(other.routes(), [""; 0], "{redirected}");
    }
}

/// Connects with the registration at `saved`, which now leads to `hub`: it is what the file has next, with the token.
fn follows(saved: &str, hub: &str) {
    let path = registered_at(saved);
    let connected = block_on(session::connect(&agent_of_names(), &path)).unwrap().unwrap();
    assert_eq!(connected.server, hub, "{saved}");
    let config = config::load(&path).unwrap().unwrap();
    assert_eq!(
        (config.server.as_str(), config.device),
        (hub, Some(device())),
        "{saved}"
    );
}

#[test]
fn follows_the_hub_to_another_port_and_from_http_to_https() {
    for (saved, named) in [
        ("http://hub.test", "http://hub.test"),
        ("https://hub.test", "https://hub.test"),
        ("http://hub.test", "https://hub.test"),
    ] {
        let hub = knows_the_device();
        let hub_url = at(named, &hub);
        let answered = hub_url.clone();
        let old = moved(move || names(&answered));
        follows(&at(saved, &old), &hub_url);
    }
}

#[test]
fn follows_the_redirects_of_the_same_host_and_from_http_to_https() {
    for to in ["http://hub.test", "https://hub.test"] {
        let hub = knows_the_device();
        let hub_url = at("https://hub.test", &hub);
        let answered = hub_url.clone();
        let web = moved(move || names(&answered));
        let location = format!("{}{WELL_KNOWN}", at(to, &web));
        let old = moved(move || redirect(&location));
        follows(&at("http://hub.test", &old), &hub_url);
    }

    let hub = knows_the_device();
    let hub_url = at("http://hub.test", &hub);
    let answered = hub_url.clone();
    let old = Server::start(move |r| match r.path.as_str() {
        WELL_KNOWN => redirect("/moved"),
        "/moved" => names(&answered),
        _ => not_found(),
    });
    follows(&at("http://hub.test", &old), &hub_url);
}

#[test]
fn gives_up_on_redirects_that_go_round() {
    let old = moved(|| redirect(WELL_KNOWN));
    let path = registered_at(&old.url);
    assert_eq!(
        block_on(session::connect(&hub::agent(), &path)),
        Err(Error::Unreachable)
    );
}

// A person gives the URL and a code: what it leads to is registered at, wherever it is.
#[test]
fn registers_with_the_hub_gasho_web_names_on_another_host() {
    let hub = hub_server();
    let hub_url = at("http://hub.test", &hub);
    let answered = hub_url.clone();
    let web = moved(move || names(&answered));
    let location = format!("{}{WELL_KNOWN}", at("http://web.test", &web));
    let old = moved(move || redirect(&location));
    let path = common::temp_dir("register-elsewhere").join("gpui.json");
    let url = at("http://old.test", &old);
    let paired = block_on(session::pair(&agent_of_names(), &path, &url, "desk", "ABCD")).unwrap();
    assert_eq!(paired.server, hub_url);
    assert_eq!(config::load(&path).unwrap().unwrap().server, hub_url);
}
