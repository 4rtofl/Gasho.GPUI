// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens before the connection, as gasho-web's `views/pair.tsx`: checking the saved token, trying again, and
//! registering this device with a code. The server's URL, which a browser has from its address, is a line under the
//! form here, opened to change it.

use crate::ui::theme::{NEUTRAL_300, SURFACE, alpha};
use gpui::{AnyElement, Context, Entity, FontWeight, div, prelude::*, px};

use super::anim::HoverColorsExt;
use super::icons::icon;
use super::input::TextInput;
use super::theme::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, MONO, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_2XL, RADIUS_MD, TwText, border,
    button, quiet_button,
};
use super::{CODE, NAME, Root, Screen, URL};

pub fn render(root: &Root, screen: &Screen, idle: bool, cx: &Context<Root>) -> AnyElement {
    let card = div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .p(px(24.))
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE(), 0x99));
    let error = root
        .message
        .clone()
        .map(|message| div().tw_text_sm().text_color(DESTRUCTIVE()).child(message));
    let card = match screen {
        Screen::Connecting | Screen::Connected(_) => card.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(MUTED_FG())
                .child(icon("refresh-cw", 16., MUTED_FG()))
                .child("gasho-hub に接続しています…"),
        ),
        Screen::Retry => card
            .child(heading(
                "refresh-cw",
                "gasho-hub に接続できません",
                "サーバーの URL を確かめて、もう一度接続してください。",
            ))
            .children(error)
            .child(field("サーバー URL", &root.inputs[URL]))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        button("retry", "再接続", idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.retry(cx))),
                    )
                    .child(
                        quiet_button("to-pair", "登録し直す", idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.back_to_pair(cx))),
                    ),
            ),
        Screen::Pair => {
            let filled = [CODE, NAME]
                .iter()
                .all(|&i| !root.inputs[i].read(cx).text().trim().is_empty());
            let ready = idle && filled;
            card.child(heading(
                "key-round",
                "この端末を登録する",
                "Gasho を使うには、登録コードでこの端末を登録します。",
            ))
            .child(field("登録コード", &root.inputs[CODE]))
            .child(field("この端末の名前", &root.inputs[NAME]))
            .when(root.show_server, |b| b.child(field("サーバー URL", &root.inputs[URL])))
            .children(error)
            .child(
                div()
                    .id("pair")
                    .w_full()
                    .py(px(8.))
                    .flex()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .bg(PRIMARY())
                    .text_color(PRIMARY_FG())
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .when(!ready, |b| b.opacity(0.5))
                    .hover_now(move |b| if ready { b.bg(NEUTRAL_300()) } else { b })
                    .when(ready, |b| {
                        b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.pair(cx)))
                    })
                    .child(if idle {
                        "登録する"
                    } else {
                        "登録しています…"
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .tw_text_xs()
                    .leading_relaxed()
                    .text_color(MUTED_FG())
                    .child("登録コードは、次のどちらかで発行します。コードは10分間有効で、1回だけ使えます。")
                    .child(bullet(
                        div()
                            .flex()
                            .flex_wrap()
                            .child("Gasho サーバーで ")
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_color(alpha(FOREGROUND(), 0xcc))
                                    .child("gasho-hub pair"),
                            )
                            .child(" を実行する"),
                    ))
                    .child(bullet(div().child("登録済みの端末で、Gasho の「端末」画面を開く"))),
            )
            .when(!root.show_server, |b| {
                b.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(format!("接続先サーバー: {}", root.inputs[URL].read(cx).text())),
                        )
                        .child(
                            div()
                                .id("show-server")
                                .flex_none()
                                .text_color(FOREGROUND())
                                .cursor_pointer()
                                .hover_now(|b| b.underline())
                                .on_click(cx.listener(|this, _, window, cx| this.show_server(window, cx)))
                                .child("変更"),
                        ),
                )
            })
        }
    };
    div()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
        .p_4()
        .bg(BACKGROUND())
        .child(card)
        .into_any_element()
}

fn heading(name: &'static str, title: &'static str, text: impl Into<gpui::SharedString>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon(name, 20., FOREGROUND()))
                .child(title),
        )
        .child(div().tw_text_sm().text_color(MUTED_FG()).child(text.into()))
}

fn field(label: &'static str, input: &Entity<TextInput>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().tw_text_xs().text_color(MUTED_FG()).child(label))
        .child(input.clone())
}

fn bullet(text: gpui::Div) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .pl_1()
        .child(div().flex_none().child("•"))
        .child(text.flex_1().min_w_0())
}
