// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::config::Device;
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub::{
    self, DeviceInfo, Error, Health, MAX_MEDIA_BYTES, Media, PROTOCOLS, PairingCode, WellKnown,
};
use gasho_gpui_test_support::{Reply, Server, closed_url, health, not_found};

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
    assert_eq!(block_on(hub::resolve(&hub::agent(), &url)).unwrap(), hub_server.url);
    assert_eq!(hub_server.routes(), ["GET /api/health"]);
}

#[test]
fn follows_gasho_web_to_the_hub_it_names() {
    let hub_server = Server::start(|_| health(1));
    let web = web(hub_server.url.clone());
    assert_eq!(block_on(hub::resolve(&hub::agent(), &web.url)).unwrap(), hub_server.url);
    assert_eq!(web.routes(), ["GET /api/health", "GET /.well-known/gasho-hub"]);
    assert_eq!(hub_server.routes(), ["GET /api/health"]);
}

// gasho-web's hubFromConfig: the paths asked are gasho-hub's own, whatever path its URL has.
#[test]
fn keeps_only_the_origin_of_the_hub_the_well_known_names() {
    let hub_server = Server::start(|_| health(1));
    let web = web(format!("{}/gasho/?from=web#top", hub_server.url));
    assert_eq!(block_on(hub::resolve(&hub::agent(), &web.url)).unwrap(), hub_server.url);
    assert_eq!(hub_server.routes(), ["GET /api/health"]);
}

#[test]
fn a_code_keeps_the_characters_of_the_server_s_alphabet_in_capitals() {
    assert_eq!(hub::code_chars("ab-cd ef23"), "ABCDEF23");
    assert_eq!(hub::code_chars("iIlLoO01あ"), "");
    assert_eq!(hub::CODE_ALPHABET.len(), 31);
}

/// gasho-web's `errorText` of a request with no answer.
const UNREACHABLE: &str = "Gasho サーバーにつながりません。";

#[test]
fn says_that_nothing_answers_as_gasho_web() {
    let agent = hub::agent();
    let resolved = |url: &str| block_on(hub::resolve(&agent, url)).unwrap_err().to_string();
    assert_eq!(resolved(&closed_url()), UNREACHABLE);
    assert_eq!(
        resolved(&web(closed_url()).url),
        UNREACHABLE,
        "the server gasho-web names is down"
    );

    let (url, device) = (closed_url(), device());
    for error in [
        block_on(hub::pair(&agent, &url, "desk", "ABCD-1234")).unwrap_err(),
        block_on(hub::me(&agent, &url, &device)).unwrap_err(),
        block_on(hub::logout(&agent, &url, &device)).unwrap_err(),
        block_on(hub::list_devices(&agent, &url, &device)).unwrap_err(),
        block_on(hub::fetch_media(&agent, &url, &device, "m1", "s1", "a.png")).unwrap_err(),
    ] {
        assert_eq!(error.to_string(), UNREACHABLE);
    }
}

// gasho-web's `healthProtocol`: a gasho-hub from before it told its protocol (1.0.2) is of protocol 1.
#[test]
fn a_hub_that_tells_no_protocol_is_of_protocol_1() {
    for body in [r#"{"ok":true,"version":"1.0.2"}"#, r#"{"ok":true}"#] {
        let server = Server::start(move |_| Reply::json(200, body));
        assert_eq!(
            block_on(hub::resolve(&hub::agent(), &server.url)),
            Ok(server.url.clone()),
            "{body}"
        );
        assert_eq!(server.routes(), ["GET /api/health"]);
    }
    let health: Health = serde_json::from_str(r#"{"ok":true}"#).unwrap();
    assert_eq!(health.protocol, 1);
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
    assert!(matches!(
        block_on(hub::resolve(&hub::agent(), &web1.url)),
        Err(Error::Other(_))
    ));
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
        let err = block_on(hub::resolve(&hub::agent(), &web.url)).unwrap_err();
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
    assert!(matches!(
        block_on(hub::resolve(&hub::agent(), &server.url)),
        Err(Error::Other(_))
    ));
}

// gasho-hub answered, so the well-known has nothing better to say. As gasho-web, the app goes on with it: the
// connection tells the mismatch.
#[test]
fn uses_a_hub_whose_protocol_it_cannot_use() {
    for protocol in [0, 2] {
        let server = Server::start(move |_| health(protocol));
        assert_eq!(
            block_on(hub::resolve(&hub::agent(), &server.url)),
            Ok(server.url.clone())
        );
        assert_eq!(server.routes(), ["GET /api/health"]);
    }
}

#[test]
fn uses_a_hub_whose_protocol_it_cannot_use_behind_gasho_web() {
    let hub_server = Server::start(|_| health(2));
    let web = web(hub_server.url.clone());
    assert_eq!(
        block_on(hub::resolve(&hub::agent(), &web.url)),
        Ok(hub_server.url.clone())
    );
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
    let paired = block_on(hub::pair(&hub::agent(), &server.url, "desk", "ABCD-1234")).unwrap();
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
        block_on(hub::pair(&hub::agent(), &server.url, "desk", "c")),
        Err(Error::Other(_))
    ));
}

