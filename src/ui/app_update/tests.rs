// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! This app's card on the 端末 screen in a window: what it says and offers, that nothing is downloaded before the person
//! says to, nor twice, and the sidebar's mark.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gasho_gpui::self_update::feed::Archive;
use gasho_gpui::self_update::place::Package;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::accounts::unified::Provider;
use super::super::dialogs::{AccountAdd, AddField, account_add::Added};
use super::super::parts::{run_until, window_for_test};
use super::super::sidebar::items;
use super::super::tab_stops::session_tests::{redraw, tab_to};
use super::super::tests::root_for_test;
use super::super::{Answer, Live, Pressed, Route, trial};
use super::*;

const NEW: &str = "999.0.0";

/// A server that answers 404 to everything, and what it was asked for.
fn no_releases() -> (Feed, Arc<Mutex<Vec<String>>>) {
    releases(None)
}

/// A server that answers `archive` to everything, else 404, and what it was asked for.
fn releases(archive: Option<Vec<u8>>) -> (Feed, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let feed = Feed::at(&format!("http://{}", listener.local_addr().unwrap()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let first = lines.next().unwrap_or_default();
            lines.take_while(|line| !line.is_empty()).for_each(drop);
            seen.lock().unwrap().push(first);
            let status = if archive.is_some() { 200 } else { 404 };
            let body = archive.as_deref().unwrap_or_default();
            let head = format!(
                "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(head.as_bytes())
                .and_then(|()| stream.write_all(body))
                .ok();
        }
    });
    (feed, asked)
}

/// The app in a folder of its own.
fn place(name: &str) -> Place {
    let dir: PathBuf = std::env::temp_dir().join(format!("gasho-app-update-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gasho-gpui"), "as it was").unwrap();
    Place::of(&dir.join("gasho-gpui"))
}

fn offer(how: Option<How>) -> Offer {
    Offer {
        version: Version::parse(NEW).unwrap(),
        how: how.unwrap_or(How::Replace(Archive {
            file: "a.zip".into(),
            sha256: "a".repeat(64),
            size: 1,
        })),
    }
}

fn window(app: &mut TestAppContext, updates: Updates) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.updates = updates;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

/// [`window`] on the 端末 screen, connected to a Gasho server that tells of no update.
fn devices(app: &mut TestAppContext, updates: Updates) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, updates);
    open(&root, cx, Route::Devices);
    (root, cx)
}

fn live(root: &mut Root) -> &mut Live {
    root.live_mut().expect("connected")
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, route: Route) {
    root.update(cx, |root, _| {
        let live = live(root);
        live.route = route;
        live.detail = None;
    });
    settle(root, cx);
}

/// Draws `root` until nothing of it moves.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(400));
        redraw(root, cx);
    }
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) {
    let there = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(there.center(), Modifiers::none());
    settle(root, cx);
}

fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.debug_bounds(id).is_some()
}

fn found(root: &Entity<Root>, cx: &mut VisualTestContext, offer: Offer) {
    root.update(cx, |root, cx| root.update_found(offer, cx));
    settle(root, cx);
}

/// This app is as `state` says.
fn set(root: &Entity<Root>, cx: &mut VisualTestContext, state: State) {
    root.update(cx, |root, _| root.updates.state = state);
    settle(root, cx);
}

fn state(root: &Entity<Root>, cx: &VisualTestContext) -> &'static str {
    root.read_with(cx, |root, _| root.update_state())
}

/// Waits for the download under way to end.
fn downloaded(root: &Entity<Root>, cx: &mut VisualTestContext) {
    run_until(cx, |cx| state(root, cx) != "working");
    settle(root, cx);
}

/// What the card's note says, how it looks, and the button beside it.
fn card(state: &State) -> (Option<(Tone, String)>, Option<String>) {
    let Card { note, action, .. } = state.card(false);
    (
        note.map(|note| (note.tone, note.text)),
        action.map(|action| action.label()),
    )
}

const BUTTONS: [&str; 4] = ["app-update", "app-retry", "app-release", "app-leave"];

/// The buttons in the card.
fn buttons(cx: &mut VisualTestContext) -> Vec<&'static str> {
    BUTTONS.into_iter().filter(|id| drawn(cx, id)).collect()
}

