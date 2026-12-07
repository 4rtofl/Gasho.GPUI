//! The window: pairing with gasho-hub, then the machines and their sessions on the left and the open session on
//! the right.

mod auth;
mod detail;
mod input;
mod launcher;
mod sidebar;
mod theme;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gasho_gpui::config;
use gasho_gpui::hub::{self, Error};
use gasho_gpui::launch::{Launch, LaunchFlow, LaunchOutcome};
use gasho_gpui::question::QuestionDraft;
use gasho_gpui::session::{self, Connected};
use gasho_gpui::state::{
    ClientToHub, CommandResult, HubToClient, MachineInfo, Machines, PastConversation, PermissionDecision, PlanMode,
    QuestionAnswer, SentFileKind, SessionInfo, Transcript, TranscriptBlock, display_name,
};
use gasho_gpui::ws;
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, ScrollHandle, SharedString, Task, Window, div, prelude::*, px, rgb,
};

use input::{InputEvent, TextInput};
use theme::{CANVAS, TEXT};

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
    /// The session open on the right; none, and the right asks to pick one.
    detail: Option<Detail>,
    /// Starting or resuming a session on a machine, shown on the right in place of the session.
    launcher: Option<Launcher>,
    /// The `requestId` of the `session.remove` not answered yet, kept after its session is closed, for a failure that
    /// comes after the list no longer has the session.
    removing: Option<String>,
}

/// The right pane that starts a session on a machine, or opens one of its past conversations again.
struct Launcher {
    machine: String,
    flow: LaunchFlow,
    /// Whether `session.history` also reads the folders inside the one given.
    subfolders: bool,
    /// The `requestId` and the folder of the `session.history` not answered yet.
    reading: Option<(String, String)>,
    /// The last history read, with the folder it was read for.
    history: Option<(String, Vec<PastConversation>)>,
    /// The `requestId` of the `session.resume` not answered yet.
    resuming: Option<String>,
    notice: Option<SharedString>,
    error: Option<SharedString>,
}

impl Launcher {
    fn new(machine: &str) -> Self {
        Self {
            machine: machine.into(),
            flow: LaunchFlow::Idle,
            subfolders: true,
            reading: None,
            history: None,
            resuming: None,
            notice: None,
            error: None,
        }
    }

    /// Whether a launch or a resume waits for its answer: either would close the launcher on the other's result.
    fn busy(&self) -> bool {
        self.flow.is_sending() || self.resuming.is_some()
    }

    fn connection_lost(&mut self) {
        let waited = self.flow.connection_lost() | self.reading.take().is_some() | self.resuming.take().is_some();
        if waited {
            self.notice = None;
            self.error =
                Some("接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください".into());
        }
    }

    /// What a `command.result` changes here: the session to open once one was started or resumed, with the result's
    /// warning.
    fn result(&mut self, request_id: &str, result: &CommandResult) -> Option<(String, String, Option<String>)> {
        let warning = result.warning.clone();
        if let Some(outcome) = self.flow.result(request_id, result) {
            self.notice = None;
            self.error = None;
            match outcome {
                LaunchOutcome::Started {
                    machine,
                    session_id: Some(session_id),
                } => return Some((machine, session_id, warning)),
                LaunchOutcome::Started { session_id: None, .. } => {
                    self.notice = Some(with_warning("起動しました", &warning))
                }
                LaunchOutcome::NeedsTrust => {}
                LaunchOutcome::Failed(error) => self.error = Some(format!("起動できませんでした: {error}").into()),
            }
        } else if let Some((_, cwd)) = self.reading.take_if(|(r, _)| r == request_id) {
            self.notice = None;
            self.error = None;
            if result.ok {
                self.history = Some((cwd, result.history.clone().unwrap_or_default()));
            } else {
                self.error = Some(failed("履歴を読めませんでした", result));
            }
        } else if self.resuming.take_if(|r| r == request_id).is_some() {
            self.notice = None;
            self.error = None;
            if !result.ok {
                self.error = Some(failed("再開できませんでした", result));
            } else if let Some(session_id) = &result.session_id {
                return Some((self.machine.clone(), session_id.clone(), warning));
            } else {
                self.notice = Some(with_warning("再開しました", &warning));
            }
        }
        None
    }
}

/// The answers being written to a permission request that asks questions or a plan: one field per question, or the
/// feedback to send a plan back with.
struct PermissionForm {
    permission_id: String,
    draft: QuestionDraft,
    fields: Vec<Entity<TextInput>>,
}

/// The paths of the images a SendUserFile call sent to be shown, not offered as files.
fn shown_images(block: &TranscriptBlock) -> impl Iterator<Item = &str> {
    let files = match block {
        TranscriptBlock::ToolUse { sent: Some(sent), .. } if !sent.attach => sent.files.as_slice(),
        _ => &[],
    };
    files
        .iter()
        .filter(|f| f.kind == SentFileKind::Image)
        .map(|f| f.path.as_str())
}