// gasho-web's `errorText`.
#[test]
fn says_why_it_could_not_register_as_gasho_web() {
    for (status, body, said) in [
        (
            400,
            r#"{"error":"the code is wrong, used or expired"}"#,
            "コードが正しくないか、使用済みか、期限が切れています。",
        ),
        (
            429,
            r#"{"error":"too many attempts; wait a few minutes"}"#,
            "試行が多すぎます。数分待ってから、もう一度入力してください。",
        ),
        (
            401,
            r#"{"error":"this browser is not registered"}"#,
            "この端末は登録されていません。",
        ),
        (
            400,
            r#"{"error":"a name is needed"}"#,
            "エラー（400）：a name is needed",
        ),
        (502, "<html></html>", "エラー（502）：Bad Gateway"),
    ] {
        let server = Server::start(move |_| Reply::json(status, body));
        let error = block_on(hub::pair(&hub::agent(), &server.url, "desk", "c")).unwrap_err();
        assert_eq!(error.to_string(), said);
    }
}

// gasho-hub answers all that an address asks which its GASHO_ALLOW_NETS does not have with 403 and "forbidden".
#[test]
fn knows_a_server_that_does_not_allow_the_network_by_asking_once() {
    for (status, body, shut_out) in [
        (403, "forbidden", true),
        (403, "forbidden\n", true),
        // Another's: a proxy's page, and what gasho-hub itself refuses.
        (403, "<html></html>", false),
        (403, r#"{"error":"forbidden origin"}"#, false),
        (200, "forbidden", false),
    ] {
        let server = Server::start(move |_| Reply::json(status, body));
        assert_eq!(
            block_on(hub::shuts_out(&hub::agent(), &server.url)),
            shut_out,
            "{status} {body}"
        );
        assert_eq!(server.routes(), ["GET /api/health"]);
    }
    assert!(!block_on(hub::shuts_out(&hub::agent(), &closed_url())));
}

#[test]
fn asks_who_it_is_with_the_cookie() {
    let server = Server::start(|_| {
        Reply::json(
            200,
            r#"{"id":"dev1","kind":"browser","name":"desk","createdAt":"2026-12-07T00:00:00Z","current":true}"#,
        )
    });
    let me = block_on(hub::me(&hub::agent(), &server.url, &device())).unwrap();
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
        block_on(hub::me(&hub::agent(), &revoked.url, &device())),
        Err(Error::Unauthorized)
    );

    let broken = Server::start(|_| Reply::json(500, r#"{"error":"internal"}"#));
    assert!(matches!(
        block_on(hub::me(&hub::agent(), &broken.url, &device())),
        Err(Error::Other(_))
    ));
}

#[test]
fn logs_out_with_json_and_the_cookie() {
    let server = Server::start(|_| Reply::json(200, r#"{"ok":true}"#));
    block_on(hub::logout(&hub::agent(), &server.url, &device())).unwrap();
    let request = &server.requests()[0];
    assert_eq!(request.route(), "POST /api/logout");
    assert_eq!(request.header("origin"), None);
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
}

#[test]
fn device_is_not_current_when_the_field_is_missing() {
    let info: DeviceInfo =
        serde_json::from_str(r#"{"id":"dev2","kind":"machine","name":"build","createdAt":1760000000100}"#).unwrap();
    assert!(!info.current);
}

#[test]
fn manages_devices_with_the_cookie_and_no_origin() {
    let server = Server::start(|r| match r.route().as_str() {
        "GET /api/devices" => Reply::json(
            200,
            r#"[
                {"id":"dev1","kind":"browser","name":"desk","createdAt":1760000000000,"current":true},
                {"id":"dev2","kind":"machine","name":"build","createdAt":1760000000100,"lastSeenAt":1760000000200,"current":false}
            ]"#,
        ),
        "POST /api/pairing-codes" => Reply::json(201, r#"{"code":"ABCD-1234","expiresAt":1760000000300}"#),
        "PATCH /api/devices/%E7%AB%AF%E6%9C%AB%2F%20%3F%23" | "DELETE /api/devices/%E7%AB%AF%E6%9C%AB%2F%20%3F%23" => {
            Reply::json(200, r#"{"ok":true}"#)
        }
        _ => not_found(),
    });
    let agent = hub::agent();
    let url = &server.url;
    let device = device();
    assert_eq!(
        block_on(hub::list_devices(&agent, url, &device)).unwrap(),
        [
            DeviceInfo {
                id: "dev1".into(),
                kind: "browser".into(),
                name: "desk".into(),
                created_at: 1_760_000_000_000.0,
                last_seen_at: None,
                current: true,
            },
            DeviceInfo {
                id: "dev2".into(),
                kind: "machine".into(),
                name: "build".into(),
                created_at: 1_760_000_000_100.0,
                last_seen_at: Some(1_760_000_000_200.0),
                current: false,
            },
        ]
    );
    assert_eq!(
        block_on(hub::create_pairing_code(&agent, url, &device)).unwrap(),
        PairingCode {
            code: "ABCD-1234".into(),
            expires_at: 1_760_000_000_300.0,
        }
    );
    block_on(hub::rename_device(&agent, url, &device, "端末/ ?#", "開発 \"PC\"")).unwrap();
    block_on(hub::revoke_device(&agent, url, &device, "端末/ ?#")).unwrap();

    let requests = server.requests();
    assert_eq!(requests.len(), 4);
    for request in &requests {
        assert_eq!(request.header("origin"), None);
        assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
    }
    assert!(requests[0].body.is_empty());
    assert_eq!(requests[0].header("content-type"), None);
    for request in &requests[1..] {
        assert_eq!(request.header("content-type"), Some("application/json"));
    }
    assert_eq!(requests[1].body, "{}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&requests[2].body).unwrap(),
        serde_json::json!({"name":"開発 \"PC\""})
    );
    assert_eq!(requests[3].body, "{}");
}

#[test]
fn reports_device_api_authentication_and_json_errors() {
    for (status, expected) in [
        (401, Error::Unauthorized),
        (
            403,
            Error::Other("Gasho サーバーが 403 を返しました: access denied".into()),
        ),
        // Told apart: the device is gone (4rtofl/Gasho.Epic#1753).
        (
            404,
            Error::NotFound("Gasho サーバーが 404 を返しました: access denied".into()),
        ),
    ] {
        let server = Server::start(move |_| Reply::json(status, r#"{"error":"access denied"}"#));
        let agent = hub::agent();
        let url = &server.url;
        let device = device();
        assert_eq!(block_on(hub::list_devices(&agent, url, &device)).unwrap_err(), expected);
        assert_eq!(
            block_on(hub::create_pairing_code(&agent, url, &device)).unwrap_err(),
            expected
        );
        assert_eq!(
            block_on(hub::rename_device(&agent, url, &device, "dev2", "build")).unwrap_err(),
            expected
        );
        assert_eq!(
            block_on(hub::revoke_device(&agent, url, &device, "dev2")).unwrap_err(),
            expected
        );
    }
}

#[test]
fn encodes_uri_components_as_javascript_does() {
    for (raw, encoded) in [
        ("abcXYZ019-_.~", "abcXYZ019-_.~"),
        ("a b", "a%20b"),
        ("#?&=/+%", "%23%3F%26%3D%2F%2B%25"),
        (r"C:\Users\me\shot.png", "C%3A%5CUsers%5Cme%5Cshot.png"),
        ("画像", "%E7%94%BB%E5%83%8F"),
        ("🎉", "%F0%9F%8E%89"),
        ("", ""),
    ] {
        assert_eq!(hub::encode_uri_component(raw), encoded, "{raw}");
    }
}

#[test]
fn a_branch_page_keeps_the_slashes_and_encodes_the_rest_of_the_name() {
    let repo = "https://github.com/4rtofl/Gasho.GPUI";
    assert_eq!(hub::branch_url(repo, "main"), format!("{repo}/tree/main"));
    assert_eq!(
        hub::branch_url(repo, "feat/#32 web?"),
        format!("{repo}/tree/feat/%2332%20web%3F")
    );
}

fn image(status: u16, content_type: &str, body: &str) -> Reply {
    Reply {
        status,
        headers: vec![("content-type".into(), content_type.into())],
        body: body.into(),
    }
}

#[test]
fn fetches_media_with_the_device_cookie() {
    let server = Server::start(|_| image(200, "image/png", "PNGDATA"));
    let media = block_on(hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a/shot.png",
    ))
    .unwrap();
    assert_eq!(
        media,
        Media {
            mime: "image/png".into(),
            bytes: b"PNGDATA".to_vec()
        }
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.route(), "GET /media/m1/s1?path=%2Fa%2Fshot.png");
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
    assert_eq!(request.header("origin"), None);
}

#[test]
fn encodes_the_machine_the_session_and_the_path() {
    let server = Server::start(|_| image(200, "image/jpeg", "x"));
    block_on(hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "my machine/#1",
        "s?&2",
        r"C:\写真\a b#c?d&e.jpg",
    ))
    .unwrap();
    assert_eq!(
        server.routes(),
        vec![
            "GET /media/my%20machine%2F%231/s%3F%262?path=C%3A%5C%E5%86%99%E7%9C%9F%5Ca%20b%23c%3Fd%26e.jpg".to_owned()
        ]
    );
}

#[test]
fn reads_the_media_type_without_its_parameters() {
    let server = Server::start(|_| image(200, "Image/PNG; charset=binary", "x"));
    let media = block_on(hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.png",
    ))
    .unwrap();
    assert_eq!(media.mime, "image/png");
}

#[test]
fn tells_401_from_other_failures() {
    let server = Server::start(|_| Reply::json(401, r#"{"error":"unauthorized"}"#));
    assert_eq!(
        block_on(hub::fetch_media(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            "/a.png"
        )),
        Err(Error::Unauthorized)
    );
    let server = Server::start(|_| image(404, "text/plain; charset=utf-8", "ファイルがありません。"));
    match block_on(hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.png",
    )) {
        Err(Error::Other(message)) => {
            assert!(
                message.contains("404") && message.contains("ファイルがありません。"),
                "{message}"
            )
        }
        other => panic!("{other:?}"),
    }
    let server = Server::start(|_| image(502, "text/plain", ""));
    match block_on(hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.png",
    )) {
        Err(Error::Other(message)) => assert!(message.contains("502"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        block_on(hub::fetch_media(
            &hub::agent(),
            &closed_url(),
            &device(),
            "m1",
            "s1",
            "/a.png"
        )),
        Err(Error::Unreachable)
    );
}

#[test]
fn takes_media_up_to_the_limit() {
    let server = Server::start(|_| image(200, "image/png", "12345"));
    let media = block_on(hub::fetch_media_with_limit(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.png",
        5,
    ))
    .unwrap();
    assert_eq!(media.bytes, b"12345");
    assert_eq!(MAX_MEDIA_BYTES, 10 * 1024 * 1024);
}

// gasho-hub answers a Range with 206, and an empty file, which has none of it, with 416. What answers with the whole file
// is not read further.
#[test]
fn reads_the_start_of_media_alone() {
    let start = |status, body: &'static str| {
        let server = Server::start(move |_| image(status, "image/heic", body));
        let (agent, device) = (hub::agent(), device());
        let read = hub::fetch_media_start(&agent, &server.url, &device, "m1", "s1", "/a.heic", 4);
        let read = block_on(read);
        assert_eq!(server.requests()[0].header("range"), Some("bytes=0-3"));
        assert_eq!(server.requests()[0].header("cookie"), Some("gasho_device=dev1.tok1"));
        read
    };
    assert_eq!(start(206, "1234"), Ok(b"1234".to_vec()));
    assert_eq!(start(206, "12"), Ok(b"12".to_vec()));
    assert_eq!(start(200, "123456"), Ok(b"1234".to_vec()));
    assert_eq!(start(416, "range not satisfiable"), Ok(Vec::new()));
    assert_eq!(start(401, ""), Err(Error::Unauthorized));
    assert!(matches!(start(404, "ファイルがありません。"), Err(Error::Other(_))));
}

#[test]
fn refuses_media_whose_length_is_over_the_limit() {
    let server = Server::start(|_| image(200, "image/png", "123456"));
    assert!(matches!(
        block_on(hub::fetch_media_with_limit(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            "/a.png",
            5
        )),
        Err(Error::TooLarge(5))
    ));
}

// Without Content-Length, the bytes that come are counted.
#[test]
fn refuses_media_whose_body_is_over_the_limit() {
    let server =
        Server::start(|_| image(200, "image/png", "6\r\n123456\r\n0\r\n\r\n").header("transfer-encoding", "chunked"));
    assert!(matches!(
        block_on(hub::fetch_media_with_limit(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            "/a.png",
            5
        )),
        Err(Error::TooLarge(5))
    ));
    let server =
        Server::start(|_| image(200, "image/png", "5\r\n12345\r\n0\r\n\r\n").header("transfer-encoding", "chunked"));
    let media = block_on(hub::fetch_media_with_limit(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.png",
        5,
    ))
    .unwrap();
    assert_eq!(media.bytes, b"12345");
}

// As a browser loads gasho-web's `ReplyImage` (`referrerPolicy="no-referrer"`): from its address alone, with nothing of
// gasho-hub's.
#[test]
fn fetches_an_image_on_the_web_with_neither_the_device_cookie_nor_a_referrer() {
    let server = Server::start(|_| image(200, "image/png; x=1", "PNGDATA"));
    let url = format!("{}/shots/a.png?v=2", server.url);
    let media = block_on(hub::fetch_web_image(&hub::agent(), &url)).unwrap();
    assert_eq!(
        media,
        Media {
            mime: "image/png".into(),
            bytes: b"PNGDATA".to_vec()
        }
    );
    let requests = server.requests();
    assert_eq!(requests[0].route(), "GET /shots/a.png?v=2");
    assert_eq!(requests[0].header("cookie"), None);
    assert_eq!(requests[0].header("referer"), None);

    let server = Server::start(|_| image(404, "text/html", "<p>not found</p>"));
    match block_on(hub::fetch_web_image(&hub::agent(), &format!("{}/a.png", server.url))) {
        Err(Error::Other(message)) => assert!(message.contains("404"), "{message}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn downloads_a_sent_file_with_cookie_and_download_query() {
    let server = Server::start(|_| image(200, "application/octet-stream", "hello,csv\n1,2\n"));
    let dest = std::env::temp_dir().join(format!("gasho-gpui-download-ok-{}.csv", std::process::id()));
    let _ = std::fs::remove_file(&dest);

    let written = block_on(hub::download_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/work/out.csv",
        &dest,
    ))
    .unwrap();
    assert_eq!(written, 14);
    assert_eq!(std::fs::read(&dest).unwrap(), b"hello,csv\n1,2\n");
    let _ = std::fs::remove_file(&dest);

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].route(),
        "GET /media/m1/s1?path=%2Fwork%2Fout.csv&download=1"
    );
    assert_eq!(requests[0].header("cookie"), Some("gasho_device=dev1.tok1"));
}

#[test]
fn download_media_reports_401_and_http_errors_without_creating_file() {
    let dest = std::env::temp_dir().join(format!("gasho-gpui-download-err-{}.bin", std::process::id()));
    let _ = std::fs::remove_file(&dest);

    let server = Server::start(|_| Reply::json(401, r#"{"error":"unauthorized"}"#));
    assert_eq!(
        block_on(hub::download_media(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            "/a.bin",
            &dest
        )),
        Err(Error::Unauthorized)
    );
    assert!(!dest.exists());

    let server = Server::start(|_| image(404, "text/plain; charset=utf-8", "見つかりません"));
    match block_on(hub::download_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/a.bin",
        &dest,
    )) {
        Err(Error::Other(msg)) => assert!(msg.contains("404") && msg.contains("見つかりません"), "{msg}"),
        other => panic!("{other:?}"),
    }
    assert!(!dest.exists());
}

// 4rtofl/Gasho.Epic#1260: the Viewer asks for the size alone first.
#[test]
fn the_size_of_a_file_is_told_without_reading_it() {
    let server = Server::start(|request| match request.path.as_str() {
        "/media/m1/s1?path=%2Fwork%2Fa.zip" => image(200, "application/zip", "").header("content-length", "62914560"),
        "/media/m1/s1?path=%2Fwork%2Fgone.zip" => image(404, "text/plain", ""),
        "/media/m1/s1?path=%2Fwork%2Foffline.zip" => image(503, "text/plain", ""),
        "/media/m1/s1?path=%2Fwork%2Flate.zip" => image(504, "text/plain", ""),
        _ => image(403, "text/plain", ""),
    });
    let size = |path: &str| block_on(hub::media_size(&hub::agent(), &server.url, &device(), "m1", "s1", path));
    assert_eq!(size("/work/a.zip"), Ok(62_914_560));
    let request = &server.requests()[0];
    assert_eq!(request.route(), "HEAD /media/m1/s1?path=%2Fwork%2Fa.zip");
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
    for (path, why) in [
        ("/work/gone.zip", "ファイルがありません"),
        ("/work/offline.zip", "working server がオフライン"),
        ("/work/late.zip", "working server から応答がありません"),
    ] {
        match size(path) {
            Err(Error::Other(message)) => assert!(message.contains(why), "{message}"),
            other => panic!("{other:?}"),
        }
    }
    // Told from what may pass: an older gasho-daemon answers so of every file of the session's folder.
    match size("/etc/a.zip") {
        Err(Error::Refused(message)) => {
            assert!(
                message.contains("working server") && message.contains("403"),
                "{message}"
            )
        }
        other => panic!("{other:?}"),
    }

    let server = Server::start(|_| image(401, "text/plain", ""));
    assert_eq!(
        block_on(hub::media_size(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            "/a.zip"
        )),
        Err(Error::Unauthorized)
    );
}

// Condition 3 of 4rtofl/Gasho.GPUI#742: a video is asked for a part at a time.
#[test]
fn a_part_of_a_file_is_read_and_anything_but_that_part_refused() {
    use std::sync::Arc;

    let server = Server::start(|request| match request.path.as_str() {
        "/media/m1/s1?path=%2Fa%20b.mp4" => image(206, "video/mp4", "cde"),
        "/media/m1/s1?path=%2Fwhole.mp4" => image(200, "video/mp4", "abcdefgh"),
        "/media/m1/s1?path=%2Fshort.mp4" => image(206, "video/mp4", "c"),
        "/media/m1/s1?path=%2Fgone.mp4" => image(404, "text/plain", "ファイルがありません。"),
        _ => image(401, "text/plain", ""),
    });
    let part = |path: &str, length| {
        block_on(hub::fetch_media_range(
            &hub::agent(),
            &server.url,
            &device(),
            "m1",
            "s1",
            path,
            2,
            length,
            &Arc::default(),
        ))
    };
    assert_eq!(part("/a b.mp4", 3), Ok(b"cde".to_vec()));
    let request = &server.requests()[0];
    assert_eq!(request.method, "GET");
    assert_eq!(request.header("range"), Some("bytes=2-4"));
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
    assert_eq!(part("/a b.mp4", 0), Ok(Vec::new()));
    assert_eq!(server.requests().len(), 1, "nothing is asked for nothing");

    for (path, said) in [
        ("/whole.mp4", "途中から"),
        ("/short.mp4", "変わりました"),
        ("/gone.mp4", "404"),
    ] {
        match part(path, 3) {
            Err(Error::Other(message)) => assert!(message.contains(said), "{path}: {message}"),
            other => panic!("{path}: {other:?}"),
        }
    }
    assert_eq!(part("/other.mp4", 3), Err(Error::Unauthorized));
}

// 4rtofl/Gasho.Epic#1260: closing the Viewer ends the reading, and gasho-hub's with it.
#[test]
fn media_is_read_no_further_once_told_to_stop() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let stop = Arc::new(AtomicBool::new(false));
    let closing = stop.clone();
    // Whether the app closed the connection before the 10 seconds a file sent slowly is given here.
    let closed = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0u8; 1024]);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: 52428800\r\n\r\n")
            .unwrap();
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(10) {
            if stream.write_all(&[0u8; 1024]).is_err() {
                return true;
            }
            thread::sleep(Duration::from_millis(1));
            if started.elapsed() > Duration::from_millis(100) {
                closing.store(true, Ordering::Relaxed);
            }
        }
        false
    });
    let read = block_on(hub::fetch_media_until(
        &hub::download_agent(),
        &url,
        &device(),
        "m1",
        "s1",
        "/work/a.zip",
        50 * 1024 * 1024,
        &stop,
    ));
    assert!(matches!(read, Err(Error::Other(_))), "{read:?}");
    assert!(closed.join().unwrap(), "the connection is closed");
}

// 4rtofl/Gasho.Epic#1260: nothing tells of a connection cut on its way (the network changed, the computer slept). The one
// who waits for the file is told, and what reads it for a Viewer closed since ends too. As gasho-hub closes the
// connection, once it cannot read the rest or the file changed, it is told in words as well.
#[test]
fn media_that_stops_coming_is_given_up() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    let waits = hub::download_agent().config().timeout_per_read();
    assert_eq!(waits, Some(Duration::from_secs(30)));

    let cut_off = "通信が途中で切れたか、読んでいる間にファイルが変わりました";
    // gasho-hub sends no head either, when the file changed before its first part was read.
    for (begins, stays_open, why) in [
        (true, true, "通信が途中で止まりました"),
        (true, false, cut_off),
        (false, false, cut_off),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        // Each connection has the start of a file and nothing more, or nothing at all.
        let sent = thread::spawn(move || {
            [(); 2].map(|()| {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = stream.read(&mut [0u8; 1024]);
                if begins {
                    stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: 1000\r\n\r\nPK",
                        )
                        .unwrap();
                }
                stays_open.then_some(stream)
            })
        });
        let config = ureq::Agent::config_builder().timeout_per_read(Some(Duration::from_millis(200)));
        let agent: gasho_gpui_core::http::Agent = ureq::Agent::from(config.build()).into();
        let read = block_on(hub::fetch_media_until(
            &agent,
            &url,
            &device(),
            "m1",
            "s1",
            "/work/a.zip",
            1000,
            &Arc::default(),
        ));
        let folder = std::env::temp_dir().join(format!("gasho-gpui-still-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let saved = block_on(hub::download_media(
            &agent,
            &url,
            &device(),
            "m1",
            "s1",
            "/work/a.zip",
            &folder.join("a.zip"),
        ));
        for result in [read.map(|_| ()), saved.map(|_| ())] {
            match result {
                Err(Error::Other(said)) => assert!(said.contains(why), "{said}"),
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0, "nothing of it is left");
        let _ = std::fs::remove_dir_all(&folder);
        drop(sent.join().unwrap());
    }
}

#[test]
fn download_media_preserves_existing_file_when_transfer_aborts() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let _ = stream.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 1000\r\nConnection: close\r\n\r\npartial",
        );
        let _ = stream.flush();
    });

    let dir = std::env::temp_dir().join(format!("gasho-gpui-download-abort-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("existing.bin");
    std::fs::write(&dest, b"original-content").unwrap();

    let url = format!("http://{addr}");
    let err = block_on(hub::download_media(
        &hub::download_agent(),
        &url,
        &device(),
        "m1",
        "s1",
        "/work/existing.bin",
        &dest,
    ))
    .unwrap_err();
    handle.join().unwrap();

    assert!(matches!(err, Error::Other(_)), "{err:?}");
    assert_eq!(std::fs::read(&dest).unwrap(), b"original-content");
    let entries: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("existing.bin")]);
    let _ = std::fs::remove_dir_all(&dir);
}
