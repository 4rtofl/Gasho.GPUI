// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The launch form as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps what
//! is picked and typed in it, and what it waits for. There are two, as gasho-web's: the home's, drawn in the home's
//! view, and the dialog's, drawn from gpui's cache over the window. Each stays as long as the window; which are open
//! is [`Root`]'s ([`Live::launch_open`]), as of the other dialogs, and so is the focus of their controls.

use std::ops::Index;

use gasho_gpui::folders::repo_folder_name;
use gasho_gpui::i18n;
use gasho_gpui::launch::{LaunchFlow, LaunchOutcome, launch_agent};
use gasho_gpui::state::{CommandResult, MachineInfo, result_lost};
use gpui::{App, Context, Empty, Entity, Render, SharedString, WeakEntity, Window, prelude::*};

use super::super::input::{Placeholder, TextInput};
use super::super::{
    CLONE_AS, CLONE_REPO, FOLDER, FOLDER_NAME, LAUNCH_FIELDS, LAUNCH_NAME, Live, Root, Screen, dialogs,
};
use super::{FOLDER_PLACEHOLDER, NAME_MAX, REPO_PLACEHOLDER, name_placeholder, selected_machine};

/// What the launcher makes in the folder picked before starting there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum Tool {
    /// A new folder inside it (`folder.create`).
    Folder,
    /// A GitHub repository cloned into it (`repo.clone`).
    Clone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum LaunchPlacement {
    Home,
    Modal,
}

/// The form that starts a session on a working server.
pub(in crate::ui) struct Launcher {
    pub(in crate::ui) placement: LaunchPlacement,
    /// The working server picked: the form shows the first that can start a session while this one cannot.
    pub(in crate::ui) machine: String,
    pub(in crate::ui) agent: Option<&'static str>,
    /// The account picked for the agent; its default until one is.
    pub(in crate::ui) account: Option<String>,
    /// Whether it starts as an orchestrator, and the model picked for it (the trial feature orchestration, Gasho
    /// Canary's).
    #[cfg(feature = "canary")]
    pub(in crate::ui) orchestration: gasho_gpui::trial::orchestration::Picks,
    /// The folder picked from the list on the working server it was picked on; `None` for one typed in (gasho-web's
    /// `picked`).
    pub(in crate::ui) folder: (String, Option<String>),
    pub(in crate::ui) flow: LaunchFlow,
    /// A session that started with something to tell, shown before it opens: its working server, its id, and what it
    /// tells (gasho-web's `started`).
    pub(in crate::ui) started: Option<(String, String, SharedString)>,
    pub(in crate::ui) notice: Option<SharedString>,
    pub(in crate::ui) error: Option<SharedString>,
    /// The tool open under the folder.
    pub(in crate::ui) tool: Option<Tool>,
    /// The tool that waits for its answer, with its `requestId`.
    pub(in crate::ui) working: Option<(Tool, String)>,
    pub(in crate::ui) tool_error: Option<SharedString>,
    /// Folders made here, by working server, offered until the working server lists them itself.
    pub(in crate::ui) made: Vec<(String, String)>,
    /// What the last tool made: what to say, the folder, and whether to offer picking it (a clone).
    pub(in crate::ui) made_notice: Option<(SharedString, String, bool)>,
}

impl Launcher {
    pub(in crate::ui) fn new(machine: &str, placement: LaunchPlacement) -> Self {
        Self {
            placement,
            machine: machine.into(),
            agent: None,
            account: None,
            #[cfg(feature = "canary")]
            orchestration: Default::default(),
            folder: (machine.into(), None),
            flow: LaunchFlow::Idle,
            started: None,
            notice: None,
            error: None,
            tool: None,
            working: None,
            tool_error: None,
            made: vec![],
            made_notice: None,
        }
    }

    /// The folders made here on `machine`.
    pub(in crate::ui) fn made_on(&self, machine: &str) -> Vec<String> {
        self.made
            .iter()
            .filter(|(on, _)| on == machine)
            .map(|(_, path)| path.clone())
            .collect()
    }