fn with_warning(done: &str, warning: &Option<String>) -> SharedString {
    match warning {
        Some(warning) => format!("{done}（{warning}）").into(),
        None => done.to_owned().into(),
    }
}

fn failed(what: &str, result: &CommandResult) -> SharedString {
    format!("{what}: {}", result.error.as_deref().unwrap_or("理由は不明です")).into()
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
    /// The forms of the permission requests that ask questions or a plan, kept in step with the session's.
    forms: Vec<PermissionForm>,
    /// The `requestId` of the `session.interrupt` not answered yet.
    interrupting: Option<String>,
    /// Whether the name is being edited, in the header.
    editing_name: bool,
    /// The `requestId` of the `session.rename` not answered yet.
    renaming: Option<String>,
    /// Whether the header asks to confirm the removal.
    confirm_remove: bool,
    /// The `requestId` of the `session.remove` not answered yet.
    removing: Option<String>,
    /// Opened as soon as it was started, before gasho-hub lists it: its transcript is asked for once it is listed.
    awaiting: bool,
    /// What became of the last input or answer.
    notice: Option<SharedString>,
    error: Option<SharedString>,
    scroll: ScrollHandle,
    /// The tool calls and results opened or closed by a click, by [`detail::fold_key`]: the others stay as they are
    /// first drawn (an error open, the rest closed).
    toggled: HashSet<String>,
    /// The images Claude sent in this session, by their path on the working server.
    media: HashMap<String, MediaEntry>,
}

/// An image Claude sent, read through gasho-hub's `/media/` once it is shown.
enum MediaEntry {
    /// Asked for, by the ask of this generation: an answer of another is dropped.
    Loading(u64),
    Loaded(Arc<gpui::RenderImage>),
    /// Read, in a type GPUI does not draw.
    Unsupported(String),
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Loading {
    Last,
    Older,
}

impl Detail {
    /// Forgets what is waiting for an answer the lost connection will not bring, saying so when there was any.
    fn connection_lost(&mut self) {
        let waited = self.loading.is_some()
            || self.sending.is_some()
            || !self.answering.is_empty()
            || self.interrupting.is_some()
            || self.renaming.is_some()
            || self.removing.is_some();
        self.loading = None;
        self.sending = None;
        self.answering.clear();
        self.interrupting = None;
        self.renaming = None;
        self.removing = None;
        if waited {
            self.notice = None;
            self.error =
                Some("接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください".into());
        }
    }

