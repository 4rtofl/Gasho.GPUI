//! The screens before the connection: checking the saved token, trying again, and pairing.

use gpui::{AnyElement, Context, Entity, div, prelude::*, px, rgb};

use super::input::TextInput;
use super::theme::{BORDER, ERROR, SECONDARY, SURFACE, button, quiet_button};
use super::{CODE, NAME, Root, Screen, URL};

pub fn render(root: &Root, screen: &Screen, idle: bool, cx: &Context<Root>) -> AnyElement {
    let card = div()
        .w(px(440.))
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .rounded_lg()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE));
    let card = match screen {
        Screen::Connecting | Screen::Connected(_) => {
            card.child(div().text_color(rgb(SECONDARY)).child("gasho-hub に接続しています…"))
        }
        Screen::Retry => card
            .child(div().text_lg().child("gasho-hub に接続できません"))
            .child(field("サーバー URL", &root.inputs[URL]))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("retry", "再接続", idle).on_click(cx.listener(|this, _, _, cx| this.retry(cx))))
                    .child(
                        quiet_button("to-pair", "ペアリングし直す", idle)
                            .on_click(cx.listener(|this, _, _, cx| this.back_to_pair(cx))),
                    ),
            ),
        Screen::Pair => card
            .child(div().text_lg().child("gasho-hub とペアリング"))
            .child(field("サーバー URL", &root.inputs[URL]))
            .child(field("端末名", &root.inputs[NAME]))
            .child(field("登録コード", &root.inputs[CODE]))
            .child(
                div().flex().child(
                    button(
                        "pair",
                        if idle {
                            "ペアリング"
                        } else {
                            "ペアリング中…"
                        },
                        idle,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.pair(cx))),
                ),
            ),
    };
    div()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
        .child(card.when_some(root.message.clone(), |b, message| {
            b.child(div().text_color(rgb(ERROR)).child(message))
        }))
        .into_any_element()
}

fn field(label: &'static str, input: &Entity<TextInput>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_xs().text_color(rgb(SECONDARY)).child(label))
        .child(input.clone())
}