    pub(in crate::ui) fn effective_agent<'a>(&self, machine: &MachineInfo, live: &'a Live) -> &'a str {
        launch_agent(
            machine,
            self.agent,
            live.machines
                .server
                .as_ref()
                .and_then(|server| server.default_agent.as_deref()),
        )
    }

    /// Whether a launch, a resume or a tool waits for its answer: the form stays open to show it.
    pub(in crate::ui) fn busy(&self) -> bool {
        self.flow.is_sending() || self.working.is_some()
    }

    /// The `requestId` of what waits for its answer.
    pub(in crate::ui) fn waiting(&self) -> Option<&str> {
        match (&self.flow, &self.working) {
            (LaunchFlow::Sending { request_id, .. }, _) | (_, Some((_, request_id))) => Some(request_id),
            _ => None,
        }
    }

    pub(in crate::ui) fn connection_lost(&mut self) {
        let waited = self.flow.connection_lost() | self.working.take().is_some();
        if waited {
            self.notice = None;
            self.error = Some(result_lost().into());
        }
    }

    /// What a `command.result` changes here: the session to open once one was started. One that started with something
    /// to tell stays in the form, which tells it, until 「セッションを開く」 is pressed (gasho-web's `started`).
    pub(in crate::ui) fn result(&mut self, request_id: &str, result: &CommandResult) -> Option<(String, String)> {
        let outcome = self.flow.result(request_id, result)?;
        self.notice = None;
        self.error = None;
        match outcome {
            LaunchOutcome::Started {
                machine,
                session_id: Some(session_id),
            } => match result.warning.clone() {
                Some(warning) => self.started = Some((machine, session_id, warning.into())),
                None => return Some((machine, session_id)),
            },
            LaunchOutcome::Started { session_id: None, .. } => {
                self.notice = Some(match &result.warning {
                    Some(warning) => {
                        i18n::text_with("app-launched-warning", [("warning", warning.as_str().into())]).into()
                    }
                    None => i18n::text("app-launched").into(),
                })
            }
            LaunchOutcome::NeedsTrust => {}
            LaunchOutcome::Failed(error) => self.error = Some(error.into()),
        }
        None
    }
}

/// The fields of a launch form, by their places in [`LAUNCH_FIELDS`].
pub(in crate::ui) struct LaunchFields([Entity<TextInput>; LAUNCH_FIELDS.len()]);

impl Index<usize> for LaunchFields {
    type Output = Entity<TextInput>;

    fn index(&self, field: usize) -> &Entity<TextInput> {
        let at = LAUNCH_FIELDS.iter().position(|&index| index == field);
        &self.0[at.expect("a field of a launch form")]
    }
}

pub(in crate::ui) struct LaunchFormView {
    root: WeakEntity<Root>,
    pub(in crate::ui) form: Launcher,
    pub(in crate::ui) fields: LaunchFields,
}

