// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No update-together, in Gasho: 「すべて更新」 updates the Gasho server and the working servers one after another, a
//! Senju is not updated from the 端末 screen, and no panel lies over the window.

use gasho_gpui::bulk_update::UpdateTarget;
use gasho_gpui::devices_cards::{CardNote, Mark, Summary};
use gasho_gpui::state::{CommandResult, SenjuInfo};
use gpui::{AnyElement, Context, Div, Entity, InteractiveElement, SharedString, Window};

use super::super::devices::UpdateAsk;
use super::super::devices::cards::CardItem;
use super::super::{Live, Root};

/// Nothing is asked of several at once: there is none of it.
pub enum TogetherAsk {}

/// Nothing is kept of updating at once.
#[derive(Default)]
pub(in crate::ui) struct Together {
    _none: (),
}

impl Together {
    pub(in crate::ui) fn connection_lost(&mut self) {}
}

/// 「すべて更新」 asks as before.
pub(in crate::ui) fn ask_update_together(_: &mut Root, _: &Window, _: &mut Context<Root>) -> bool {
    false
}

/// An item of a card's 「…」 asks of the one update.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
pub(in crate::ui) fn app_update_ask(version: String) -> UpdateAsk {
    UpdateAsk::App(version)
}

pub(in crate::ui) fn update_ask(_: &Root, target: UpdateTarget) -> UpdateAsk {
    UpdateAsk::One(target)
}

/// 「更新する」 starts as before.
pub(in crate::ui) fn run_update_together(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn update_together_step(_: &mut Root, _: &mut Context<Root>) {}

/// No answer is a run's.
pub(in crate::ui) fn update_together_result(_: &mut Root, _: &str, _: &CommandResult, _: &mut Context<Root>) -> bool {
    false
}

/// Gasho's dialog asks of this app alone.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
pub(in crate::ui) fn update_together_asks_app(ask: &TogetherAsk) -> bool {
    match *ask {}
}

/// This app, downloaded and checked, opens again by itself unless something is written.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
pub(in crate::ui) fn update_together_holds_app(_: &mut Root) -> bool {
    false
}

pub(in crate::ui) fn update_together_failure(_: &Together, _machine: Option<&str>) -> Option<String> {
    None
}

/// The sentence at the top and the number of 「すべて更新（N）」 are of the Gasho server and the working servers.
pub(in crate::ui) fn update_together_summary(
    _: &Live,
    _: &Together,
    summary: Summary,
    count: usize,
    _manual: bool,
) -> (Summary, usize) {
    (summary, count)
}

/// A Senju's newer version is not told of.
pub(in crate::ui) fn senju_update_out(_: &Live) -> bool {
    false
}

pub(in crate::ui) fn senju_update_items(_: &Live, _id: &str, _running: bool) -> Vec<CardItem> {
    vec![]
}

pub(in crate::ui) fn senju_update_mark(_: &Live, _: &SenjuInfo) -> Option<Mark> {
    None
}

pub(in crate::ui) fn senju_update_notes(_: &Live, _: &Together, _: &SenjuInfo) -> Vec<CardNote> {
    vec![]
}

/// The dialog of one update says what it said.
pub(in crate::ui) fn update_lock_line(_back: bool) -> Option<String> {
    None
}

pub(in crate::ui) fn together_text(_: &Live, ask: &TogetherAsk) -> (String, SharedString) {
    match *ask {}
}

pub(in crate::ui) fn together_body(_: &Live, ask: &TogetherAsk, _: &Context<Root>) -> Div {
    match *ask {}
}

pub(in crate::ui) fn update_lock_shown(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn update_lock_focused(_: &Root, _: &Window) -> bool {
    false
}

pub(in crate::ui) fn sync_update_lock(_: &mut Root, _: &mut Window, _: &mut Context<Root>) {}

/// No key is kept from the screen.
pub(in crate::ui) fn lock_keys<E: InteractiveElement>(shell: E, _: &Entity<Root>, _: &Window) -> E {
    shell
}

pub(in crate::ui) fn update_lock_panel(_: &Root, _: &Context<Root>) -> Option<AnyElement> {
    None
}

// 完了の条件 17 (4rtofl/Gasho.GPUI#1060): Gasho's 端末 screen is as it was. What it shows and does is in the tests of
// `src/ui/devices.rs` and `src/ui/app_update/tests.rs`, which go on passing; here, that nothing of updating at once is
// in the way.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::devices_cards::SummaryMark;
    use gasho_gpui::state::LatestVersions;
    use gpui::AppContext as _;

    use super::*;
    use crate::ui::Screen;
    use crate::ui::tests::root_for_test;

    #[test]
    fn gasho_updates_one_after_another_and_tells_of_no_senju() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                // A Senju older than the latest, which says it can be updated.
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.latest = Some(LatestVersions {
                    senju: Some("1.2.0".into()),
                    ..LatestVersions::default()
                });
                live.machines.senju = Some(vec![
                    serde_json::from_value(serde_json::json!({
                        "id": "d1", "name": "desk", "connected": true, "version": "1.1.0", "update": {"canUpdate": true}
                    }))
                    .unwrap(),
                ]);
                let senju = live.machines.senju.as_ref().unwrap()[0].clone();
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                assert!(!senju_update_out(live), "no badge for a Senju alone");
                assert!(senju_update_items(live, "d1", false).is_empty());
                assert_eq!(senju_update_mark(live, &senju), None);
                assert!(senju_update_notes(live, &root.together, &senju).is_empty());
                let summary = Summary {
                    mark: SummaryMark::Latest,
                    title: "すべて最新です".into(),
                    sub: None,
                    bar: None,
                    update: false,
                    check: true,
                };
                let (said, count) = update_together_summary(live, &root.together, summary.clone(), 0, false);
                assert_eq!((said, count), (summary, 0));
                assert_eq!(update_lock_line(false), None);
                assert!(update_lock_panel(root, cx).is_none());
                assert!(!run_update_together(root, cx));
                assert!(!update_together_holds_app(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
