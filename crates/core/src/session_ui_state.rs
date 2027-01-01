// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screen of a session shows, and in which words, worked out from the state of the app and the time without
//! drawing it: `src/ui/` only draws it, in its colors and sizes. It is in three, as the parts of the screen are drawn
//! apart, each when what it shows changes: the header ([`HeaderUiState`]), the top of the conversation
//! ([`TranscriptTop`]) and the message box ([`MessageBoxUiState`]), with what is said over the box ([`said`],
//! [`hibernation_note`], [`permission_card`]). The words are in the language the screens are in (`i18n`).

use std::borrow::Cow;

use crate::attachment;
use crate::folders::daemon_at_least;
use crate::i18n;
use crate::state::{
    AgentAccount, AskedQuestion, BrowserAsk, CLAUDE, GitHubRepo, MachineInfo, PermissionRequestInfo, ScreenAsk,
    SessionInfo, SessionProfile, SessionRepo, SessionStatus, Transcript, WaitingInput, agent_name, agent_speaker,
    display_name, result_lost,
};
use crate::transcript_group::is_shell_input;
use crate::usage::relative_time_in;
use crate::worktree::{basename, shown_status};

// The state of the session.

/// A session's state as its dot shows it (gasho-web's `sessionDot`): not known while its working server is offline,
/// and working while Claude Code comes back from hibernation.
pub fn dot_status(machine: &MachineInfo, session: &SessionInfo) -> SessionStatus {
    if !machine.connected {
        SessionStatus::Unknown
    } else if session.hibernation.as_deref() == Some("resuming") {
        SessionStatus::Busy
    } else {
        shown_status(session)
    }
}

/// Whether the state of the session is said over its conversation (gasho-web's `SessionState`): not while it waits for
/// an answer, which the panel over the message box, its tab, the sidebar and its activity say, nor while its working
/// server is offline, which the conversation says (4rtofl/Gasho.Epic#1751).
pub fn shows_status(machine: &MachineInfo, session: &SessionInfo) -> bool {
    machine.connected && shown_status(session) != SessionStatus::Waiting
}

// The header.

/// What the header is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct HeaderInput<'a> {
    /// The ids the screen was opened with, said while the session is in no list.
    pub machine_id: &'a str,
    pub session_id: &'a str,
    pub open: Option<(&'a MachineInfo, &'a SessionInfo)>,
    /// In ms since the epoch.
    pub now: f64,
    /// Of the local time, in seconds east of UTC.
    pub offset: i64,
}

/// What the header shows.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderUiState<'a> {
    pub name: String,
    /// The working server, and the session's folder on it.
    pub place: String,
    /// None while the session is in no list.
    pub meta: Option<HeaderMeta<'a>>,
}

