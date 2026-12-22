// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which pieces of a code are its comments, its strings, its keywords and so on, read by syntect with bat's syntaxes
//! (`two-face`). It is read a few lines at a time from its start ([`Colors::next_step`]), for the screens to run each step
//! away from them and draw what is read so far.

use std::ops::Range;
use std::sync::LazyLock;

use gpui::SharedString;
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};

#[cfg(test)]
mod tests;

/// Reads each line with its `\n`, which some of its syntaxes tell the end of a comment by.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// How many bytes a step reads: few at first, for the top of the text to be in its colors soon, then as many as were
/// read, up to the most, which takes half a second in the slowest syntaxes (TypeScript's).
const FIRST_STEP: usize = 4 * 1024;
const LONGEST_STEP: usize = 64 * 1024;

/// A line longer than this stays in one color: a step ends only between lines, and a minified file can be one line.
const LONGEST_LINE: usize = 10_000;

/// The places the reading can go on from are at least this far apart, but for the last.
const MARKS_APART: usize = 4 * 1024;

/// What a piece of a code is, among what has a color of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Comment,
    String,
    Keyword,
    /// A number or another constant (`true`, `null`), and what is escaped in a string.
    Constant,
    Function,
    Type,
    /// The name of a tag, of an attribute, or of a key.
    Tag,
}

/// What a scope of syntect's says of the text in it.
#[derive(Clone, Copy)]
enum Says {
    Is(Kind),
    /// The scope around it tells what it is.
    AsAround,
    /// It has the text's own color, whatever is around it.
    Plain,
    /// An operator: one written as a word (`not`, `as`) is a keyword.
    Operator,
}

/// The first that is the start of a scope tells of it; a scope of none of them is as the one around it.
static SCOPES: LazyLock<Vec<(Scope, Says)>> = LazyLock::new(|| {
    use Kind::*;
    [
        ("comment", Says::Is(Comment)),
        ("punctuation.definition.comment", Says::AsAround),
        ("punctuation.definition.constant", Says::AsAround),
        ("punctuation.definition.string", Says::AsAround),
        ("punctuation.separator.decimal", Says::AsAround),
        // YAML's words with no quotes.
        ("string.unquoted", Says::AsAround),
        ("string", Says::Is(String)),
        ("constant", Says::Is(Constant)),
        ("keyword.operator", Says::Operator),
        ("punctuation", Says::Plain),
        ("keyword", Says::Is(Keyword)),
        ("storage", Says::Is(Keyword)),
        ("entity.name.function", Says::Is(Function)),
        ("support.function", Says::Is(Function)),
        ("variable.function", Says::Is(Function)),
        ("entity.name.tag", Says::Is(Tag)),
        ("entity.other.attribute-name", Says::Is(Tag)),
        ("support.type.property-name", Says::Is(Tag)),
        ("entity.name", Says::Is(Type)),
        ("support.type", Says::Is(Type)),
        ("support.class", Says::Is(Type)),
        ("variable", Says::Plain),
        // A code in a string or in a tag.
        ("meta.template.expression", Says::Plain),
        ("meta.embedded", Says::Plain),
    ]
    .into_iter()
    .map(|(scope, says)| (Scope::new(scope).expect("a scope's name"), says))
    .collect()
});

/// What `text` is, in the scopes `scopes`, the outermost first.
fn kind_of(scopes: &[Scope], text: &str) -> Option<Kind> {
    for scope in scopes.iter().rev() {
        let says = SCOPES
            .iter()
            .find(|(start, _)| start.is_prefix_of(*scope))
            .map_or(Says::AsAround, |(_, says)| *says);
        match says {
            Says::Is(kind) => return Some(kind),
            Says::AsAround => {}
            Says::Plain => return None,
            Says::Operator => {
                return text
                    .starts_with(|c: char| c.is_ascii_alphabetic())
                    .then_some(Kind::Keyword);
            }
        }
    }
    None
}

/// What tells a code's language.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    /// The path of its file: its whole name (`Dockerfile`), or its extension.
    OfFile(String),
    /// What a code block is said to be in: a language's name, or the extension of its files.
    Named(String),
}

/// The names and the extensions the syntaxes do not have, and one of the same language they have.
const ALIASES: [(&str, &str); 24] = [
    ("cjs", "js"),
    ("console", "sh"),
    ("csharp", "cs"),
    ("docker", "dockerfile"),
    ("fsharp", "fs"),
    ("golang", "go"),
    ("json5", "json"),
    ("jsonc", "json"),
    ("jsonl", "json"),
    ("jsx", "tsx"),
    ("mdx", "md"),
    ("mjs", "js"),
    ("ndjson", "json"),
    ("node", "js"),
    ("objc", "m"),
    ("objectivec", "m"),
    ("plist", "xml"),
    ("postcss", "css"),
    ("python3", "py"),
    ("shell", "sh"),
    ("shell-session", "sh"),
    ("shellscript", "sh"),
    ("webmanifest", "json"),
    ("xhtml", "html"),
];