// 完了の条件 1・4・7.
#[test]
fn the_card_offers_a_newer_version_and_nothing_is_downloaded_until_the_person_says_to() {
    let (feed, asked) = no_releases();
    let place = place("pressed");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    assert!(buttons(cx).is_empty());

    found(&root, cx, offer(None));
    assert_eq!(buttons(cx), ["app-update"]);
    assert_eq!(
        card(&State::Offered(offer(None))),
        (None, Some("999.0.0 に更新".to_owned()))
    );

    // Asked first: 「キャンセル」 leaves everything as it was.
    click(&root, cx, "app-update");
    assert!(drawn(cx, "confirm-run"));
    click(&root, cx, "confirm-cancel");
    assert!(!drawn(cx, "confirm-run"));
    assert_eq!(state(&root, cx), "offered");
    assert!(asked.lock().unwrap().is_empty());
    assert!(!place.work().exists());

    // 「更新する」 downloads, and what went wrong is told with this version as it was.
    click(&root, cx, "app-update");
    click(&root, cx, "confirm-run");
    downloaded(&root, cx);
    assert!(!drawn(cx, "confirm-run"));
    assert_eq!(state(&root, cx), "failed");
    assert_eq!(*asked.lock().unwrap(), [format!("GET /{NEW}/a.zip HTTP/1.1")]);
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");
    assert_eq!(buttons(cx), ["app-retry"]);
    assert!(drawn(cx, "app-note-0"));

    // Gasho Canary updates under a panel over the window (update-together), closed once it has told what went wrong.
    root.update(cx, |root, cx| root.update_all_step(cx));
    settle(&root, cx);
    if drawn(cx, "update-lock-close") {
        click(&root, cx, "update-lock-close");
    }

    // 「もう一度」 downloads again.
    click(&root, cx, "app-retry");
    downloaded(&root, cx);
    assert_eq!(asked.lock().unwrap().len(), 2);
    assert_eq!(state(&root, cx), "failed");
}

#[test]
fn an_update_asked_for_twice_is_downloaded_once() {
    let (feed, asked) = no_releases();
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place("twice")), None));
    found(&root, cx, offer(None));
    root.update(cx, |root, cx| {
        root.start_update(cx);
        root.start_update(cx);
        assert_eq!(root.update_state(), "working");
    });
    downloaded(&root, cx);
    assert_eq!(asked.lock().unwrap().len(), 1);
}

// 4rtofl/Gasho.Epic#1859: a download that stands still holds none of the threads the app does all else on.
#[test]
fn a_download_that_waits_for_its_server_does_not_hold_the_app_s_executor() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let feed = Feed::at(&format!("http://{}", listener.local_addr().unwrap()));
    let (answer, answered) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        // At most: an executor that is held is seen, and the test ends.
        answered.recv_timeout(Duration::from_secs(3)).ok();
        drop(stream);
    });
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place("held")), None));
    found(&root, cx, offer(None));
    root.update(cx, |root, cx| root.start_update(cx));
    settle(&root, cx);
    assert_eq!(state(&root, cx), "working");
    answer.send(()).unwrap();
    run_until(cx, |cx| state(&root, cx) == "failed");
}

// 完了の条件 2: what is at the top of a screen stays where it is.
#[test]
fn no_screen_has_a_band_of_a_newer_version() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    for (route, top) in [(Route::Home, "home"), (Route::Devices, "devices-summary")] {
        set(&root, cx, State::Quiet);
        open(&root, cx, route);
        let before = cx.debug_bounds(top).unwrap_or_else(|| panic!("{top} is drawn")).top();
        for state in [
            State::Offered(offer(None)),
            State::Working(offer(None), Step::Checking),
            State::Failed(offer(None), "だめでした".into()),
        ] {
            set(&root, cx, state);
            assert_eq!(cx.debug_bounds(top).map(|b| b.top()), Some(before), "{top}");
        }
    }
}

// 完了の条件 3.
#[test]
fn the_sidebar_marks_the_devices_while_a_newer_version_is_out() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    open(&root, cx, Route::Home);
    let badge = |cx: &mut VisualTestContext| {
        root.update(cx, |root, _| {
            // In Gasho Canary 端末 is in the settings, and 「設定」 has its mark.
            if trial::DEVICES_IN_SETTINGS {
                return trial::settings_badge(live(root));
            }
            let items = items::first(live(root));
            let devices = items.into_iter().find(|item| item.page == "devices");
            devices.expect("端末 is in the sidebar").badge
        })
    };
    assert_eq!(badge(cx), None, "the latest");
    found(&root, cx, offer(None));
    assert_eq!(badge(cx).as_deref(), Some("更新"));
    set(&root, cx, State::Quiet);
    assert_eq!(badge(cx), None);
    found(&root, cx, offer(Some(How::ByHand(ByHand::Elsewhere))));
    assert_eq!(badge(cx).as_deref(), Some("更新"), "one got by hand");
}

