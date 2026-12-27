// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A unified diff read into its files, each with its lines and their numbers on both sides, as a plugin's part `diff`
//! gives it: what `git diff` writes, what GitHub gives as the patch of one file (from its first `@@`), or only lines
//! that start with `+` and `-`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Added,
    Removed,
    Context,
    /// `@@ -1,2 +1,3 @@`: where the lines after it are.
    Hunk,
    /// What the diff says of the file or of a line (「Binary files … differ」, `\ No newline at end of file`).
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub kind: LineKind,
    /// Its number in the file before, and in the one after: none where it is not in it, or where the diff does not say.
    pub old: Option<u32>,
    pub new: Option<u32>,
    /// Without the `+`, `-` or space it starts with.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct File {
    /// Its path after the change (before it, of one removed); none when the diff does not say.
    pub path: Option<String>,
    /// The path it had, of one renamed.
    pub from: Option<String>,
    pub added: usize,
    pub removed: usize,
    pub lines: Vec<Line>,
}

impl File {
    /// The largest number of a line it has.
    pub fn last_number(&self) -> Option<u32> {
        (self.lines.iter())
            .flat_map(|line| [line.old, line.new])
            .flatten()
            .max()
    }

    fn started(&self) -> bool {
        self.path.is_some() || !self.lines.is_empty()
    }
}

/// Where the next line of a hunk is on both sides (none past the last number there is), and how many of its lines are
/// still to come.
struct Hunk {
    old: Option<u32>,
    new: Option<u32>,
    old_left: u32,
    new_left: u32,
}

/// `-1,2` (or `+1`): from which line, and how many.
fn side(range: &str, sign: char) -> Option<(u32, u32)> {
    let range = range.strip_prefix(sign)?;
    match range.split_once(',') {
        Some((from, count)) => Some((from.parse().ok()?, count.parse().ok()?)),
        None => Some((range.parse().ok()?, 1)),
    }
}

impl Hunk {
    fn read(line: &str) -> Option<Hunk> {
        let mut parts = line.strip_prefix("@@ ")?.split(' ');
        let (old, old_left) = side(parts.next()?, '-')?;
        let (new, new_left) = side(parts.next()?, '+')?;
        parts.next().filter(|end| *end == "@@")?;
        Some(Hunk {
            old: Some(old),
            new: Some(new),
            old_left,
            new_left,
        })
    }

    fn done(&self) -> bool {
        self.old_left == 0 && self.new_left == 0
    }
}

/// The number of the line at `next`, which the one after it is at then.
fn number(next: &mut Option<u32>) -> Option<u32> {
    let number = *next;
    *next = number.and_then(|number| number.checked_add(1));
    number
}

/// The path of a `---` or `+++` line: without its `a/` or `b/` and what follows a tab; none for `/dev/null`.
fn path_of(said: &str) -> Option<String> {
    let said = said.split('\t').next().unwrap_or_default().trim_end();
    let path = unquoted(said);
    if path == "/dev/null" || path.is_empty() {
        return None;
    }
    let bare = path.strip_prefix("a/").or_else(|| path.strip_prefix("b/"));
    Some(bare.map_or(path.clone(), str::to_owned))
}

