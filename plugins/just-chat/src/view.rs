use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, relative, rems, rgb};

use crate::Key;

/// Tailwind 4's text sizes with the line heights Tailwind gives them, as the app's own `TwText`: gpui's `text_xs()`
/// and the like set the size alone and leave the line at 1.618 times it.
trait TwText: Styled + Sized {
    /// `text-xs`: 12px on lines of 16px.
    fn tw_text_xs(self) -> Self {
        self.text_size(rems(0.75)).line_height(relative(1. / 0.75))
    }

    /// `text-sm`: 14px on lines of 20px.
    fn tw_text_sm(self) -> Self {
        self.text_size(rems(0.875)).line_height(relative(1.25 / 0.875))
    }

    /// `text-lg`: 18px on lines of 28px.
    fn tw_text_lg(self) -> Self {
        self.text_size(rems(1.125)).line_height(relative(1.75 / 1.125))
    }
}

impl<E: Styled> TwText for E {}

pub struct Theme {
    pub foreground: u32,
    pub muted: u32,
    pub border: u32,
    pub selected: u32,
    pub error: u32,
    pub secondary: u32,
    pub primary: u32,
    pub primary_text: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Machine,
    Agent,
    Model,
    Effort,
}

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Machine => "working server",
            Self::Agent => "エージェント",
            Self::Model => "モデル",
            Self::Effort => "effort",
        }
    }
}

pub enum Action {
    Refresh,
    List,
    New,
    Select(Key),
    Toggle(Field),
    Pick(Field, String),
    Create,
    Launch,
    Reopen,
    Attach,
    Rename,
    SaveName,
    CancelName,
    ConfirmRemove(bool),
    Remove,
}

pub type Dispatch = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

pub struct Row {
    pub key: Key,
    pub title: String,
    pub subtitle: String,
    pub selected: bool,
}

pub struct OptionRow {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}

pub struct Picker {
    pub field: Field,
    pub selected: String,
    pub options: Vec<OptionRow>,
}

pub struct Form {
    pub fields: Vec<Picker>,
    pub open: Option<Field>,
    pub can_create: bool,
    pub unavailable: Vec<String>,
    pub error: Option<String>,
}

pub struct Conversation {
    pub title: String,
    pub subtitle: String,
    pub ready: bool,
    pub name_input: Option<AnyElement>,
    pub confirm_remove: bool,
    pub warning: Option<String>,
    pub error: Option<String>,
    pub attach_failed: bool,
    pub body: Body,
}

pub enum Body {
    Session(AnyElement),
    Status {
        text: Option<String>,
        error: bool,
        retry: Option<Retry>,
    },
}

#[derive(Clone, Copy)]
pub enum Retry {
    Launch,
    Reopen,
}

pub enum Panel {
    Unavailable,
    List { message: String, back: bool },
    New(Form),
    Chat(Conversation),
}

pub struct Page {
    pub rows: Vec<Row>,
    pub list_messages: Vec<String>,
    pub panel: Panel,
    pub narrow: bool,
    pub online: bool,
    pub idle: bool,
}