/// What the session is in, under its name.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderMeta<'a> {
    pub repo: HeaderRepo<'a>,
    /// None as well where there are several repositories, each with its own.
    pub branch: Option<HeaderBranch<'a>>,
    /// The files of its folder can be opened: gasho-daemon 0.11 reads and writes them.
    pub files: bool,
    pub last_activity: Option<String>,
    pub cost: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HeaderRepo<'a> {
    /// Those of a folder of several, to pick from.
    Several(&'a [SessionRepo]),
    /// The session's own, or the only one of its folder, shown as if the session worked in it.
    One {
        name: String,
        /// Where it is on GitHub.
        url: Option<&'a str>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderBranch<'a> {
    pub name: &'a str,
    /// The repository whose graph shows it, in the session's folder: none for the session's own.
    pub repo: Option<&'a str>,
    /// Where its repository is on GitHub.
    pub repo_url: Option<&'a str>,
}

impl<'a> HeaderUiState<'a> {
    pub fn new(input: &HeaderInput<'a>) -> Self {
        let Some((machine, session)) = input.open else {
            return Self {
                name: input.session_id.to_owned(),
                place: input.machine_id.to_owned(),
                meta: None,
            };
        };
        Self {
            name: display_name(session),
            place: i18n::in_a_row([&machine.name, &session.cwd]),
            meta: Some(HeaderMeta::new(machine, session, input.now, input.offset)),
        }
    }
}

impl<'a> HeaderMeta<'a> {
    fn new(machine: &MachineInfo, session: &'a SessionInfo, now: f64, offset: i64) -> Self {
        let (repo, branch) = match session.repos.as_slice() {
            [] => (
                one_repo(session.github.as_ref(), basename(&session.cwd)),
                // `branchLabel`: Claude Code records "HEAD" outside git repositories.
                (session.git_branch.as_deref())
                    .filter(|branch| *branch != "HEAD" || session.github.is_some())
                    .map(|name| HeaderBranch {
                        name,
                        repo: None,
                        repo_url: repo_url(session.github.as_ref()),
                    }),
            ),
            [only] => (
                one_repo(only.github.as_ref(), &only.path),
                only.branch.as_deref().map(|name| HeaderBranch {
                    name,
                    repo: Some(&only.path),
                    repo_url: repo_url(only.github.as_ref()),
                }),
            ),
            several => (HeaderRepo::Several(several), None),
        };
        Self {
            repo,
            branch,
            files: daemon_at_least(machine.daemon_version.as_deref(), 0, 11),
            last_activity: session
                .last_activity_at
                .map(|at| i18n::text_with("tabs-last-active", [("ago", relative_time_in(at, now, offset).into())])),
            cost: session.cost_usd.map(i18n::cost_label),
        }
    }
}

/// A repository named as on GitHub, or by its `folder`.
fn one_repo<'a>(github: Option<&'a GitHubRepo>, folder: &str) -> HeaderRepo<'a> {
    HeaderRepo::One {
        name: github.map_or_else(|| folder.to_owned(), |g| format!("{}/{}", g.owner, g.name)),
        url: repo_url(github),
    }
}

fn repo_url(github: Option<&GitHubRepo>) -> Option<&str> {
    github.map(|g| g.url.as_str()).filter(|url| !url.is_empty())
}

/// What the account a session runs with is, for the pointer over its name in the header.
pub fn account_title(account: &AgentAccount) -> Cow<'static, str> {
    match &account.api {
        Some(api) => i18n::text_with("tabs-session-api", [("model", api.model.as_str().into())]).into(),
        None => i18n::text("tabs-session-account"),
    }
}

// The conversation.

/// The page of the conversation being read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loading {
    Last,
    Older,
}

/// What the top of the conversation is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct TranscriptInput<'a> {
    pub transcript: &'a Transcript,
    /// The page not answered yet.
    pub loading: Option<Loading>,
    /// Why an older page could not be read.
    pub older_error: Option<&'a str>,
    /// Why the latest page could not be read.
    pub error: Option<&'a str>,
    pub online: bool,
    /// An input sent is shown, not in the transcript yet.
    pub pending: bool,
}

/// What is over the entries of the conversation, or in their place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranscriptTop {
    /// A row of the same height whatever it says, so that what is on screen does not move when it changes.
    Row(TopRow),
    InPlace(InPlace),
    Nothing,
}

/// The row over the entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopRow {
    Failed {
        said: String,
        /// The older page can be asked for again.
        again: bool,
    },
    /// An older page is being read.
    Reading,
    /// There are older entries, not being read.
    Blank,
}

/// What the conversation says in place of its entries, when it has none to show (gasho-web's `Transcript`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InPlace {
    /// Why the latest page could not be read, with a button to ask for it again.
    Failed(String),
    Note(Cow<'static, str>),
    /// Not asked for while the working server is offline, which the note over the message box says ([`offline_said`]):
    /// it is read once that connects.
    Offline,
}