// 完了の条件 4.
#[test]
fn the_card_shows_how_far_the_download_is() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    let at = |done| State::Working(offer(None), Step::Downloading { done, total: 200 });
    for (done, share) in [(0, 0.), (84, 0.42), (200, 1.)] {
        set(&root, cx, at(done));
        let track = cx.debug_bounds("app-progress").expect("the bar is drawn");
        let fill = cx.debug_bounds("app-progress-done").map_or(px(0.), |b| b.size.width);
        assert!(
            (fill - track.size.width * share).abs() <= px(1.),
            "{done}: {fill:?} of {track:?}"
        );
        assert!(buttons(cx).is_empty());
    }
    let says = |state: &State| card(state).0.expect("a note").1;
    assert_eq!(says(&at(84)), "999.0.0 をダウンロードしています（42%）");
    assert_eq!(
        says(&State::Working(offer(None), Step::Checking)),
        "999.0.0 を確かめています…"
    );
    let version = Version::parse(NEW).unwrap();
    assert_eq!(says(&State::Leaving(version)), "999.0.0 で開き直します…");
}

// 完了の条件 4: what is asked before the download, in two sentences, with the changes on GitHub.
#[test]
fn the_update_is_asked_in_two_sentences_with_its_changes() {
    let (title, lines) = super::super::devices::app_update_text(NEW);
    assert_eq!(title, "GPUI を 999.0.0 に更新しますか？");
    assert_eq!(
        lines,
        [
            "ダウンロードして確かめてから、アプリを開き直します。",
            "うまく起動しなかったときは、自動で前のバージョンに戻します。"
        ]
    );
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    found(&root, cx, offer(None));
    if trial::DEVICES_IN_SETTINGS {
        // Gasho Canary has them over the machines, beside 「すべて更新」.
        root.update(cx, trial::open_devices);
        settle(&root, cx);
        click(&root, cx, "machines-changes");
    } else {
        click(&root, cx, "app-update");
        click(&root, cx, "update-changes");
    }
    let this = env!("CARGO_PKG_VERSION");
    let tag = edition::RELEASE_TAG;
    assert_eq!(
        cx.opened_url(),
        Some(format!(
            "https://github.com/4rtofl/Gasho.GPUI/compare/{tag}{this}...{tag}{NEW}"
        ))
    );
}

// Asked of one version, the person does not get another.
#[test]
fn a_version_found_while_another_is_asked_about_is_offered_later() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    let offered = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| match &root.updates.state {
            State::Offered(offer) => offer.version.to_string(),
            _ => panic!("offered"),
        })
    };
    let next = || Offer {
        version: Version::parse("999.0.1").unwrap(),
        ..offer(None)
    };
    found(&root, cx, offer(None));
    click(&root, cx, "app-update");
    found(&root, cx, next());
    assert_eq!(offered(cx), NEW);
    click(&root, cx, "confirm-cancel");
    found(&root, cx, next());
    assert_eq!(offered(cx), "999.0.1");
}

// 完了の条件 6.
#[test]
fn an_app_that_cannot_replace_itself_has_the_release_to_open_and_says_how() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    found(&root, cx, offer(Some(How::ByHand(ByHand::Elsewhere))));
    assert_eq!(buttons(cx), ["app-release"]);
    click(&root, cx, "app-release");
    assert_eq!(cx.opened_url(), Some(feed::page(Version::parse(NEW).unwrap())));
    let by_hand = |why| card(&State::Offered(offer(Some(How::ByHand(why)))));
    assert_eq!(
        by_hand(ByHand::Elsewhere),
        (
            Some((
                Tone::Muted,
                "999.0.0 が出ています。入れたときと同じ方法で上げてください。".to_owned()
            )),
            Some("リリースを開く".to_owned())
        )
    );
    let (note, _) = by_hand(ByHand::Translocated);
    assert!(note.unwrap().1.contains("アプリケーションフォルダに移して"));
}

