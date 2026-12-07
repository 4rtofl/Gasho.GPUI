use std::path::{Path, PathBuf};

use gasho_gpui::config;
use gasho_gpui::hub::{self, Error};
use gasho_gpui::session::{self, Connected};
use gasho_gpui::state::{
    ClientToHub, CommandResult, HubToClient, MachineInfo, Machines, PermissionDecision, PermissionRequestInfo,
    SessionInfo, SessionStatus, Transcript, TranscriptBlock, TranscriptEntry, TranscriptRole, display_name,
};
use gasho_gpui::ws;
use gpui::{
    AnyElement, App, Application, Bounds, Context, ElementId, FocusHandle, KeyDownEvent, Rgba, ScrollHandle,
    SharedString, Task, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

/// gasho-hub's own port on this machine: what a person running everything on one machine pairs with.
const DEFAULT_SERVER: &str = "http://localhost:7742";

/// How many transcript entries to ask for at a time.
const PAGE: u64 = 50;

enum Screen {
    /// Checking the saved token at startup.
    Connecting,
    /// The saved token could not be checked for a reason other than 401: try again, perhaps at another URL.
    Retry,
    Pair,
    Connected(Box<Live>),
}

/// The connected screen: the machines `/ws/client` tells of, while it is open.
struct Live {
    connected: Connected,
    link: Link,
    machines: Machines,
    /// The connection and the task that takes its events to the screen. Dropping them stops both, and no event of the
    /// connection reaches the screen after.
    ws: Option<(ws::Client, Task<()>)>,
    /// The session open on the screen; the list when none is.
    detail: Option<Detail>,
}

/// The screen of one session: its transcript, its permission requests, and the input to send it.
struct Detail {
    transcript: Transcript,
    /// The `transcript.get` not answered yet.
    loading: Option<Loading>,
    /// The `requestId` and the text of the `session.input` not answered yet.
    sending: Option<(String, String)>,
    /// The permission requests answered and not acknowledged yet, by `permissionId`, with the `requestId`.
    answering: Vec<(String, String)>,
    /// What became of the last input or answer.
    notice: Option<SharedString>,
    error: Option<SharedString>,
    scroll: ScrollHandle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Loading {
    Last,
    Older,
}

impl Detail {
    /// Forgets what is waiting for an answer the lost connection will not bring, saying so when there was any.
    fn connection_lost(&mut self) {
        let waited = self.loading.is_some() || self.sending.is_some() || !self.answering.is_empty();
        self.loading = None;
        self.sending = None;
        self.answering.clear();
        if waited {
            self.notice = None;
            self.error =
                Some("接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください".into());
        }
    }
}

impl Live {
    /// The open session as `machines` has it now: `None` once it is gone (or with no session open).
    fn open_session(&self) -> Option<(&MachineInfo, &SessionInfo)> {
        let detail = self.detail.as_ref()?;
        self.machines
            .session(&detail.transcript.machine, &detail.transcript.session_id)
    }

    fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        match &self.ws {
            Some((client, _)) => client.send(message),
            None => Err(Error::Other("gasho-hub に接続していません".into())),
        }
    }

    /// Asks for the last entries of the open transcript, or for those before the ones shown.
    fn load(&mut self, which: Loading) {
        let Some(detail) = &self.detail else {
            return;
        };
        if detail.loading.is_some() {
            return;
        }
        let transcript = &detail.transcript;
        let before = match which {
            Loading::Last => None,
            Loading::Older if transcript.loaded && transcript.start > 0 => Some(transcript.start),
            Loading::Older => return,
        };
        let message = ClientToHub::TranscriptGet {
            machine: transcript.machine.clone(),
            session_id: transcript.session_id.clone(),
            before,
            limit: PAGE,
        };
        let sent = self.send(&message);
        if let Some(detail) = &mut self.detail {
            match sent {
                Ok(()) => detail.loading = Some(which),
                Err(e) => detail.error = Some(format!("トランスクリプトを読み込めませんでした: {e}").into()),
            }
        }
    }

    /// What a message changes on the open session's screen. `input` is the message field, emptied once its text went.
    fn message_for_detail(&mut self, message: HubToClient, input: &mut String) {
        if self.detail.is_none() {
            return;
        }
        if let HubToClient::Snapshot { .. } = message {
            // A new connection: the transcript may have grown meanwhile, and gasho-hub appends only once asked.
            if let Some(detail) = &mut self.detail {
                detail.loading = None;
            }
            self.load(Loading::Last);
            return;
        }
        let Some(detail) = &mut self.detail else {
            return;
        };
        match message {
            HubToClient::TranscriptPage {
                machine,
                session_id,
                entries,
                start,
                total,
                error,
            } => {
                // Asked for before the session was opened again: the page asked for since comes after it.
                let Some(loading) = detail.loading else {
                    return;
                };
                let older = loading == Loading::Older;
                let shown = detail.transcript.entries.len();
                if !detail
                    .transcript
                    .apply_page(&machine, &session_id, &entries, start, total, error.as_deref(), older)
                {
                    return;
                }
                detail.loading = None;
                if let Some(error) = error {
                    detail.error = Some(format!("トランスクリプトを読み込めませんでした: {error}").into());
                } else if older {
                    // Keeps the entry that was first in view where it was, below those that came.
                    let added = detail.transcript.entries.len() - shown;
                    detail.scroll.scroll_to_top_of_item(added + 1);
                } else {
                    detail.scroll.scroll_to_bottom();
                }
            }
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            } => {
                let scroll = &detail.scroll;
                let at_bottom = scroll.offset().y <= -scroll.max_offset().height + px(24.);
                if detail.transcript.apply_append(&machine, &session_id, &entries) && at_bottom {
                    detail.scroll.scroll_to_bottom();
                }
            }
            HubToClient::CommandResult { request_id, result, .. } => {
                if let Some((_, text)) = detail.sending.take_if(|(r, _)| *r == request_id) {
                    // Unless another message was written in it meanwhile.
                    if result.ok && input.trim() == text {
                        input.clear();
                    }
                    detail.result(&result, "送信しました（セッションの手が空いたら渡します）");
                } else if let Some(at) = detail.answering.iter().position(|(_, r)| *r == request_id) {
                    detail.answering.remove(at);
                    detail.result(&result, "");
                }
            }
            _ => {}
        }
    }
}