impl TranscriptTop {
    pub fn new(input: &TranscriptInput<'_>) -> Self {
        let older = input.transcript.start > 0;
        if let Some(said) = failed_message(input) {
            Self::Row(TopRow::Failed { said, again: older })
        } else if older {
            Self::Row(if input.loading == Some(Loading::Older) {
                TopRow::Reading
            } else {
                TopRow::Blank
            })
        } else {
            in_place_of_entries(input).map_or(Self::Nothing, Self::InPlace)
        }
    }
}

fn not_read(error: &str) -> String {
    i18n::text_with("conversation-not-loaded", [("error", error.into())])
}

/// Why the conversation could not be read, while entries are on screen: an older page, or the conversation read again.
pub fn failed_message(input: &TranscriptInput<'_>) -> Option<String> {
    (input.older_error.or(input.error))
        .filter(|_| !input.transcript.entries.is_empty())
        .map(not_read)
}

/// What the conversation says in place of its entries: none while it has some, or while an input sent is shown.
pub fn in_place_of_entries(input: &TranscriptInput<'_>) -> Option<InPlace> {
    let loaded = input.transcript.loaded;
    let none = input.transcript.entries.is_empty();
    if let Some(error) = input.error.filter(|_| none) {
        return Some(InPlace::Failed(not_read(error)));
    }
    if !loaded && input.loading.is_none() && !input.online {
        return Some(InPlace::Offline);
    }
    if !loaded || (input.loading.is_some() && none) {
        Some(InPlace::Note(i18n::text("common-loading")))
    } else if none && !input.pending {
        Some(InPlace::Note(i18n::text("conversation-empty")))
    } else {
        None
    }
}

/// What the conversation says of its working server, `name`, being offline.
pub fn offline_said(name: &str) -> String {
    i18n::text_with("conversation-offline", [("server", name.into())])
}

// The inputs sent.

/// How far an input sent has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingState {
    Sending,
    /// gasho-hub took it, to send once the session is idle.
    Queued,
    Sent,
}

impl PendingState {
    /// How far an input has got, under it in the conversation (gasho-web's `PendingView`). `while_working`: it was typed
    /// into the session while it worked. `shell`: it is a command of Claude Code's shell mode.
    pub fn said(self, while_working: bool, shell: bool) -> Cow<'static, str> {
        i18n::text(match (self, shell) {
            (Self::Queued, true) => "conversation-pending-command",
            (Self::Sent, true) => "conversation-pending-running",
            (Self::Queued, false) => "conversation-pending-message",
            (_, false) if while_working => "conversation-pending-step",
            _ => "common-sending",
        })
    }
}

/// An input sent from here and not in the transcript yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingInput<'a> {
    pub text: &'a str,
    /// The names of the files sent with it.
    pub files: &'a [String],
    pub state: PendingState,
    /// Typed into the session while it worked.
    pub while_working: bool,
    /// It begins a turn, which the pages show as the newest page until it comes.
    pub page: bool,
}

/// An input sent that has not reached the agent yet, in the list at the top of the pages' message box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingRow {
    pub text: String,
    pub note: String,
    /// Typed into the work going on already: it cannot be taken back.
    pub uncancellable: bool,
    /// What `session.cancelInput` takes: one waiting on the working server.
    pub id: Option<String>,
}

/// Whether `session` waits for an answer, from Gasho or not.
pub fn asking(session: &SessionInfo) -> bool {
    session.status == SessionStatus::Waiting || !session.permission_requests.is_empty()
}