// 4rtofl/Gasho.GPUI#1270, 8.
#[test]
fn an_app_a_package_manager_keeps_has_its_command_in_the_card_and_no_button() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    for package in [Package::Apt, Package::Dnf, Package::Pacman, Package::Brew] {
        let offered = || offer(Some(How::ByHand(ByHand::Package(package))));
        set(&root, cx, State::Quiet);
        found(&root, cx, offered());
        assert!(buttons(cx).is_empty(), "{package:?}");
        assert!(drawn(cx, "app-command-0"), "{package:?}");
        let Card { note, action, .. } = State::Offered(offered()).card(false);
        let note = note.unwrap();
        assert_eq!(note.text, "999.0.0 が出ています。次のコマンドで更新できます。");
        assert_eq!(note.command, package.command(), "{package:?}");
        assert!(note.command.is_some() && action.is_none(), "{package:?}");
    }
}

// 完了の条件 7.
#[test]
fn a_failed_download_is_told_with_why_and_can_be_tried_again() {
    let failed = |why: &str| State::Failed(offer(None), why.into());
    let cut = failed("ダウンロードが途中で切れました: Peer disconnected");
    assert_eq!(
        cut.card(false).note.unwrap().detail.as_deref(),
        Some("Peer disconnected")
    );
    let busy = "ほかの更新が進んでいます。終わるまで待ってください。";
    assert_eq!(
        card(&failed(busy)).0.unwrap().1,
        format!("999.0.0 に更新できませんでした。{busy}")
    );
    assert_eq!(
        card(&cut),
        (
            Some((
                Tone::Error,
                "999.0.0 に更新できませんでした。ダウンロードが途中で切れました。".to_owned()
            )),
            Some("もう一度".to_owned())
        )
    );
}

// Chinese has a colon of its own, French a space before it, and Hindi and Bengali another full stop.
#[cfg(feature = "canary")]
#[test]
fn a_failed_download_is_told_with_why_in_every_language() {
    let told = |why: &str| State::Failed(offer(None), why.into()).card(false).note.unwrap();
    // What is filled in has marks around it in Arabic and Hebrew.
    let unmarked = |text: &str| text.replace(['\u{2068}', '\u{2069}'], "");
    for language in gasho_gpui::trial::LANGUAGES {
        i18n::use_language_on_this_thread(language);
        let error = "Peer disconnected: os error 54";
        let cut = told(&i18n::text_with("app-update-cut", [("error", error.into())]));
        assert_eq!(cut.detail.as_deref(), Some(error), "{language:?}");
        let said = unmarked(&cut.text);
        let said = said.trim_end_matches(['。', '.', '।']);
        let left = |c: char| c.is_whitespace() || matches!(c, ':' | '：');
        assert!(!said.ends_with(left), "{language:?}: {said:?}");
        let busy = i18n::text("app-update-busy");
        let text = unmarked(&told(&busy).text);
        assert!(text.ends_with(&*busy), "{language:?}: {text:?}");
    }
}

// 完了の条件 8.
#[test]
fn the_version_before_says_that_it_is_there_again() {
    let back = |was_put| Back {
        version: NEW.into(),
        was_put,
    };
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::new(None, None, Some(back(true))));
    assert_eq!(buttons(cx), ["app-release"]);
    assert!(drawn(cx, "app-note-0"));
    // The version that did not start is not offered at once, but the next is.
    found(&root, cx, offer(None));
    assert_eq!(state(&root, cx), "back");
    click(&root, cx, "app-release");
    assert_eq!(cx.opened_url(), Some(feed::page(Version::parse(NEW).unwrap())));
    let next = Offer {
        version: Version::parse("999.0.1").unwrap(),
        ..offer(None)
    };
    found(&root, cx, next);
    assert_eq!(state(&root, cx), "offered");

    let this = env!("CARGO_PKG_VERSION");
    assert_eq!(
        card(&State::Back(back(true))).0,
        Some((
            Tone::Warn,
            format!("999.0.0 が起動しなかったので、{this} に戻しました。")
        ))
    );
    assert!(
        card(&State::Back(back(false)))
            .0
            .unwrap()
            .1
            .contains("置き換えられなかった")
    );
}

