// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which pieces of a code are its comments, its strings, its keywords and so on, read by syntect with bat's syntaxes
//! (`two-face`). It is read a few lines at a time from its start ([`Colors::next_step`]), for the screens to run each step
//! away from them and draw what is read so far.

use std::collections::HashMap;
use std::ops::{Deref, Range};
use std::sync::LazyLock;
use std::time::Duration;

use gpui::SharedString;
use syntect::parsing::{ParseState, Scope, ScopeStack, ScopeStackOp, SyntaxReference, SyntaxSet};
use web_time::Instant;

#[cfg(test)]
mod tests;

/// Reads each line with its `\n`, which some of its syntaxes tell the end of a comment by.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// How many bytes a step reads: few at first, for the top of the text to be in its colors soon, then as many as were
/// read, up to the most, which takes an eighth of a second in the slowest syntaxes (TypeScript's): a code that comes in
/// view meanwhile waits for it.
const FIRST_STEP: usize = 4 * 1024;
const LONGEST_STEP: usize = 16 * 1024;

/// How long a step takes at most, but for a line that takes longer by itself: on the web, whose one thread draws the
/// screens too.
const STEP_TIME: Option<Duration> = if cfg!(target_family = "wasm") {
    Some(Duration::from_millis(8))
} else {
    None
};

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
    /// A line a diff adds, and one it removes.
    Inserted,
    Deleted,
}

/// What a scope of syntect's says of the text in it.
#[derive(Clone, Copy)]
enum Says {
    Is(Kind),
    /// The scope around it tells what it is.
    AsAround,
    /// It has the text's own color, whatever is around it but for [`WHOLE`].
    Plain,
    /// A keyword where it is written as a word (`not`, `#include`): one of signs alone (`==`, F#'s `(`) has the text's
    /// own color.
    Word,
}

