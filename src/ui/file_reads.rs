// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What asks for the folders and the files of the sessions, and hears what came of it. Whom an answer of gasho-hub's is
//! for, and whether it is to be let go, is the [`FileResponseRouter`]'s alone to say.

use gasho_gpui::{
    file_router::{Answered, FileKey, FileResponseRouter, FileSource},
    i18n,
    state::{ClientToHub, HubToClient, Machines},
};
use gpui::Context;

use super::{Link, MediaEntry, Root, Screen, dock_panel::UNCONNECTED, trial};

/// What asked for a folder or a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reader {
    /// The panel, for the one open in it.
    Panel,
    /// The panel, for the images beside the one open in it.
    PanelImages,
    /// An image of a reply, by the generation it was asked for with ([`MediaEntry::Loading`]).
    Reply(u64),
}

pub(super) type FileReads = FileResponseRouter<Reader>;

/// The working servers connected.
pub(super) fn connected(machines: &Machines) -> Vec<String> {
    let connected = machines.list.iter().filter(|machine| machine.connected);
    connected.map(|machine| machine.id.clone()).collect()
}

impl Root {
    /// Sends `message`, or says why it is not sent.
    pub(super) fn send_online(&self, message: &ClientToHub) -> Result<(), String> {
        match &self.screen {
            Screen::Connected(live) if matches!(live.link, Link::Online) => {
                live.send(message).map_err(|error| error.to_string())
            }
            _ => Err(i18n::text(UNCONNECTED).into()),
        }
    }

    /// Has `source` read for `reader`, a file in `encoding` or in any, unless it is being read already; or says why it
    /// is not read.
    pub(super) fn read_source(
        &mut self,
        source: FileSource,
        encoding: Option<&str>,
        reader: Reader,
    ) -> Result<(), String> {
        let message = match (&source, encoding) {
            (FileSource::File(key), Some(encoding)) => self.file_reads.ask_in(key.clone(), encoding, reader),
            _ => self.file_reads.ask(source.clone(), reader),
        };
        let sent = message.map_or(Ok(()), |message| self.send_online(&message));
        if sent.is_err() {
            // `reader` alone asked for it, just now.
            self.file_reads.unsent(&source);
        }
        sent
    }

    /// Takes gasho-hub's answer to a `file.get` or a `dir.get`.
    pub(super) fn file_answered(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        match self.file_reads.receive(&message) {
            Answered::Current(readers) => {
                for reader in readers {
                    if let Reader::Reply(generation) = reader
                        && let Some(at) = self.asked_by_reply(generation)
                    {
                        at.on(self, |root| root.reply_file_received(&message, cx));
                    }
                }
                self.panel_message(message, cx);
            }
            Answered::Outdated(Some(again)) => {
                if let Err(error) = self.send_online(&again) {
                    let readers = source_of(&message).map(|source| self.file_reads.unsent(&source));
                    self.not_read(readers.unwrap_or_default(), Some(&error), cx);
                }
            }
            Answered::Outdated(None) | Answered::Unasked => {}
        }
    }

    /// The working servers that went away, of those `connected` before: what they were asked for does not come.
    pub(super) fn files_lost_with(&mut self, connected: &[String], cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let still = self::connected(&live.machines);
        for machine in connected.iter().filter(|machine| !still.contains(machine)) {
            let readers = self.file_reads.machine_lost(machine);
            // The panel says that it is offline.
            self.not_read(readers, None, cx);
        }
    }

    /// Tells `readers` that what they asked for does not come: the panel says why, when it is told.
    fn not_read(&mut self, readers: Vec<Reader>, why: Option<&str>, cx: &mut Context<Self>) {
        for reader in readers {
            match reader {
                Reader::Panel => {
                    self.dock.update(cx, |dock, _| {
                        dock.files.loading = false;
                        dock.files.error = why.map(str::to_owned);
                    });
                    self.panel_shows(cx);
                }
                // The image is shown all the same, with no arrows.
                Reader::PanelImages => {}
                Reader::Reply(generation) => {
                    if let Some(at) = self.asked_by_reply(generation) {
                        at.on(self, |root| root.reply_file_unread(generation, cx));
                    }
                }
            }
        }
    }

    /// The conversation on the screen with the image asked for with `generation`, unless it was asked for again since.
    fn asked_by_reply(&self, generation: u64) -> Option<trial::Conversation> {
        trial::Conversation::find(self, |detail| {
            let mut asked = detail.asked_files.values();
            asked.any(|(_, asked)| *asked == generation)
        })
    }

    /// The image of the open conversation asked for with `generation` is its link.
    fn reply_file_unread(&mut self, generation: u64, cx: &mut Context<Self>) {
        let asked = self.detail_mut().and_then(|detail| {
            let mut asked = detail.asked_files.extract_if(|_, (_, asked)| *asked == generation);
            asked.next()
        });
        if let Some((_, (path, _))) = asked {
            self.media_done(&path, generation, MediaEntry::Failed, cx);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// Takes `event` as if the panel had asked for the file or the folder it brings, for the tests of what is shown of it.
    pub(super) fn answered_for_test(&mut self, event: gasho_gpui::ws::Event, cx: &mut Context<Self>) {
        if let gasho_gpui::ws::Event::Message(message) = &event
            && let Some(source) = source_of(message)
        {
            let _ = self.file_reads.ask(source, Reader::Panel);
        }
        self.ws_event(event, cx);
    }
}

/// What `message` is the answer for.
fn source_of(message: &HubToClient) -> Option<FileSource> {
    let (HubToClient::Dir {
        machine,
        session_id,
        path,
        ..
    }
    | HubToClient::File {
        machine,
        session_id,
        path,
        ..
    }) = message
    else {
        return None;
    };
    let key = FileKey {
        machine: machine.clone(),
        session_id: session_id.clone(),
        path: path.clone(),
    };
    Some(match message {
        HubToClient::Dir { .. } => FileSource::Folder(key),
        _ => FileSource::File(key),
    })
}