impl Language {
    fn syntax(&self) -> Option<&'static SyntaxReference> {
        let known = |name: &str| {
            ALIASES
                .iter()
                .find(|(alias, _)| alias.eq_ignore_ascii_case(name))
                .map_or(name.to_owned(), |(_, known)| (*known).to_owned())
        };
        let syntax = match self {
            Self::OfFile(path) => {
                let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
                SYNTAXES.find_syntax_by_extension(name).or_else(|| {
                    let (_, extension) = name.rsplit_once('.')?;
                    SYNTAXES.find_syntax_by_extension(&known(extension))
                })
            }
            Self::Named(name) => SYNTAXES.find_syntax_by_token(&known(name)),
        };
        syntax.filter(|syntax| syntax.name != SYNTAXES.find_syntax_plain_text().name)
    }
}

/// Reads a code's lines, each from where the one before it left off.
#[derive(Clone)]
struct Reader {
    state: ParseState,
    scopes: ScopeStack,
}

impl Reader {
    /// None for a language not known.
    fn new(language: &Language) -> Option<Self> {
        Some(Self {
            state: ParseState::new(language.syntax()?),
            scopes: ScopeStack::new(),
        })
    }

    /// Reads `line`, which starts at `at` in its text, and adds its pieces to `pieces`; none once it cannot be read,
    /// nor what comes after it.
    fn read(&mut self, line: &str, at: usize, pieces: &mut Vec<Piece>) -> Option<()> {
        if line.len() > LONGEST_LINE {
            return Some(());
        }
        let changes = self.state.parse_line(line, &SYNTAXES).ok()?;
        let first = pieces.len();
        let end = line.trim_end_matches('\n').len();
        let mut add = |range: Range<usize>, scopes: &ScopeStack| {
            let range = range.start..range.end.min(end);
            if range.is_empty() {
                return;
            }
            let Some(kind) = line
                .get(range.clone())
                .and_then(|text| kind_of(scopes.as_slice(), text))
            else {
                return;
            };
            let (start, end) = ((at + range.start) as u32, (at + range.end) as u32);
            match pieces.get_mut(first..).and_then(|line| line.last_mut()) {
                Some(last) if last.end == start && last.kind == kind => last.end = end,
                _ => pieces.push(Piece { start, end, kind }),
            }
        };
        let mut start = 0;
        for (to, change) in &changes {
            add(start..*to, &self.scopes);
            start = start.max(*to);
            self.scopes.apply(change).ok()?;
        }
        add(start..line.len(), &self.scopes);
        Some(())
    }
}

/// The bytes of a text that are of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Piece {
    start: u32,
    end: u32,
    kind: Kind,
}

/// A line read: where it starts in the text, and the first of its pieces.
#[derive(Clone, Copy)]
struct Line {
    start: u32,
    first: u32,
}

/// A place between two lines the reading can go on from.
#[derive(Clone)]
struct Mark {
    at: usize,
    /// The lines before it.
    lines: usize,
    reader: Reader,
}

/// The colors of a text, as far as it is read.
#[derive(Clone)]
pub struct Colors {
    language: Language,
    text: SharedString,
    lines: Vec<Line>,
    pieces: Vec<Piece>,
    marks: Vec<Mark>,
    /// The bytes read, a last line with no `\n` among them.
    read: usize,
    /// There is no more to read, whatever is left: the language is not known, or the text cannot be read on.
    stopped: bool,
}

impl Colors {
    pub fn new(language: Language, text: SharedString) -> Self {
        Self {
            language,
            text,
            lines: Vec::new(),
            pieces: Vec::new(),
            marks: Vec::new(),
            read: 0,
            stopped: false,
        }
    }

    pub fn language(&self) -> &Language {
        &self.language
    }

    pub fn text(&self) -> &SharedString {
        &self.text
    }