impl Detail {
    fn result(&mut self, result: &CommandResult, queued: &'static str) {
        self.notice = None;
        self.error = None;
        if !result.ok {
            let error = result.error.as_deref().unwrap_or("理由は不明です");
            self.error = Some(format!("gasho-hub が受け付けませんでした: {error}").into());
        } else if result.queued && !queued.is_empty() {
            self.notice = Some(queued.into());
        }
    }
}

enum Link {
    Connecting,
    Online,
    Reconnecting(String),
    Stopped,
}

struct Field {
    label: &'static str,
    value: String,
    focus: FocusHandle,
}

const URL: usize = 0;
const NAME: usize = 1;
const CODE: usize = 2;
const INPUT: usize = 3;

struct Root {
    agent: ureq::Agent,
    path: Result<PathBuf, String>,
    screen: Screen,
    fields: [Field; 4],
    message: Option<SharedString>,
    /// The request in flight: while there is one, the buttons and Enter do nothing.
    task: Option<Task<()>>,
    /// For the next `requestId` sent on `/ws/client`.
    next_request: u64,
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
            field("メッセージ", String::new()),
        ];
        window.focus(&fields[CODE].focus);
        let mut root = Self {
            agent: hub::agent(),
            path,
            screen: Screen::Connecting,
            fields,
            message: None,
            task: None,
            next_request: 0,
        };
        root.connect(cx);
        root
    }

    /// Runs `work` off the window's thread, then `done` with its result.
    fn run<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&ureq::Agent, &Path) -> Result<T, Error> + Send + 'static,
        done: impl FnOnce(&mut Self, Result<T, Error>, &mut Context<Self>) + 'static,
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
                done(this, result, cx);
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

    fn connect_done(&mut self, result: Result<Option<Connected>, Error>, cx: &mut Context<Self>) {
        match result {
            Ok(Some(connected)) => self.connected(connected, cx),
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
        let [url, name, code, _] = self.fields.each_ref().map(|f| f.value.trim().to_owned());
        if code.is_empty() {
            self.message = Some("登録コードを入力してください".into());
            cx.notify();
            return;
        }
        self.message = None;
        self.run(
            cx,
            move |agent, path| session::pair(agent, path, &url, &name, &code),
            |this, result, cx| match result {
                Ok(connected) => {
                    this.fields[CODE].value.clear();
                    this.connected(connected, cx);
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
        // The connection is closed before the token is revoked, off the window's thread: else gasho-hub could take
        // the logout first and cut the connection with 4401.
        let mut client = None;
        if let Screen::Connected(live) = &mut self.screen {
            client = live.ws.take().map(|(client, _events)| client);
            live.link = Link::Stopped;
        }
        let logout = move |agent: &ureq::Agent, path: &Path| {
            if let Some(client) = client {
                client.join();
            }
            session::logout(agent, path)
        };
        self.run(cx, logout, |this, result, cx| match result {
            Ok(()) => this.screen = Screen::Pair,
            Err(e) => {
                this.message = Some(format!("ログアウトできませんでした: {e}").into());
                this.open_ws(cx);
            }
        });
    }

    fn connected(&mut self, connected: Connected, cx: &mut Context<Self>) {
        self.fields[URL].value = connected.server.clone();
        self.message = None;
        self.screen = Screen::Connected(Box::new(Live {
            connected,
            link: Link::Stopped,
            machines: Machines::default(),
            ws: None,
            detail: None,
        }));
        self.open_ws(cx);
    }

    /// Opens `/ws/client` for the connected screen, its events taken to [`Self::ws_event`].
    fn open_ws(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (tx, rx) = async_channel::unbounded();
        let client = ws::Client::start(
            &live.connected.server,
            &live.connected.device,
            ws::Options::default(),
            move |event| {
                tx.send_blocking(event).ok();
            },
        );
        let client = match client {
            Ok(client) => client,
            Err(e) => {
                live.link = Link::Reconnecting(e.to_string());
                return;
            }
        };
        let task = cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                if this.update(cx, |this, cx| this.ws_event(event, cx)).is_err() {
                    return;
                }
            }
        });
        live.link = Link::Connecting;
        live.ws = Some((client, task));
    }

    fn ws_event(&mut self, event: ws::Event, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        match event {
            ws::Event::Connecting => live.link = Link::Connecting,
            ws::Event::Connected => {
                live.link = Link::Online;
                if let Some(detail) = &mut live.detail {
                    detail.connection_lost();
                }
            }
            ws::Event::Reconnecting { error } => {
                live.link = Link::Reconnecting(error);
                if let Some(detail) = &mut live.detail {
                    detail.connection_lost();
                }
            }
            ws::Event::Message(message) => {
                live.machines.apply(&message);
                live.message_for_detail(message, &mut self.fields[INPUT].value);
            }
            ws::Event::Unauthorized => {
                self.message = Some(Error::Unauthorized.to_string().into());
                self.screen = Screen::Pair;
            }
        }
        cx.notify();
    }

    /// The fields the screen shows, in Tab order.
    fn visible_fields(&self) -> &'static [usize] {
        match &self.screen {
            Screen::Pair => &[URL, NAME, CODE],
            Screen::Retry => &[URL],
            Screen::Connected(live) if live.open_session().is_some_and(|(_, s)| s.managed) => &[INPUT],
            Screen::Connecting | Screen::Connected(_) => &[],
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        match self.screen {
            Screen::Pair => self.pair(cx),
            Screen::Retry => self.retry(cx),
            Screen::Connected(_) => self.send_input(cx),
            Screen::Connecting => {}
        }
    }

    fn request_id(&mut self) -> String {
        self.next_request += 1;
        format!("gpui-{}", self.next_request)
    }

    /// Opens the session's screen and asks for the last entries of its transcript.
    fn open_session(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        self.fields[INPUT].value.clear();
        live.detail = Some(Detail {
            transcript: Transcript::new(machine, session_id),
            loading: None,
            sending: None,
            answering: vec![],
            notice: None,
            error: None,
            scroll: ScrollHandle::new(),
        });
        live.load(Loading::Last);
        cx.notify();
    }

    fn close_session(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.detail = None;
        }
        cx.notify();
    }

    fn load_older(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.load(Loading::Older);
        }
        cx.notify();
    }

    fn send_input(&mut self, cx: &mut Context<Self>) {
        let text = self.fields[INPUT].value.trim().to_owned();
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (Some((_, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return;
        };
        if text.is_empty() || !session.managed || detail.sending.is_some() {
            return;
        }
        let message = ClientToHub::SessionInput {
            request_id: request_id.clone(),
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
            text: text.clone(),
        };
        let sent = live.send(&message);
        if let Some(detail) = &mut live.detail {
            detail.notice = None;
            match sent {
                Ok(()) => {
                    detail.sending = Some((request_id, text));
                    detail.error = None;
                }
                Err(e) => detail.error = Some(format!("送信できませんでした: {e}").into()),
            }
        }
        cx.notify();
    }

    fn answer(&mut self, permission_id: &str, decision: PermissionDecision, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        if detail.answering.iter().any(|(p, _)| p == permission_id) {
            return;
        }
        let message = ClientToHub::PermissionAnswer {
            request_id: request_id.clone(),
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
            permission_id: permission_id.to_owned(),
            decision,
        };
        let sent = live.send(&message);
        if let Some(detail) = &mut live.detail {
            detail.notice = None;
            match sent {
                Ok(()) => {
                    detail.answering.push((permission_id.to_owned(), request_id));
                    detail.error = None;
                }
                Err(e) => detail.error = Some(format!("応答を送れませんでした: {e}").into()),
            }
        }
        cx.notify();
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
        let multiline = visible[at] == INPUT;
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
                    let text = if multiline {
                        text.replace("\r\n", "\n").replace('\r', "\n")
                    } else {
                        text
                    };
                    value.extend(text.chars().filter(|&c| !c.is_control() || (multiline && c == '\n')));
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
                    .min_h_9()
                    .py_1()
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

fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool) -> gpui::Stateful<gpui::Div> {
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
        .child(label.into())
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
            Screen::Connected(live) => {
                let header = render_header(live, idle, cx);
                let body = match &live.detail {
                    Some(detail) => {
                        let input = self.render_field(INPUT, window, cx).into_any_element();
                        render_detail(live, detail, input, self.message.clone(), cx)
                    }
                    None => render_list(live, self.message.clone(), cx),
                };
                return div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .bg(rgb(0xf4f4f4))
                    .text_color(rgb(0x222222))
                    .on_key_down(cx.listener(Self::key_down))
                    .child(header)
                    .child(body)
                    .into_any_element();
            }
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
            .into_any_element()
    }
}

const RED: u32 = 0xc0392b;
const MUTED: u32 = 0x666666;
const ORANGE: u32 = 0xd35400;

fn link_state(link: &Link) -> (String, u32) {
    match link {
        Link::Connecting => ("接続中…".to_owned(), 0x8a6d00),
        Link::Online => ("オンライン".to_owned(), 0x1e8449),
        Link::Reconnecting(error) => (format!("再接続中（{error}）"), RED),
        Link::Stopped => ("切断".to_owned(), MUTED),
    }
}

/// The bar at the top: the server and the device on the list, the session on its screen.
fn render_header(live: &Live, idle: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let (link, link_color) = link_state(&live.link);
    let what = match &live.detail {
        None => div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().text_sm().child(format!("サーバー: {}", live.connected.server)))
            .child(div().text_sm().child(format!("端末名: {}", live.connected.me.name))),
        Some(detail) => {
            let open = live.open_session();
            let name = open.map_or_else(|| detail.transcript.session_id.clone(), |(_, s)| display_name(s));
            let machine = open.map_or_else(|| detail.transcript.machine.clone(), |(m, _)| m.name.clone());
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                .child(button("back", "← 一覧へ", true).on_click(cx.listener(|this, _, _, cx| this.close_session(cx))))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().min_w_0().truncate().child(name))
                                .when_some(open, |b, (_, session)| b.child(status_badge(session.status))),
                        )
                        .child(div().text_sm().text_color(rgb(MUTED)).truncate().child(match open {
                            Some((_, session)) => format!("{machine} ・ {}", session.cwd),
                            None => machine,
                        })),
                )
        }
    };
    div()
        .flex()
        .items_center()
        .gap_4()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(rgb(0xdddddd))
        .bg(rgb(0xffffff))
        .child(what)
        .child(div().text_sm().text_color(rgb(link_color)).child(link))
        .child(button("logout", "ログアウト", idle).on_click(cx.listener(|this, _, _, cx| this.logout(cx))))
}