// 完了の条件 9.
#[test]
fn the_latest_version_has_only_its_number_in_the_card() {
    let mut app = TestAppContext::single();
    let (_, cx) = devices(&mut app, Updates::default());
    assert!(drawn(cx, "devices-card-app"));
    assert!(buttons(cx).is_empty());
    assert!(!drawn(cx, "app-note-0"));
    assert!(!drawn(cx, "app-progress"));
    assert_eq!(card(&State::Quiet), (None, None));
}

// The sentence at the top does not say that all is the latest while this app is not; 「すべて更新」 leaves it out.
#[test]
fn the_sentence_at_the_top_is_told_of_this_app() {
    let of = |state| {
        Updates {
            state,
            ..Updates::default()
        }
        .part()
    };
    assert_eq!(of(State::Quiet), None);
    let part = of(State::Offered(offer(None))).unwrap();
    assert_eq!((part.name.as_str(), part.to.as_deref()), ("GPUI", Some(NEW)));
    let back = Back {
        version: NEW.into(),
        was_put: true,
    };
    for state in [State::Failed(offer(None), "だめでした".into()), State::Back(back)] {
        let part = of(state).unwrap();
        assert_eq!(part.to, None);
        assert_eq!(part.not_updated.unwrap().version.as_deref(), Some(NEW));
    }
}

#[test]
fn the_card_s_button_is_come_to_by_tab_and_pressed_by_enter() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    found(&root, cx, offer(None));
    tab_to(&root, cx, "devices:app-update");
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    assert!(drawn(cx, "confirm-run"));
}

// Side by side in a window that leaves them little room, the card's button is under its name, in the card.
#[test]
fn the_button_stays_in_a_narrow_card() {
    let mut app = TestAppContext::single();
    let (root, cx) = devices(&mut app, Updates::default());
    found(&root, cx, offer(None));
    for width in [1200., 700., 400.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        let card = cx.debug_bounds("devices-card-app").expect("the card");
        let button = cx.debug_bounds("app-update").expect("the button");
        let name = cx.debug_bounds("card-name-app").expect("the name");
        assert!(
            card.contains(&button.origin) && card.contains(&button.bottom_right()),
            "{width}"
        );
        assert!(name.size.width >= px(35.), "{width}: {name:?}");
    }
}

/// A new version that says which app it is, and does nothing else.
fn new_version() -> Vec<u8> {
    let script = format!(
        "#!/bin/sh\necho '{{\"app\":\"{}\",\"version\":\"{NEW}\"}}'\n",
        edition::APP_ID
    );
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut tar = tar::Builder::new(gz);
    let mut header = tar::Header::new_gnu();
    header.set_size(script.len() as u64);
    header.set_mode(0o755);
    tar.append_data(&mut header, "gasho-gpui", script.as_bytes()).unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}

/// Where [`new_version`] is downloaded from, and how.
fn new_release() -> (Feed, How) {
    use sha2::{Digest, Sha256};

    let archive = new_version();
    let how = How::Replace(Archive {
        file: "a.tar.gz".into(),
        sha256: Sha256::digest(&archive).iter().map(|b| format!("{b:02x}")).collect(),
        size: archive.len() as u64,
    });
    (releases(Some(archive)).0, how)
}

// 完了の条件 5. What is written is asked about once the new version is ready: the app is as it was until the person says to go on.
#[test]
fn an_update_waits_for_the_person_while_something_is_written() {
    let (feed, how) = new_release();
    let place = place("written");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    found(&root, cx, offer(Some(how)));
    click(&root, cx, "app-update");
    click(&root, cx, "confirm-run");
    downloaded(&root, cx);
    assert_eq!(state(&root, cx), "waiting");
    assert_eq!(buttons(cx), ["app-leave"]);
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");
    root.read_with(cx, |root, _| {
        let says = |unsaved| {
            let Card { note, action, .. } = root.updates.state.card(unsaved);
            assert_eq!(action.unwrap().label(), "開き直す");
            let note = note.unwrap();
            (note.tone, note.text)
        };
        assert_eq!(
            says(false),
            (
                Tone::Warn,
                "999.0.0 の準備ができました。開き直すと、書きかけの文は消えます。".to_owned()
            )
        );
        assert!(says(true).1.contains("保存していないファイルの変更"));
    });
    // Given up, as when the app ends: what was downloaded goes, and the text stays.
    set(&root, cx, State::Quiet);
    assert_eq!(std::fs::read_dir(place.work()).unwrap().count(), 2, "the two locks");
    assert!(root.read_with(cx, |root, cx| root.something_written(cx)));
}