/// The rows of what was sent and waits: the inputs sent from here that wait (those the working server does not list,
/// from a gasho-daemon that does not), then those `queued` lists, of the session of `agent`. `next_number`: the number
/// the next instruction of its own gets. `asking`: the session waits for an answer ([`asking`]).
pub fn waiting_rows<'a>(
    pending: impl IntoIterator<Item = PendingInput<'a>>,
    queued: Option<&[WaitingInput]>,
    agent: &str,
    next_number: usize,
    asking: bool,
) -> Vec<WaitingRow> {
    let shown = |text: &str, files: &[String]| {
        if text.is_empty() {
            i18n::listed(files)
        } else {
            text.to_owned()
        }
    };
    let mut rows: Vec<WaitingRow> = pending
        .into_iter()
        .filter_map(|p| {
            let (note, uncancellable) = match p.state {
                // One that begins a turn shows as its page meanwhile.
                PendingState::Sending if !p.page => ("composer-waiting-sending", false),
                PendingState::Queued if queued.is_none() => ("composer-waiting-until-done", false),
                PendingState::Sent if p.while_working => ("composer-waiting-for-step", true),
                _ => return None,
            };
            Some(WaitingRow {
                text: shown(p.text, p.files),
                note: i18n::text(note).into(),
                uncancellable,
                id: None,
            })
        })
        .collect();
    // One not typed as an instruction of its own: Claude Code's goes into the work going on once it can take it, after
    // the confirmation where one is asked; Antigravity's (sent while it comes back from hibernation or switches its
    // effort level) goes into the work the one before begins (gasho-web's `joins`).
    let joins = i18n::text(match (agent == CLAUDE, asking) {
        (true, true) => "composer-waiting-for-answer",
        (true, false) => "composer-waiting-until-step",
        (false, _) => "composer-waiting-to-join",
    });
    let mut number = next_number;
    for input in queued.unwrap_or_default() {
        let note = if input.next {
            number += 1;
            i18n::text_with("composer-waiting-until-done-turn", [("turn", i18n::plain(number - 1))])
        } else {
            joins.clone().into()
        };
        rows.push(WaitingRow {
            text: shown(&input.text, &input.files),
            note,
            uncancellable: false,
            id: Some(input.id.clone()),
        });
    }
    rows
}

/// What waits to be sent as an instruction of its own once the work is done (gasho-web's `queuedNext`).
pub fn queued_next(session: &SessionInfo) -> usize {
    session
        .queued_inputs
        .as_ref()
        .map_or(0, |queued| queued.iter().filter(|w| w.next).count())
}

// What is asked over the message box.