fn render_list(live: &Live, message: Option<SharedString>, cx: &Context<Root>) -> AnyElement {
    let machines = &live.machines;
    div()
        .id("machines")
        .flex_1()
        .overflow_y_scroll()
        .p_4()
        .flex()
        .flex_col()
        .gap_4()
        .when_some(message, |b, message| b.child(div().text_color(rgb(RED)).child(message)))
        .when(machines.list.is_empty(), |b| {
            b.child(div().text_color(rgb(MUTED)).child(if machines.received {
                "gasho-hub に登録されたマシンはありません"
            } else {
                "マシンの一覧を待っています…"
            }))
        })
        .children(machines.list.iter().map(|m| render_machine(m, cx)))
        .into_any_element()
}

fn render_machine(machine: &MachineInfo, cx: &Context<Root>) -> impl IntoElement + use<> {
    let (state, color) = if machine.connected {
        ("オンライン", 0x1e8449)
    } else {
        ("オフライン", MUTED)
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(div().text_lg().child(machine.name.clone()))
                .child(badge(state, rgb(color)))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child(format!("セッション {} 件", machine.sessions.len())),
                ),
        )
        .when(machine.sessions.is_empty(), |b| {
            b.child(div().text_sm().text_color(rgb(MUTED)).child("セッションはありません"))
        })
        .children(machine.sessions.iter().map(|s| render_session(&machine.id, s, cx)))
}