impl Page {
    #[expect(
        clippy::disallowed_methods,
        reason = "the app's hover parts are out of the plugin's reach: its hover drops on a key's press until 4rtofl/Gasho.Epic#695"
    )]
    pub fn render(self, theme: &Theme, dispatch: Dispatch) -> impl IntoElement + use<> {
        let view = View {
            theme,
            dispatch,
            idle: self.idle,
            online: self.online,
        };
        let enabled = !matches!(self.panel, Panel::Unavailable);
        let show_right = !matches!(self.panel, Panel::List { back: false, .. });
        let list_placeholder = match &self.panel {
            Panel::List { message, back: false } if self.narrow && self.rows.is_empty() => Some(message.clone()),
            _ => None,
        };
        let list = div()
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .when(self.narrow, |b| b.w_full())
            .when(!self.narrow, |b| {
                b.w(px(280.)).border_r_1().border_color(rgb(theme.border))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Chat"))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(view.button("更新", Action::Refresh, enabled && self.online, Button::Quiet))
                            .child(view.button("新しいチャット", Action::New, enabled, Button::Quiet)),
                    ),
            )
            .child(
                div()
                    .id("chat-list")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .p_2()
                    .children(self.list_messages.into_iter().map(|message| {
                        div()
                            .px_2()
                            .py_1()
                            .tw_text_xs()
                            .text_color(rgb(theme.error))
                            .child(message)
                    }))
                    .when_some(list_placeholder, |b, text| {
                        b.child(div().px_2().py_1().child(view.note(text, false)))
                    })
                    .children(self.rows.into_iter().map(|row| {
                        let click = view.dispatch.clone();
                        let id = format!("chat-row/{}/{}", row.key.machine, row.key.chat);
                        let action = Action::Select(row.key);
                        div()
                            .id(SharedString::from(id))
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .px_2()
                            .py_2()
                            .rounded(px(6.))
                            .when(row.selected, |b| b.bg(rgb(theme.selected)))
                            .when(self.idle && self.online, |b| {
                                b.cursor_pointer()
                                    .hover(|b| b.bg(rgb(theme.selected)))
                                    .on_click(move |_, window, cx| click(&action, window, cx))
                            })
                            .child(div().truncate().text_color(rgb(theme.foreground)).child(row.title))
                            .child(
                                div()
                                    .truncate()
                                    .tw_text_xs()
                                    .text_color(rgb(theme.muted))
                                    .child(row.subtitle),
                            )
                    })),
            );
        let right = match self.panel {
            Panel::Unavailable => div()
                .p_4()
                .child(view.note("Just Chat の組み込み画面を利用できません。", false))
                .into_any_element(),
            Panel::List { message, back } => div()
                .p_4()
                .flex()
                .flex_col()
                .items_start()
                .gap_3()
                .when(back && self.narrow, |b| b.child(view.back()))
                .child(view.note(message, false))
                .into_any_element(),
            Panel::New(form) => view.form(form, self.narrow),
            Panel::Chat(chat) => view.chat(chat, self.narrow),
        };
        div()
            .flex()
            .size_full()
            .min_h_0()
            .when(!self.narrow || !show_right, |b| b.child(list))
            .when(!self.narrow || show_right, |b| {
                b.child(div().flex_1().min_w_0().min_h_0().flex().flex_col().child(right))
            })
    }
}

#[derive(Clone, Copy)]
enum Button {
    Primary,
    Quiet,
    Danger,
}

struct View<'a> {
    theme: &'a Theme,
    dispatch: Dispatch,
    idle: bool,
    online: bool,
}