// The comments on the pages of the IntegratedBrowser too (4rtofl/Gasho.GPUI#817), of whichever session: the update takes
// none of them before the person says to go on.
#[cfg(feature = "canary")]
#[test]
fn an_update_waits_for_the_person_and_takes_no_comment_on_a_page() {
    let (feed, how) = new_release();
    let place = place("commented");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place), None));
    let sessions = ["s1", "s2"].map(|id| ("m1".to_owned(), id.to_owned()));
    let browser = root.read_with(cx, |root, cx| root.browser(cx));
    browser.update(cx, |browser, cx| {
        for of in &sessions {
            browser.comment_sent_for_test(of, "r1");
        }
        // It was refused: it is to be sent again.
        browser.comments_answered(&sessions[0], "r1", false, cx);
    });
    let left = |cx: &mut VisualTestContext| {
        browser.read_with(cx, |browser, _| {
            sessions.each_ref().map(|of| browser.comments_left_for_test(of))
        })
    };
    found(&root, cx, offer(Some(how)));
    click(&root, cx, "app-update");
    click(&root, cx, "confirm-run");
    downloaded(&root, cx);
    assert_eq!(state(&root, cx), "waiting");
    assert_eq!(left(cx), [(1, 1), (1, 0)]);
    set(&root, cx, State::Quiet);
    assert_eq!(left(cx), [(1, 1), (1, 0)]);
}

#[test]
fn what_is_written_and_not_sent_is_seen() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    assert!(!root.read_with(cx, |root, cx| root.something_written(cx)));
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    assert!(root.read_with(cx, |root, cx| root.something_written(cx)));
}

fn written(root: &Entity<Root>, cx: &VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.something_written(cx))
}

/// The open session asks `request`, whose card has one field to write in.
fn ask(root: &Entity<Root>, cx: &mut VisualTestContext, request: &Value) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{
                "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting",
                "permissionRequests": [request]
            }]
        }]))
        .unwrap();
        root.sync_forms(cx);
    });
    redraw(root, cx);
}

/// What is written in the card of `request` is asked about until it is taken; nothing is while its field is empty.
fn the_card_s_field_is_seen(request: &Value) {
    let id = request["id"].as_str().unwrap();
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    ask(&root, cx, request);
    assert!(!written(&root, cx), "nothing is written yet");

    let field = root.read_with(cx, |root, _| {
        root.form(id).expect("the card has a form").fields[0].clone()
    });
    let mut write = |text: &str| {
        field.update(cx, |field, cx| field.set_text(text, cx));
        redraw(&root, cx);
        written(&root, cx)
    };
    assert!(write("書きかけ"));
    assert!(!write(" \n"), "only spaces");
    assert!(write("書きかけ"));

    // Sent, it may still not be taken; once it is, nothing is lost.
    let mut answer = |answer: Answer| {
        root.update(cx, |root, _| {
            root.detail_mut().unwrap().answers.insert(id.to_owned(), answer);
        });
        written(&root, cx)
    };
    let request_id = || "r1".to_owned();
    assert!(answer(Answer::Sending {
        request_id: request_id(),
        pressed: Pressed::Deny
    }));
    assert!(answer(Answer::Failed("送れませんでした".into())));
    assert!(!answer(Answer::Sent {
        request_id: request_id()
    }));
}

#[test]
fn an_answer_written_to_a_question_is_seen() {
    the_card_s_field_is_seen(&json!({
        "id": "p1", "toolName": "AskUserQuestion", "input": "{}",
        "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]
    }));
}

#[test]
fn what_to_change_in_a_plan_is_seen() {
    the_card_s_field_is_seen(&json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}));
}

#[cfg(feature = "canary")]
#[test]
fn why_a_screen_tool_is_refused_is_seen() {
    the_card_s_field_is_seen(&json!({
        "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
        "screen": {"device": "d1", "deviceName": "DELL-PC", "level": "view"}
    }));
}

