// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! This app among all that Gasho Canary updates at once (4rtofl/Gasho.GPUI#1060): it is downloaded with the rest,
//! waits for them once it is ready, and asks before it opens again over something written.

use gasho_gpui::trial::update_together::Stand;
use sha2::{Digest, Sha256};

use super::*;
use crate::ui::test_hub::ws_hub;
use crate::ui::tests::connect_for_test;

/// Looks at the run now, as it does with each message of the Gasho server and from time to time.
fn step(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.update_all_step(cx));
    settle(root, cx);
}

fn lock(root: &Entity<Root>, cx: &VisualTestContext) -> Option<(&'static str, Vec<(String, Stand)>)> {
    root.read_with(cx, |root, _| root.update_lock_for_test())
}

// 完了の条件 2・3・6・8.
#[test]
fn this_app_waits_for_the_rest_and_asks_before_it_opens_again_over_something_written() {
    let archive = new_version();
    let how = How::Replace(Archive {
        file: "a.tar.gz".into(),
        sha256: Sha256::digest(&archive).iter().map(|b| format!("{b:02x}")).collect(),
        size: archive.len() as u64,
    });
    let (feed, _) = releases(Some(archive));
    let place = place("together");
    let (url, next) = ws_hub(&["hub.update"]);
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    root.update(cx, |root, cx| {
        connect_for_test(root, &url, cx);
        let live = live(root);
        live.machines.received = true;
        live.machines.server =
            serde_json::from_value(json!({"version": "1.0.0", "update": {"canUpdate": true}})).unwrap();
        live.machines.latest = serde_json::from_value(json!({"hub": "2.0.0"})).unwrap();
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    found(&root, cx, offer(Some(how)));

    // 「すべて更新（2）」 lists the Gasho server and this app, and says last that this app is opened again.
    click(&root, cx, "devices-update-all");
    for part in ["update-all-name-0", "update-all-name-1", "update-together-line-2"] {
        assert!(drawn(cx, part), "{part}");
    }
    assert!(!drawn(cx, "update-all-name-2"));

    // 「更新する」 sends the Gasho server its command and downloads this app, neither waiting for the other.
    click(&root, cx, "device-update-run");
    assert_eq!(next()["type"], "hub.update");
    downloaded(&root, cx);
    step(&root, cx);
    // Ready, this app waits for the Gasho server: it is not opened again.
    assert_eq!(state(&root, cx), "waiting");
    let (phase, rows) = lock(&root, cx).expect("the panel is over the window");
    assert_eq!(phase, "running");
    assert!(matches!(rows[0].1, Stand::Running { .. }), "{rows:?}");
    assert_eq!(rows[1], ("GPUI".to_owned(), Stand::Ready));
    assert!(!drawn(cx, "update-lock-reopen"));
    assert!(drawn(cx, "update-lock-count"));
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");

    // The Gasho server is updated: something is written, so the person is asked first.
    root.update(cx, |root, _| {
        live(root).machines.server =
            serde_json::from_value(json!({"version": "2.0.0", "update": {"canUpdate": true}})).unwrap();
    });
    step(&root, cx);
    assert_eq!(lock(&root, cx).map(|(phase, _)| phase), Some("ready"));
    assert_eq!(state(&root, cx), "waiting");
    assert!(drawn(cx, "update-lock-later"));
    assert!(drawn(cx, "update-lock-reopen"));
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");

    // 「あとで」 closes the panel, and this app's card keeps 「開き直す」.
    click(&root, cx, "update-lock-later");
    assert!(lock(&root, cx).is_none());
    assert!(!drawn(cx, "update-lock"));
    assert_eq!(state(&root, cx), "waiting");
    assert_eq!(buttons(cx), ["app-leave"]);
    // Given up, as when the app ends.
    set(&root, cx, State::Quiet);
}

// 完了の条件 9・11.
#[test]
fn this_app_s_own_update_goes_under_the_panel_and_what_went_wrong_stays_in_its_card() {
    let (feed, asked) = no_releases();
    let place = place("alone");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place), None));
    found(&root, cx, offer(None));
    click(&root, cx, "app-update");
    click(&root, cx, "device-update-run");
    downloaded(&root, cx);
    step(&root, cx);
    assert_eq!(state(&root, cx), "failed");
    let (phase, rows) = lock(&root, cx).expect("the panel is over the window");
    assert_eq!(phase, "failed");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "GPUI");
    assert!(
        matches!(&rows[0].1, Stand::Failed(why) if why.starts_with("999.0.0 に更新できませんでした。")),
        "{rows:?}"
    );
    assert!(drawn(cx, "update-lock-close"));
    assert!(!drawn(cx, "update-lock-reopen"));
    assert!(!drawn(cx, "update-lock-count"), "one line has nothing to count");

    // The card under the panel is not pressed.
    click(&root, cx, "app-retry");
    assert_eq!(asked.lock().unwrap().len(), 1);

    // 「閉じる」: the card says what went wrong, with 「もう一度」.
    click(&root, cx, "update-lock-close");
    assert!(lock(&root, cx).is_none());
    assert_eq!(buttons(cx), ["app-retry"]);
    assert!(drawn(cx, "app-note-0"));
    click(&root, cx, "app-retry");
    downloaded(&root, cx);
    assert_eq!(asked.lock().unwrap().len(), 2);
}

