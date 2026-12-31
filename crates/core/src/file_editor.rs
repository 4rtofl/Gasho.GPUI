// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The files being edited (4rtofl/Gasho.Epic#1873), as gasho-web's store and `Editor` keep them: what is typed and not
//! saved, the save on its way, and the version of the file it is written over. Several files are edited at once: one
//! left with something typed keeps it until it is opened again.
//!
//! What only the screen knows is asked of it: that gasho-hub and the working server are connected, that the file is
//! writable as last read, and that no input method is composing, before [`FileEditorController::save`]; and which file
//! is open.

use std::collections::{BTreeMap, btree_map::Entry};

use crate::{
    file_router::FileKey,
    file_text::EditableText,
    i18n,
    state::{ClientToHub, CommandResult, FileContent, FileStamp, result_lost},
};

/// What a save does with a file changed since it was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveMode {
    /// Has gasho-daemon refuse it.
    IfUnchanged,
    /// 「上書きして保存」: writes over the change.
    Overwrite,
}

/// The file is not the one the draft was opened on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// The last save was refused for it.
    Refused,
    /// The file read since says so.
    Changed,
}

/// Whether what is typed can be left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Leaving {
    /// Nothing is lost.
    Now,
    /// The person is asked first, as what is not saved is lost.
    Ask,
}

/// A file written by a save.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub key: FileKey,
    /// The whole text of the file now, with its BOM and its own line breaks.
    pub text: String,
    /// `None` when gasho-daemon did not say: the file is to be read again.
    pub stamp: Option<FileStamp>,
}

/// What came of a save. The draft has it already.
#[derive(Clone, Debug, PartialEq)]
pub enum Answered {
    Saved(Saved),
    NotSaved(FileKey),
}

/// A save on its way.
#[derive(Debug)]
struct Save {
    request_id: String,
    /// The text sent, which what is typed since is not.
    value: String,
}

/// A file being edited.
#[derive(Debug)]
pub struct Draft {
    text: String,
    /// The file as it was opened, or last saved.
    original: EditableText,
    /// The version `original` is of.
    base_hash: Option<String>,
    save: Option<Save>,
    refused: bool,
    error: Option<String>,
    saved_at: Option<f64>,
}

impl Draft {
    fn new(original: EditableText, base_hash: Option<String>) -> Self {
        Self {
            text: original.value.clone(),
            original,
            base_hash,
            save: None,
            refused: false,
            error: None,
            saved_at: None,
        }
    }

    /// Without the file's BOM, its line breaks as `\n`.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the file has CRLF line breaks, which it is saved with.
    pub fn crlf(&self) -> bool {
        self.original.crlf
    }

    pub fn unsaved(&self) -> bool {
        self.text != self.original.value
    }

    pub fn saving(&self) -> bool {
        self.save.is_some()
    }

    /// Why the last save did not go through, but for a conflict.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// When it was last saved, while nothing typed since is unsaved.
    pub fn saved_at(&self) -> Option<f64> {
        self.saved_at.filter(|_| !self.unsaved() && self.error.is_none())
    }

    /// Whether the file changed since it was opened, `file` being what was last read of it.
    pub fn conflict(&self, file: Option<&FileContent>) -> Option<Conflict> {
        if self.refused {
            return Some(Conflict::Refused);
        }
        let current = file?.hash.as_ref()?;
        (current != self.base_hash.as_ref()?).then_some(Conflict::Changed)
    }

    /// The save on its way ended without an answer.
    fn save_failed(&mut self, why: &str) {
        self.save = None;
        self.error = Some(why.to_owned());
    }

    fn answered(&mut self, value: String, result: &CommandResult, now: f64) {
        self.refused = result.conflict;
        self.error = (!result.ok && !result.conflict).then(|| {
            result
                .error
                .clone()
                .unwrap_or_else(|| i18n::text("files-not-saved").into())
        });
        self.saved_at = result.ok.then_some(now);
        if result.ok {
            self.original.value = value;
            self.base_hash = result.written.as_ref().map(|stamp| stamp.hash.clone());
        }
    }
}

/// The files being edited, by where they are.
#[derive(Debug, Default)]
pub struct FileEditorController {
    drafts: BTreeMap<FileKey, Draft>,
}

impl FileEditorController {
    pub fn draft(&self, key: &FileKey) -> Option<&Draft> {
        self.drafts.get(key)
    }

    /// Edits the file at `key`, read as `file`: nothing when it is being edited already, or is no text to be written.
    /// One read in another encoding than UTF-8 is not, as a save writes UTF-8.
    pub fn edit(&mut self, key: FileKey, file: &FileContent) {
        let writable = file.writable && file.encoding.as_deref().is_none_or(|read| read == "UTF-8");
        if let (Entry::Vacant(entry), true, Some(text)) = (self.drafts.entry(key), writable, &file.text) {
            entry.insert(Draft::new(EditableText::new(text), file.hash.clone()));
        }
    }

