// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::api_account::{ApiForm, checked, key_problem, url_of};
use gasho_gpui_core::state::{ApiKey, ClientToHub};
use serde_json::json;

#[test]
fn the_form_is_checked_as_gasho_daemon_checks_it() {
    assert_eq!(
        checked(
            " 社内の推論サーバー ",
            "https://api.example.com/anthropic",
            " qwen3 ",
            ""
        ),
        Ok(ApiForm {
            name: "社内の推論サーバー".into(),
            url: "https://api.example.com/anthropic".into(),
            model: "qwen3".into(),
            context_tokens: None,
        })
    );
    assert_eq!(
        checked("a", "https://x.example", "m", "200000").map(|f| f.context_tokens),
        Ok(Some(200_000))
    );
    let name = checked(&"名".repeat(65), "https://x.example", "m", "").unwrap_err();
    assert_eq!(name, "名前は、制御文字を含まない 1〜64 文字にしてください。");
    assert!(checked(&"名".repeat(64), "https://x.example", "m", "").is_ok());
    assert_eq!(checked("a\u{7}", "https://x.example", "m", ""), Err(name));
    assert_eq!(
        checked("a", "https://x.example", "", ""),
        Err("モデル名は、制御文字を含まない 1〜200 文字にしてください。".into())
    );
    for tokens in ["0", "100000001", "1e6"] {
        assert_eq!(
            checked("a", "https://x.example", "m", tokens),
            Err("コンテキストのトークン数は、1〜100000000 にしてください。".into()),
            "{tokens}"
        );
    }
}

#[test]
fn http_is_only_for_this_machine_private_addresses_and_tailscale() {
    for near in [
        "http://localhost:8080/v1",
        "http://127.0.0.1",
        "http://10.0.0.2/",
        "http://192.168.1.5:11434",
        "http://172.16.0.1",
        "http://100.64.0.1",
        "http://100.127.255.255",
        "http://box.tail1234.ts.net",
        "http://[::1]:8080",
        "http://[fd7a:115c:a1e0::1]",
    ] {
        assert!(url_of(near).is_ok(), "{near}");
    }
    let far = "http の URL は、このマシン・プライベートアドレス・Tailscale のアドレスだけに使えます。ほかは https にしてください。";
    for url in ["http://api.example.com", "http://8.8.8.8", "http://100.128.0.1"] {
        assert_eq!(url_of(url), Err(far.into()), "{url}");
    }
    assert!(url_of("https://api.example.com").is_ok());
    assert_eq!(
        url_of("ftp://x.example"),
        Err("URL は https:// か http:// で始めてください。".into())
    );
    assert_eq!(
        url_of("https://me:secret@api.example.com"),
        Err("ユーザー名やパスワードを含む URL は使えません。".into())
    );
    assert_eq!(url_of("https://a b.example"), Err("URL が正しくありません。".into()));
    assert_eq!(url_of("https://x.example:"), Err("URL が正しくありません。".into()));
}

#[test]
fn a_key_is_one_line_of_visible_characters() {
    assert_eq!(key_problem(" sk-abc\n"), None);
    let problem = Some("API キーは、空白と制御文字を含まない 1〜4096 バイトの 1 行にしてください。".to_owned());
    assert_eq!(key_problem(""), problem);
    assert_eq!(key_problem("sk abc"), problem);
    assert_eq!(key_problem(&"k".repeat(4097)), problem);
}

#[test]
fn the_key_is_sent_but_never_told_by_debug() {
    let add = ClientToHub::AccountApiAdd {
        request_id: "r1".into(),
        machine: "m1".into(),
        name: "社内".into(),
        url: "https://api.example.com".into(),
        model: "qwen3".into(),
        context_tokens: None,
        key: ApiKey("sk-secret".into()),
    };
    assert_eq!(
        serde_json::to_value(&add).unwrap(),
        json!({
            "type": "account.api.add", "requestId": "r1", "machine": "m1", "name": "社内",
            "url": "https://api.example.com", "model": "qwen3", "key": "sk-secret",
        })
    );
    assert!(!format!("{add:?}").contains("sk-secret"));
}