impl LaunchFormView {
    fn new(root: WeakEntity<Root>, placement: LaunchPlacement, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            form: Launcher::new("", placement),
            fields: LaunchFields(LAUNCH_FIELDS.map(|index| cx.new(|cx| launch_field(index, cx)))),
        }
    }

    /// Starts over with `form`, and with nothing typed but the folder.
    fn open(&mut self, form: Launcher, folder: &str, cx: &mut Context<Self>) {
        self.form = form;
        for index in LAUNCH_FIELDS {
            let text = if index == FOLDER { folder } else { "" };
            self.fields[index].update(cx, |field, cx| field.set_text(text, cx));
        }
        cx.notify();
    }

    /// What the form was, which it forgets: it is closed.
    fn close(&mut self) -> Launcher {
        let placement = self.form.placement;
        std::mem::replace(&mut self.form, Launcher::new("", placement))
    }

    /// What the fields say while empty, as gasho-web's: the name's who names a session started without one; the folder's
    /// and the repository's gasho-web's own; the clone's folder the name the repository gives.
    pub(in crate::ui) fn sync_placeholders(&self, live: &Live, cx: &mut App) {
        let placeholders: [(usize, Placeholder); 4] = match selected_machine(live, &self.form) {
            Some(machine) => {
                let name = name_placeholder(machine, self.form.effective_agent(machine, live));
                let repo = self.fields[CLONE_REPO].read(cx).text().trim();
                [
                    (LAUNCH_NAME, name.into()),
                    (FOLDER, Placeholder::Text(FOLDER_PLACEHOLDER)),
                    (CLONE_REPO, Placeholder::Text(REPO_PLACEHOLDER)),
                    (CLONE_AS, repo_folder_name(repo).unwrap_or_default().into()),
                ]
            }
            None => [LAUNCH_NAME, FOLDER, CLONE_REPO, CLONE_AS].map(|i| (i, launch_placeholder(i))),
        };
        for (i, placeholder) in placeholders {
            self.fields[i].update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        }
    }
}

