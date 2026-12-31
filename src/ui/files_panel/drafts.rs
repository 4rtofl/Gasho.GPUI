// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The files being edited in the panel. What is typed and not saved, and what came of its save, is the
//! [`FileEditorController`]'s alone to say; here is the field each is typed in, what is sent of it and of a new file, and
//! what is asked of the person.

use std::cell::Cell;
use std::collections::HashMap;

use gasho_gpui::{
    file_editor::{Answered, Draft, FileEditorController, Leaving, SaveMode, Saved},
    file_router::FileKey,
    file_text::{is_svg, join_path, line_count, new_file_name_problem},
    i18n,
    state::{ClientToHub, CommandResult, FileContent, FileStamp},
    usage::now_ms,
};
use gpui::{App, Context, Entity, PromptButton, PromptLevel, Subscription, Window, prelude::*};

use super::super::{Root, Screen, dock_panel::DockView, file_reads::FileReads, input::TextInput};
use super::{NewFile, Shown, Written, move_kept};

/// The field a file is edited in.
struct Editor {
    input: Entity<TextInput>,
    _changes: Subscription,
    /// The version of its text the controller has.
    told: u64,
    /// The lines of the text being edited, by its version.
    lines: Cell<Option<(u64, usize)>>,
    /// What the buttons over it were last drawn from ([`Editing::buttons`]).
    drawn: Cell<Option<(bool, bool)>>,
}

/// A file being edited.
#[derive(Clone, Copy)]
pub(super) struct Editing<'a> {
    pub(super) state: &'a Draft,
    pub(super) input: &'a Entity<TextInput>,
    editor: &'a Editor,
}

impl Editing<'_> {
    /// What of the text the buttons over it say: whether it differs from the file's, and whether the IME converts in it.
    fn buttons(&self, cx: &App) -> (bool, bool) {
        (self.state.unsaved(), self.input.read(cx).is_composing())
    }

    /// [`Self::buttons`], for the buttons being drawn.
    pub(super) fn draw_buttons(&self, cx: &App) -> (bool, bool) {
        let buttons = self.buttons(cx);
        self.editor.drawn.set(Some(buttons));
        buttons
    }

    pub(super) fn line_count(&self, cx: &App) -> usize {
        let input = self.input.read(cx);
        match self.editor.lines.get() {
            Some((version, lines)) if version == input.version() => lines,
            _ => {
                let lines = line_count(input.text());
                self.editor.lines.set(Some((input.version(), lines)));
                lines
            }
        }
    }
}

/// The files being edited, by where they are.
#[derive(Default)]
pub(super) struct Drafts {
    controller: FileEditorController,
    /// Of each of the controller's drafts, and of no other file.
    editors: HashMap<FileKey, Editor>,
}

impl Drafts {
    pub(super) fn get(&self, key: &FileKey) -> Option<Editing<'_>> {
        let editor = self.editors.get(key)?;
        Some(Editing {
            state: self.controller.draft(key)?,
            input: &editor.input,
            editor,
        })
    }

    /// Whether a file is being edited and not saved, also by what the controller is yet to be told.
    pub(super) fn unsaved(&self, cx: &App) -> bool {
        self.controller.leaving() == Leaving::Ask
            // Else the text it has of each is the file's own.
            || self.editors.iter().any(|(key, editor)| {
                let input = editor.input.read(cx);
                editor.told != input.version()
                    && (self.controller.draft(key)).is_some_and(|draft| draft.text() != input.text())
            })
    }

    /// Tells the controller what was typed since it was last told. The fields tell of it once what changed them is done
    /// with: what goes by the text asks for it first.
    fn take_typed(&mut self, cx: &App) {
        for (key, editor) in &mut self.editors {
            let input = editor.input.read(cx);
            if editor.told != input.version() {
                editor.told = input.version();
                self.controller.typed(key, input.text());
            }
        }
    }

    /// The file at `key` is no longer open.
    pub(super) fn left(&mut self, key: &FileKey, cx: &App) {
        self.take_typed(cx);
        self.controller.left(key);
        self.close_ended();
    }

    /// Whether the person is asked before [`Self::discard`]; `None` while it is not to be ended.
    fn discarding(&mut self, key: &FileKey, cx: &App) -> Option<Leaving> {
        self.take_typed(cx);
        self.controller.discarding(key)
    }

    fn discard(&mut self, key: &FileKey) -> bool {
        let discarded = self.controller.discard(key);
        self.close_ended();
        discarded
    }

    pub(super) fn save(&mut self, key: &FileKey, mode: SaveMode, request_id: &str, cx: &App) -> Option<ClientToHub> {
        self.take_typed(cx);
        self.controller.save(key, mode, request_id)
    }

    fn answered(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        now: f64,
        open: Option<&FileKey>,
        cx: &App,
    ) -> Option<Answered> {
        self.take_typed(cx);
        let answered = self.controller.answered(request_id, result, now, open);
        self.close_ended();
        answered
    }

    pub(super) fn connection_lost(&mut self) {
        self.controller.connection_lost();
    }

    /// The session `from` of `machine` goes on as `to`, after /clear.
    pub(super) fn move_session(&mut self, machine: &str, from: &str, to: &str) {
        self.controller.move_session(machine, from, to);
        move_kept(&mut self.editors, machine, from, to);
    }

    pub(super) fn forget(&mut self) {
        self.controller.forget();
        self.close_ended();
    }

    /// Lets go of the fields of the files no longer edited.
    fn close_ended(&mut self) {
        self.editors.retain(|key, _| self.controller.draft(key).is_some());
    }
}

