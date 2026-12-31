// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the parts of the bands above the page are (4rtofl/Gasho.GPUI#1128).

use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::{traffic_lights, window_controls};
use super::*;

/// The bands that tell something, each with its icon and what is at its right.
const BANDS: [[&str; 3]; 3] = [
    ["protocol", "protocol-icon", "protocol-action"],
    ["list-unread", "list-unread-icon", "list-unread-action"],
    ["notice", "notice-icon", "notice-close"],
];

/// The home in a window `width` wide, with a band of `protocol`'s, or, without one, the one of a list that could not be
/// read, and `notice` under it.
fn window(
    app: &mut TestAppContext,
    width: f32,
    protocol: bool,
    notice: String,
) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("", "", cx);
        let super::super::Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.route = Route::Home;
        live.detail = None;
        live.protocol = protocol.then_some(ProtocolMismatch::HubTooNew(99));
        live.list_unread = !protocol;
        root.notice = Some(notice.into());
        root
    });
    cx.simulate_resize(size(px(width), px(900.)));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    (root, cx)
}

fn laid(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

/// What is in a band begins 16 from its left and ends 16 from its right, 12 in a narrow window, past the window's own
/// buttons where they lie over it.
#[test]
fn what_is_in_a_band_keeps_off_its_sides_and_the_window_s_buttons() {
    let controls = window_controls::WIDTH;
    for (lights, windows, width, left, right) in [
        (false, false, 1400., 16., 16.),
        (false, false, 700., 12., 12.),
        (false, true, 1400., 16., controls + 16.),
        (false, true, 700., 12., controls + 12.),
        // Beside the sidebar, macOS's are over that.
        (true, false, 1400., 16., 16.),
        (true, false, 700., traffic_lights::ROOM, 12.),
    ] {
        for protocol in [true, false] {
            window_controls::show_for_test(windows);
            traffic_lights::show_for_test(lights);
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, width, protocol, "送れませんでした".into());
            let mut bands = 0;
            for [band, icon, last] in BANDS {
                if cx.debug_bounds(band).is_none() {
                    continue;
                }
                bands += 1;
                let case = format!("{band} {lights} {windows} {width}");
                let [band, icon, last] = [band, icon, last].map(|name| laid(cx, name));
                assert_eq!(band.right(), px(width), "{case}");
                assert_eq!(icon.left() - band.left(), px(left), "{case}");
                assert_eq!(band.right() - last.right(), px(right), "{case}");
                // On the line of the words, over the band's own.
                let middle = (band.top() + band.bottom() - px(1.)) / 2.;
                for part in [icon, last] {
                    assert!(
                        (part.center().y - middle).abs() <= px(0.5),
                        "{case}: {part:?} in {band:?}"
                    );
                }
            }
            assert_eq!(bands, 2);
        }
    }
    window_controls::show_for_test(false);
    traffic_lights::show_for_test(false);
}

/// Where there is no room for the button beside the words, those of the versions and of the list have it under them; a
/// notice keeps it at its right.
#[test]
fn a_band_with_no_room_for_its_button_has_it_under_its_words() {
    for (protocol, [band, icon, action]) in [(true, BANDS[0]), (false, BANDS[1])] {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, 170., protocol, device_gone().to_string());
        let [band, icon, action] = [band, icon, action].map(|name| laid(cx, name));
        assert_eq!(action.left(), band.left() + px(12.));
        assert_eq!(band.bottom() - action.bottom(), px(8. + 1.));
        assert!(action.top() > icon.bottom());
        if protocol {
            assert_eq!(action.top() - laid(cx, "protocol-text").bottom(), px(4.));
        }

        let [icon, action, close] = ["notice-icon", "notice-action", "notice-close"].map(|name| laid(cx, name));
        assert_eq!(icon.center().y, close.center().y);
        assert_eq!(action.center().y, close.center().y);
        assert!(close.left() > action.right());
    }
}
