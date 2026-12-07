use std::path::{Path, PathBuf};

use gasho_gpui::config;
use gasho_gpui::hub::{self, Error};
use gasho_gpui::session::{self, Connected};
use gpui::{
    App, Application, Bounds, Context, FocusHandle, KeyDownEvent, SharedString, Task, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

/// gasho-hub's own port on this machine: what a person running everything on one machine pairs with.
const DEFAULT_SERVER: &str = "http://localhost:7742";

enum Screen {
    /// Checking the saved token at startup.
    Connecting,
    /// The saved token could not be checked for a reason other than 401: try again, perhaps at another URL.
    Retry,
    Pair,
    Connected(Connected),
}

struct Field {
    label: &'static str,
    value: String,
    focus: FocusHandle,
}

const URL: usize = 0;
const NAME: usize = 1;
const CODE: usize = 2;

struct Root {
    agent: ureq::Agent,
    path: Result<PathBuf, String>,
    screen: Screen,
    fields: [Field; 3],
    message: Option<SharedString>,
    /// The request in flight: while there is one, the buttons and Enter do nothing.
    task: Option<Task<()>>,
}

impl Root {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = config::path().map_err(|e| e.to_string());
        let server = path.as_deref().ok().and_then(session::saved_server);
        let field = |label, value: String| Field {
            label,
            value,
            focus: cx.focus_handle(),
        };
        let fields = [
            field("サーバー URL", server.unwrap_or_else(|| DEFAULT_SERVER.into())),
            field("端末名", default_name()),
            field("登録コード", String::new()),
        ];
        window.focus(&fields[CODE].focus);
        let mut root = Self {
            agent: hub::agent(),
            path,
            screen: Screen::Connecting,
            fields,
            message: None,
            task: None,
        };
        root.connect(cx);
        root
    }

    /// Runs `work` off the window's thread, then `done` with its result.
    fn run<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&ureq::Agent, &Path) -> Result<T, Error> + Send + 'static,
        done: impl FnOnce(&mut Self, Result<T, Error>) + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        let agent = self.agent.clone();
        let path = self.path.clone();
        let work = cx
            .background_executor()
            .spawn(async move { work(&agent, &path.map_err(Error::Other)?) });
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.task = None;
                done(this, result);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn connect(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Connecting;
        self.run(cx, session::connect, Self::connect_done);
    }

    fn connect_done(&mut self, result: Result<Option<Connected>, Error>) {
        match result {
            Ok(Some(connected)) => self.connected(connected),
            Ok(None) => self.screen = Screen::Pair,
            Err(Error::Unauthorized) => {
                self.message = Some(Error::Unauthorized.to_string().into());
                self.screen = Screen::Pair;
            }
            Err(e) => {
                self.message = Some(e.to_string().into());
                self.screen = Screen::Retry;
            }
        }
    }

    /// Connects again with the saved token, at the URL in the form.
    fn retry(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let url = self.fields[URL].value.trim().to_owned();
        self.message = None;
        self.screen = Screen::Connecting;
        self.run(
            cx,
            move |agent, path| session::reconnect(agent, path, &url),
            Self::connect_done,
        );
    }

    fn pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let [url, name, code] = self.fields.each_ref().map(|f| f.value.trim().to_owned());
        if code.is_empty() {
            self.message = Some("登録コードを入力してください".into());
            cx.notify();
            return;
        }
        self.message = None;
        self.run(
            cx,
            move |agent, path| session::pair(agent, path, &url, &name, &code),
            |this, result| match result {
                Ok(connected) => {
                    this.fields[CODE].value.clear();
                    this.connected(connected);
                }
                Err(e) => this.message = Some(e.to_string().into()),
            },
        );
    }

    fn logout(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.message = None;
        self.run(cx, session::logout, |this, result| match result {
            Ok(()) => this.screen = Screen::Pair,
            Err(e) => this.message = Some(format!("ログアウトできませんでした: {e}").into()),
        });
    }

    fn connected(&mut self, connected: Connected) {
        self.fields[URL].value = connected.server.clone();
        self.message = None;
        self.screen = Screen::Connected(connected);
    }

    /// The fields the screen shows, in Tab order.
    fn visible_fields(&self) -> &'static [usize] {
        match self.screen {
            Screen::Pair => &[URL, NAME, CODE],
            Screen::Retry => &[URL],
            Screen::Connecting | Screen::Connected(_) => &[],
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        match self.screen {
            Screen::Pair => self.pair(cx),
            Screen::Retry => self.retry(cx),
            Screen::Connecting | Screen::Connected(_) => {}
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_fields();
        let Some(at) = visible.iter().position(|&i| self.fields[i].focus.is_focused(window)) else {
            return;
        };
        let keystroke = &event.keystroke;
        if keystroke.key == "enter" {
            self.submit(cx);
            cx.stop_propagation();
            return;
        }
        let value = &mut self.fields[visible[at]].value;
        match keystroke.key.as_str() {
            "tab" => {
                let next = if keystroke.modifiers.shift {
                    (at + visible.len() - 1) % visible.len()
                } else {
                    (at + 1) % visible.len()
                };
                window.focus(&self.fields[visible[next]].focus);
            }
            "backspace" => {
                value.pop();
            }
            "v" if keystroke.modifiers.secondary() => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    value.extend(text.chars().filter(|c| !c.is_control()));
                }
            }
            _ => match &keystroke.key_char {
                Some(typed) if !keystroke.modifiers.control && !keystroke.modifiers.platform => {
                    value.extend(typed.chars().filter(|c| !c.is_control()));
                }
                _ => return,
            },
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn render_field(&self, index: usize, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = &self.fields[index];
        let focused = field.focus.is_focused(window);
        let focus = field.focus.clone();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_sm().text_color(rgb(0x555555)).child(field.label))
            .child(
                div()
                    .id(("field", index))
                    .track_focus(&field.focus)
                    .on_click(cx.listener(move |_, _, window, _| window.focus(&focus)))
                    .h_9()
                    .px_2()
                    .flex()
                    .items_center()
                    .border_1()
                    .rounded_md()
                    .border_color(if focused { rgb(0x2f6fde) } else { rgb(0xbbbbbb) })
                    .bg(rgb(0xffffff))
                    .child(format!("{}{}", field.value, if focused { "|" } else { "" })),
            )
    }
}