    fn result(&mut self, result: &CommandResult, queued: &'static str) {
        self.notice = None;
        self.error = None;
        if !result.ok {
            let error = result.error.as_deref().unwrap_or("理由は不明です");
            self.error = Some(format!("gasho-hub が受け付けませんでした: {error}").into());
        } else {
            let notices: Vec<&str> = [
                (result.queued && !queued.is_empty()).then_some(queued),
                result.warning.as_deref(),
            ]
            .into_iter()
            .flatten()
            .collect();
            if !notices.is_empty() {
                self.notice = Some(notices.join("。").into());
            }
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

    /// The images already read that new entries of `message` send again, perhaps changed under the same path.
    fn resent_images(&self, message: &HubToClient) -> Vec<String> {
        let (
            Some(detail),
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            },
        ) = (&self.detail, message)
        else {
            return vec![];
        };
        if !detail.transcript.is_for(machine, session_id) {
            return vec![];
        }
        let new = entries
            .iter()
            .filter(|e| e.uuid.is_empty() || !detail.transcript.entries.iter().any(|known| known.uuid == e.uuid));
        new.flat_map(|e| &e.blocks)
            .flat_map(shown_images)
            .filter(|path| detail.media.contains_key(*path))
            .map(str::to_owned)
            .collect()
    }

    fn connection_lost(&mut self) {
        self.removing = None;
        if let Some(detail) = &mut self.detail {
            detail.connection_lost();
        }
        if let Some(launcher) = &mut self.launcher {
            launcher.connection_lost();
        }
    }

    /// Follows the open session in the list: asks for its transcript once a session opened as soon as it was started
    /// is listed, and closes it once it is gone while its removal waits for an answer.
    fn follow_open_session(&mut self) {
        let listed = self.open_session().is_some();
        let Some(detail) = &mut self.detail else {
            return;
        };
        if listed && detail.awaiting {
            detail.awaiting = false;
            self.load(Loading::Last);
        } else if !listed && !detail.awaiting && detail.removing.is_some() {
            self.detail = None;
        }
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

    /// What a message changes on the open session's screen. Gives back the text of an input gasho-hub took, to be
    /// emptied from the message field unless another was written in it meanwhile.
    fn message_for_detail(&mut self, message: HubToClient) -> Option<String> {
        self.detail.as_ref()?;
        if let HubToClient::Snapshot { .. } = message {
            // A new connection: the transcript may have grown meanwhile, and gasho-hub appends only once asked.
            if let Some(detail) = &mut self.detail {
                detail.loading = None;
            }
            self.load(Loading::Last);
            return None;
        }
        let detail = self.detail.as_mut()?;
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
                let loading = detail.loading?;
                let older = loading == Loading::Older;
                let shown = detail.transcript.entries.len();
                if !detail
                    .transcript
                    .apply_page(&machine, &session_id, &entries, start, total, error.as_deref(), older)
                {
                    return None;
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
                let at_bottom = scroll.offset().y <= -scroll.max_offset().height + gpui::px(24.);
                if detail.transcript.apply_append(&machine, &session_id, &entries) && at_bottom {
                    detail.scroll.scroll_to_bottom();
                }
            }
            HubToClient::CommandResult { request_id, result, .. } => {
                if let Some((_, text)) = detail.sending.take_if(|(r, _)| *r == request_id) {
                    detail.result(&result, "送信しました（セッションの手が空いたら渡します）");
                    return result.ok.then_some(text);
                } else if let Some(at) = detail.answering.iter().position(|(_, r)| *r == request_id) {
                    detail.answering.remove(at);
                    detail.result(&result, "");
                } else if detail.interrupting.take_if(|r| *r == request_id).is_some() {
                    detail.result(&result, "");
                    if result.ok && detail.notice.is_none() {
                        detail.notice = Some("中断しました".into());
                    }
                } else if detail.renaming.take_if(|r| *r == request_id).is_some() {
                    detail.result(&result, "");
                    if result.ok {
                        detail.editing_name = false;
                    }
                } else if detail.removing.take_if(|r| *r == request_id).is_some() {
                    detail.result(&result, "");
                    if result.ok {
                        self.detail = None;
                    } else {
                        detail.confirm_remove = false;
                    }
                }
            }
            _ => {}
        }
        None
    }
}

enum Link {
    Connecting,
    Online,
    Reconnecting(String),
    Stopped,
}

const URL: usize = 0;
const NAME: usize = 1;
const CODE: usize = 2;
const INPUT: usize = 3;
const FOLDER: usize = 4;
const LAUNCH_NAME: usize = 5;
const RENAME: usize = 6;

pub struct Root {
    agent: ureq::Agent,
    path: Result<PathBuf, String>,
    screen: Screen,
    /// The fields, by [`URL`], [`NAME`], [`CODE`], [`INPUT`], [`FOLDER`], [`LAUNCH_NAME`] and [`RENAME`].
    inputs: [Entity<TextInput>; 7],
    message: Option<SharedString>,
    /// The request in flight: while there is one, the buttons and Enter do nothing.
    task: Option<Task<()>>,
    /// For the next `requestId` sent on `/ws/client`.
    next_request: u64,
    /// For the generation of the next image asked for.
    next_media: u64,
    /// The images read and drawn, until [`Self::release_images`] drops them.
    images: Vec<Arc<gpui::RenderImage>>,
}

impl Root {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = config::path().map_err(|e| e.to_string());
        let server = path.as_deref().ok().and_then(session::saved_server);
        let server = server.unwrap_or_else(|| DEFAULT_SERVER.into());
        let inputs = [
            cx.new(|cx| TextInput::new(false, &server, DEFAULT_SERVER, cx)),
            cx.new(|cx| TextInput::new(false, &default_name(), "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(true, "", "メッセージ（Enter で送信、Shift+Enter で改行）", cx)),
            cx.new(|cx| TextInput::new(false, "", "/home/me/project", cx)),
            cx.new(|cx| TextInput::new(false, "", "空なら Claude Code が名付けます", cx)),
            cx.new(|cx| TextInput::new(false, "", "新しい名前", cx)),
        ];
        for (index, input) in inputs.iter().enumerate() {
            cx.subscribe_in(input, window, move |this, _, event, window, cx| {
                this.input_event(index, event, window, cx)
            })
            .detach();
        }
        window.focus(&inputs[CODE].read(cx).focus_handle(cx));
        let mut root = Self {
            agent: hub::agent(),
            path,
            screen: Screen::Connecting,
            inputs,
            message: None,
            task: None,
            next_request: 0,
            next_media: 0,
            images: vec![],
        };
        root.connect(cx);
        root
    }

    fn value(&self, index: usize, cx: &App) -> String {
        self.inputs[index].read(cx).text().trim().to_owned()
    }

    fn set_value(&self, index: usize, text: &str, cx: &mut Context<Self>) {
        self.inputs[index].update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Whether the IME is converting in one of the fields: what it holds is not the text to send yet.
    fn composing(&self, fields: &[usize], cx: &App) -> bool {
        fields.iter().any(|&i| self.inputs[i].read(cx).is_composing())
    }

    fn focus(&self, index: usize, cx: &App) -> FocusHandle {
        self.inputs[index].read(cx).focus_handle(cx)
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
        if self.composing(&[URL], cx) {
            return;
        }
        let url = self.value(URL, cx);
        self.message = None;
        self.screen = Screen::Connecting;
        self.run(
            cx,
            move |agent, path| session::reconnect(agent, path, &url),
            Self::connect_done,
        );
    }

    fn back_to_pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.message = None;
        self.screen = Screen::Pair;
        cx.notify();
    }

    fn pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        if self.composing(&[URL, NAME, CODE], cx) {
            return;
        }
        let [url, name, code] = [URL, NAME, CODE].map(|i| self.value(i, cx));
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
                    this.set_value(CODE, "", cx);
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
        self.set_value(URL, &connected.server, cx);
        self.message = None;
        self.screen = Screen::Connected(Box::new(Live {
            connected,
            link: Link::Stopped,
            machines: Machines::default(),
            ws: None,
            detail: None,
            launcher: None,
            removing: None,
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
                live.connection_lost();
            }
            ws::Event::Reconnecting { error } => {
                live.link = Link::Reconnecting(error);
                live.connection_lost();
            }
            ws::Event::Message(message) => {
                live.machines.apply(&message);
                let open = match (&message, &mut live.launcher) {
                    (HubToClient::CommandResult { request_id, result, .. }, Some(launcher)) => {
                        launcher.result(request_id, result)
                    }
                    _ => None,
                };
                // A removal that failed once its session was closed: said here, as no detail is left to say it.
                let mut remove_failed = None;
                if let HubToClient::CommandResult { request_id, result, .. } = &message
                    && live.removing.take_if(|r| r == request_id).is_some()
                    && !result.ok
                    && live
                        .detail
                        .as_ref()
                        .is_none_or(|d| d.removing.as_ref() != Some(request_id))
                {
                    remove_failed = Some(failed("セッションを削除できませんでした", result));
                }
                let resent = live.resent_images(&message);
                let sent = live.message_for_detail(message);
                live.follow_open_session();
                if let Some(error) = remove_failed {
                    self.message = Some(error);
                }
                if let Some((machine, session_id, warning)) = open {
                    self.open_session(&machine, &session_id, cx);
                    if let (Some(warning), Some(detail)) = (warning, self.detail_mut()) {
                        detail.notice = Some(warning.into());
                    }
                }
                self.sync_forms(cx);
                if let Some(detail) = self.detail_mut() {
                    for path in resent {
                        detail.media.remove(&path);
                    }
                }
                self.fetch_media(cx);
                if let Some(sent) = sent {
                    self.inputs[INPUT].update(cx, |input, cx| {
                        // Unless another message was written in it meanwhile.
                        if input.text().trim() == sent {
                            input.set_text("", cx);
                        }
                    });
                }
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
            Screen::Connected(live) if live.launcher.is_some() => &[FOLDER, LAUNCH_NAME],
            Screen::Connected(live) if live.open_session().is_some_and(|(_, s)| s.managed) => match &live.detail {
                Some(detail) if detail.editing_name => &[RENAME, INPUT],
                _ => &[INPUT],
            },
            Screen::Connecting | Screen::Connected(_) => &[],
        }
    }

    /// The fields of the open session's permission forms, which Tab does not reach.
    fn form_fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        let detail = match &self.screen {
            Screen::Connected(live) if live.launcher.is_none() => live.detail.as_ref(),
            _ => None,
        };
        detail
            .into_iter()
            .flat_map(|d| d.forms.iter().flat_map(|f| f.fields.iter()))
    }

    fn input_event(&mut self, index: usize, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_fields();
        let Some(at) = visible.iter().position(|&i| i == index) else {
            return;
        };
        match event {
            InputEvent::Submit => self.submit(index, cx),
            InputEvent::Tab { back } => {
                let next = if *back {
                    (at + visible.len() - 1) % visible.len()
                } else {
                    (at + 1) % visible.len()
                };
                window.focus(&self.focus(visible[next], cx));
            }
        }
    }

    fn submit(&mut self, index: usize, cx: &mut Context<Self>) {
        match self.screen {
            Screen::Pair => self.pair(cx),
            Screen::Retry => self.retry(cx),
            Screen::Connected(_) => match index {
                FOLDER | LAUNCH_NAME => self.launch(cx),
                RENAME => self.save_rename(cx),
                _ => self.send_input(cx),
            },
            Screen::Connecting => {}
        }
    }

    fn request_id(&mut self) -> String {
        self.next_request += 1;
        format!("gpui-{}", self.next_request)
    }

    /// Opens the session on the right and asks for the last entries of its transcript.
    fn open_session(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Some(detail) = &live.detail
            && detail.transcript.machine == machine
            && detail.transcript.session_id == session_id
        {
            self.reload(cx);
            return;
        }
        let awaiting = live.machines.session(machine, session_id).is_none();
        live.launcher = None;
        live.detail = Some(Detail {
            transcript: Transcript::new(machine, session_id),
            loading: None,
            sending: None,
            answering: vec![],
            forms: vec![],
            interrupting: None,
            editing_name: false,
            renaming: None,
            confirm_remove: false,
            removing: None,
            awaiting,
            notice: None,
            error: None,
            scroll: ScrollHandle::new(),
            toggled: HashSet::new(),
            media: HashMap::new(),
        });
        if !awaiting {
            live.load(Loading::Last);
        }
        self.set_value(INPUT, "", cx);
        self.set_value(RENAME, "", cx);
        self.sync_forms(cx);
        cx.notify();
    }

    /// Asks again for the last entries of the open transcript when the first ask failed or brought an error.
    fn reload(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        if detail.loading.is_some() || (detail.transcript.loaded && detail.error.is_none()) {
            return;
        }
        detail.error = None;
        live.load(Loading::Last);
        cx.notify();
    }

    /// Opens a closed tool call or result, or closes an open one.
    fn toggle_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && !detail.toggled.remove(key)
        {
            detail.toggled.insert(key.to_owned());
        }
        cx.notify();
    }

