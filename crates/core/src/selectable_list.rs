// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The highlight of a list picked from with the keys while a query narrows it, as the command palette's and the message
//! box's "/" and ":" lists: which row it is on, and whether Esc closed the list. It holds no rows, only how many can be
//! picked; what picking one does is the caller's.

/// Where the highlight is when a list opens, and again at each new query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// On the first row.
    First,
    /// On none until ↑↓ or the pointer choose one: Enter is not the list's until then.
    Unpicked,
}

/// A key a list takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Escape,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The highlight went to this row, which is to be scrolled to.
    Moved(usize),
    /// This row is picked. The list stays as it is: some rows cannot be done, and leave it open.
    Picked(usize),
    /// The list closed.
    Closed,
    /// Nothing: the key is for what is behind the list.
    Ignored,
}

/// A list of rows that a query of type `Q` narrows. It is closed for the query Esc closed it at, and open at any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectableList<Q> {
    start: Start,
    query: Q,
    rows: usize,
    /// The row last highlighted. It may be past the last row, where rows went since: [`Self::highlighted`] is the one
    /// shown, and this its place once they are back.
    place: Option<usize>,
    closed_at: Option<Q>,
}

impl<Q: Clone + PartialEq> SelectableList<Q> {
    /// An open list of the `rows` rows `query` finds.
    pub fn new(start: Start, query: Q, rows: usize) -> Self {
        Self {
            start,
            query,
            rows,
            place: start.place(),
            closed_at: None,
        }
    }

    /// Takes the `rows` rows `query` finds now. A new query starts the highlight over; rows that come and go under the
    /// same one leave it at its place, or at the last row while there are fewer. Whether the query is a new one.
    pub fn show(&mut self, query: Q, rows: usize) -> bool {
        let new = query != self.query;
        if new {
            self.query = query;
            self.place = self.start.place();
        }
        self.rows = rows;
        new
    }

    /// Closes the list at `query`, as Esc does at the one it shows, which may be another: the list is then open, its
    /// highlight where it was, until `query` is shown.
    pub fn close_at(&mut self, query: Q) {
        self.closed_at = Some(query);
    }

    pub fn is_open(&self) -> bool {
        self.closed_at.as_ref() != Some(&self.query)
    }

    /// The row to show highlighted: none while the list is closed or empty, or no row is chosen yet.
    pub fn highlighted(&self) -> Option<usize> {
        let last = self.rows.checked_sub(1).filter(|_| self.is_open())?;
        self.place.map(|at| at.min(last))
    }

    /// The pointer moved over `row`.
    pub fn point_at(&mut self, row: usize) {
        self.place = Some(row);
    }

    /// ↑↓ move the highlight round the ends, from none to the last or the first row; Enter picks the row highlighted;
    /// Esc closes the list.
    pub fn press(&mut self, key: Key) -> Outcome {
        if !self.is_open() {
            return Outcome::Ignored;
        }
        let highlighted = self.highlighted();
        let to = match key {
            Key::Escape => {
                self.close_at(self.query.clone());
                return Outcome::Closed;
            }
            Key::Enter => return highlighted.map_or(Outcome::Ignored, Outcome::Picked),
            Key::Up | Key::Down if self.rows == 0 => return Outcome::Ignored,
            Key::Up => highlighted.unwrap_or(0).checked_sub(1).unwrap_or(self.rows - 1),
            Key::Down => highlighted.map_or(0, |at| (at + 1) % self.rows),
        };
        self.place = Some(to);
        Outcome::Moved(to)
    }
}

impl Start {
    fn place(self) -> Option<usize> {
        match self {
            Self::First => Some(0),
            Self::Unpicked => None,
        }
    }
}

/// How keyboard navigation behaves at the first and last rows of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// Past the last row wraps to the first, and before the first wraps to the last.
    Wrap,
    /// Clamps at the first and last rows.
    Stop,
}

/// Computes the next highlighted row for `"up"`, `"down"`, `"home"`, or `"end"`.
/// Returns `None` when `len == 0` or `key` is not a list navigation key.
pub fn step_row(current: Option<usize>, len: usize, key: &str, ends: Ends) -> Option<usize> {
    step_row_where(current, len, key, ends, |_| true)
}

/// Like [`step_row`], skipping rows where `enabled` returns `false`.
pub fn step_row_where(
    current: Option<usize>,
    len: usize,
    key: &str,
    ends: Ends,
    enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let clamped = current.map(|at| at.min(len - 1));
    match key {
        "home" => (0..len).find(|&i| enabled(i)),
        "end" => (0..len).rev().find(|&i| enabled(i)),
        "down" => match clamped {
            None => (0..len).find(|&i| enabled(i)),
            Some(at) => match ends {
                Ends::Wrap => ((at + 1)..len).chain(0..=at).find(|&i| enabled(i)),
                Ends::Stop => ((at + 1)..len)
                    .find(|&i| enabled(i))
                    .or_else(|| enabled(at).then_some(at)),
            },
        },
        "up" => match clamped {
            None => (0..len).rev().find(|&i| enabled(i)),
            Some(at) => match ends {
                Ends::Wrap => (0..at).rev().chain((at..len).rev()).find(|&i| enabled(i)),
                Ends::Stop => (0..at)
                    .rev()
                    .find(|&i| enabled(i))
                    .or_else(|| enabled(at).then_some(at)),
            },
        },
        _ => None,
    }
}