/// A path as git quotes one that is not of plain ASCII (`"a/\343\201\202"`).
fn unquoted(said: &str) -> String {
    let Some(inner) = said.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return said.to_owned();
    };
    let mut bytes = Vec::with_capacity(inner.len());
    let mut rest = inner.bytes().peekable();
    while let Some(byte) = rest.next() {
        if byte != b'\\' {
            bytes.push(byte);
            continue;
        }
        match rest.next() {
            Some(digit @ b'0'..=b'7') => {
                let mut code = u32::from(digit - b'0');
                for _ in 0..2 {
                    if let Some(digit) = rest.next_if(|b| (b'0'..=b'7').contains(b)) {
                        code = code * 8 + u32::from(digit - b'0');
                    }
                }
                bytes.push(code as u8);
            }
            Some(b't') => bytes.push(b'\t'),
            Some(b'n') => bytes.push(b'\n'),
            Some(other) => bytes.push(other),
            None => {}
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The path both sides of `diff --git a/x b/x` say, for a file whose change has no `---` and `+++` (its mode, a binary).
fn path_of_git(said: &str) -> Option<String> {
    let half = said.len().checked_sub(1)? / 2;
    let (old, new) = (said.get(..half)?, said.get(half + 1..)?);
    let (old, new) = (path_of(old)?, path_of(new)?);
    (old == new).then_some(new)
}

/// The files of `diff`, in its order.
pub fn read(diff: &str) -> Vec<File> {
    let mut files: Vec<File> = Vec::new();
    let mut file = File::default();
    let mut hunk: Option<Hunk> = None;
    let mut lines = diff.lines().peekable();
    // What says of the file rather than of its lines (`index …`, `new file mode …`) is over at the first hunk.
    let mut of_git = false;
    while let Some(line) = lines.next() {
        // Also within a hunk that was cut short: a line of one starts with its sign.
        if let Some(said) = line.strip_prefix("diff --git ") {
            next(&mut files, &mut file);
            file.path = path_of_git(said);
            (hunk, of_git) = (None, true);
            continue;
        }
        let in_hunk = hunk.as_ref().is_some_and(|hunk| !hunk.done());
        if !in_hunk {
            if let Some(said) = line.strip_prefix("--- ")
                && lines.peek().is_some_and(|next| next.starts_with("+++ "))
            {
                if !file.lines.is_empty() {
                    next(&mut files, &mut file);
                }
                let new = lines.next().and_then(|next| path_of(&next[4..]));
                let old = path_of(said);
                if file.from.is_none() && old != new && new.is_some() {
                    file.from = old.clone();
                }
                file.path = new.or(old).or(file.path.take());
                (hunk, of_git) = (None, false);
                continue;
            }
            // One side alone says the file too.
            if line.starts_with("--- ") || line.starts_with("+++ ") {
                file.path = path_of(&line[4..]).or(file.path.take());
                continue;
            }
            if let Some(read) = Hunk::read(line) {
                hunk = Some(read);
                of_git = false;
                push(&mut file, LineKind::Hunk, None, None, line);
                continue;
            }
            if of_git {
                if let Some(from) = line.strip_prefix("rename from ") {
                    file.from = Some(unquoted(from));
                } else if let Some(to) = line.strip_prefix("rename to ") {
                    file.path = Some(unquoted(to));
                } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
                    push(&mut file, LineKind::Note, None, None, line);
                }
                continue;
            }
        }
        let numbered = hunk.as_mut();
        match line.as_bytes().first() {
            Some(b'+') => {
                let new = numbered.and_then(|hunk| {
                    hunk.new_left = hunk.new_left.saturating_sub(1);
                    number(&mut hunk.new)
                });
                file.added += 1;
                push(&mut file, LineKind::Added, None, new, &line[1..]);
            }
            Some(b'-') => {
                let old = numbered.and_then(|hunk| {
                    hunk.old_left = hunk.old_left.saturating_sub(1);
                    number(&mut hunk.old)
                });
                file.removed += 1;
                push(&mut file, LineKind::Removed, old, None, &line[1..]);
            }
            Some(b'\\') => push(&mut file, LineKind::Note, None, None, line),
            _ => {
                let (old, new) = match numbered {
                    Some(hunk) => {
                        hunk.old_left = hunk.old_left.saturating_sub(1);
                        hunk.new_left = hunk.new_left.saturating_sub(1);
                        (number(&mut hunk.old), number(&mut hunk.new))
                    }
                    None => (None, None),
                };
                push(
                    &mut file,
                    LineKind::Context,
                    old,
                    new,
                    line.strip_prefix(' ').unwrap_or(line),
                );
            }
        }
    }
    next(&mut files, &mut file);
    files
}

fn next(files: &mut Vec<File>, file: &mut File) {
    let done = std::mem::take(file);
    if done.started() {
        files.push(done);
    }
}

fn push(file: &mut File, kind: LineKind, old: Option<u32>, new: Option<u32>, text: &str) {
    file.lines.push(Line {
        kind,
        old,
        new,
        text: text.to_owned(),
    });
}
