use std::time::Duration;

use gasho_gpui::state::{BETA_FEATURES, BetaFeature, BetaMissing, CommandResult};
use gpui::{ClickEvent, Context, Div, FontWeight, SharedString, Task, Window, div, prelude::*, px, rgb};

use super::anim::HoverColorsExt;
use super::scrollbar::ScrollbarsExt;
use super::theme::TwText;
use super::{
    Link, Live, Root, Route, Screen, failed,
    theme::{AMBER, CARD, DESTRUCTIVE, EMERALD, FOREGROUND, MUTED_FG, RADIUS_2XL, border, quiet_button, switch},
};

pub(super) enum Change {
    Pending { request_id: String, _timeout: Task<()> },
    Saved,
    Error(SharedString),
}

impl Live {
    pub(super) fn beta_result(&mut self, request_id: &str, result: &CommandResult) {
        if let Some(change) = self
            .beta_changes
            .values_mut()
            .find(|change| matches!(change, Change::Pending { request_id: pending, .. } if pending == request_id))
        {
            *change = if result.ok {
                Change::Saved
            } else {
                Change::Error(failed("設定を変更できませんでした", result))
            };
        }
    }

    pub(super) fn beta_disconnected(&mut self) {
        for change in self.beta_changes.values_mut() {
            if matches!(change, Change::Pending { .. }) {
                *change = Change::Error("接続が切れたため、設定の変更を確認できませんでした。".into());
            }
        }
    }
}

impl Root {
    fn set_beta(&mut self, id: &str, on: Option<bool>, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.route != Route::Beta
            || !matches!(live.link, Link::Online)
            || matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))
        {
            return;
        }
        let Some(message) = live.machines.beta_set(request_id.clone(), id, on) else {
            return;
        };
        let change = match live.send(&message) {
            Ok(()) => {
                let id = id.to_owned();
                let request = request_id.clone();
                let timer = cx.background_executor().timer(Duration::from_secs(20));
                let timeout = cx.spawn(async move |this, cx| {
                    timer.await;
                    this.update(cx, |this, cx| {
                        if let Screen::Connected(live) = &mut this.screen
                            && let Some(change @ Change::Pending { .. }) = live.beta_changes.get_mut(&id)
                            && matches!(change, Change::Pending { request_id, .. } if *request_id == request)
                        {
                            *change = Change::Error("Gasho サーバーから応答がありませんでした。".into());
                            cx.notify();
                        }
                    })
                    .ok();
                });
                Change::Pending {
                    request_id,
                    _timeout: timeout,
                }
            }
            Err(error) => Change::Error(format!("設定を変更できませんでした。{error}").into()),
        };
        live.beta_changes.insert(id.to_owned(), change);
        cx.notify();
    }
}

pub(super) fn render(live: &Live, cx: &Context<Root>) -> impl IntoElement + use<> {
    let features = live.machines.beta_features();
    let note = match features {
        Some([]) => Some("今は、機能はありません。"),
        Some(_) => None,
        None => Some(match live.machines.beta.as_ref() {
            Some(_) => "Stable チャネルでは、Beta 機能はすべてオフです。",
            None => "Gasho サーバーから Beta 機能の一覧を受け取っていません。",
        }),
    };
    div()
        .id("beta")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .child(
            div()
                .mx_auto()
                .w_full()
                .max_w(px(768.))
                .p_6()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("Beta 機能"))
                .when_some(note, |page, note| page.child(card().child(detail(note))))
                .when(note.is_none(), |page| {
                    page.child(detail(
                        "オン・オフの設定は、この Gasho サーバーにつながる全端末に適用されます。",
                    ))
                })
                .children(
                    features
                        .into_iter()
                        .flatten()
                        .map(|feature| feature_card(feature, live, cx)),
                ),
        )
        .scrollbars()
}

fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(rgb(CARD))
}

fn detail(text: impl Into<SharedString>) -> Div {
    div().tw_text_xs().text_color(rgb(MUTED_FG)).child(text.into())
}

fn on_off(value: bool) -> &'static str {
    if value { "オン" } else { "オフ" }
}