    /// Reads the images of the open transcript not asked for yet, each once.
    fn fetch_media(&mut self, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let mut wanted = Vec::new();
        for block in detail.transcript.entries.iter().flat_map(|e| &e.blocks) {
            for path in shown_images(block) {
                if !detail.media.contains_key(path) && !wanted.iter().any(|w| w == path) {
                    wanted.push(path.to_owned());
                }
            }
        }
        for path in wanted {
            self.spawn_media(path, cx);
        }
    }

    /// Reads an image that could not be read again.
    fn retry_media(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if matches!(detail.media.get(path), Some(MediaEntry::Loading(_))) {
            return;
        }
        self.spawn_media(path.to_owned(), cx);
        cx.notify();
    }

    /// Asks for the image at `path` of the open session, marked as asked for first, so that the same path is asked for
    /// once. The answer is decoded off the window's thread, so that a broken image is said as one.
    fn spawn_media(&mut self, path: String, cx: &mut Context<Self>) {
        self.next_media += 1;
        let generation = self.next_media;
        let agent = self.agent.clone();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        detail.media.insert(path.clone(), MediaEntry::Loading(generation));
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
        let machine = detail.transcript.machine.clone();
        let session_id = detail.transcript.session_id.clone();
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let media = match hub::fetch_media(&agent, &server, &device, &machine, &session_id, &path) {
                Ok(media) => media,
                Err(e) => return (path, MediaEntry::Failed(e.to_string())),
            };
            let entry = match gpui::ImageFormat::from_mime_type(&media.mime) {
                None => MediaEntry::Unsupported(media.mime),
                Some(format) => match gpui::Image::from_bytes(format, media.bytes).to_image_data(svg_renderer) {
                    Ok(image) => MediaEntry::Loaded(image),
                    Err(e) => MediaEntry::Failed(format!("画像をデコードできませんでした: {e}")),
                },
            };
            (path, entry)
        });
        cx.spawn(async move |this, cx| {
            let (path, entry) = work.await;
            this.update(cx, |this, cx| this.media_done(&path, generation, entry, cx))
                .ok();
        })
        .detach();
    }