/// The first that is the start of a scope tells of it; a scope of none of them is as the one around it.
static SCOPES: LazyLock<Vec<(Scope, Says)>> = LazyLock::new(|| {
    use Kind::*;
    [
        ("comment", Says::Is(Comment)),
        ("punctuation.definition.comment", Says::AsAround),
        ("punctuation.definition.constant", Says::AsAround),
        ("punctuation.definition.deleted", Says::AsAround),
        ("punctuation.definition.from-file", Says::AsAround),
        ("punctuation.definition.inserted", Says::AsAround),
        ("punctuation.definition.to-file", Says::AsAround),
        ("punctuation.definition.string", Says::AsAround),
        ("punctuation.separator.decimal", Says::AsAround),
        ("markup.deleted", Says::Is(Deleted)),
        ("markup.inserted", Says::Is(Inserted)),
        // The names of a diff's files, which a line of `-- ` removed is taken for, and one of `++ ` added.
        ("meta.header.from-file", Says::Is(Deleted)),
        ("meta.header.to-file", Says::Is(Inserted)),
        ("string.unquoted.heredoc", Says::Is(String)),
        // YAML's words with no quotes.
        ("string.unquoted", Says::AsAround),
        ("string", Says::Is(String)),
        ("constant", Says::Is(Constant)),
        // The words CSS has for a value, and `Math.PI`.
        ("support.constant", Says::Is(Constant)),
        ("punctuation", Says::Plain),
        ("keyword", Says::Word),
        // Swift's `do` and `catch`, as its syntax spells it.
        ("kewyord", Says::Is(Keyword)),
        // Go's names of types: its keywords are `storage.type.keyword`.
        ("storage.type.go", Says::Is(Type)),
        ("storage", Says::Is(Keyword)),
        ("entity.name.function", Says::Is(Function)),
        ("entity.name.macro", Says::Is(Function)),
        // Swift's.
        ("entity.type.function", Says::Is(Function)),
        ("support.function", Says::Is(Function)),
        ("support.macro", Says::Is(Function)),
        ("variable.function", Says::Is(Function)),
        ("entity.name.tag", Says::Is(Tag)),
        ("entity.other.attribute-name", Says::Is(Tag)),
        ("entity.other.pseudo-class", Says::Is(Tag)),
        ("entity.other.pseudo-element", Says::Is(Tag)),
        ("support.type.property-name", Says::Is(Tag)),
        ("support.type.vendor-prefix", Says::AsAround),
        ("entity.name", Says::Is(Type)),
        ("entity.other.inherited-class", Says::Is(Type)),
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

/// The keys of JSON and of TOML, which can be strings as well.
static KEYS: LazyLock<[Scope; 2]> = LazyLock::new(|| {
    ["meta.mapping.key.json", "meta.tag.key.toml"].map(|key| Scope::new(key).expect("a scope's name"))
});

/// What is of one kind, the signs and the names in it too: `0x1f`, `&amp;`, a comment with `@param {string} name`.
static WHOLE: LazyLock<[Scope; 2]> =
    LazyLock::new(|| ["comment", "constant"].map(|whole| Scope::new(whole).expect("a scope's name")));

/// The names of CSS's properties and values: its syntax finds the ones it knows in others too, as `filter` in
/// `backdrop-filter`, and all of the name is of that kind.
static NAMES: LazyLock<[Scope; 3]> = LazyLock::new(|| {
    [
        "support.type.property-name",
        "support.constant.property-value",
        "support.constant.font-name",
    ]
    .map(|name| Scope::new(name).expect("a scope's name"))
});

/// The colon after a key of YAML's. The key itself is told of by what it is written as: a string, a number, or a word
/// that is a constant elsewhere (`on`).
static YAML_COLON: LazyLock<Scope> =
    LazyLock::new(|| Scope::new("punctuation.separator.key-value.mapping.yaml").expect("a scope's name"));

/// The scopes of the head of a function of Swift's, and of what it returns. Its syntax ends them with the function's
/// body alone, and one in a protocol has none: they go on over what comes after it, comments too, in no color. That is
/// read from a start of its own.
static SWIFT_HEAD: LazyLock<[Scope; 3]> = LazyLock::new(|| {
    [
        "source.swift",
        "meta.function-declaration.swift",
        "meta.function-result.swift",
    ]
    .map(|name| Scope::new(name).expect("a scope's name"))
});

/// What a line that goes on with the head of a function of Swift's starts with.
const SWIFT_HEAD_GOES_ON: [&str; 6] = ["->", "async", "rethrows", "throws", "where", "{"];

/// What `text` is, in the scopes `scopes`, the outermost first.
fn kind_of(scopes: &[Scope], text: &str) -> Option<Kind> {
    let is_in = |of: &[Scope]| scopes.iter().any(|around| of.iter().any(|of| of.is_prefix_of(*around)));
    for scope in scopes.iter().rev() {
        let says = SCOPES
            .iter()
            .find(|(start, _)| start.is_prefix_of(*scope))
            .map_or(Says::AsAround, |(_, says)| *says);
        match says {
            Says::Is(Kind::String) if is_in(KEYS.as_slice()) => return Some(Kind::Tag),
            Says::Is(kind) => return Some(kind),
            Says::Word if text.contains(|c: char| c.is_ascii_alphabetic()) => return Some(Kind::Keyword),
            Says::Plain | Says::Word if !is_in(WHOLE.as_slice()) => return None,
            Says::AsAround | Says::Plain | Says::Word => {}
        }
    }
    None
}

/// What tells a code's language.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    /// The path of its file: its whole name (`Dockerfile`), or its extension.
    OfFile(String),
    /// What a code block is said to be in: a language's name, or the extension of its files. More may come after it
    /// (`ts:src/app.ts`, `rust,ignore`).
    Named(String),
}

/// The names and the extensions the syntaxes do not have, or have of another language or of less of it, and one they
/// have that the code is read by. JavaScript is read by TypeScript's syntax with tags: by its own, a closing tag starts a
/// regular expression, which goes on over the lines after it.
const ALIASES: [(&str, &str); 39] = [
    ("batch", "bat"),
    ("cjs", "tsx"),
    ("csharp", "cs"),
    ("docker", "dockerfile"),
    ("elisp", "lisp"),
    ("fortran", "f90"),
    ("fs", "fsx"),
    ("fsharp", "fsx"),
    ("golang", "go"),
    ("graphviz", "dot"),
    ("h", "cpp"),
    ("javascript", "tsx"),
    ("js", "tsx"),
    ("json5", "json"),
    ("jsonc", "json"),
    ("jsonl", "json"),
    ("jsx", "tsx"),
    ("mdx", "md"),
    ("mjs", "tsx"),
    ("mysql", "sql"),
    ("ndjson", "json"),
    ("node", "tsx"),
    ("obj-c", "m"),
    ("objc", "m"),
    ("objectivec", "m"),
    ("pgsql", "sql"),
    ("plist", "xml"),
    ("plsql", "sql"),
    ("postcss", "css"),
    ("postgres", "sql"),
    ("postgresql", "sql"),
    ("python3", "py"),
    ("shell", "sh"),
    ("shellscript", "sh"),
    ("sqlite", "sql"),
    ("tsql", "sql"),
    ("vimscript", "vim"),
    ("webmanifest", "json"),
    ("xhtml", "html"),
];

/// What `named`, all that is after a block's fence, names its language by.
pub fn language_of(named: &str) -> &str {
    let end = named.find(|c: char| !(c.is_ascii_alphanumeric() || "_+#.-".contains(c)));
    &named[..end.unwrap_or(named.len())]
}

/// How many bytes `a` and `b` have in common from their start, and how many from their end after those.
pub fn alike(a: &str, b: &str) -> (usize, usize) {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let above = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let under = (a[above..].iter().rev().zip(b[above..].iter().rev()))
        .take_while(|(a, b)| a == b)
        .count();
    (above, under)
}

/// The line of `text` that starts at `at`, without its `\n`.
fn line_at(text: &str, at: usize) -> &str {
    text[at..].split('\n').next().unwrap_or_default()
}

/// Adds the line that starts at `start` to `lines`, and to `pieces` those of the one that was at `was`, `of_line`, in its
/// first `most` bytes.
fn add_line(
    lines: &mut Vec<Line>,
    pieces: &mut Vec<Piece>,
    start: usize,
    (was, of_line): (usize, &[Piece]),
    most: usize,
) {
    lines.push(Line {
        start: start as u32,
        first: pieces.len() as u32,
    });
    let in_line = of_line
        .iter()
        .map(|piece| (piece.start as usize - was, piece.end as usize - was, piece.kind));
    pieces.extend(
        in_line
            .take_while(|(from, ..)| *from < most)
            .map(|(from, to, kind)| Piece {
                start: (start + from) as u32,
                end: (start + to.min(most)) as u32,
                kind,
            }),
    );
}

impl Language {
    /// The syntax `text`, a code in it, is read by.
    fn syntax(&self, text: &str) -> Option<&'static SyntaxReference> {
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
            Self::Named(name) => {
                let name = language_of(name);
                // PHP's syntax reads a page, whose code is in `<?php`.
                if name.eq_ignore_ascii_case("php") && !text.trim_start().starts_with('<') {
                    SYNTAXES.find_syntax_by_name("PHP Source")
                } else {
                    SYNTAXES.find_syntax_by_token(&known(name))
                }
            }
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
    /// Reads `text` from its start; none for a language not known.
    fn new(language: &Language, text: &str) -> Option<Self> {
        Some(Self {
            state: ParseState::new(language.syntax(text)?),
            scopes: ScopeStack::new(),
        })
    }

    /// Reads `line`, which starts at `at` in its text, and adds its pieces to `pieces`; none once it cannot be read,
    /// nor what comes after it.
    fn read(&mut self, line: &str, at: usize, pieces: &mut Vec<Piece>) -> Option<()> {
        if line.len() > LONGEST_LINE {
            return Some(());
        }
        let start = line.trim_start();
        if self.is_in_swift_head() && !SWIFT_HEAD_GOES_ON.iter().any(|word| start.starts_with(word)) {
            *self = Self::of_swift()?;
        }
        let comment = (line.match_indices('/').map(|(at, _)| at))
            .find(|at| line[at + 1..].starts_with(['/', '*']))
            .filter(|at| !line[..*at].trim_start().is_empty());
        if let Some(comment) = comment
            && (self.scopes.as_slice().first()).is_none_or(|scope| *scope == SWIFT_HEAD[0])
        {
            let (mut head, mut of_head) = (self.clone(), Vec::new());
            let is_read = head.read_part(&line[..comment], at, &mut of_head).is_some();
            if is_read && head.is_in_swift_head() {
                *self = Self::of_swift()?;
                pieces.extend(of_head);
                return self.read_part(&line[comment..], at + comment, pieces);
            }
        }
        self.read_part(line, at, pieces)
    }

    fn of_swift() -> Option<Self> {
        Self::new(&Language::Named("swift".to_owned()), "")
    }

    fn is_in_swift_head(&self) -> bool {
        let scopes = self.scopes.as_slice();
        scopes.len() > 1 && SWIFT_HEAD.starts_with(scopes)
    }

    /// Reads `line`, or a part of one, as its syntax alone tells.
    fn read_part(&mut self, line: &str, at: usize, pieces: &mut Vec<Piece>) -> Option<()> {
        // The syntaxes tell the end of a line by `\n` alone, and a Markdown file's code can have `\r\n`.
        let in_lf = line.strip_suffix("\r\n").map(|line| format!("{line}\n"));
        let line = in_lf.as_deref().unwrap_or(line);
        let changes = self.state.parse_line(line, &SYNTAXES).ok()?;
        let first = pieces.len();
        let end = line.trim_end_matches('\n').len();
        let add = |pieces: &mut Vec<Piece>, range: Range<usize>, scopes: &ScopeStack| {
            // The piece before it may be of a name that goes on in it.
            let after = |pieces: &[Piece]| pieces[first..].last().map_or(0, |last| last.end as usize - at);
            let mut range = range.start.max(after(pieces))..range.end.min(end);
            if range.is_empty() {
                return;
            }
            let scopes = scopes.as_slice();
            let Some(kind) = line.get(range.clone()).and_then(|text| kind_of(scopes, text)) else {
                return;
            };
            if let Some(scope) = scopes.last()
                && NAMES.iter().any(|name| name.is_prefix_of(*scope))
            {
                let in_name = |byte: &&u8| byte.is_ascii_alphanumeric() || **byte == b'-';
                let (before, under) = (&line.as_bytes()[..range.start], &line.as_bytes()[range.end..]);
                range.start -= before.iter().rev().take_while(in_name).count();
                range.end += under.iter().take_while(in_name).count();
                while pieces[first..]
                    .last()
                    .is_some_and(|last| last.start as usize >= at + range.start)
                {
                    pieces.pop();
                }
                range.start = range.start.max(after(pieces));
            }
            let (start, end) = ((at + range.start) as u32, (at + range.end) as u32);
            match pieces.get_mut(first..).and_then(|line| line.last_mut()) {
                Some(last) if last.end == start && last.kind == kind => last.end = end,
                _ => pieces.push(Piece { start, end, kind }),
            }
        };
        let mut start = 0;
        for (to, change) in &changes {
            add(pieces, start..*to, &self.scopes);
            start = start.max(*to);
            if matches!(change, ScopeStackOp::Push(scope) if *scope == *YAML_COLON) {
                let mut key = (at + start) as u32;
                for piece in pieces[first..].iter_mut().rev() {
                    if piece.end != key {
                        break;
                    }
                    piece.kind = Kind::Tag;
                    key = piece.start;
                }
            }
            self.scopes.apply(change).ok()?;
        }
        add(pieces, start..line.len(), &self.scopes);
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
    /// a code that is still being written, or a file read again. The other lines that are as before keep theirs until
    /// they are read again.
    pub fn set_text(&mut self, text: SharedString) {
        if self.text.len() == text.len() && (self.text.as_ptr() == text.as_ptr() || self.text == text) {
            // The next time, the same bytes tell it is.
            self.text = text;
            return;
        }
        let (same, under) = alike(&self.text, &text);
        let same = text.floor_char_boundary(same);
        let top = text[..same].rfind('\n').map_or(0, |at| at + 1);
        let above = self.lines.partition_point(|line| (line.start as usize) < top);
        let (lines, pieces) = self.lines_kept(above, (same, under), &text);
        while self.marks.last().is_some_and(|mark| mark.at > same) {
            self.marks.pop();
        }
        self.replace_from(above, lines, pieces);
        if text[..same].trim_start().is_empty() {
            // What it starts with may tell how it is read.
            self.marks.clear();
        }
        self.read = self.marks.last().map_or(0, |mark| mark.at);
        self.stopped = false;
        self.text = text;
    }

    /// The lines of `text` from the line `above` on, the first that may not be as before, with the pieces they had: the
    /// two texts have `in_common` that many bytes from their start, and from their end. A line between those is told by
    /// what is in it. None where the text before was not read that far.
    fn lines_kept(&self, above: usize, in_common: (usize, usize), text: &str) -> (Vec<Line>, Vec<Piece>) {
        let (mut lines, mut pieces) = (Vec::new(), Vec::new());
        let Some(first) = self.lines.get(above) else {
            return (lines, pieces);
        };
        let (same, under) = in_common;
        // From the first line that is whole.
        let whole = |text: &str| text.len() == under || text.as_bytes()[text.len() - under - 1] == b'\n';
        let cut = if whole(&self.text) && whole(text) {
            0
        } else {
            let end = &text.as_bytes()[text.len() - under..];
            end.iter().position(|byte| *byte == b'\n').map_or(under, |at| at + 1)
        };
        let (from, to) = (self.text.len() - under + cut, text.len() - under + cut);
        let last = self.lines.partition_point(|line| (line.start as usize) < from);

        let between = self.by_text(above..last);
        let mut start = first.start as usize;
        while start < to {
            let line = line_at(text, start);
            let (of, most) = match between.get(line) {
                Some(Some(was)) => (self.of_line(*was), line.len()),
                // The first may start as it did.
                _ => (self.of_line(above), same.saturating_sub(start)),
            };
            add_line(&mut lines, &mut pieces, start, of, most);
            start += line.len() + 1;
        }
        for line in last..self.lines.len() {
            let of = self.of_line(line);
            add_line(&mut lines, &mut pieces, of.0 - from + to, of, usize::MAX);
        }
        (lines, pieces)
    }

    /// Its lines not read yet are in the colors they have in the first of `others` that has each, where these go further,
    /// until they are read.
    pub fn fill(&mut self, others: &[impl Deref<Target = Self>]) {
        let others: Vec<_> = (others.iter())
            .map(|other| (other, other.by_text(0..other.lines.len())))
            .collect();
        let colored_to = |(start, pieces): (usize, &[Piece])| pieces.last().map_or(0, |last| last.end as usize - start);
        // Where its next step starts: more may have been written of the last line read.
        let mut start = self.marks.last().map_or(0, |mark| mark.at);
        let above = self.lines.partition_point(|line| (line.start as usize) < start);
        let (mut lines, mut pieces) = (Vec::new(), Vec::new());
        while start < self.text.len() {
            let line = line_at(&self.text, start);
            let own = self.of_line(above + lines.len());
            let of = others
                .iter()
                .find_map(|(other, lines)| Some(other.of_line((*lines.get(line)?)?)));
            let of = of.filter(|of| colored_to(*of) > colored_to(own)).unwrap_or(own);
            add_line(&mut lines, &mut pieces, start, of, usize::MAX);
            start += line.len() + 1;
        }
        self.replace_from(above, lines, pieces);
    }

    /// The lines from the line `above` on are now `lines`, with their `pieces`.
    fn replace_from(&mut self, above: usize, lines: Vec<Line>, pieces: Vec<Piece>) {
        let first = self
            .lines
            .get(above)
            .map_or(self.pieces.len(), |line| line.first as usize);
        self.lines.truncate(above);
        self.pieces.truncate(first);
        self.lines.extend(lines.into_iter().map(|line| Line {
            first: line.first + first as u32,
            ..line
        }));
        self.pieces.extend(pieces);
    }

    /// Those of `lines` by their text: none for one that several have, not all in the same colors, as a `}` in a string
    /// and one in none. One that may only have no color yet is not among them.
    fn by_text(&self, lines: Range<usize>) -> HashMap<&str, Option<usize>> {
        let mut by_text = HashMap::with_capacity(lines.len());
        for line in lines {
            let (start, pieces) = self.of_line(line);
            if pieces.is_empty() && start >= self.read {
                continue;
            }
            let was = by_text.entry(line_at(&self.text, start)).or_insert(Some(line));
            if was.is_some_and(|was| !self.line(was).eq(self.line(line))) {
                *was = None;
            }
        }
        by_text
    }

    /// Whether all of it that can be is read.
    pub fn is_read(&self) -> bool {
        self.stopped || self.read == self.text.len()
    }

    /// The lines read of a text with more to read.
    pub fn lines_read(&self) -> usize {
        self.marks.last().map_or(0, |mark| mark.lines)
    }

    /// How many of its bytes are read.
    pub fn read_to(&self) -> usize {
        self.read
    }

    /// Where the last color in its first `bytes` ends, read or kept from before the text changed.
    pub fn colored_to(&self, bytes: usize) -> usize {
        let pieces = self.pieces.partition_point(|piece| (piece.start as usize) < bytes);
        self.pieces[..pieces]
            .last()
            .map_or(0, |piece| bytes.min(piece.end as usize))
    }

    /// What to read next; none once all of it is.
    pub fn next_step(&self) -> Option<Step> {
        if self.is_read() {
            return None;
        }
        let from = self.marks.last();
        let at = from.map_or(0, |mark| mark.at);
        Some(Step {
            language: self.language.clone(),
            text: self.text.clone(),
            at,
            lines: self.lines_read(),
            reader: from.map(|mark| mark.reader.clone()),
            most: at.clamp(FIRST_STEP, LONGEST_STEP),
            time: STEP_TIME,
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
        self.read = read.to;
        self.stopped = read.next.is_none();
        if self.is_read() {
            self.lines.truncate(read.lines().end);
        }
        // In place of the same lines as they were before a change, if they are there.
        let under = self.lines.len().min(read.lines().end);
        let first_of = |line: usize| {
            self.lines
                .get(line)
                .map_or(self.pieces.len(), |line| line.first as usize)
        };
        let (first, last) = (first_of(read.lines_before), first_of(under));
        let changed = self.pieces[first..last] != read.pieces[..];
        for line in &mut self.lines[under..] {
            line.first = (line.first as usize - last + first + read.pieces.len()) as u32;
        }
        let lines = read.lines.iter().map(|line| Line {
            first: line.first + first as u32,
            ..*line
        });
        drop(self.lines.splice(read.lines_before..under, lines));
        drop(self.pieces.splice(first..last, read.pieces));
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
        let (start, pieces) = self.of_line(line);
        pieces
            .iter()
            .map(move |piece| (piece.start as usize - start..piece.end as usize - start, piece.kind))
    }

    /// Where the line `line` starts, and its pieces.
    fn of_line(&self, line: usize) -> (usize, &[Piece]) {
        let Some(of) = self.lines.get(line) else {
            return (0, &[]);
        };
        let end = self
            .lines
            .get(line + 1)
            .map_or(self.pieces.len(), |next| next.first as usize);
        (of.start as usize, &self.pieces[of.first as usize..end])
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
    time: Option<Duration>,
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

impl Read {
    /// The lines read, from 0.
    pub fn lines(&self) -> Range<usize> {
        self.lines_before..self.lines_before + self.lines.len()
    }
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
        let Some(mut reader) = self.reader.or_else(|| Reader::new(&self.language, &read.text)) else {
            return read;
        };
        let (mut at, mut lines) = (self.at, self.lines);
        let started = Instant::now();
        for line in read.text[self.at..].split_inclusive('\n') {
            let out_of_time = || self.time.is_some_and(|time| started.elapsed() >= time);
            if read.to - self.at >= self.most || (read.to > self.at && out_of_time()) {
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
