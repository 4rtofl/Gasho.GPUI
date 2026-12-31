// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::i18n;
use gpui::{ClipboardItem, ElementId, div, prelude::*, px};

use super::super::anim::{HoverColors, HoverColorsExt, Hovered};
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::tooltip;
use super::{BACKGROUND, FOREGROUND, MONO, RADIUS_MD, alpha, border, border_hover};

/// A command to run on a machine, copied with a click (gasho-web's `CommandLine`, `components/command-line.tsx`): 6px
/// under what it follows, as gasho-web's own `mt-1.5`, so that the screens using it add no room of their own.
pub(in crate::ui) fn command_line(id: impl Into<ElementId>, command: String) -> Hovered<gpui::Stateful<gpui::Div>> {
    let color = alpha(FOREGROUND(), 0xcc);
    div()
        .id(id)
        .mt(px(6.))
        .flex()
        .items_start()
        .gap_2()
        .w_full()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_MD))
        .border_1()
        .bg(BACKGROUND())
        .font_family(MONO)
        .text_size(px(11.))
        .text_color(color)
        .cursor_pointer()
        .tooltip(tooltip::text(i18n::text("common-copy")))
        .hover_colors(HoverColors::default().border(border(), border_hover()))
        .child(
            div()
                .debug_selector(|| "command-line-text".into())
                .flex_1()
                .min_w_0()
                .child(mono_text(command.clone())),
        )
        .child(
            icon("copy", 14., color)
                .debug_selector(|| "command-line-copy".into())
                .mt(px(2.)),
        )
        .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(command.clone())))
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    /// A part `width` across and 10 high, found by `name`.
    fn part(name: &'static str, width: f32) -> gpui::Div {
        div()
            .debug_selector(move || name.to_owned())
            .flex_none()
            .w(px(width))
            .h(px(10.))
    }

    /// A command line under a part 10 high, 300 across, on lines of 16px.
    struct Commanded;

    impl gpui::Render for Commanded {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .w(px(300.))
                .flex()
                .flex_col()
                .line_height(px(16.))
                .child(part("above", 300.))
                .child(command_line("command", "gasho-daemon attach".into()).debug_selector(|| "command-line".into()))
        }
    }

    // gasho-web's `CommandLine`: `mt-1.5 … items-start gap-2 … border … px-2 py-1.5`, its command `flex-1` and its icon
    // `mt-0.5 size-3.5`; the screens using it add no room above it.
    #[test]
    fn a_command_line_is_laid_out_as_gasho_web_s() {
        let mut app = gpui::TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| Commanded);
        let [line, text, copy] = ["command-line", "command-line-text", "command-line-copy"]
            .map(|name| cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn")));
        assert_eq!(line.origin, point(px(0.), px(16.)));
        assert_eq!(line.size, gpui::size(px(300.), px(30.)));
        assert_eq!(text.origin - line.origin, point(px(9.), px(7.)));
        assert_eq!(copy.origin - line.origin, point(px(300. - 9. - 14.), px(9.)));
        assert_eq!(copy.size, gpui::size(px(14.), px(14.)));
        assert_eq!(copy.left() - text.right(), px(8.));
    }

    // gasho-web's `CommandLine`: `bg-background font-mono text-[11px] text-foreground/80`, its icon in the text's color.
    #[test]
    fn a_command_line_is_colored_as_gasho_web_s() {
        let mut line = command_line("command", "gasho-daemon attach".into());
        assert_eq!(line.style().background, Some(BACKGROUND().into()));
        let text = line.text_style().clone();
        assert_eq!(text.color, Some(alpha(FOREGROUND(), 0xcc).into()));
        assert_eq!(text.font_size, Some(px(11.).into()));
        assert_eq!(text.font_family, Some(MONO.into()));
    }
}