/// The card of a permission request.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PermissionCard<'a> {
    /// To be answered in the terminal, for this reason.
    Terminal(&'a str),
    Questions(&'a [AskedQuestion]),
    Plan(&'a str),
    /// A question of a session's screen tools, while the trial feature senju is enabled.
    Screen(&'a ScreenAsk),
    /// A question about the site a session's browser tool is to open, with the trial feature integrated-browser.
    Browser(&'a BrowserAsk),
    Permission,
}

/// The card `request` has. `screens`: the trial feature senju is enabled, and a question of a screen tool has a card of
/// its own; while it is not, it is shown as any other permission (gasho-web's `PermissionRequests`).
pub fn permission_card(request: &PermissionRequestInfo, screens: bool) -> PermissionCard<'_> {
    if let Some(reason) = request.unanswerable_reason() {
        PermissionCard::Terminal(reason)
    } else if let Some(questions) = request.questions.as_deref().filter(|questions| !questions.is_empty()) {
        PermissionCard::Questions(questions)
    } else if let Some(ask) = request.screen.as_ref().filter(|_| screens) {
        PermissionCard::Screen(ask)
    } else if let Some(ask) = (request.browser.as_ref()).filter(|_| crate::trial::INTEGRATED_BROWSER) {
        PermissionCard::Browser(ask)
    } else if let Some(plan) = request.plan.as_deref() {
        PermissionCard::Plan(plan)
    } else {
        PermissionCard::Permission
    }
}

/// What a card of questions by `agent` is headed with.
pub fn question_from(agent: &str) -> String {
    i18n::text_with("composer-question-from", [("agent", agent_speaker(agent).into())])
}

/// A permission's card's heading, by its tool (gasho-web's `PermissionCard`).
pub fn permission_heading(request: &PermissionRequestInfo, agent: &str) -> String {
    match request.tool_name.as_str() {
        "AskUserQuestion" => question_from(agent),
        "ExitPlanMode" => i18n::text("composer-plan-heading").into(),
        _ => i18n::text("composer-permission-heading").into(),
    }
}

/// A question to answer in the terminal's heading: what asks, a tool's name otherwise (gasho-web's
/// `TerminalAnswerCard`).
pub fn terminal_heading(request: &PermissionRequestInfo, agent: &str) -> String {
    if request.tool_name == "AskUserQuestion" || request.questions.is_some() {
        question_from(agent)
    } else {
        request.tool_name.clone()
    }
}

/// What a permission's 拒否 does, by the agent that asks.
pub fn deny_title(agent: &str) -> String {
    if agent == CLAUDE {
        i18n::text("composer-permission-deny-claude").into()
    } else {
        i18n::text_with(
            "composer-permission-deny-agent",
            [("agent", agent_speaker(agent).into())],
        )
    }
}

/// What a card of questions' 答えずに止める does, by the agent that asks.
pub fn stop_questions_title(agent: &str) -> String {
    if agent == CLAUDE {
        i18n::text("composer-question-stop-claude").into()
    } else {
        i18n::text_with("composer-question-stop-agent", [("agent", agent_speaker(agent).into())])
    }
}

/// What becomes of the instructions sent meanwhile, as the first request is not answered: where the session has some.
pub fn next_if_refused(session: &SessionInfo) -> Option<Cow<'static, str>> {
    let asking = session.permission_requests.first()?;
    let queued = session.queued_inputs.as_ref().is_some_and(|q| !q.is_empty());
    queued.then(|| {
        i18n::text(if asking.questions.is_some() {
            "composer-next-if-stopped"
        } else {
            "composer-next-if-denied"
        })
    })
}

// What is said over the message box.

/// Why a hibernated session could not be brought back as it was asked here, with what the session said then
/// (gasho-web's HibernationNotice's `error`, with its `state`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WakeError {
    text: String,
    hibernation: Option<String>,
    resume_error: Option<String>,
}

impl WakeError {
    pub fn new(text: String, session: &SessionInfo) -> Self {
        Self {
            text,
            hibernation: session.hibernation.clone(),
            resume_error: session.resume_error.clone(),
        }
    }

    /// What it says of `session`: nothing once the session came back or failed again since.
    fn of(&self, session: &SessionInfo) -> Option<&str> {
        (self.hibernation == session.hibernation && self.resume_error == session.resume_error).then_some(&self.text)
    }
}

/// What the message box says over it of a hibernated session being brought back, and whether it could not be: why
/// it could not be as it was `asked` here, while the session is as it was then, in place of what the session says.
pub fn hibernation_note(
    machine: &MachineInfo,
    session: &SessionInfo,
    asked: Option<&WakeError>,
) -> Option<(String, bool)> {
    if !machine.connected {
        return None;
    }
    let (note, failed) = match (session.hibernation.as_deref(), &session.resume_error) {
        (Some("resuming"), _) => (
            i18n::text_with("composer-resuming", [("agent", agent_name(session.agent()).into())]),
            false,
        ),
        (Some("hibernated"), Some(error)) => (
            i18n::text_with("composer-not-resumed", [("error", error.as_str().into())]),
            true,
        ),
        _ => return None,
    };
    let text = asked.and_then(|asked| asked.of(session)).map_or(note, str::to_owned);
    Some((text, failed))
}

/// What an input the connection was lost in is said to be, by its id.
pub const UNSENT: &str = "composer-unsent";

/// What the bubble over the message box tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The last input, stop or file was not taken.
    Failed,
    /// Inputs that may not have been sent.
    Unsent,
    /// What the last input comes with, though it was taken.
    Notice,
    /// What the session's state is.
    State(State),
}

/// The states of a session told in the bubble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// What it waits for did not reach Gasho.
    Unanswerable,
    /// Inputs wait to be sent.
    Waiting,
}