fn status_badge(status: SessionStatus) -> impl IntoElement {
    let (label, color) = match status {
        SessionStatus::Waiting => ("確認待ち", rgb(ORANGE)),
        SessionStatus::Busy => ("実行中", rgb(0x2f6fde)),
        SessionStatus::Idle => ("待機", rgb(0x7f8c8d)),
        SessionStatus::Unknown => ("不明", rgb(0xaaaaaa)),
    };
    badge(label, color)
}

fn render_session(machine: &str, session: &SessionInfo, cx: &Context<Root>) -> impl IntoElement + use<> {
    let agent = match session.agent.as_deref() {
        None | Some("claude") => "Claude Code",
        Some("codex") => "Codex",
        Some(other) => other,
    };
    let folder = match &session.git_branch {
        Some(branch) => format!("{} ・ {branch}", session.cwd),
        None => session.cwd.clone(),
    };
    let id = SharedString::from(format!("session-{machine}-{}", session.session_id));
    let (machine, session_id) = (machine.to_owned(), session.session_id.clone());
    div()
        .id(id)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.open_session(&machine, &session_id, cx)))
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(if session.status == SessionStatus::Waiting {
            rgb(ORANGE)
        } else {
            rgb(0xdddddd)
        })
        .bg(rgb(0xffffff))
        .hover(|b| b.bg(rgb(0xf7f9fd)))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w_0().child(display_name(session)))
                .child(status_badge(session.status))
                .when_some(session.waiting_for.clone(), |b, waiting_for| {
                    b.child(div().text_sm().text_color(rgb(ORANGE)).child(waiting_for))
                }),
        )
        .child(div().text_sm().text_color(rgb(MUTED)).child(folder))
        .child(div().text_xs().text_color(rgb(MUTED)).child(agent.to_owned()))
}