    /// Keeps what was read, unless it was asked for again since or for another session (whose ask has another
    /// generation). A 401 is said on the image, not by leaving the screen: the connection, which would hear it too, is
    /// what sends back to pairing. An image not kept was never drawn, and goes with its last `Arc`.
    fn media_done(&mut self, path: &str, generation: u64, entry: MediaEntry, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let Some(slot) = detail
            .media
            .get_mut(path)
            .filter(|e| matches!(e, MediaEntry::Loading(g) if *g == generation))
        else {
            return;
        };
        let loaded = match &entry {
            MediaEntry::Loaded(image) => Some(image.clone()),
            _ => None,
        };
        *slot = entry;
        // The image pushes what is below it down: the latest entries stay in view when they were.
        let scroll = &detail.scroll;
        if loaded.is_some() && scroll.offset().y <= -scroll.max_offset().height + px(24.) {
            scroll.scroll_to_bottom();
        }
        self.images.extend(loaded);
        cx.notify();
    }

    /// Frees, in every window, the images no longer held by the open session (closed, switched, logged out of, read
    /// again or sent again): GPUI keeps an image drawn from its own bytes until it is told to drop it.
    fn release_images(&mut self, cx: &mut Context<Self>) {
        let held: HashSet<*const gpui::RenderImage> = match &self.screen {
            Screen::Connected(live) => live
                .detail
                .iter()
                .flat_map(|d| d.media.values())
                .filter_map(|e| match e {
                    MediaEntry::Loaded(image) => Some(Arc::as_ptr(image)),
                    _ => None,
                })
                .collect(),
            _ => HashSet::new(),
        };
        let (kept, released): (Vec<_>, Vec<_>) = std::mem::take(&mut self.images)
            .into_iter()
            .partition(|image| held.contains(&Arc::as_ptr(image)));
        self.images = kept;
        for image in released {
            // Deferred, so that the window being updated now is among those it is dropped from.
            cx.defer(move |cx| cx.drop_image(image, None));
        }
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
        if self.composing(&[INPUT], cx) {
            return;
        }
        let text = self.value(INPUT, cx);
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
        self.answer_with(permission_id, decision, None, None, None, cx);
    }