fn feature_card(feature: &BetaFeature, live: &Live, cx: &Context<Root>) -> impl IntoElement + use<> {
    let change = live.beta_changes.get(&feature.id);
    let can_edit = matches!(live.link, Link::Online) && !matches!(change, Some(Change::Pending { .. }));
    let supported = BETA_FEATURES.contains(&feature.id.as_str());
    let status = match feature.status.as_str() {
        "trial" => "試用中",
        "iterate" => "改善中",
        status => status,
    };
    let setting = if feature.chosen {
        "変更済み"
    } else {
        "既定値を使用中"
    };
    let set = |on: Option<bool>| {
        let id = feature.id.clone();
        cx.listener(
            move |root: &mut Root, _: &ClickEvent, _: &mut Window, cx: &mut Context<Root>| root.set_beta(&id, on, cx),
        )
    };
    let requires = [
        ("gasho-web", feature.requires.web.as_deref()),
        ("gasho-daemon", feature.requires.daemon.as_deref()),
    ]
    .into_iter()
    .filter_map(|(part, version)| version.map(|version| format!("{part} {version} 以上")))
    .collect::<Vec<_>>()
    .join("、");
    let (effective, color) = effective(feature);

    card()
        .id(SharedString::from(feature.id.clone()))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(feature.name.clone()))
        .child(detail(format!(
            "{status} · {}",
            if supported { "GPUI 対応" } else { "GPUI 非対応" }
        )))
        .child(detail(feature.description.clone()))
        .child(detail(format!(
            "共通設定 {}（{}） · 既定値 {}",
            on_off(feature.on),
            setting,
            on_off(feature.default),
        )))
        .child(
            div()
                .tw_text_xs()
                .flex()
                .flex_wrap()
                .gap_x_2()
                .child("この接続に対する Hub の判定")
                .child(div().text_color(rgb(color)).child(effective)),
        )
        .child(detail(format!(
            "要る部品　{}",
            if requires.is_empty() { "なし" } else { &requires }
        )))
        .children(
            feature
                .missing
                .iter()
                .map(|missing| detail(missing_text(missing)).text_color(rgb(AMBER))),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x_3()
                .gap_y_1()
                .child(issue("epic", "元の Issue", Some(&feature.epic)))
                .child(issue("judge", "判定の Issue", feature.judge.as_deref())),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .when(feature.chosen, |row| {
                    row.child(quiet_button("reset", "既定に戻す", can_edit).when(can_edit, |b| b.on_click(set(None))))
                })
                .child(switch("toggle", feature.on, can_edit).when(can_edit, |b| b.on_click(set(Some(!feature.on))))),
        )
        .children(match change {
            Some(Change::Pending { .. }) => Some(detail("保存中…")),
            Some(Change::Saved) => Some(detail("設定を保存しました。").text_color(rgb(EMERALD))),
            Some(Change::Error(message)) => Some(detail(message.clone()).text_color(rgb(DESTRUCTIVE))),
            None => None,
        })
}

fn effective(feature: &BetaFeature) -> (&'static str, u32) {
    match (feature.enabled, feature.on, feature.missing.is_empty()) {
        (true, _, _) => ("有効", EMERALD),
        (_, false, _) => ("オフ", MUTED_FG),
        (_, true, false) => ("部品不足で無効", AMBER),
        _ => ("無効", MUTED_FG),
    }
}

fn missing_text(missing: &BetaMissing) -> String {
    let part = match missing.part.as_str() {
        "web" => "gasho-web",
        "daemon" => "gasho-daemon",
        part => part,
    };
    let need = &missing.need;
    let device = missing.name.as_deref().or(missing.machine.as_deref());
    let part = match device {
        Some(device) => format!("{device} の {part}"),
        None => part.to_owned(),
    };
    let have = missing.have.as_deref().unwrap_or("版は不明");
    match (missing.part.as_str(), missing.reason.as_str()) {
        ("web", "version" | "undeclared") => {
            format!("この接続は gasho-web の要件（{need} 以上と機能の申告）を満たしていません。")
        }
        (_, "version") => format!("{part} の更新が必要です（{need} 以上。現在は {have}）。"),
        (_, "undeclared") => format!("{part}（{have}）はこの機能に対応していません。"),
        (_, "offline") => format!("{part}（{need} 以上）がつながっていません。"),
        _ => format!("{part}（{need} 以上）が必要です。"),
    }
}