/// The open session's screen below the header: its transcript, then its permission requests and the input.
fn render_detail(
    live: &Live,
    detail: &Detail,
    input: AnyElement,
    message: Option<SharedString>,
    cx: &Context<Root>,
) -> AnyElement {
    let open = live.open_session().map(|(_, session)| session);
    let transcript = &detail.transcript;
    let loading_older = detail.loading == Some(Loading::Older);
    // Always the first child, so that the entries keep their index for scrolling when it changes.
    let top = if !transcript.loaded {
        div()
            .text_sm()
            .text_color(rgb(MUTED))
            .child(if detail.loading.is_some() {
                "トランスクリプトを読み込んでいます…"
            } else {
                "トランスクリプトはまだありません"
            })
    } else if transcript.start > 0 {
        div().flex().justify_center().child(
            button(
                "older",
                if loading_older {
                    "読み込み中…"
                } else {
                    "過去の履歴を読み込む"
                },
                !loading_older,
            )
            .on_click(cx.listener(|this, _, _, cx| this.load_older(cx))),
        )
    } else if transcript.entries.is_empty() {
        div().text_sm().text_color(rgb(MUTED)).child("まだ何もありません")
    } else {
        div().text_xs().text_color(rgb(MUTED)).child("ここから始まります")
    };
    let entries = div()
        .id("transcript")
        .track_scroll(&detail.scroll)
        .flex_1()
        .overflow_y_scroll()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(top)
        .children(transcript.entries.iter().map(render_entry));
    let footer = div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .border_t_1()
        .border_color(rgb(0xdddddd))
        .bg(rgb(0xffffff))
        .when_some(message, |b, message| {
            b.child(div().text_sm().text_color(rgb(RED)).child(message))
        })
        .when_some(detail.error.clone(), |b, error| {
            b.child(div().text_sm().text_color(rgb(RED)).child(error))
        })
        .when_some(detail.notice.clone(), |b, notice| {
            b.child(div().text_sm().text_color(rgb(MUTED)).child(notice))
        });
    let footer = match open {
        None => footer.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(div().text_color(rgb(MUTED)).child("このセッションは終了しました"))
                .child(
                    button("gone-back", "一覧へ戻る", true)
                        .on_click(cx.listener(|this, _, _, cx| this.close_session(cx))),
                ),
        ),
        Some(session) => footer
            .children(
                session
                    .permission_requests
                    .iter()
                    .enumerate()
                    .map(|(i, request)| render_permission(i, request, detail, cx)),
            )
            .child(if session.managed {
                let sending = detail.sending.is_some();
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(input))
                    .child(
                        button("send", if sending { "送信中…" } else { "送信" }, !sending)
                            .on_click(cx.listener(|this, _, _, cx| this.send_input(cx))),
                    )
            } else {
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child("Gasho から起動したセッションではないため、入力を送信できません")
            }),
    };
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(entries)
        .child(footer)
        .into_any_element()
}