impl Render for LaunchFormView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let view = &*self;
        self.root
            .update(cx, |root, cx| {
                let Screen::Connected(live) = &root.screen else {
                    return Empty.into_any_element();
                };
                // Here, as what is typed in the form draws it alone.
                view.sync_placeholders(live, cx);
                super::render(root, live, view, cx)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// The two launch forms.
#[derive(Clone)]
pub(in crate::ui) struct LaunchForms {
    pub(in crate::ui) home: Entity<LaunchFormView>,
    pub(in crate::ui) dialog: Entity<LaunchFormView>,
}

impl LaunchForms {
    pub(in crate::ui) fn new(cx: &mut Context<Root>) -> Self {
        let root = cx.weak_entity();
        let [home, dialog] = [LaunchPlacement::Home, LaunchPlacement::Modal]
            .map(|placement| cx.new(|cx| LaunchFormView::new(root.clone(), placement, cx)));
        Self { home, dialog }
    }

    fn at(&self, placement: LaunchPlacement) -> &Entity<LaunchFormView> {
        match placement {
            LaunchPlacement::Home => &self.home,
            LaunchPlacement::Modal => &self.dialog,
        }
    }

    /// Forgets all that is picked and typed in them, and what they wait for: another registration signs in, or none.
    pub(in crate::ui) fn reset(&self, cx: &mut App) {
        for placement in [LaunchPlacement::Home, LaunchPlacement::Modal] {
            self.at(placement)
                .update(cx, |view, cx| view.open(Launcher::new("", placement), "", cx));
        }
    }

    /// Until a field of theirs is touched, on a device used by touch, the keyboard is not up for it.
    pub(in crate::ui) fn untouched(&self, cx: &mut App) {
        for form in [&self.home, &self.dialog] {
            for field in form.read(cx).fields.0.clone() {
                field.update(cx, |input, _| input.set_touched(false));
            }
        }
    }
}

/// Which of the [`LaunchForms`] are open: the home's stays so under a dialog.
#[derive(Clone, Copy, Default)]
pub(in crate::ui) struct LaunchOpen {
    pub(in crate::ui) home: bool,
    pub(in crate::ui) dialog: bool,
}

impl LaunchOpen {
    fn at(&mut self, placement: LaunchPlacement) -> &mut bool {
        match placement {
            LaunchPlacement::Home => &mut self.home,
            LaunchPlacement::Modal => &mut self.dialog,
        }
    }
}

/// The launch forms open.
impl Live {
    /// Where the form that is used now is: the dialog's, or the home's with no dialog over it.
    pub(in crate::ui) fn launcher_open(&self, cx: &App) -> Option<LaunchPlacement> {
        if self.launch_open.dialog {
            Some(LaunchPlacement::Modal)
        } else if self.launch_open.home && self.dialog(cx).is_none() {
            Some(LaunchPlacement::Home)
        } else {
            None
        }
    }

    pub(in crate::ui) fn launcher_at(&self, placement: LaunchPlacement, cx: &App) -> bool {
        self.launcher_open(cx) == Some(placement)
    }

    /// The form that is used now.
    pub(in crate::ui) fn launch_form(&self, cx: &App) -> Option<&Entity<LaunchFormView>> {
        self.launcher_open(cx).map(|placement| self.launch.at(placement))
    }

    pub(in crate::ui) fn launcher<'a>(&self, cx: &'a App) -> Option<&'a Launcher> {
        self.launch_form(cx).map(|form| &form.read(cx).form)
    }

    /// `change` of the form that is used now, which is drawn again.
    pub(in crate::ui) fn change_launcher<T>(&self, cx: &mut App, change: impl FnOnce(&mut Launcher) -> T) -> Option<T> {
        self.launch_form(cx).map(|form| {
            form.update(cx, |view, cx| {
                cx.notify();
                change(&mut view.form)
            })
        })
    }

    /// Whether the dialog open waits for an answer, and so stays.
    pub(in crate::ui) fn modal_busy(&self, cx: &App) -> bool {
        self.dialog(cx).is_some_and(dialogs::Dialog::busy)
            || (self.launch_open.dialog && self.launch.dialog.read(cx).form.busy())
    }

    /// Opens `form` where it is placed, with `folder` typed in: the dialog's over the home's, and the home's in place of
    /// the dialog's.
    pub(in crate::ui) fn open_launcher(&mut self, form: Launcher, folder: &str, cx: &mut App) {
        let placement = form.placement;
        self.launch_open.dialog = false;
        *self.launch_open.at(placement) = true;
        self.launch
            .at(placement)
            .update(cx, |view, cx| view.open(form, folder, cx));
    }

    /// Closes the form that is used now, unless it waits for an answer.
    pub(in crate::ui) fn close_launcher(&mut self, cx: &mut App) {
        if let Some(placement) = self.launcher_open(cx)
            && self.launcher(cx).is_some_and(|launcher| !launcher.busy())
        {
            self.take_launcher(placement, cx);
        }
    }

    /// Closes the form at `placement`: what it was, if it was open.
    pub(in crate::ui) fn take_launcher(&mut self, placement: LaunchPlacement, cx: &mut App) -> Option<Launcher> {
        std::mem::take(self.launch_open.at(placement))
            .then(|| self.launch.at(placement).update(cx, |view, _| view.close()))
    }

    /// The connection is lost: what the forms open wait for does not come.
    pub(in crate::ui) fn launch_connection_lost(&self, cx: &mut App) {
        for (open, form) in [
            (self.launch_open.home, &self.launch.home),
            (self.launch_open.dialog, &self.launch.dialog),
        ] {
            if open {
                form.update(cx, |view, cx| {
                    view.form.connection_lost();
                    cx.notify();
                });
            }
        }
    }
}

/// A field of [`LAUNCH_FIELDS`], as gasho-web's launch form has it: the name takes 60 characters at most. What the
/// fields say while empty follows the form ([`LaunchFormView::sync_placeholders`]).
fn launch_field(index: usize, cx: &mut Context<TextInput>) -> TextInput {
    let field = TextInput::new(false, "", launch_placeholder(index), cx);
    if index == LAUNCH_NAME {
        field.max_chars(NAME_MAX)
    } else {
        field
    }
}

/// What a field of [`LAUNCH_FIELDS`] says while empty, while the form has no working server to start on.
fn launch_placeholder(index: usize) -> Placeholder {
    match index {
        FOLDER => "/home/me/project".into(),
        FOLDER_NAME => Placeholder::Text("app-folder-name"),
        CLONE_REPO => Placeholder::Text("app-clone-repo"),
        CLONE_AS => Placeholder::Text("app-clone-folder"),
        _ => "".into(),
    }
}