impl State {
    /// The state of `session` to tell of, if any. `paged`: the pages list the inputs that wait.
    pub fn of(machine: &MachineInfo, session: &SessionInfo, paged: bool) -> Option<Self> {
        // The box of a session Gasho did not start says why it takes nothing; that the working server is offline is said
        // over all that is over the box ([`offline_said`]).
        if !session.managed || !machine.connected {
            return None;
        }
        // Coming back, or why it could not, is said above the box.
        if session.hibernation.as_deref().is_some_and(|h| !h.is_empty()) {
            return None;
        }
        if session.pending_inputs > 0 && !(paged && session.queued_inputs.is_some()) {
            return Some(Self::Waiting);
        }
        (session.status == SessionStatus::Waiting && session.permission_requests.is_empty())
            .then_some(Self::Unanswerable)
    }

    fn text(self, session: &SessionInfo) -> Cow<'static, str> {
        match self {
            Self::Unanswerable => i18n::text("composer-waiting-elsewhere"),
            Self::Waiting => i18n::text_with(
                "composer-waiting-to-send",
                [("count", i18n::plain(session.pending_inputs))],
            )
            .into(),
        }
    }
}

/// What the message box says of the inputs that may not have been sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsentView {
    pub count: usize,
    /// The first has a text, or files the box takes now: 入力欄に戻す is enabled.
    pub can_put_back: bool,
}

/// What the bubble says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said<'a> {
    pub source: Source,
    pub text: Cow<'a, str>,
    /// The button that puts the input back in the box: what it says, and whether it does now.
    pub put_back: Option<(String, bool)>,
}

impl<'a> Said<'a> {
    fn plain(source: Source, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            source,
            text: text.into(),
            put_back: None,
        }
    }

    /// That inputs may not have been sent, the first of which the button puts back.
    pub fn unsent(unsent: UnsentView) -> Self {
        let label = if unsent.count > 1 {
            i18n::text_with("composer-unsent-put-back-of", [("count", i18n::plain(unsent.count))])
        } else {
            i18n::text("composer-unsent-put-back").into()
        };
        Self {
            put_back: Some((label, unsent.can_put_back)),
            ..Self::plain(Source::Unsent, i18n::text(UNSENT))
        }
    }
}

/// What became of what was done in the message box, which the bubble over it says.
#[derive(Debug, Clone, Copy, Default)]
pub struct Outcome<'a> {
    /// Why files were not attached.
    pub attach_error: Option<&'a str>,
    /// Why the last input or stop was not taken.
    pub error: Option<&'a str>,
    /// The inputs whose results were lost, kept to be put back.
    pub unsent: Option<UnsentView>,
    /// The result of an input not kept was lost.
    pub sent_unknown: bool,
    /// What the last input comes with, though it was taken.
    pub notice: Option<&'a str>,
    /// The session's state whose bubble was closed.
    pub closed_state: Option<State>,
}

/// The first of what there is to say over the box of `session`: what was not sent, what may not have been, what cannot
/// be answered from Gasho, what the last input comes with, then the session's state. `paged`: as [`State::of`]'s.
pub fn said<'a>(machine: &MachineInfo, session: &SessionInfo, outcome: &Outcome<'a>, paged: bool) -> Option<Said<'a>> {
    // What else waited as the connection was lost was not refused: it hides no input that may not have been sent, which
    // can be put back.
    let sent_unknown = outcome.unsent.is_some() || outcome.sent_unknown;
    let error = outcome.error.filter(|error| !(sent_unknown && *error == result_lost()));
    if let Some(error) = outcome.attach_error.or(error) {
        return Some(Said::plain(Source::Failed, error));
    }
    if let Some(unsent) = outcome.unsent {
        return Some(Said::unsent(unsent));
    }
    // A chat's is not kept to be put back.
    if outcome.sent_unknown {
        return Some(Said::plain(Source::Unsent, i18n::text(UNSENT)));
    }
    let state = State::of(machine, session, paged).filter(|state| outcome.closed_state != Some(*state));
    let notice = outcome.notice.filter(|_| state != Some(State::Unanswerable));
    match (notice, state) {
        (Some(notice), _) => Some(Said::plain(Source::Notice, notice)),
        (None, Some(state)) => Some(Said::plain(Source::State(state), state.text(session))),
        (None, None) => None,
    }
}