fn render_entry(entry: &TranscriptEntry) -> impl IntoElement {
    let (who, color, bg) = match entry.role {
        TranscriptRole::User => ("あなた", 0x2f6fde, 0xeef3fc),
        TranscriptRole::Assistant => ("Claude", 0x1e8449, 0xffffff),
        TranscriptRole::System => ("システム", 0x8a6d00, 0xfbf7e9),
        TranscriptRole::Unknown => ("不明", MUTED, 0xf0f0f0),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_md()
        .border_l_4()
        .border_color(rgb(color))
        .bg(rgb(bg))
        .child(div().text_xs().text_color(rgb(color)).child(who))
        .when(entry.interrupted, |b| {
            b.child(
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child("（ユーザーが中断しました）"),
            )
        })
        .children(entry.blocks.iter().filter_map(render_block))
}

fn render_block(block: &TranscriptBlock) -> Option<AnyElement> {
    let element = match block {
        TranscriptBlock::Text { text } => div().min_w_0().child(text.clone()),
        TranscriptBlock::ToolUse { name, summary, .. } => div()
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(0xdddddd))
            .bg(rgb(0xfafafa))
            .text_sm()
            .child(div().text_color(rgb(0x6c3483)).child(name.clone()))
            .when_some(summary.clone(), |b, summary| {
                b.child(div().min_w_0().text_color(rgb(MUTED)).child(clip(&summary, 300)))
            }),
        TranscriptBlock::ToolResult { content, is_error, .. } => div()
            .px_2()
            .py_1()
            .rounded_md()
            .text_xs()
            .text_color(rgb(if *is_error { RED } else { MUTED }))
            .bg(rgb(if *is_error { 0xfdecea } else { 0xf6f6f6 }))
            .child(clip(content, 1500)),
        TranscriptBlock::Image => div().text_sm().text_color(rgb(MUTED)).child("［画像］"),
        TranscriptBlock::Unrecognized => return None,
    };
    Some(element.into_any_element())
}