impl Root {
    pub(super) fn create_panel_file(&mut self, cx: &mut Context<Self>) {
        let files = &self.dock.read(cx).files;
        if !self.files_online() || files.creating() {
            return;
        }
        let (Some(folder), Some(form)) = (files.key(true).cloned(), &files.create) else {
            return;
        };
        let input = form.input.read(cx);
        // As gasho-web's form, whose 作る waits for a name.
        if input.is_composing() || input.text().trim().is_empty() {
            return;
        }
        if let Some(problem) = new_file_name_problem(input.text()) {
            self.say_of_creation(Some(problem.into()), cx);
            return;
        }
        let path = join_path(&folder.path, input.text());
        let request_id = self.request_id();
        let message = ClientToHub::FileWrite {
            request_id: request_id.clone(),
            machine: folder.machine.clone(),
            session_id: folder.session_id.clone(),
            path: path.clone(),
            content: String::new(),
            base_hash: None,
            create: Some(true),
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let sent = live.send(&message);
        if sent.is_ok() {
            self.dock.update(cx, |dock, _| {
                dock.files.new_files.insert(request_id, NewFile { folder, path });
            });
        }
        self.say_of_creation(sent.err().map(|error| error.to_string()), cx);
    }

    pub(in crate::ui) fn edit_panel_file(&mut self, cx: &mut Context<Self>) {
        self.dock.update(cx, |dock, cx| {
            let files = &mut dock.files;
            if let Some(key) = files.key(false).cloned()
                && files.drafts.get(&key).is_none()
                && let Some(file) = &files.file
            {
                files.drafts.controller.edit(key.clone(), file);
                // It is no longer seen, and would be copied before what is picked in the editor.
                files.view.let_go(cx);
                dock.open_editor(key, cx);
            }
        });
        cx.notify();
    }

    pub(in crate::ui) fn save_panel_file(&mut self, cx: &mut Context<Self>) {
        self.write_panel_file(SaveMode::IfUnchanged, cx);
    }

    pub(super) fn write_panel_file(&mut self, mode: SaveMode, cx: &mut Context<Self>) {
        let files = &self.dock.read(cx).files;
        let Some(key) = files.key(false).cloned() else {
            return;
        };
        let composing = files.draft().is_some_and(|draft| draft.input.read(cx).is_composing());
        if composing || !self.files_online() || !files.file.as_ref().is_some_and(|file| file.writable) {
            return;
        }
        let request_id = self.request_id();
        let message = (self.dock).update(cx, |dock, cx| dock.files.drafts.save(&key, mode, &request_id, cx));
        let (Some(message), Screen::Connected(live)) = (message, &self.screen) else {
            return;
        };
        if let Err(error) = live.send(&message) {
            self.dock.update(cx, |dock, _| {
                (dock.files.drafts.controller).unsent(&request_id, &error.to_string());
            });
        }
        self.panel_shows(cx);
    }

    pub(super) fn discard_panel_draft(&mut self, reload: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.dock.read(cx).files.key(false).cloned() else {
            return;
        };
        match (self.dock).update(cx, |dock, cx| dock.files.drafts.discarding(&key, cx)) {
            None => {}
            Some(Leaving::Now) => self.finish_discard(&key, reload, cx),
            Some(Leaving::Ask) => {
                // gasho-web's `window.confirm`, which asks one thing for leaving the editor and another for reading
                // again.
                let question = i18n::text(if reload {
                    "files-discard-and-reload-question"
                } else {
                    "files-discard-question"
                });
                let answer = window.prompt(
                    PromptLevel::Warning,
                    &question,
                    None,
                    &[
                        PromptButton::Ok("OK".into()),
                        PromptButton::Cancel(i18n::text("common-cancel").into()),
                    ],
                    cx,
                );
                cx.spawn(async move |this, cx| {
                    if answer.await == Ok(0) {
                        this.update(cx, |this, cx| this.finish_discard(&key, reload, cx)).ok();
                    }
                })
                .detach();
            }
        }
    }

    pub(super) fn finish_discard(&mut self, key: &FileKey, reload: bool, cx: &mut Context<Self>) {
        let discarded = self.dock.update(cx, |dock, _| {
            dock.files.key(false) == Some(key) && dock.files.drafts.discard(key)
        });
        if !discarded {
            return;
        }
        if reload {
            self.reload_panel(cx);
        }
        cx.notify();
    }
}

impl DockView {
    /// Opens the editor on the file just made at `key`, empty, to be saved over the version `written`.
    pub(super) fn edit_new_file(&mut self, key: FileKey, written: Option<&FileStamp>, cx: &mut Context<Self>) {
        let base_hash = written.map(|stamp| stamp.hash.clone());
        self.files.drafts.controller.created(key.clone(), base_hash);
        self.open_editor(key, cx);
    }