    /// Edits the file just made at `key`, empty, before it is read.
    pub fn created(&mut self, key: FileKey, base_hash: Option<String>) {
        self.drafts.insert(key, Draft::new(EditableText::new(""), base_hash));
    }

    /// The text of the file being edited at `key` is `text` now.
    pub fn typed(&mut self, key: &FileKey, text: &str) {
        if let Some(draft) = self.drafts.get_mut(key) {
            draft.text = text.to_owned();
        }
    }

    /// Saves the file at `key`: what to send, unless it is being saved or has nothing to save.
    #[must_use]
    pub fn save(&mut self, key: &FileKey, mode: SaveMode, request_id: &str) -> Option<ClientToHub> {
        let draft = self.drafts.get_mut(key)?;
        let base_hash = match mode {
            _ if draft.saving() => return None,
            SaveMode::IfUnchanged if !draft.unsaved() => return None,
            SaveMode::IfUnchanged => draft.base_hash.clone(),
            SaveMode::Overwrite => None,
        };
        draft.error = None;
        draft.save = Some(Save {
            request_id: request_id.to_owned(),
            value: draft.text.clone(),
        });
        Some(ClientToHub::FileWrite {
            request_id: request_id.to_owned(),
            machine: key.machine.clone(),
            session_id: key.session_id.clone(),
            path: key.path.clone(),
            content: draft.original.encode(&draft.text),
            base_hash,
            create: None,
        })
    }

    /// The save `request_id` could not be sent.
    pub fn unsent(&mut self, request_id: &str, why: &str) {
        if let Some((_, draft)) = self.saved_as(request_id) {
            draft.save_failed(why);
        }
    }

    /// Takes the result of the command `request_id`, come at `now` while the file at `open` is open: `None` when it is
    /// of no save on its way. A file that is not open is no longer edited once nothing of it is unsaved.
    #[must_use]
    pub fn answered(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        now: f64,
        open: Option<&FileKey>,
    ) -> Option<Answered> {
        let (key, draft) = self.saved_as(request_id)?;
        let key = key.clone();
        let Save { value, .. } = draft.save.take()?;
        let text = result.ok.then(|| draft.original.encode(&value));
        draft.answered(value, result, now);
        if open != Some(&key) {
            self.left(&key);
        }
        Some(match text {
            Some(text) => Answered::Saved(Saved {
                key,
                text,
                stamp: result.written.clone(),
            }),
            None => Answered::NotSaved(key),
        })
    }

    /// The connection to gasho-hub went away, and the results with it: whether the files were written is not known.
    pub fn connection_lost(&mut self) {
        for draft in self.drafts.values_mut().filter(|draft| draft.saving()) {
            draft.save_failed(&result_lost());
        }
    }

    /// The file at `key` is no longer open: it is no longer edited, unless something of it is unsaved or being saved.
    pub fn left(&mut self, key: &FileKey) {
        if self
            .drafts
            .get(key)
            .is_some_and(|draft| !draft.unsaved() && !draft.saving())
        {
            self.drafts.remove(key);
        }
    }

    /// Whether the person is asked before [`Self::discard`]; `None` while it is not to be ended: it is being saved, or
    /// is not edited.
    pub fn discarding(&self, key: &FileKey) -> Option<Leaving> {
        let draft = self.drafts.get(key).filter(|draft| !draft.saving())?;
        Some(if draft.unsaved() { Leaving::Ask } else { Leaving::Now })
    }

    /// Ends the draft at `key` with what is typed in it, and says whether it did: not while it is being saved, which
    /// may have begun since the person was asked.
    #[must_use]
    pub fn discard(&mut self, key: &FileKey) -> bool {
        self.discarding(key).is_some() && self.drafts.remove(key).is_some()
    }

    /// Whether the person is asked before the window closes, or what else loses all the drafts.
    pub fn leaving(&self) -> Leaving {
        if self.drafts.values().any(Draft::unsaved) {
            Leaving::Ask
        } else {
            Leaving::Now
        }
    }

    /// The session `from` of `machine` goes on as `to` (`/clear`), and its drafts with it, also those being saved. What
    /// was under `to` is of a session that ended, and gives way.
    pub fn move_session(&mut self, machine: &str, from: &str, to: &str) {
        let (moved, kept): (BTreeMap<_, _>, BTreeMap<_, _>) = std::mem::take(&mut self.drafts)
            .into_iter()
            .partition(|(key, _)| key.machine == machine && key.session_id == from);
        self.drafts = kept;
        self.drafts.extend(moved.into_iter().map(|(key, draft)| {
            let session_id = to.to_owned();
            (FileKey { session_id, ..key }, draft)
        }));
    }

    /// The person signed out: another may use the machine next.
    pub fn forget(&mut self) {
        self.drafts.clear();
    }

    /// The draft whose save on its way is `request_id`.
    fn saved_as(&mut self, request_id: &str) -> Option<(&FileKey, &mut Draft)> {
        (self.drafts.iter_mut())
            .find(|(_, draft)| draft.save.as_ref().is_some_and(|save| save.request_id == request_id))
    }
}