fn issue(id: &'static str, label: &str, issue: Option<&str>) -> impl IntoElement + use<> {
    let url = issue.and_then(issue_url);
    detail(format!("{label}　{}", issue.unwrap_or("まだありません")))
        .id(id)
        .hover_now({
            let opens = url.is_some();
            move |link| if opens { link.text_color(rgb(FOREGROUND)) } else { link }
        })
        .when_some(url, |link, url| {
            link.cursor_pointer()
                .underline()
                .on_click(move |_, _, cx| cx.open_url(&url))
        })
}

fn issue_url(issue: &str) -> Option<String> {
    let (repo, number) = issue.split_once('#')?;
    let (owner, name) = repo.split_once('/')?;
    let valid = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
    (valid(owner)
        && valid(name)
        && !number.starts_with('0')
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit()))
    .then(|| format!("https://github.com/{repo}/issues/{number}"))
}

#[cfg(test)]
mod view_tests {
    use gasho_gpui::state::BetaRequirements;

    use super::*;

    fn missing(part: &str, reason: &str, have: Option<&str>, machine: Option<&str>, name: Option<&str>) -> BetaMissing {
        BetaMissing {
            part: part.into(),
            need: if part == "web" { "1.43.0" } else { "1.30.0" }.into(),
            reason: reason.into(),
            have: have.map(Into::into),
            machine: machine.map(Into::into),
            name: name.map(Into::into),
        }
    }

    #[test]
    fn missing_text_names_the_part_and_why_it_falls_short() {
        for (missing, text) in [
            (
                missing("daemon", "version", Some("1.29.0"), Some("m1"), Some("ノート")),
                "ノート の gasho-daemon の更新が必要です（1.30.0 以上。現在は 1.29.0）。",
            ),
            (
                missing("daemon", "version", None, Some("m1"), None),
                "m1 の gasho-daemon の更新が必要です（1.30.0 以上。現在は 版は不明）。",
            ),
            (
                missing("daemon", "undeclared", Some("1.30.0"), None, None),
                "gasho-daemon（1.30.0）はこの機能に対応していません。",
            ),
            (
                missing("daemon", "undeclared", None, Some("m1"), None),
                "m1 の gasho-daemon（版は不明）はこの機能に対応していません。",
            ),
            (
                missing("daemon", "offline", None, Some("m1"), Some("ノート")),
                "ノート の gasho-daemon（1.30.0 以上）がつながっていません。",
            ),
            (
                missing("daemon", "offline", None, None, None),
                "gasho-daemon（1.30.0 以上）がつながっていません。",
            ),
            (
                missing("daemon", "later", None, None, None),
                "gasho-daemon（1.30.0 以上）が必要です。",
            ),
            (
                missing("web", "version", Some("1.42.0"), None, None),
                "この接続は gasho-web の要件（1.43.0 以上と機能の申告）を満たしていません。",
            ),
            (
                missing("web", "undeclared", Some("1.43.0"), None, None),
                "この接続は gasho-web の要件（1.43.0 以上と機能の申告）を満たしていません。",
            ),
            (
                missing("web", "offline", None, None, None),
                "gasho-web（1.43.0 以上）がつながっていません。",
            ),
        ] {
            assert_eq!(missing_text(&missing), text, "{missing:?}");
        }
    }

    #[test]
    fn issue_url_links_only_owner_repo_and_number() {
        assert_eq!(
            issue_url("4rtofl/Gasho.Epic#262").as_deref(),
            Some("https://github.com/4rtofl/Gasho.Epic/issues/262")
        );
        assert_eq!(
            issue_url("a_b/c-d.e#10").as_deref(),
            Some("https://github.com/a_b/c-d.e/issues/10")
        );
        for issue in [
            "not an issue",
            "",
            "#262",
            "4rtofl#262",
            "4rtofl/Gasho.Epic",
            "4rtofl/Gasho.Epic#",
            "4rtofl/Gasho.Epic#0",
            "4rtofl/Gasho.Epic#0262",
            "4rtofl/Gasho.Epic#26a",
            "4rtofl/Gasho.Epic#-1",
            "4rtofl/Gasho.Epic#1#2",
            "/Gasho.Epic#262",
            "4rtofl/#262",
            "4rtofl/Gasho/Epic#262",
            "4rtofl/Gasho Epic#262",
            "4rtofl/Gasho.Epic?#262",
        ] {
            assert_eq!(issue_url(issue), None, "{issue}");
        }
    }

