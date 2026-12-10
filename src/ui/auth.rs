//! The screens before the connection, as gasho-web's `views/pair.tsx`: checking the saved token, trying again, and
//! registering this device with a code. The server's URL, which a browser has from its address, is a line under the
//! form here, opened to change it.

use gasho_gpui::hub::ProtocolMismatch;
use gpui::{AnyElement, Context, Entity, FontWeight, div, prelude::*, px, rgb, rgba};

use super::icons::icon;
use super::input::TextInput;
use super::theme::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, MONO, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_2XL, RADIUS_MD, border, button,
    quiet_button,
};
use super::{CODE, NAME, Root, Screen, URL};

impl Root {
    pub(super) fn open_update_guide(&mut self, cx: &mut Context<Self>) {
        if let Screen::Retry(Some(mismatch)) = self.screen {
            self.screen = Screen::UpdateGuide(mismatch);
            cx.notify();
        }
    }

    pub(super) fn close_update_guide(&mut self, cx: &mut Context<Self>) {
        if let Screen::UpdateGuide(mismatch) = self.screen {
            self.screen = Screen::Retry(Some(mismatch));
            cx.notify();
        }
    }
}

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
        .bg(rgba(0x12121299));
    let error = root
        .message
        .clone()
        .map(|message| div().text_sm().text_color(rgb(DESTRUCTIVE)).child(message));
    let card = match screen {
        Screen::Connecting | Screen::Connected(_) => card.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(rgb(MUTED_FG))
                .child(icon("refresh-cw", 16., rgb(MUTED_FG)))
                .child("gasho-hub に接続しています…"),
        ),
        Screen::Retry(mismatch) => card
            .child(match mismatch {
                Some(mismatch) => heading("refresh-cw", "protocol が合いません", mismatch.to_string()),
                None => heading(
                    "refresh-cw",
                    "gasho-hub に接続できません",
                    "サーバーの URL を確かめて、もう一度接続してください。",
                ),
            })
            .children(error)
            .when(mismatch.is_some(), |card| {
                card.child(
                    button("show-update-guide", "更新の案内を開く", idle)
                        .on_click(cx.listener(|this, _, _, cx| this.open_update_guide(cx))),
                )
            })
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
        Screen::UpdateGuide(mismatch) => {
            let (text, label, url) = match mismatch {
                ProtocolMismatch::HubTooOld(_) => (
                    "接続先の管理者に、このアプリの対応範囲に入る gasho-hub への更新を依頼してください。",
                    "gasho-hub の更新手順を開く",
                    "https://github.com/4rtofl/Gasho.Hub/blob/main/docs/install.md#更新",
                ),
                ProtocolMismatch::HubTooNew(_) => (
                    "接続先の protocol に対応する GPUI アプリに更新し、もう一度接続してください。",
                    "GPUI アプリのリリースを開く",
                    "https://github.com/4rtofl/Gasho.GPUI/releases/latest",
                ),
            };
            card.child(heading("circle-arrow-up", "更新の案内", mismatch.to_string()))
                .child(div().text_sm().child(text))
                .child(button("open-update-instructions", label, true).on_click(move |_, _, cx| cx.open_url(url)))
                .child(
                    quiet_button("back-to-retry", "再接続画面に戻る", true).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.close_update_guide(cx);
                            window.focus(&this.focus(URL, cx));
                        },
                    )),
                )
        }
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
                    .bg(rgb(PRIMARY))
                    .text_color(rgb(PRIMARY_FG))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .when(!ready, |b| b.opacity(0.5))
                    .when(ready, |b| {
                        b.cursor_pointer()
                            .hover(|b| b.bg(rgb(0xd4d4d4)))
                            .on_click(cx.listener(|this, _, _, cx| this.pair(cx)))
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
                    .text_xs()
                    .line_height(px(19.5))
                    .text_color(rgb(MUTED_FG))
                    .child("登録コードは、次のどちらかで発行します。コードは10分間有効で、1回だけ使えます。")
                    .child(bullet(
                        div()
                            .flex()
                            .flex_wrap()
                            .child("Gasho サーバーで ")
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_color(rgba(0xfafafacc))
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
                        .text_xs()
                        .text_color(rgb(MUTED_FG))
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
                                .text_color(rgb(FOREGROUND))
                                .cursor_pointer()
                                .hover(|b| b.underline())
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
        .bg(rgb(BACKGROUND))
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
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon(name, 20., rgb(FOREGROUND)))
                .child(title),
        )
        .child(div().text_sm().text_color(rgb(MUTED_FG)).child(text.into()))
}

fn field(label: &'static str, input: &Entity<TextInput>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_xs().text_color(rgb(MUTED_FG)).child(label))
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
