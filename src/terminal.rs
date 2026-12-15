// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! One terminal a built-in plugin opens: the login shell of a session's folder, which gasho-daemon keeps running and
//! gasho-hub relays to this connection only (`terminal.*`, Gasho.Hub's `docs/terminal.md`). As gasho-web's
//! `lib/terminals.ts`: opened at the size it is drawn at, keys typed while it opens sent once it is open, and opened
//! again after a new connection to gasho-hub, which draws the screen again (`reset`). The screen is kept by `vt100`.

use std::num::NonZeroU16;

use crate::state::{ClientToHub, HubToClient};

/// What this app's `terminal.open` request IDs start with, to tell its answers from other ones.
pub const REQUEST_PREFIX: &str = "gpui-terminal-";
/// The lines kept above the screen: what gasho-daemon draws again on a reattach.
const SCROLLBACK: usize = 1000;
/// What gasho-hub takes for one `terminal.input`.
const INPUT_MAX_BYTES: usize = 64 * 1024;

/// A terminal's size as gasho-hub takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    cols: u16,
    rows: u16,
}

impl Size {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols: cols.clamp(2, 500),
            rows: rows.clamp(1, 200),
        }
    }

    fn dimensions(self) -> (NonZeroU16, NonZeroU16) {
        (NonZeroU16::new(self.rows).unwrap(), NonZeroU16::new(self.cols).unwrap())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    /// To be opened once it can be: before it is drawn, or after the connection to gasho-hub went away.
    Waiting,
    Opening {
        request_id: String,
        size: Size,
    },
    /// Open: gasho-hub's ID of it.
    Open(String),
    /// Not opened, for people.
    Failed(String),
    /// The shell ended or the terminal was closed on the way, for people.
    Exited(String),
}

pub struct Terminal {
    pub status: Status,
    size: Size,
    parser: vt100::Parser,
    /// Keys typed while it was opening: sent once it is open.
    queued: String,
}

impl Default for Terminal {
    fn default() -> Self {
        let size = Size::new(80, 24);
        let (rows, cols) = size.dimensions();
        Self {
            status: Status::Waiting,
            size,
            parser: vt100::Parser::new(rows, cols, SCROLLBACK),
            queued: String::new(),
        }
    }
}

impl Terminal {
    pub fn open(&mut self, request_id: String, plugin: String, machine: String, session_id: String) -> ClientToHub {
        self.status = Status::Opening {
            request_id: request_id.clone(),
            size: self.size,
        };
        ClientToHub::TerminalOpen {
            request_id,
            plugin,
            machine,
            session_id,
            cols: self.size.cols,
            rows: self.size.rows,
        }
    }

    pub fn pending(&self, request: &str) -> bool {
        matches!(&self.status, Status::Opening { request_id, .. } if request_id == request)
    }

    /// It did not open, or it stopped: the keys waiting for it go.
    pub fn fail(&mut self, error: String) {
        self.status = Status::Failed(error);
        self.queued.clear();
    }

    /// The connection to gasho-hub went away, which closes its terminals: opened again on the next one, if it was open
    /// or opening.
    pub fn disconnected(&mut self) {
        if matches!(self.status, Status::Opening { .. } | Status::Open(_)) {
            self.status = Status::Waiting;
        }
        self.queued.clear();
    }

    /// "開き直す" after it failed or exited.
    pub fn retry(&mut self) {
        if matches!(self.status, Status::Failed(_) | Status::Exited(_)) {
            self.status = Status::Waiting;
        }
    }

    /// Takes gasho-hub's message for it; what to send back (the size it changed to while opening, the keys typed then).
    pub fn receive(&mut self, message: HubToClient) -> Vec<ClientToHub> {
        match message {
            HubToClient::TerminalOpened {
                request_id,
                terminal,
                error,
                ..
            } if self.pending(&request_id) => match (terminal, error) {
                (Some(terminal), None) => {
                    let resized = matches!(self.status, Status::Opening { size, .. } if size != self.size);
                    self.status = Status::Open(terminal);
                    let queued = std::mem::take(&mut self.queued);
                    return resized
                        .then(|| self.resize_message())
                        .flatten()
                        .into_iter()
                        .chain(self.input(&queued))
                        .collect();
                }
                (_, error) => self.fail(error.unwrap_or_else(|| "ターミナルを開けませんでした。".into())),
            },
            HubToClient::TerminalOutput { terminal, data, reset } if self.id() == Some(&terminal) => {
                if reset {
                    let (rows, cols) = self.size.dimensions();
                    self.parser = vt100::Parser::new(rows, cols, SCROLLBACK);
                }
                self.parser.process(data.as_bytes());
            }
            HubToClient::TerminalExit { terminal, code, error } if self.id() == Some(&terminal) => {
                self.status = Status::Exited(match (error, code) {
                    (Some(error), _) => format!("ターミナルが終了しました：{error}"),
                    (None, Some(code)) => format!("シェルが終了しました（終了コード {code}）。"),
                    (None, None) => "シェルが終了しました。".into(),
                });
            }
            _ => {}
        }
        Vec::new()
    }