fn button(id: &'static str, label: &'static str, enabled: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h_9()
        .px_4()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .bg(if enabled { rgb(0x2f6fde) } else { rgb(0x9fb6e0) })
        .text_color(rgb(0xffffff))
        .when(enabled, |b| b.cursor_pointer())
        .child(label)
}

/// The machine's name, which gasho-web lists the device by until it is renamed.
fn default_name() -> String {
    ["COMPUTERNAME", "HOSTNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.trim().is_empty()))
        .unwrap_or_else(|| "Gasho GPUI".into())
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A screen change can hide the focused field, leaving the keys with nowhere to go.
        let visible = self.visible_fields();
        if !visible.iter().any(|&i| self.fields[i].focus.is_focused(window))
            && let Some(&first) = visible.first()
        {
            window.focus(&self.fields[first].focus);
        }
        let idle = self.task.is_none();
        let body = div().w(px(420.)).flex().flex_col().gap_3();
        let body = match &self.screen {
            Screen::Connecting => body.child("gasho-hub に接続しています…"),
            Screen::Connected(connected) => body
                .child(div().text_xl().child("接続済み"))
                .child(format!("サーバー: {}", connected.server))
                .child(format!("端末名: {}", connected.me.name))
                .child(button("logout", "ログアウト", idle).on_click(cx.listener(|this, _, _, cx| this.logout(cx)))),
            Screen::Retry => body
                .child(div().text_xl().child("gasho-hub に接続できません"))
                .child(self.render_field(URL, window, cx))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(button("retry", "再接続", idle).on_click(cx.listener(|this, _, _, cx| this.retry(cx))))
                        .child(
                            button("to-pair", "ペアリングし直す", idle).on_click(cx.listener(|this, _, _, cx| {
                                if this.task.is_some() {
                                    return;
                                }
                                this.message = None;
                                this.screen = Screen::Pair;
                                cx.notify();
                            })),
                        ),
                ),
            Screen::Pair => body
                .child(div().text_xl().child("gasho-hub とペアリング"))
                .child(self.render_field(URL, window, cx))
                .child(self.render_field(NAME, window, cx))
                .child(self.render_field(CODE, window, cx))
                .child(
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
        };
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0xf4f4f4))
            .text_color(rgb(0x222222))
            .on_key_down(cx.listener(Self::key_down))
            .child(body.when_some(self.message.clone(), |b, message| {
                b.child(div().text_color(rgb(0xc0392b)).child(message))
            }))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Root::new(window, cx)),
        )
        .expect("open the window");
        cx.activate(true);
    });
}