fn offered(root: &Entity<Root>, cx: &VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| root.app_update_offered())
}

/// The Gasho server can be updated too, so that 「すべて更新」 asks of it and of this app.
fn with_the_gasho_server(root: &Entity<Root>, cx: &mut VisualTestContext, url: &str) {
    root.update(cx, |root, cx| {
        connect_for_test(root, url, cx);
        let live = live(root);
        live.machines.received = true;
        live.machines.server =
            serde_json::from_value(json!({"version": "1.0.0", "update": {"canUpdate": true}})).unwrap();
        live.machines.latest = serde_json::from_value(json!({"hub": "2.0.0"})).unwrap();
    });
}

fn newer() -> Offer {
    Offer {
        version: Version::parse("999.1.0").unwrap(),
        ..offer(None)
    }
}

// The version the dialog of 「すべて更新」 named is the one downloaded (the review of 4rtofl/Gasho.GPUI#1062).
#[test]
fn a_newer_version_found_while_all_are_asked_about_is_left_for_the_next_look() {
    let (feed, asked) = no_releases();
    let place = place("asked");
    let (url, next) = ws_hub(&["hub.update"]);
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place), None));
    with_the_gasho_server(&root, cx, &url);
    found(&root, cx, offer(None));
    click(&root, cx, "devices-update-all");
    assert!(
        drawn(cx, "update-all-name-1"),
        "the Gasho server and this app are asked about"
    );

    // A newer version is found while the person reads the dialog: the one it names stays the one offered.
    found(&root, cx, newer());
    assert_eq!(offered(&root, cx).as_deref(), Some(NEW));

    click(&root, cx, "device-update-run");
    assert_eq!(next()["type"], "hub.update");
    downloaded(&root, cx);
    step(&root, cx);
    let asked = asked.lock().unwrap().clone();
    assert!(asked.iter().any(|path| path.contains(NEW)), "{asked:?}");
    assert!(!asked.iter().any(|path| path.contains("999.1.0")), "{asked:?}");
    set(&root, cx, State::Quiet);
}

// Should the version offered differ from the one asked about all the same, it is not downloaded in its place.
#[test]
fn another_version_than_the_one_asked_about_is_not_downloaded() {
    let (feed, asked) = no_releases();
    let place = place("changed");
    let (url, next) = ws_hub(&["hub.update"]);
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = devices(&mut app, Updates::new(Some(feed), Some(place), None));
    with_the_gasho_server(&root, cx, &url);
    found(&root, cx, offer(None));
    click(&root, cx, "devices-update-all");
    set(&root, cx, State::Offered(newer()));

    click(&root, cx, "device-update-run");
    assert_eq!(next()["type"], "hub.update");
    step(&root, cx);
    assert!(asked.lock().unwrap().is_empty(), "nothing is downloaded");
    let (_, rows) = lock(&root, cx).expect("the panel is over the window");
    assert_eq!(rows[1].0, "GPUI");
    assert_eq!(
        rows[1].1,
        Stand::Failed(
            "999.0.0 への更新を始められませんでした。999.1.0 が出ています。もう一度、更新してください。".into()
        )
    );
    // The newer one is still offered, to be asked about again.
    assert_eq!(offered(&root, cx).as_deref(), Some("999.1.0"));
    set(&root, cx, State::Quiet);
}