    #[test]
    fn effective_follows_the_hub_then_the_setting_then_the_missing_parts() {
        let feature = |enabled, on, missing: Vec<BetaMissing>| BetaFeature {
            id: "sample".into(),
            name: "サンプル".into(),
            description: "説明".into(),
            epic: "4rtofl/Gasho.Epic#1".into(),
            judge: None,
            status: "trial".into(),
            default: false,
            on,
            chosen: false,
            enabled,
            requires: BetaRequirements::default(),
            missing,
        };
        let short = || vec![missing("daemon", "offline", None, None, None)];
        for (feature, expected) in [
            (feature(true, true, vec![]), ("有効", EMERALD)),
            (feature(true, false, short()), ("有効", EMERALD)),
            (feature(false, false, vec![]), ("オフ", MUTED_FG)),
            (feature(false, false, short()), ("オフ", MUTED_FG)),
            (feature(false, true, short()), ("部品不足で無効", AMBER)),
            (feature(false, true, vec![]), ("無効", MUTED_FG)),
        ] {
            assert_eq!(effective(&feature), expected, "{feature:?}");
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{net::TcpListener, sync::mpsc, thread};

    use serde_json::{Value, json};

    use super::{super::tests::root_for_test, *};
    use crate::ui::ws;

    #[test]
    fn beta_actions_wait_for_hub_state_and_stop_on_stable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                let message: Value = serde_json::from_str(text.as_str()).unwrap();
                if matches!(message["type"].as_str(), Some("features" | "beta.set")) {
                    sent_tx.send(message).unwrap();
                }
            }
        });
        let next = move || sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let event = |message| ws::Event::Message(serde_json::from_value(message).unwrap());
        let id = "session-accounts";

        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.go(Route::Home, cx);
                root.go(Route::Beta, cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home));
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            connected_tx.send(event).ok();
                        }
                    },
                )
                .unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                root.ws_event(connected_rx.recv_timeout(Duration::from_secs(5)).unwrap(), cx);
                assert_eq!(next()["beta"], json!(BETA_FEATURES));

                let mut beta = json!({
                    "channel":"beta",
                    "features":[{
                        "id":id, "name":"アカウント選択", "description":"起動時に選ぶ", "epic":"4rtofl/Gasho.Epic#498",
                        "status":"trial", "default":true, "on":true, "chosen":false, "enabled":true
                    }]
                });
                root.ws_event(event(json!({"type":"snapshot", "machines":[], "beta":beta})), cx);
                root.go(Route::Beta, cx);
                root.set_beta(id, Some(false), cx);
                let off = next();
                assert_eq!(off["on"], false);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.route == Route::Beta && live.machines.beta_features().unwrap()[0].on
                        && matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))));
                root.ws_event(event(json!({"type":"server.result", "requestId":"unrelated", "result":{"ok":true}})), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))));

                beta["features"][0]["on"] = json!(false);
                beta["features"][0]["chosen"] = json!(true);
                beta["features"][0]["enabled"] = json!(false);
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.ws_event(event(json!({"type":"server.result", "requestId":off["requestId"], "result":{"ok":true}})), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if !live.machines.beta_features().unwrap()[0].on
                        && matches!(live.beta_changes.get(id), Some(Change::Saved))));

                root.set_beta(id, Some(true), cx);
                let on = next();
                assert_eq!(on["on"], true);
                root.ws_event(event(json!({
                    "type":"server.result", "requestId":on["requestId"], "result":{"ok":false, "error":"サーバーの理由"}
                })), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if matches!(live.beta_changes.get(id), Some(Change::Error(message)) if message.contains("サーバーの理由"))));

                root.set_beta(id, None, cx);
                let reset = next();
                assert_eq!(reset["on"], Value::Null);
                assert!(reset.get("on").is_some());
                beta["features"][0]["on"] = json!(true);
                beta["features"][0]["chosen"] = json!(false);
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.ws_event(event(json!({"type":"server.result", "requestId":reset["requestId"], "result":{"ok":true}})), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.machines.beta_features().unwrap()[0].on
                        && !live.machines.beta_features().unwrap()[0].chosen
                        && matches!(live.beta_changes.get(id), Some(Change::Saved))));

                beta["channel"] = json!("stable");
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.set_beta(id, Some(true), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.machines.beta_features().is_none()
                        && matches!(live.beta_changes.get(id), Some(Change::Saved))));
                root.go(Route::Home, cx);
                root.go(Route::Beta, cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }
}