    pub fn size(&self) -> Size {
        self.size
    }

    /// The size it is drawn at; what to send when it changed while open.
    pub fn resize(&mut self, size: Size) -> Option<ClientToHub> {
        if size == self.size {
            return None;
        }
        self.size = size;
        let (rows, cols) = size.dimensions();
        self.parser.set_size(rows, cols);
        self.resize_message()
    }

    fn resize_message(&self) -> Option<ClientToHub> {
        Some(ClientToHub::TerminalResize {
            terminal: self.id()?.into(),
            cols: self.size.cols,
            rows: self.size.rows,
        })
    }

    pub fn id(&self) -> Option<&str> {
        match &self.status {
            Status::Open(id) => Some(id),
            _ => None,
        }
    }

    pub fn screen(&self) -> &vt100::Screen {
        self.parser.screen()
    }

    /// Scrolls back (positive) or forward (negative) through the lines above the screen.
    pub fn scroll(&mut self, rows: isize) {
        let screen = self.parser.screen_mut();
        screen.set_scrollback(screen.scrollback().saturating_add_signed(rows));
    }

    /// Keys typed (a paste too): the inputs to send, cut where gasho-hub takes them. Kept while it opens, dropped while
    /// it is neither open nor opening.
    pub fn type_keys(&mut self, data: &str) -> Vec<ClientToHub> {
        if matches!(self.status, Status::Opening { .. }) {
            self.queued.push_str(data);
        }
        self.input(data)
    }

    fn input(&self, mut data: &str) -> Vec<ClientToHub> {
        let Some(terminal) = self.id() else {
            return Vec::new();
        };
        let mut inputs = Vec::new();
        while !data.is_empty() {
            let mut end = data.len().min(INPUT_MAX_BYTES);
            while !data.is_char_boundary(end) {
                end -= 1;
            }
            let (chunk, rest) = data.split_at(end);
            data = rest;
            inputs.push(ClientToHub::TerminalInput {
                terminal: terminal.into(),
                data: chunk.into(),
            });
        }
        inputs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(request_id: &str, terminal: Option<&str>, error: Option<&str>) -> HubToClient {
        HubToClient::TerminalOpened {
            request_id: request_id.into(),
            machine: "m1".into(),
            terminal: terminal.map(Into::into),
            error: error.map(Into::into),
        }
    }

    fn open(terminal: &mut Terminal) {
        terminal.open("r1".into(), "p".into(), "m1".into(), "s1".into());
    }

    #[test]
    fn keys_typed_while_opening_follow_the_size_once_it_opens() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        assert!(terminal.type_keys("ls\r").is_empty());
        assert!(terminal.resize(Size::new(100, 30)).is_none());
        assert_eq!(
            terminal.receive(opened("r1", Some("t1"), None)),
            vec![
                ClientToHub::TerminalResize {
                    terminal: "t1".into(),
                    cols: 100,
                    rows: 30
                },
                ClientToHub::TerminalInput {
                    terminal: "t1".into(),
                    data: "ls\r".into()
                },
            ]
        );
        assert_eq!(terminal.type_keys("x").len(), 1);
    }

    #[test]
    fn a_refused_open_shows_why_and_drops_the_keys() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.type_keys("ls\r");
        assert!(terminal.receive(opened("r1", None, Some("上限です"))).is_empty());
        assert_eq!(terminal.status, Status::Failed("上限です".into()));
        terminal.retry();
        open(&mut terminal);
        assert_eq!(terminal.receive(opened("r1", Some("t1"), None)), vec![]);
    }

    #[test]
    fn a_long_paste_is_cut_between_characters() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t1"), None));
        let paste = "あ".repeat(INPUT_MAX_BYTES / 3 + 1);
        let inputs = terminal.type_keys(&paste);
        let chunks: Vec<_> = inputs
            .iter()
            .map(|m| match m {
                ClientToHub::TerminalInput { data, .. } => data.as_str(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].len() <= INPUT_MAX_BYTES);
        assert_eq!(chunks.concat(), paste);
    }

    #[test]
    fn a_disconnect_opens_it_again_but_not_after_it_exited() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t1"), None));
        terminal.disconnected();
        assert_eq!(terminal.status, Status::Waiting);
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t2"), None));
        terminal.receive(HubToClient::TerminalExit {
            terminal: "t2".into(),
            code: Some(0),
            error: None,
        });
        terminal.disconnected();
        assert_eq!(
            terminal.status,
            Status::Exited("シェルが終了しました（終了コード 0）。".into())
        );
    }
}