    fn answer_with(
        &mut self,
        permission_id: &str,
        decision: PermissionDecision,
        answers: Option<Vec<QuestionAnswer>>,
        mode: Option<PlanMode>,
        message: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.form_composing(permission_id, cx) {
            return;
        }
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
            answers,
            mode,
            message,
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
        self.release_images(cx);
        // A screen change can hide the focused field, leaving the keys with nowhere to go.
        let visible = self.visible_fields();
        if !visible.iter().any(|&i| self.focus(i, cx).is_focused(window))
            && !self
                .form_fields()
                .any(|f| f.read(cx).focus_handle(cx).is_focused(window))
            && let Some(&first) = visible.first()
        {
            window.focus(&self.focus(first, cx));
        }
        // What the fields of the forms hold now, for whether their answers can be sent.
        if let Screen::Connected(live) = &mut self.screen
            && let Some(detail) = &mut live.detail
        {
            for form in &mut detail.forms {
                for (question, field) in form.fields.iter().enumerate() {
                    form.draft.set_text(question, field.read(cx).text());
                }
            }
        }
        let idle = self.task.is_none();
        let page = div().size_full().flex().bg(rgb(CANVAS)).text_color(rgb(TEXT)).text_sm();
        match &self.screen {
            Screen::Connected(live) => {
                let main = match (&live.launcher, &live.detail) {
                    (Some(launcher), _) => launcher::render(live, launcher, &self.inputs, cx).into_any_element(),
                    (None, Some(detail)) => detail::render(live, detail, &self.inputs, cx).into_any_element(),
                    (None, None) => detail::render_empty(live).into_any_element(),
                };
                // Below this, the full sidebar would leave the session too little room for its input.
                let narrow = window.viewport_size().width < px(880.);
                page.child(sidebar::render(live, idle, narrow, self.message.clone(), cx))
                    .child(main)
            }
            screen => page.child(auth::render(self, screen, idle, cx)),
        }
    }
}

/// Starting and resuming sessions, on the right in place of the open session.
impl Root {
    fn launcher_mut(&mut self) -> Option<&mut Launcher> {
        match &mut self.screen {
            Screen::Connected(live) => live.launcher.as_mut(),
            _ => None,
        }
    }

    fn open_launcher(&mut self, machine: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.detail = None;
        live.launcher = Some(Launcher::new(machine));
        self.set_value(FOLDER, "", cx);
        self.set_value(LAUNCH_NAME, "", cx);
        cx.notify();
    }

