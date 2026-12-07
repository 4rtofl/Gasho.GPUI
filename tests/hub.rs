mod common;

use common::{Reply, Server, closed_url, health, not_found};
use gasho_gpui::config::Device;
use gasho_gpui::hub::{self, Error, Health, PROTOCOLS, WellKnown};

#[test]
fn reads_health() {
    let health: Health = serde_json::from_str(r#"{"ok":true,"version":"1.3.1","protocol":1}"#).unwrap();
    assert_eq!(
        health,
        Health {
            ok: true,
            version: "1.3.1".into(),
            protocol: 1
        }
    );
    assert!(PROTOCOLS.contains(&health.protocol));
}

// gasho-hub answers its own /api/health with "self": true when it checks itself.
#[test]
fn reads_health_with_more_fields() {
    let health: Health = serde_json::from_str(r#"{"ok":true,"version":"1.3.1","protocol":1,"self":true}"#).unwrap();
    assert_eq!(health.protocol, 1);
}

#[test]
fn reads_well_known() {
    let known: WellKnown = serde_json::from_str(r#"{"hub":"http://host:7742"}"#).unwrap();
    assert_eq!(known.hub, "http://host:7742");
}

fn device() -> Device {
    Device {
        device_id: "dev1".into(),
        token: "tok1".into(),
        name: "desk".into(),
    }
}

/// gasho-web: its own page at /api/health, and the hub at the well-known.
fn web(hub: String) -> Server {
    Server::start(move |r| match r.path.as_str() {
        "/.well-known/gasho-hub" => Reply::json(200, &format!(r#"{{"hub":"{hub}"}}"#)),
        _ => Reply {
            status: 200,
            headers: vec![("content-type".into(), "text/html".into())],
            body: "<!doctype html>".into(),
        },
    })
}

#[test]
fn normalizes_urls() {
    assert_eq!(hub::normalize_url(" http://host:7742/ ").unwrap(), "http://host:7742");
    assert_eq!(hub::normalize_url("https://host").unwrap(), "https://host");
    for bad in ["host:7742", "ftp://host", "http://", "http://a b", ""] {
        assert!(hub::normalize_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn makes_the_websocket_url() {
    for (server, ws) in [
        ("http://host:7742", "ws://host:7742/ws/client"),
        ("https://hub.example", "wss://hub.example/ws/client"),
        (" http://host:7742/ ", "ws://host:7742/ws/client"),
        ("https://example.com/gasho/", "wss://example.com/gasho/ws/client"),
        ("http://[::1]:7742", "ws://[::1]:7742/ws/client"),
        ("http://host:7742/?a=1#top", "ws://host:7742/ws/client"),
        ("https://host/base#x", "wss://host/base/ws/client"),
    ] {
        assert_eq!(hub::ws_url(server).unwrap(), ws, "{server}");
    }
    for bad in ["host:7742", "ws://host", "ftp://host", "http://", "http://?a=1", ""] {
        assert!(hub::ws_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn resolves_a_hub_that_answers() {
    let hub_server = Server::start(|_| health(1));
    let url = format!("{}/", hub_server.url);
    assert_eq!(hub::resolve(&hub::agent(), &url).unwrap(), hub_server.url);
    assert_eq!(hub_server.routes(), ["GET /api/health"]);
}

#[test]
fn follows_gasho_web_to_the_hub_it_names() {
    let hub_server = Server::start(|_| health(1));
    let web = web(hub_server.url.clone());
    assert_eq!(hub::resolve(&hub::agent(), &web.url).unwrap(), hub_server.url);
    assert_eq!(web.routes(), ["GET /api/health", "GET /.well-known/gasho-hub"]);
    assert_eq!(hub_server.routes(), ["GET /api/health"]);
}

#[test]
fn asks_the_well_known_when_nothing_answers_and_fails_with_it() {
    assert!(matches!(
        hub::resolve(&hub::agent(), &closed_url()),
        Err(Error::Other(_))
    ));
}

// Two gasho-webs naming each other: the second's well-known is never asked.
#[test]
fn follows_the_well_known_once() {
    let second = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let first_url = second.clone();
    let web2 = Server::start(move |r| match r.path.as_str() {
        "/.well-known/gasho-hub" => Reply::json(200, &format!(r#"{{"hub":"{}"}}"#, first_url.lock().unwrap())),
        _ => not_found(),
    });
    let web1 = web(web2.url.clone());
    *second.lock().unwrap() = web1.url.clone();
    assert!(matches!(hub::resolve(&hub::agent(), &web1.url), Err(Error::Other(_))));
    assert_eq!(web1.routes(), ["GET /api/health", "GET /.well-known/gasho-hub"]);
    assert_eq!(web2.routes(), ["GET /api/health"]);
}

#[test]
fn a_bad_well_known_is_an_error() {
    for answer in [
        Reply::json(200, r#"{"hub":"ftp://host"}"#),
        Reply::json(200, r#"{"hub":"host:7742"}"#),
        not_found(),
        Reply::json(200, "not json"),
        Reply::json(200, r#"{"url":"http://host"}"#),
    ] {
        let answer = std::sync::Mutex::new(Some(answer));
        let web = Server::start(move |r| match r.path.as_str() {
            "/.well-known/gasho-hub" => answer.lock().unwrap().take().unwrap(),
            _ => not_found(),
        });
        let err = hub::resolve(&hub::agent(), &web.url).unwrap_err();
        assert!(matches!(err, Error::Other(_)), "{err}");
        assert_eq!(web.routes(), ["GET /api/health", "GET /.well-known/gasho-hub"]);
    }
}

#[test]
fn a_hub_that_is_not_ok_is_not_used() {
    let server = Server::start(|r| match r.path.as_str() {
        "/api/health" => Reply::json(200, r#"{"ok":false,"version":"1.3.1","protocol":1}"#),
        _ => not_found(),
    });
    assert!(matches!(hub::resolve(&hub::agent(), &server.url), Err(Error::Other(_))));
}

// gasho-hub answered, so the well-known has nothing better to say.
#[test]
fn stops_at_a_protocol_it_cannot_use() {
    for protocol in [0, 2] {
        let server = Server::start(move |_| health(protocol));
        assert_eq!(hub::resolve(&hub::agent(), &server.url), Err(Error::Protocol(protocol)));
        assert_eq!(server.routes(), ["GET /api/health"]);
    }
}

#[test]
fn stops_at_a_protocol_it_cannot_use_behind_gasho_web() {
    let hub_server = Server::start(|_| health(2));
    let web = web(hub_server.url.clone());
    assert_eq!(hub::resolve(&hub::agent(), &web.url), Err(Error::Protocol(2)));
}

#[test]
fn pairs_as_a_browser() {
    let server = Server::start(|_| {
        Reply::json(201, r#"{"deviceId":"dev1","name":"desk"}"#)
            .header("set-cookie", "other=1; Path=/")
            .header(
                "set-cookie",
                "gasho_device=dev1.tok1; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000",
            )
    });
    let paired = hub::pair(&hub::agent(), &server.url, "desk", "ABCD-1234").unwrap();
    assert_eq!(paired, device());

    let request = &server.requests()[0];
    assert_eq!(request.route(), "POST /api/pair");
    assert_eq!(request.header("origin"), None);
    assert_eq!(request.header("content-type"), Some("application/json"));
    let body: serde_json::Value = serde_json::from_str(&request.body).unwrap();
    assert_eq!(
        body,
        serde_json::json!({"kind":"browser","name":"desk","code":"ABCD-1234"})
    );
}

#[test]
fn reads_the_device_cookie() {
    assert_eq!(
        hub::device_cookie(["a=b", " gasho_device=dev1.tok.en ; Path=/; HttpOnly"]),
        Some(("dev1".into(), "tok.en".into()))
    );
    for bad in [
        "gasho_device=",
        "gasho_device=dev1",
        "gasho_device=.tok1",
        "gasho_device=dev1.",
        "x_gasho_device=a.b",
    ] {
        assert_eq!(hub::device_cookie([bad, "other=a.b"]), None, "{bad}");
    }
    assert_eq!(hub::device_cookie([]), None);
}

#[test]
fn pairing_without_the_cookie_is_an_error() {
    let server = Server::start(|_| {
        Reply::json(201, r#"{"deviceId":"dev1","name":"desk"}"#).header("set-cookie", "gasho_device=dev1; Path=/")
    });
    assert!(matches!(
        hub::pair(&hub::agent(), &server.url, "desk", "c"),
        Err(Error::Other(_))
    ));
}

#[test]
fn passes_on_gasho_hubs_error() {
    let server = Server::start(|_| Reply::json(400, r#"{"error":"the code is wrong, used or expired"}"#));
    let err = hub::pair(&hub::agent(), &server.url, "desk", "c").unwrap_err();
    assert!(err.to_string().contains("the code is wrong, used or expired"), "{err}");
}

#[test]
fn asks_who_it_is_with_the_cookie() {
    let server = Server::start(|_| {
        Reply::json(
            200,
            r#"{"id":"dev1","kind":"browser","name":"desk","createdAt":"2026-12-07T00:00:00Z","current":true}"#,
        )
    });
    let me = hub::me(&hub::agent(), &server.url, &device()).unwrap();
    assert_eq!(
        me,
        hub::Me {
            id: "dev1".into(),
            name: "desk".into()
        }
    );
    let request = &server.requests()[0];
    assert_eq!(request.route(), "GET /api/me");
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
}

#[test]
fn tells_a_revoked_token_from_other_errors() {
    let revoked = Server::start(|_| Reply::json(401, r#"{"error":"this browser is not registered"}"#));
    assert_eq!(
        hub::me(&hub::agent(), &revoked.url, &device()),
        Err(Error::Unauthorized)
    );

    let broken = Server::start(|_| Reply::json(500, r#"{"error":"internal"}"#));
    assert!(matches!(
        hub::me(&hub::agent(), &broken.url, &device()),
        Err(Error::Other(_))
    ));
    assert!(matches!(
        hub::me(&hub::agent(), &closed_url(), &device()),
        Err(Error::Other(_))
    ));
}

#[test]
fn logs_out_with_json_and_the_cookie() {
    let server = Server::start(|_| Reply::json(200, r#"{"ok":true}"#));
    hub::logout(&hub::agent(), &server.url, &device()).unwrap();
    let request = &server.requests()[0];
    assert_eq!(request.route(), "POST /api/logout");
    assert_eq!(request.header("origin"), None);
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
}