// The message box.

/// The most characters an input may have.
pub const MAX_INPUT: usize = 20_000;

/// How long an input is, as its counter shows it: in UTF-16 units, as gasho-web's `text.length` counts it (an emoji
/// such as 😀 is 2).
pub fn input_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Whether the message box holds more than can be sent: counted as its counter shows it.
pub fn over_limit(text: &str) -> bool {
    input_len(text) > MAX_INPUT
}

/// What the message box is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct MessageBoxInput<'a> {
    pub machine: &'a MachineInfo,
    pub session: &'a SessionInfo,
    /// What is written in it.
    pub text: &'a str,
    /// How many files are attached.
    pub attachments: usize,
    /// The window is narrower than a computer's screen.
    pub narrow: bool,
    /// A time is picked for the message to be sent at.
    pub scheduled: bool,
    /// The box offers the work in the background: not while the conversation shows it, nor in a chat's box.
    pub offers_background: bool,
    /// How many of the sessions it handed work to are at it.
    pub subtasks: usize,
}

/// What the message box shows and takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageBoxUiState {
    /// It is a field to write in: the session was started by Gasho.
    pub writable: bool,
    /// What it holds can be sent once written: its working server is connected as well.
    pub enabled: bool,
    /// What is written is a command of Claude Code's shell mode ("!").
    pub shell: bool,
    /// The agent works: the box glows, and a ring turns round its send button.
    pub streaming: bool,
    /// The agent takes files.
    pub attaches: bool,
    /// Files dropped on it are attached.
    pub droppable: bool,
    /// One more file can be attached.
    pub can_attach: bool,
    pub send: SendState,
    pub send_title: Cow<'static, str>,
    pub count: InputCount,
    /// How much work runs in the background, with the sessions it handed work to that are at it, on the button that
    /// lists it; none without the button.
    pub background: Option<usize>,
    pub hints: Option<Hints>,
}

/// How long what is written is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputCount {
    pub len: usize,
    /// It is too long to be sent.
    pub over: bool,
    /// Said beside the send button, near the limit where there is no line under the box to say it.
    pub beside_send: bool,
}

/// What the line under the box says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hints {
    /// The keys that send, with what they do, and the count. The keys stand where the language has them in the
    /// sentence: between these.
    Keys { before: String, after: String },
    /// Why the box takes nothing.
    TakesNothing(Cow<'static, str>),
}

impl MessageBoxUiState {
    pub fn new(input: &MessageBoxInput<'_>) -> Self {
        let MessageBoxInput {
            machine,
            session,
            text,
            attachments,
            ..
        } = *input;
        let chat = session.profile == Some(SessionProfile::Chat);
        let writable = session.managed;
        let enabled = writable && machine.connected;
        let shell = session.allows_shell(machine) && is_shell_input(text);
        let attaches = attachment::allows_attachments(machine, session);
        let droppable = enabled && attaches && !shell;
        let send = SendState::of(machine, session, attachments, text);
        let len = input_len(text);
        Self {
            writable,
            enabled,
            shell,
            // gasho-web tells the message box of a session it did not start nothing of its work.
            streaming: writable && session.status == SessionStatus::Busy,
            attaches,
            droppable,
            can_attach: droppable && attachments < attachment::MAX_FILES,
            send,
            send_title: send_title(send.stop, input.scheduled, shell),
            count: InputCount {
                len,
                over: len > MAX_INPUT,
                beside_send: (chat || input.narrow) && len > MAX_INPUT * 85 / 100,
            },
            background: background_toggle(machine, session, input.subtasks, input.offers_background)
                .then_some(session.background.len() + input.subtasks),
            hints: hints(writable, chat, input.narrow, shell),
        }
    }
}