fn render_permission(
    index: usize,
    request: &PermissionRequestInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !detail.answering.iter().any(|(p, _)| *p == request.id);
    let answer = |id: &'static str, label: String, decision: PermissionDecision| {
        let permission = request.id.clone();
        button((id, index), label, idle)
            .on_click(cx.listener(move |this, _, _, cx| this.answer(&permission, decision, cx)))
    };
    // "allow" would leave the questions unanswered: this app cannot answer them yet.
    let asks = request.questions.is_some();
    let buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .when(asks, |b| {
            b.child(
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child("質問への回答は Web 画面（gasho-web）から行ってください"),
            )
        })
        .when(!asks, |b| {
            b.child(answer("allow", "許可".into(), PermissionDecision::Allow))
        })
        .when_some(request.always.as_ref().filter(|_| !asks), |b, always| {
            b.child(answer(
                "always",
                format!("常に許可（{}）", clip(always, 60)),
                PermissionDecision::Always,
            ))
        })
        .child(answer("deny", "拒否".into(), PermissionDecision::Deny));
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(ORANGE))
        .bg(rgb(0xfff8f2))
        .child(
            div()
                .flex()
                .gap_2()
                .child(div().text_color(rgb(ORANGE)).child("権限の確認"))
                .child(div().child(request.tool_name.clone()))
                .when_some(request.summary.clone(), |b, summary| {
                    b.child(div().min_w_0().text_color(rgb(MUTED)).child(clip(&summary, 200)))
                }),
        )
        .child(div().text_xs().text_color(rgb(MUTED)).child(clip(&request.input, 600)))
        .child(buttons)
}

/// `text` cut to at most `max` characters, marked where it was cut.
fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

fn badge(label: &'static str, color: Rgba) -> impl IntoElement {
    div()
        .px_2()
        .rounded_md()
        .text_xs()
        .text_color(rgb(0xffffff))
        .bg(color)
        .child(label)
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