/// A plugin's view with a note, which holds `note`, and a search box.
#[cfg(feature = "canary")]
fn view(note: &str) -> Value {
    json!({"nodes": [
        {"key": "note", "part": {"tag": "field", "val": {
            "name": "note", "label": "メモ", "kind": "multiline", "value": note
        }}},
        {"key": "find", "part": {"tag": "field", "val": {
            "name": "find", "label": "探す", "kind": "search", "value": ""
        }}},
        {"part": {"tag": "form", "val": {"action": "save", "submitLabel": "保存", "children": [0, 1]}}}
    ]})
}

#[cfg(feature = "canary")]
#[test]
fn what_is_written_in_a_plugin_s_view_is_seen_but_not_what_it_came_with() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    let show = |cx: &mut VisualTestContext, note: &str| {
        root.update(cx, |root, cx| root.show_view_for_test(view(note), cx));
        redraw(&root, cx);
    };
    let write = |cx: &mut VisualTestContext, key: &str, text: &str| {
        let field = root.read_with(cx, |root, cx| root.view_input_for_test(key, cx));
        field.update(cx, |field, cx| field.set_text(text, cx));
        redraw(&root, cx);
    };
    show(cx, "前のメモ");
    assert!(!written(&root, cx), "as it came");

    write(cx, "note", "前のメモに足す");
    assert!(written(&root, cx));
    // The plugin has it now.
    show(cx, "前のメモに足す");
    assert!(!written(&root, cx), "kept by the plugin");
    write(cx, "note", "");
    assert!(!written(&root, cx), "empty");
    write(cx, "note", "前のメモ");
    assert!(!written(&root, cx), "as it came again");

    write(cx, "find", "探す言葉");
    assert!(!written(&root, cx), "a search is no text to keep");
}

// The plugin draws its view again with another value: the field, which nobody wrote in, still shows the first one.
#[cfg(feature = "canary")]
#[test]
fn a_field_of_a_plugin_s_view_nobody_wrote_in_is_not_seen_when_its_value_changes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    for note in ["前のメモ", "ほかで直したメモ"] {
        root.update(cx, |root, cx| root.show_view_for_test(view(note), cx));
        redraw(&root, cx);
        assert!(!written(&root, cx), "{note}");
    }
}

#[test]
fn what_is_written_in_the_form_of_an_api_connection_is_seen_while_it_is_open() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    let write = |cx: &mut VisualTestContext, field: AddField, text: &str| {
        let input = root.read_with(cx, |root, cx| root.accounts.read(cx).add[field].clone());
        input.update(cx, |input, cx| input.set_text(text, cx));
        redraw(&root, cx);
    };
    let form = |cx: &mut VisualTestContext, change: fn(&mut AccountAdd)| {
        root.update(cx, |root, cx| match &mut root.overlay.as_mut(cx).dialog {
            Some(Dialog::AccountAdd(d, _)) => change(d),
            _ => panic!("the form is open"),
        });
    };
    let open_form = |cx: &mut VisualTestContext| {
        root.update_in(cx, |root, window, cx| {
            let live = root.live_mut().expect("connected");
            live.machines.list =
                serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": []}]))
                    .unwrap();
            root.open_account_add("m1", Provider::Api, window, cx);
        });
        redraw(&root, cx);
    };

    // Left in a field while no form is open, it is nothing being written.
    write(cx, AddField::Name, "社内");
    assert!(!written(&root, cx), "no form is open");
    open_form(cx);
    assert!(!written(&root, cx), "it opens empty");
    for (field, text) in [
        (AddField::Name, "社内"),
        (AddField::Url, "https://api.example.com"),
        (AddField::Model, "qwen3"),
        (AddField::Tokens, "200000"),
        (AddField::Key, "k-1"),
    ] {
        write(cx, field, text);
        assert!(written(&root, cx), "{text}");
        write(cx, field, " ");
        assert!(!written(&root, cx), "{text} taken away");
    }

    // Added: what the fields still hold is the working server's.
    write(cx, AddField::Name, "社内");
    assert!(written(&root, cx));
    form(cx, |d| {
        d.added = Some(Added {
            name: "社内".into(),
            detail: "API".into(),
        });
    });
    assert!(!written(&root, cx), "added");
    // Given up: the form is closed with the name in it.
    form(cx, |d| d.added = None);
    assert!(written(&root, cx));
    root.update(cx, |root, cx| root.close_modal(cx));
    assert!(!written(&root, cx), "closed");
}

/// This app among all that Gasho Canary updates at once (update-together).
#[cfg(feature = "canary")]
mod together;