impl View<'_> {
    fn note(&self, text: impl Into<SharedString>, error: bool) -> gpui::Div {
        div()
            .tw_text_sm()
            .text_color(rgb(if error { self.theme.error } else { self.theme.muted }))
            .child(text.into())
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the app's hover parts are out of the plugin's reach: its hover drops on a key's press until 4rtofl/Gasho.Epic#695"
    )]
    fn button(&self, label: &'static str, action: Action, enabled: bool, kind: Button) -> Stateful<gpui::Div> {
        let enabled = self.idle && enabled;
        let click = self.dispatch.clone();
        let (bg, foreground, hover) = match kind {
            Button::Primary => (self.theme.primary, self.theme.primary_text, 0xd4d4d4),
            Button::Quiet => (self.theme.secondary, self.theme.foreground, 0x303030),
            Button::Danger => (self.theme.selected, self.theme.error, 0x303030),
        };
        div()
            .id(label)
            .px_3()
            .py_1()
            .min_h(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .rounded(px(8.))
            .bg(rgb(bg))
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(foreground))
            .when(!enabled, |b| b.opacity(0.5))
            .when(enabled, |b| {
                b.cursor_pointer()
                    .hover(move |b| b.bg(rgb(hover)))
                    .on_click(move |_, window, cx| click(&action, window, cx))
            })
            .child(label)
    }

    fn back(&self) -> Stateful<gpui::Div> {
        self.button("← チャット一覧", Action::List, true, Button::Quiet)
    }

    fn form(&self, form: Form, back: bool) -> AnyElement {
        let enabled = !form.fields.is_empty() && self.online;
        div()
            .id("new-chat-form")
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .p_4()
            .child(
                div()
                    .mx_auto()
                    .max_w(px(520.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .when(back, |b| b.child(self.back()))
                            .child(
                                div()
                                    .tw_text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("新しいチャット"),
                            ),
                    )
                    .when_some(form.error, |b, error| b.child(self.note(error, true)))
                    .children(form.unavailable.into_iter().map(|text| self.note(text, false)))
                    .children(form.fields.into_iter().map(|picker| self.field(picker, form.open)))
                    .when(enabled, |b| {
                        b.child(div().flex().child(self.button(
                            if self.idle {
                                "チャットを始める"
                            } else {
                                "起動しています…"
                            },
                            Action::Create,
                            form.can_create,
                            Button::Primary,
                        )))
                    }),
            )
            .into_any_element()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the app's hover parts are out of the plugin's reach: its hover drops on a key's press until 4rtofl/Gasho.Epic#695"
    )]
    fn field(&self, picker: Picker, open: Option<Field>) -> impl IntoElement + use<> {
        let label = picker.field.label();
        let current = picker
            .options
            .iter()
            .find(|option| option.id == picker.selected)
            .map_or_else(String::new, |option| option.label.clone());
        let click = self.dispatch.clone();
        let field = picker.field;
        let color = self.theme.selected;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().tw_text_xs().text_color(rgb(self.theme.muted)).child(label))
            .child(
                div()
                    .id(label)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgb(self.theme.border))
                    .when(self.idle, |b| {
                        b.cursor_pointer()
                            .hover(move |b| b.bg(rgb(color)))
                            .on_click(move |_, window, cx| click(&Action::Toggle(field), window, cx))
                    })
                    .child(div().truncate().child(current))
                    .child("⌄"),
            )
            .when(open == Some(field) && self.idle, |b| {
                b.child(
                    div()
                        .id("chat-choices")
                        .max_h(px(190.))
                        .overflow_y_scroll()
                        .border_1()
                        .border_color(rgb(self.theme.border))
                        .rounded(px(6.))
                        .p_1()
                        .children(picker.options.into_iter().enumerate().map(|(i, option)| {
                            let click = self.dispatch.clone();
                            let selected = option.id == picker.selected;
                            let action = Action::Pick(field, option.id);
                            div()
                                .id(("chat-option", i))
                                .px_3()
                                .py_1()
                                .rounded(px(6.))
                                .when(selected, |b| b.bg(rgb(color)))
                                .when(!option.enabled, |b| b.opacity(0.5))
                                .when(option.enabled, |b| {
                                    b.cursor_pointer()
                                        .hover(move |b| b.bg(rgb(color)))
                                        .on_click(move |_, window, cx| click(&action, window, cx))
                                })
                                .child(option.label)
                        })),
                )
            })
    }

    fn chat(&self, chat: Conversation, back: bool) -> AnyElement {
        let body = match chat.body {
            Body::Session(body) => body,
            Body::Status { text, error, retry } => div()
                .p_4()
                .flex()
                .flex_col()
                .items_start()
                .gap_3()
                .when_some(text, |b, text| b.child(self.note(text, error)))
                .when_some(retry, |b, retry| match retry {
                    Retry::Launch => b.child(self.button("起動する", Action::Launch, chat.ready, Button::Primary)),
                    Retry::Reopen => b.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.button("もう一度開く", Action::Reopen, chat.ready, Button::Primary))
                            .child(self.button("新しいチャットを始める", Action::New, true, Button::Quiet)),
                    ),
                })
                .into_any_element(),
        };
        let editing = chat.name_input.is_some();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(self.theme.border))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .when(back, |b| b.child(self.back()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .tw_text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(chat.title),
                            )
                            .when(!editing && !chat.confirm_remove, |b| {
                                b.child(self.button("名前を変える", Action::Rename, chat.ready, Button::Quiet))
                                    .child(self.button("削除", Action::ConfirmRemove(true), chat.ready, Button::Danger))
                            }),
                    )
                    .child(self.note(chat.subtitle, false))
                    .when_some(chat.name_input, |b, input| {
                        b.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(input))
                                .child(self.button("保存", Action::SaveName, chat.ready, Button::Primary))
                                .child(self.button("やめる", Action::CancelName, true, Button::Quiet)),
                        )
                    })
                    .when(chat.confirm_remove, |b| {
                        b.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(self.note("このチャットを削除しますか？", false))
                                .child(self.button("削除する", Action::Remove, chat.ready, Button::Danger))
                                .child(self.button("やめる", Action::ConfirmRemove(false), true, Button::Quiet)),
                        )
                    })
                    .when_some(chat.warning, |b, warning| b.child(self.note(warning, false)))
                    .when_some(chat.error, |b, error| b.child(self.note(error, true)))
                    .when(chat.attach_failed && self.idle, |b| {
                        b.child(div().flex().child(self.button(
                            "セッションを一覧に保存する",
                            Action::Attach,
                            chat.ready,
                            Button::Quiet,
                        )))
                    }),
            )
            .child(body)
            .into_any_element()
    }
}