/// The line under the box: none under a chat's, nor in a narrow window (gasho-web's session screen on a phone:
/// `showCount={!phone}`, `hint={phone ? false : undefined}`) but to say why it takes nothing.
fn hints(writable: bool, chat: bool, narrow: bool, shell: bool) -> Option<Hints> {
    match (chat, writable) {
        (true, _) => None,
        (false, false) => Some(Hints::TakesNothing(i18n::text("composer-hint-not-started-here"))),
        (false, true) => (!narrow).then(|| {
            let sends = if shell {
                "composer-hint-run"
            } else {
                "composer-hint-send"
            };
            let (before, after) = i18n::around(sends, "keys", []);
            Hints::Keys { before, after }
        }),
    }
}

/// What the send button does: it is disabled while it does neither (`disabled={!sendReady}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendState {
    /// It stops the agent's work (`stopShown`).
    pub stop: bool,
    /// It sends what the box holds (`canSend`).
    pub ready: bool,
}

impl SendState {
    /// What it does in `session`'s box, which holds `text` and as many files as `attachments`.
    pub fn of(machine: &MachineInfo, session: &SessionInfo, attachments: usize, text: &str) -> Self {
        let managed = session.managed;
        let busy = session.status == SessionStatus::Busy;
        Self {
            stop: attachment::is_stop_shown(busy, managed, text, attachments),
            ready: managed
                && machine.connected
                && (attachments == 0 || attachment::allows_attachments(machine, session))
                && attachment::can_send(text, attachments, over_limit(text)),
        }
    }
}

/// `prompt-input.tsx`'s `title` of the send button: 停止（Esc） while it stops the agent (`stop`), else 予約 while a
/// time is picked for the message (`scheduled`, its `sendLabel`), 実行 for a shell command (`shell`), or 送信.
pub fn send_title(stop: bool, scheduled: bool, shell: bool) -> Cow<'static, str> {
    i18n::text(match (stop, scheduled, shell) {
        (true, _, _) => "composer-send-stop",
        (_, true, _) => "composer-send-schedule",
        (_, _, true) => "composer-send-run",
        _ => "composer-send",
    })
}

/// Whether the box has the background tasks' button (`views/session.tsx`), where it `offers` the work in the background:
/// the session runs some, or as many as `subtasks` it handed work to are at it.
pub fn background_toggle(machine: &MachineInfo, session: &SessionInfo, subtasks: usize, offers: bool) -> bool {
    let runs = machine.can_do(session.agent(), "background") && !session.background.is_empty();
    session.managed && (runs || subtasks > 0) && offers
}

/// What the message box says while it is empty and the conversation is shown in pages (gasho-web's `placeholder`): what
/// sending does on the page shown, of `total`. `live_turn`: the number of the latest turn. `latest`: its page is the
/// one shown. `working`: it works or waits. `after_work`: of an agent that keeps what is sent until its work is done
/// (Codex), the instructions that wait so already ([`queued_next`]).
pub fn page_placeholder(
    total: usize,
    live_turn: usize,
    latest: bool,
    working: bool,
    after_work: Option<usize>,
) -> String {
    let to_turn = |id: &str, turn: usize| i18n::text_with(id, [("turn", i18n::plain(turn))]);
    match (working, latest, after_work) {
        (true, true, Some(_)) => i18n::text("turns-placeholder-after-work").into(),
        (true, false, Some(queued)) => to_turn("turns-placeholder-after-work-number", total + queued + 1),
        (true, true, None) => i18n::text("turns-placeholder-interrupt").into(),
        (true, false, None) => to_turn("turns-placeholder-interrupt-number", live_turn),
        (false, true, _) => i18n::text("turns-placeholder-next").into(),
        (false, false, _) => to_turn("turns-placeholder-next-number", total + 1),
    }
}