    fn close_launcher(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.launcher = None;
        }
        cx.notify();
    }

    fn pick_folder(&mut self, folder: &str, cx: &mut Context<Self>) {
        self.set_value(FOLDER, folder, cx);
        cx.notify();
    }

    /// Sends what `build` makes of a new `requestId` for the launcher: the `requestId`, once sent.
    fn send_for_launcher(
        &mut self,
        what: &str,
        build: impl FnOnce(&str, &Launcher) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let message = build(&request_id, live.launcher.as_ref()?);
        let sent = live.send(&message);
        let launcher = live.launcher.as_mut()?;
        launcher.notice = None;
        cx.notify();
        match sent {
            Ok(()) => {
                launcher.error = None;
                Some(request_id)
            }
            Err(e) => {
                launcher.error = Some(format!("{what}: {e}").into());
                None
            }
        }
    }

    /// The folder in its field, or `None` with the error said when there is none (or the IME is converting).
    fn launch_folder(&mut self, cx: &mut Context<Self>) -> Option<String> {
        if self.composing(&[FOLDER, LAUNCH_NAME], cx) {
            return None;
        }
        let cwd = self.value(FOLDER, cx);
        if cwd.is_empty() {
            let launcher = self.launcher_mut()?;
            launcher.error = Some("フォルダーを入力してください".into());
            cx.notify();
            return None;
        }
        Some(cwd)
    }

    fn launch(&mut self, cx: &mut Context<Self>) {
        if self
            .launcher_mut()
            .is_none_or(|l| l.flow != LaunchFlow::Idle || l.busy())
        {
            return;
        }
        let Some(cwd) = self.launch_folder(cx) else {
            return;
        };
        let name = Some(self.value(LAUNCH_NAME, cx)).filter(|n| !n.is_empty());
        let mut launch = None;
        let sent = self.send_for_launcher(
            "起動できませんでした",
            |request_id, launcher| {
                let made = Launch {
                    machine: launcher.machine.clone(),
                    cwd,
                    name,
                };
                let message = made.message(request_id, false);
                launch = Some(made);
                message
            },
            cx,
        );
        if let (Some(request_id), Some(launch), Some(launcher)) = (sent, launch, self.launcher_mut()) {
            launcher.flow.sent(launch, request_id, false);
        }
    }

    /// Launches again what asked whether to trust its folder, trusting it.
    fn trust_launch(&mut self, cx: &mut Context<Self>) {
        let Some(launch) = self
            .launcher_mut()
            .filter(|l| !l.busy())
            .and_then(|l| l.flow.to_trust().cloned())
        else {
            return;
        };
        let sent = self.send_for_launcher(
            "起動できませんでした",
            |request_id, _| launch.message(request_id, true),
            cx,
        );
        if let (Some(request_id), Some(launcher)) = (sent, self.launcher_mut()) {
            launcher.flow.sent(launch, request_id, true);
        }
    }

    fn cancel_trust(&mut self, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.flow.cancel();
        }
        cx.notify();
    }

    fn toggle_subfolders(&mut self, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.subfolders = !launcher.subfolders;
        }
        cx.notify();
    }

    fn read_history(&mut self, cx: &mut Context<Self>) {
        if self.launcher_mut().is_none_or(|l| l.reading.is_some()) {
            return;
        }
        let Some(cwd) = self.launch_folder(cx) else {
            return;
        };
        let folder = cwd.clone();
        let sent = self.send_for_launcher(
            "履歴を読めませんでした",
            |request_id, launcher| ClientToHub::SessionHistory {
                request_id: request_id.into(),
                machine: launcher.machine.clone(),
                cwd,
                subfolders: launcher.subfolders.then_some(true),
            },
            cx,
        );
        if let (Some(request_id), Some(launcher)) = (sent, self.launcher_mut()) {
            launcher.reading = Some((request_id, folder));
            // Not the folder asked for now: its conversations must not be resumed meanwhile, nor after a failure.
            launcher.history = None;
        }
    }

    fn resume(&mut self, session_id: &str, cx: &mut Context<Self>) {
        if self.launcher_mut().is_none_or(|l| l.busy()) {
            return;
        }
        let sent = self.send_for_launcher(
            "再開できませんでした",
            |request_id, launcher| ClientToHub::SessionResume {
                request_id: request_id.into(),
                machine: launcher.machine.clone(),
                session_id: session_id.into(),
            },
            cx,
        );
        if let (Some(request_id), Some(launcher)) = (sent, self.launcher_mut()) {
            launcher.resuming = Some(request_id);
        }
    }
}

/// What the header does to the open session, and the answers to questions and plans.
impl Root {
    fn detail_mut(&mut self) -> Option<&mut Detail> {
        match &mut self.screen {
            Screen::Connected(live) => live.detail.as_mut(),
            _ => None,
        }
    }

    /// Sends what `build` makes of a new `requestId`, the machine and the open session: the `requestId`, once sent.
    fn send_for_session(
        &mut self,
        what: &str,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let transcript = &live.detail.as_ref()?.transcript;
        let message = build(
            request_id.clone(),
            transcript.machine.clone(),
            transcript.session_id.clone(),
        );
        let sent = live.send(&message);
        let detail = live.detail.as_mut()?;
        detail.notice = None;
        cx.notify();
        match sent {
            Ok(()) => {
                detail.error = None;
                Some(request_id)
            }
            Err(e) => {
                detail.error = Some(format!("{what}: {e}").into());
                None
            }
        }
    }

    fn interrupt(&mut self, cx: &mut Context<Self>) {
        if self.detail_mut().is_none_or(|d| d.interrupting.is_some()) {
            return;
        }
        let sent = self.send_for_session(
            "中断できませんでした",
            |request_id, machine, session_id| ClientToHub::SessionInterrupt {
                request_id,
                machine,
                session_id,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.interrupting = Some(request_id);
        }
    }

    fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(name) = live.open_session().map(|(_, s)| display_name(s)) else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        detail.editing_name = true;
        detail.confirm_remove = false;
        self.set_value(RENAME, &name, cx);
        window.focus(&self.focus(RENAME, cx));
        cx.notify();
    }

    fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.editing_name = false;
        }
        cx.notify();
    }

    fn save_rename(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[RENAME], cx) {
            return;
        }
        let name = self.value(RENAME, cx);
        if name.is_empty()
            || self
                .detail_mut()
                .is_none_or(|d| !d.editing_name || d.renaming.is_some())
        {
            return;
        }
        let sent = self.send_for_session(
            "名前を変えられませんでした",
            |request_id, machine, session_id| ClientToHub::SessionRename {
                request_id,
                machine,
                session_id,
                name,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.renaming = Some(request_id);
        }
    }

    fn ask_remove(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.confirm_remove = true;
            detail.editing_name = false;
        }
        cx.notify();
    }

    fn cancel_remove(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.removing.is_none()
        {
            detail.confirm_remove = false;
        }
        cx.notify();
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        if self
            .detail_mut()
            .is_none_or(|d| !d.confirm_remove || d.removing.is_some())
        {
            return;
        }
        let sent = self.send_for_session(
            "削除できませんでした",
            |request_id, machine, session_id| ClientToHub::SessionRemove {
                request_id,
                machine,
                session_id,
            },
            cx,
        );
        if let (Some(request_id), Screen::Connected(live)) = (sent, &mut self.screen)
            && let Some(detail) = &mut live.detail
        {
            detail.removing = Some(request_id.clone());
            live.removing = Some(request_id);
        }
    }

    /// Keeps a form for each permission request of the open session that asks questions or a plan, and none for
    /// those gone.
    fn sync_forms(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let requests: Vec<_> = match live.open_session() {
            Some((_, session)) => session
                .permission_requests
                .iter()
                .filter(|r| r.questions.as_ref().is_some_and(|q| !q.is_empty()) || r.plan.is_some())
                .cloned()
                .collect(),
            None => vec![],
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        detail
            .forms
            .retain(|f| requests.iter().any(|r| r.id == f.permission_id));
        for request in requests {
            if detail.forms.iter().any(|f| f.permission_id == request.id) {
                continue;
            }
            let form = match &request.questions {
                Some(questions) if !questions.is_empty() => PermissionForm {
                    permission_id: request.id.clone(),
                    draft: QuestionDraft::new(questions),
                    fields: questions
                        .iter()
                        .map(|_| cx.new(|cx| TextInput::new(false, "", "その他・補足（任意）", cx)))
                        .collect(),
                },
                _ => PermissionForm {
                    permission_id: request.id.clone(),
                    draft: QuestionDraft::default(),
                    fields: vec![cx.new(|cx| TextInput::new(true, "", "差し戻す理由（任意）", cx))],
                },
            };
            detail.forms.push(form);
        }
    }

    fn form(&self, permission_id: &str) -> Option<&PermissionForm> {
        match &self.screen {
            Screen::Connected(live) => live
                .detail
                .as_ref()?
                .forms
                .iter()
                .find(|f| f.permission_id == permission_id),
            _ => None,
        }
    }

    /// Whether the IME is converting in one of the form's fields.
    fn form_composing(&self, permission_id: &str, cx: &App) -> bool {
        self.form(permission_id)
            .is_some_and(|f| f.fields.iter().any(|field| field.read(cx).is_composing()))
    }

    fn toggle_option(&mut self, permission_id: &str, question: usize, option: usize, cx: &mut Context<Self>) {
        if let Some(form) = self
            .detail_mut()
            .and_then(|d| d.forms.iter_mut().find(|f| f.permission_id == permission_id))
        {
            form.draft.toggle(question, option);
        }
        cx.notify();
    }

    fn answer_questions(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let mut draft = form.draft.clone();
        for (question, field) in form.fields.iter().enumerate() {
            draft.set_text(question, field.read(cx).text());
        }
        if !draft.is_complete() {
            return;
        }
        self.answer_with(
            permission_id,
            PermissionDecision::Allow,
            Some(draft.answers()),
            None,
            None,
            cx,
        );
    }

    fn approve_plan(&mut self, permission_id: &str, mode: PlanMode, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        self.answer_with(permission_id, PermissionDecision::Allow, None, Some(mode), None, cx);
    }

    /// Sends the plan back with what was written, or declines it when nothing was.
    fn send_back_plan(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let message = form
            .fields
            .first()
            .map(|f| f.read(cx).text().trim().to_owned())
            .filter(|m| !m.is_empty());
        self.answer_with(permission_id, PermissionDecision::Deny, None, None, message, cx);
    }
}