    /// The text is now `text`: what it starts with as before keeps its colors, and the reading goes on from there, for
    /// a code that is still being written, or a file read again.
    pub fn set_text(&mut self, text: SharedString) {
        if self.text.len() == text.len() && (self.text.as_ptr() == text.as_ptr() || self.text == text) {
            // The next time, the same bytes tell it is.
            self.text = text;
            return;
        }
        let same = (self.text.bytes().zip(text.bytes()))
            .take_while(|(before, now)| before == now)
            .count();
        let same = text.floor_char_boundary(same);
        while self.marks.last().is_some_and(|mark| mark.at > same) {
            self.marks.pop();
        }
        self.lines
            .truncate(self.lines.partition_point(|line| line.start as usize <= same));
        self.pieces
            .truncate(self.pieces.partition_point(|piece| (piece.start as usize) < same));
        if let Some(last) = self.pieces.last_mut() {
            last.end = last.end.min(same as u32);
        }
        self.read = self.marks.last().map_or(0, |mark| mark.at);
        self.stopped = false;
        self.text = text;
    }

    /// What to read next; none once all of it is.
    pub fn next_step(&self) -> Option<Step> {
        if self.stopped || self.read == self.text.len() {
            return None;
        }
        let from = self.marks.last();
        let at = from.map_or(0, |mark| mark.at);
        Some(Step {
            language: self.language.clone(),
            text: self.text.clone(),
            at,
            lines: from.map_or(0, |mark| mark.lines),
            reader: from.map(|mark| mark.reader.clone()),
            most: at.clamp(FIRST_STEP, LONGEST_STEP),
        })
    }

    /// Takes what a step read, unless the text has become another there meanwhile. Whether the text's colors changed.
    pub fn take(&mut self, read: Read) -> bool {
        let bytes = read.from..read.to;
        if self.marks.last().map_or(0, |mark| mark.at) != read.from
            || self.text.as_bytes().get(bytes.clone()) != read.text.as_bytes().get(bytes)
        {
            return false;
        }
        let first = self
            .lines
            .get(read.lines_before)
            .map_or(self.pieces.len(), |line| line.first as usize);
        let changed = self.pieces[first..] != read.pieces[..];
        self.pieces.truncate(first);
        self.lines.truncate(read.lines_before);
        self.lines.extend(read.lines.iter().map(|line| Line {
            first: line.first + first as u32,
            ..*line
        }));
        self.pieces.extend(read.pieces);
        self.read = read.to;
        self.stopped = read.next.is_none();
        if let [.., before, last] = &self.marks[..]
            && last.at - before.at < MARKS_APART
        {
            self.marks.pop();
        }
        self.marks.extend(read.next);
        changed
    }

    /// The pieces of the line `line` (from 0) with a color, by their bytes in it.
    pub fn line(&self, line: usize) -> impl Iterator<Item = (Range<usize>, Kind)> {
        let of = self.lines.get(line).map(|of| {
            let end = self
                .lines
                .get(line + 1)
                .map_or(self.pieces.len(), |next| next.first as usize);
            (of.start, &self.pieces[of.first as usize..end])
        });
        let (start, pieces) = of.unwrap_or_default();
        pieces
            .iter()
            .map(move |piece| ((piece.start - start) as usize..(piece.end - start) as usize, piece.kind))
    }

    /// The pieces of the whole text with a color.
    pub fn all(&self) -> impl Iterator<Item = (Range<usize>, Kind)> {
        self.pieces
            .iter()
            .map(|piece| (piece.start as usize..piece.end as usize, piece.kind))
    }
}

/// A few lines of a text to read, away from the screens.
pub struct Step {
    language: Language,
    text: SharedString,
    at: usize,
    lines: usize,
    /// None at the text's start, before its language is looked for.
    reader: Option<Reader>,
    most: usize,
}

/// What a [`Step`] read.
pub struct Read {
    text: SharedString,
    from: usize,
    to: usize,
    lines_before: usize,
    lines: Vec<Line>,
    pieces: Vec<Piece>,
    /// Where the next step goes on; none where there is none.
    next: Option<Mark>,
}

impl Step {
    pub fn run(self) -> Read {
        let mut read = Read {
            from: self.at,
            to: self.at,
            lines_before: self.lines,
            lines: Vec::new(),
            pieces: Vec::new(),
            next: None,
            text: self.text,
        };
        let Some(mut reader) = self.reader.or_else(|| Reader::new(&self.language)) else {
            return read;
        };
        let (mut at, mut lines) = (self.at, self.lines);
        for line in read.text[self.at..].split_inclusive('\n') {
            if read.to - self.at >= self.most {
                break;
            }
            read.lines.push(Line {
                start: read.to as u32,
                first: read.pieces.len() as u32,
            });
            if line.ends_with('\n') {
                if reader.read(line, read.to, &mut read.pieces).is_none() {
                    return read;
                }
                at = read.to + line.len();
                lines += 1;
            } else {
                // The last line may be still being written: it is read again once there is more of it.
                let _ = reader.clone().read(line, read.to, &mut read.pieces);
            }
            read.to += line.len();
        }
        read.next = Some(Mark { at, lines, reader });
        read
    }
}
