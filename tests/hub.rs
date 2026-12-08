mod common;

use common::{Reply, Server, closed_url, health, not_found};
use gasho_gpui::config::Device;
use gasho_gpui::hub::{self, DeviceInfo, Error, Health, MAX_MEDIA_BYTES, Media, PROTOCOLS, PairingCode, WellKnown};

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
        hub::list_devices(&agent, url, &device).unwrap(),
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
        hub::create_pairing_code(&agent, url, &device).unwrap(),
        PairingCode {
            code: "ABCD-1234".into(),
            expires_at: 1_760_000_000_300.0,
        }
    );
    hub::rename_device(&agent, url, &device, "端末/ ?#", "開発 \"PC\"").unwrap();
    hub::revoke_device(&agent, url, &device, "端末/ ?#").unwrap();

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
        (403, Error::Other("gasho-hub が 403 を返しました: access denied".into())),
    ] {
        let server = Server::start(move |_| Reply::json(status, r#"{"error":"access denied"}"#));
        let agent = hub::agent();
        let url = &server.url;
        let device = device();
        assert_eq!(hub::list_devices(&agent, url, &device).unwrap_err(), expected);
        assert_eq!(hub::create_pairing_code(&agent, url, &device).unwrap_err(), expected);
        assert_eq!(
            hub::rename_device(&agent, url, &device, "dev2", "build").unwrap_err(),
            expected
        );
        assert_eq!(hub::revoke_device(&agent, url, &device, "dev2").unwrap_err(), expected);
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
    let media = hub::fetch_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a/shot.png").unwrap();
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
    hub::fetch_media(
        &hub::agent(),
        &server.url,
        &device(),
        "my machine/#1",
        "s?&2",
        r"C:\写真\a b#c?d&e.jpg",
    )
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
    let media = hub::fetch_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png").unwrap();
    assert_eq!(media.mime, "image/png");
}

#[test]
fn tells_401_from_other_failures() {
    let server = Server::start(|_| Reply::json(401, r#"{"error":"unauthorized"}"#));
    assert_eq!(
        hub::fetch_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png"),
        Err(Error::Unauthorized)
    );
    let server = Server::start(|_| image(404, "text/plain; charset=utf-8", "ファイルがありません。"));
    match hub::fetch_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png") {
        Err(Error::Other(message)) => {
            assert!(
                message.contains("404") && message.contains("ファイルがありません。"),
                "{message}"
            )
        }
        other => panic!("{other:?}"),
    }
    let server = Server::start(|_| image(502, "text/plain", ""));
    match hub::fetch_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png") {
        Err(Error::Other(message)) => assert!(message.contains("502"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        hub::fetch_media(&hub::agent(), &closed_url(), &device(), "m1", "s1", "/a.png"),
        Err(Error::Other(_))
    ));
}

#[test]
fn takes_media_up_to_the_limit() {
    let server = Server::start(|_| image(200, "image/png", "12345"));
    let media = hub::fetch_media_with_limit(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png", 5).unwrap();
    assert_eq!(media.bytes, b"12345");
    assert_eq!(MAX_MEDIA_BYTES, 10 * 1024 * 1024);
}

#[test]
fn refuses_media_whose_length_is_over_the_limit() {
    let server = Server::start(|_| image(200, "image/png", "123456"));
    assert!(matches!(
        hub::fetch_media_with_limit(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png", 5),
        Err(Error::Other(_))
    ));
}

// Without Content-Length, the bytes that come are counted.
#[test]
fn refuses_media_whose_body_is_over_the_limit() {
    let server =
        Server::start(|_| image(200, "image/png", "6\r\n123456\r\n0\r\n\r\n").header("transfer-encoding", "chunked"));
    assert!(matches!(
        hub::fetch_media_with_limit(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png", 5),
        Err(Error::Other(_))
    ));
    let server =
        Server::start(|_| image(200, "image/png", "5\r\n12345\r\n0\r\n\r\n").header("transfer-encoding", "chunked"));
    let media = hub::fetch_media_with_limit(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.png", 5).unwrap();
    assert_eq!(media.bytes, b"12345");
}

#[test]
fn downloads_a_sent_file_with_cookie_and_download_query() {
    let server = Server::start(|_| image(200, "application/octet-stream", "hello,csv\n1,2\n"));
    let dest = std::env::temp_dir().join(format!("gasho-gpui-download-ok-{}.csv", std::process::id()));
    let _ = std::fs::remove_file(&dest);

    let written = hub::download_media(
        &hub::agent(),
        &server.url,
        &device(),
        "m1",
        "s1",
        "/work/out.csv",
        &dest,
    )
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
        hub::download_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.bin", &dest),
        Err(Error::Unauthorized)
    );
    assert!(!dest.exists());

    let server = Server::start(|_| image(404, "text/plain; charset=utf-8", "見つかりません"));
    match hub::download_media(&hub::agent(), &server.url, &device(), "m1", "s1", "/a.bin", &dest) {
        Err(Error::Other(msg)) => assert!(msg.contains("404") && msg.contains("見つかりません"), "{msg}"),
        other => panic!("{other:?}"),
    }
    assert!(!dest.exists());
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
    let err = hub::download_media(
        &hub::download_agent(),
        &url,
        &device(),
        "m1",
        "s1",
        "/work/existing.bin",
        &dest,
    )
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

#[test]
fn download_media_times_out_stalled_body_and_preserves_existing_file() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let release = Arc::new((Mutex::new(false), Condvar::new()));
    let release_srv = Arc::clone(&release);
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let _ = stream.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 1000\r\n\r\npartial",
        );
        let _ = stream.flush();
        // Hold the socket open without sending the rest of the body until the test finishes.
        let (lock, cvar) = &*release_srv;
        let mut done = lock.lock().unwrap();
        while !*done {
            let (guard, timeout) = cvar.wait_timeout(done, Duration::from_secs(5)).unwrap();
            done = guard;
            if timeout.timed_out() {
                break;
            }
        }
    });

    let dir = std::env::temp_dir().join(format!("gasho-gpui-download-stall-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("existing.bin");
    std::fs::write(&dest, b"keep-me").unwrap();

    let url = format!("http://{addr}");
    let agent = hub::download_agent_with_body_timeout(Duration::from_millis(120), Duration::from_millis(300));
    let started = std::time::Instant::now();
    let err = hub::download_media(&agent, &url, &device(), "m1", "s1", "/work/existing.bin", &dest).unwrap_err();
    let elapsed = started.elapsed();

    let (lock, cvar) = &*release;
    *lock.lock().unwrap() = true;
    cvar.notify_all();
    handle.join().unwrap();

    assert!(matches!(err, Error::Other(_)), "{err:?}");
    assert!(
        elapsed < Duration::from_secs(2),
        "expected client body timeout before server closed socket, took {elapsed:?}"
    );
    assert_eq!(std::fs::read(&dest).unwrap(), b"keep-me");
    let entries: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("existing.bin")]);
    let _ = std::fs::remove_dir_all(&dir);
}
