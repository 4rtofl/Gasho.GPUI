// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The side the screens are read from (4rtofl/Gasho.Epic#1310). Where it is the right, gpui draws the whole window the
//! other way round, and what is here is about what it can not know: what stays from left to right in it, and what the
//! keys do the other way round. Not the cursor of a field, which goes by the text it is in, nor the terminal.

use gasho_gpui::i18n;
pub(super) use gasho_gpui_ui_kit::reading::*;
use gpui::{App, LayoutDirection, Window};

use super::key_bindings::KeyBindings;

/// Has `window`, and what points along the line in it, start from the side the language in use is read from, and
/// gasho-gpui-ui-kit find the texts it shows in it, and its fields leave back and forward to the window: run it again as
/// the language changes.
pub(super) fn turn(window: &mut Window, cx: &mut App) {
    window.set_layout_direction(direction());
    read_from_right(i18n::reads_right_to_left());
    gasho_gpui_ui_kit::texts::find_with(i18n::text);
    super::input::leave_to_window(|keystroke, cx| KeyBindings::of(cx).way(keystroke).is_some(), cx);
}

/// The side the screens start from: the window's.
fn direction() -> LayoutDirection {
    if i18n::reads_right_to_left() {
        LayoutDirection::RightToLeft
    } else {
        LayoutDirection::LeftToRight
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::i18n::{ARABIC, use_language_on_this_thread};
    use gpui::{AppContext as _, TestAppContext};

    use super::*;
    use crate::ui::input::{Placeholder, TextInput};
    use crate::ui::parts::window_for_test;
    use crate::ui::tests::root_for_test;

    // gasho-gpui-ui-kit does not know the language, and would show a text's id, and go from the left, if it was not told.
    #[test]
    fn the_app_s_window_tells_the_ui_kit_the_side_it_is_read_from_and_its_texts() {
        use_language_on_this_thread(&ARABIC);
        let mut app = TestAppContext::single();
        let (_, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        assert_eq!(along("left"), "right");
        let field = cx.new(|cx| TextInput::new(false, "", Placeholder::Text("common-cancel"), cx));
        let shown = field.read_with(cx, |field, _| field.placeholder());
        assert_eq!(shown.as_ref(), ARABIC.text("common-cancel"));
        assert_ne!(shown.as_ref(), "common-cancel");
    }
}