    /// Opens the field of the draft at `key`, on its text.
    fn open_editor(&mut self, key: FileKey, cx: &mut Context<Self>) {
        let Some(draft) = self.files.drafts.controller.draft(&key) else {
            return;
        };
        let wrap = self.files.wrap;
        let scroll = self.files.scroll.clone();
        let input = cx.new(|cx| {
            let mut input = TextInput::editor(draft.text(), wrap, cx);
            input.set_outer_scroll(scroll);
            input
        });
        let editor = Editor {
            _changes: cx.observe(&input, Self::draft_changed),
            told: input.read(cx).version(),
            input,
            lines: Cell::new(None),
            drawn: Cell::new(None),
        };
        self.files.drafts.editors.insert(key, editor);
        // As gasho-web's, the editor opens without taking the focus.
        cx.notify();
    }

    /// What the editor `input` shows changed. In the conversation's place, the buttons over it are in the top bar, which
    /// [`Root`] draws: it is told once they say something else.
    fn draft_changed(&mut self, _: Entity<TextInput>, cx: &mut Context<Self>) {
        self.files.drafts.take_typed(cx);
        cx.notify();
        let told = (self.files.draft()).is_some_and(|draft| draft.editor.drawn.get() == Some(draft.buttons(cx)));
        if !told {
            (self.root)
                .update(cx, |root, cx| {
                    if root.panel_alone() {
                        cx.notify();
                    }
                })
                .ok();
        }
    }

    /// The answer to the save `request_id`, if it is one: what is left to do of it.
    pub(super) fn draft_answered(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        reads: &mut FileReads,
        cx: &mut Context<Self>,
    ) -> Option<Written> {
        let files = &mut self.files;
        let now = now_ms();
        let open = files.key(false).cloned();
        let Saved { key, text, stamp } = match (files.drafts).answered(request_id, result, now, open.as_ref(), cx)? {
            Answered::Saved(saved) => saved,
            Answered::NotSaved(_) => return Some(Written::Said),
        };
        reads.written(&key);
        // Written just now, it is known as it was written (gasho-web's `saveFile`).
        let written = |file: &mut FileContent| {
            file.text = Some(text.clone());
            file.image = None;
            file.binary = false;
            file.too_large = false;
            file.writable = true;
            if let Some(stamp) = &stamp {
                file.hash = Some(stamp.hash.clone());
                file.size = stamp.size;
                file.mtime = stamp.mtime;
            }
        };
        if stamp.is_some()
            && let Some((file, at)) = files.reads.get_mut(&key)
        {
            written(file);
            *at = now;
        }
        if open.as_ref() != Some(&key) {
            return Some(Written::Said);
        }
        if let Some(file) = &mut files.file {
            files.shown = Some(Shown::new(&text));
            written(file);
            if stamp.is_some() {
                files.at = Some(now);
            }
        }
        files.read_view(&self.root, cx);
        if stamp.is_none() {
            return Some(Written::Unread);
        }
        if is_svg(&key.path) {
            self.draw_panel_picture(None, cx);
        }
        Some(Written::Said)
    }
}
