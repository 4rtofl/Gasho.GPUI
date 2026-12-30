// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is in which color (4rtofl/Gasho.GPUI#693), apart from the screens.

use std::time::Duration;

use super::*;

impl Colors {
    /// The pieces of the whole text with a color.
    fn all(&self) -> impl Iterator<Item = (Range<usize>, Kind)> {
        self.pieces
            .iter()
            .map(|piece| (piece.start as usize..piece.end as usize, piece.kind))
    }
}

/// Reads all of `colors` that is left.
fn read_on(colors: &mut Colors) {
    while let Some(step) = colors.next_step() {
        colors.take(step.run());
    }
}

fn read(language: Language, text: &str) -> Colors {
    let mut colors = Colors::new(language, text.to_owned().into());
    read_on(&mut colors);
    colors
}

fn of_file(path: &str) -> Language {
    Language::OfFile(path.into())
}

fn named(name: &str) -> Language {
    Language::Named(name.into())
}

/// The kind of the whole of `piece`, where it first is in the text.
fn kind(colors: &Colors, piece: &str) -> Option<Kind> {
    let start = colors
        .text()
        .find(piece)
        .unwrap_or_else(|| panic!("{piece} is in the text"));
    colors
        .all()
        .find(|(range, _)| range.start <= start && range.end >= start + piece.len())
        .map(|(_, kind)| kind)
}

fn found(colors: &Colors) -> Vec<(String, Kind)> {
    colors
        .all()
        .map(|(range, kind)| (colors.text()[range].to_owned(), kind))
        .collect()
}

/// The languages of 4rtofl/Gasho.Epic#1274: the extensions of their files, a code, and its comment, its string and its
/// keyword.
const LANGUAGES: [(&[&str], &str, [&str; 3]); 12] = [
    (
        &["rs"],
        "// a note\nfn main() {\n    let name = \"text\";\n}\n",
        ["// a note", "\"text\"", "let"],
    ),
    (
        &["ts", "tsx"],
        "// a note\nconst name: string = \"text\";\n",
        ["// a note", "\"text\"", "const"],
    ),
    (
        &["py"],
        "# a note\ndef main():\n    return 'text'\n",
        ["# a note", "'text'", "return"],
    ),
    (
        &["go"],
        "// a note\npackage main\n\nvar name = \"text\"\n",
        ["// a note", "\"text\"", "package"],
    ),
    // JSON's, YAML's and TOML's keywords are their constants.
    (
        &["json"],
        "// a note\n{\"key\": [\"text\", true]}\n",
        ["// a note", "\"text\"", "true"],
    ),
    (
        &["yml", "yaml"],
        "# a note\nkey: \"text\"\nother: true\n",
        ["# a note", "\"text\"", "true"],
    ),
    (
        &["toml"],
        "# a note\nkey = \"text\"\nother = true\n",
        ["# a note", "\"text\"", "true"],
    ),
    (
        &["sh", "bash", "zsh"],
        "# a note\nif true; then\n  echo \"text\"\nfi\n",
        ["# a note", "\"text\"", "then"],
    ),
    // HTML's are the names of its tags.
    (
        &["html"],
        "<!-- a note -->\n<section title=\"text\"></section>\n",
        ["<!-- a note -->", "\"text\"", "section"],
    ),
    (
        &["css"],
        "/* a note */\n@media print { a { content: \"text\"; } }\n",
        ["/* a note */", "\"text\"", "media"],
    ),
    (
        &["kt"],
        "// a note\nfun main() {\n    val name = \"text\"\n}\n",
        ["// a note", "\"text\"", "val"],
    ),
    (
        &["swift"],
        "// a note\nfunc main() {\n    let name = \"text\"\n}\n",
        ["// a note", "\"text\"", "let"],
    ),
];

#[test]
fn the_comments_the_strings_and_the_keywords_of_each_language_have_colors_of_their_own() {
    // Side by side: a syntax's first line takes a second or more in a build that is not optimized.
    std::thread::scope(|scope| {
        for (extensions, code, [comment, string, keyword]) in LANGUAGES {
            scope.spawn(move || {
                for extension in extensions {
                    let colors = read(of_file(&format!("src/a.{extension}")), code);
                    let kinds = [comment, string, keyword].map(|piece| {
                        kind(&colors, piece).unwrap_or_else(|| panic!("{extension}: {piece} in {:?}", found(&colors)))
                    });
                    assert_eq!(kinds[..2], [Kind::Comment, Kind::String], "{extension}");
                    assert!(
                        matches!(kinds[2], Kind::Keyword | Kind::Constant | Kind::Tag),
                        "{extension}: {:?}",
                        kinds[2]
                    );
                }
            });
        }
    });
}

#[test]
fn a_code_block_is_in_the_language_it_is_named_by() {
    let name_of = |language: Language| language.syntax("").map(|syntax| syntax.name.as_str());
    for (names, extension) in [
        (&["rust", "rs", "Rust"][..], "rs"),
        (&["typescript", "ts", "mts"], "ts"),
        (&["tsx", "jsx", "javascript", "js", "mjs", "cjs", "node"], "tsx"),
        (&["python", "py", "python3"], "py"),
        (&["go", "golang"], "go"),
        (&["json", "jsonc", "json5"], "json"),
        (&["yaml", "yml"], "yml"),
        (&["toml"], "toml"),
        (&["sh", "bash", "zsh", "shell"], "sh"),
        (&["html"], "html"),
        (&["css"], "css"),
        (&["kotlin", "kt"], "kt"),
        (&["swift"], "swift"),
        (&["fsharp", "fs", "F#"], "fsx"),
        (&["sql", "mysql", "postgresql", "postgres", "sqlite"], "sql"),
        (&["batch", "bat", "cmd"], "bat"),
        // With more after the language: a file, how a doc test runs, the lines marked.
        (&["ts:src/app.ts", "ts,ignore", "ts{1,3}"], "ts"),
    ] {
        let of_files = name_of(of_file(&format!("a.{extension}")));
        assert!(of_files.is_some(), "{extension}");
        for name in names {
            assert_eq!(name_of(named(name)), of_files, "{name}");
        }
    }
    // Every other name goes to a syntax there is.
    for (alias, known) in ALIASES {
        assert!(name_of(named(alias)).is_some(), "{alias} is {known}");
    }
}

#[test]
fn a_file_is_known_by_its_whole_name_or_its_extension() {
    let name_of = |path: &str| of_file(path).syntax("").map(|syntax| syntax.name.as_str());
    assert_eq!(name_of("/repo/Dockerfile"), Some("Dockerfile"));
    assert_eq!(name_of("Cargo.lock"), Some("TOML"));
    assert_eq!(name_of("src/App.JSX"), name_of("App.tsx"));
    assert_eq!(name_of("src\\main.rs"), Some("Rust"));
    // Of the languages whose files have the same extension, the one it most often is.
    assert_eq!(name_of("Program.fs"), Some("F#"));
    assert_eq!(name_of("app.h"), Some("C++"));
    // Only the name is looked at, not the folders'.
    assert_eq!(name_of("src.rs/README"), None);
}

#[test]
fn a_text_in_no_language_known_stays_in_one_color() {
    let code = "// a note\nlet name = \"text\";\n";
    for language in [
        of_file("notes.unknown"),
        of_file("LICENSE"),
        of_file("notes.txt"),
        named("text"),
        named(""),
        named("gasho-ui"),
        // What a terminal showed, most of it the output of the commands.
        named("console"),
        named("{.rust}"),
    ] {
        let colors = read(language, code);
        assert_eq!(found(&colors), [], "{:?}", colors.language());
        assert_eq!(colors.line(0).count(), 0);
    }
}

#[test]
fn a_line_s_colors_are_told_from_its_own_start() {
    let colors = read(of_file("a.toml"), "# 日本語の注\n\n鍵 = 1\nkey = \"値\" # b");
    let line = |line: usize| colors.line(line).collect::<Vec<_>>();
    assert_eq!(line(0), [(0..17, Kind::Comment)]);
    assert_eq!(line(1), []);
    assert_eq!(
        line(3),
        [(0..3, Kind::Tag), (6..11, Kind::String), (12..15, Kind::Comment)]
    );
    assert_eq!(line(4), [], "past the last line");
}

#[test]
fn the_tags_in_a_javascript_are_read_as_tags_and_the_code_after_them_as_code() {
    let code = "function App() {\n  return <h1>Hello</h1>;\n}\n// a note\nconst name = \"text\";\n";
    for language in [of_file("src/App.js"), named("js"), named("javascript")] {
        let colors = read(language, code);
        for (piece, is) in [
            ("h1", Some(Kind::Tag)),
            ("Hello", None),
            ("// a note", Some(Kind::Comment)),
            ("const", Some(Kind::Keyword)),
            ("\"text\"", Some(Kind::String)),
        ] {
            assert_eq!(kind(&colors, piece), is, "{:?}: {piece}", colors.language());
        }
    }
}

#[test]
fn a_swift_function_with_no_body_leaves_what_comes_after_it_its_colors() {
    let code = "protocol Store {\n    func load() -> Item /* one */\n    /// Saves it.\n    \
        func save(_ item: Item) // (see\n    func all()\n        async -> Int\n}\nstruct Memory {\n}\n";
    let colors = read(named("swift"), code);
    for (piece, is) in [
        ("load", Kind::Function),
        ("/* one */", Kind::Comment),
        ("/// Saves it.", Kind::Comment),
        ("save", Kind::Function),
        ("// (see", Kind::Comment),
        ("all", Kind::Function),
        ("Int", Kind::Type),
        ("struct", Kind::Keyword),
    ] {
        assert_eq!(kind(&colors, piece), Some(is), "{piece}");
    }
}

#[test]
fn a_swift_function_has_its_comments_and_no_others_in_their_color() {
    let code = "func get(_ at: URL = URL(), accept: String = \"*/*\") -> Data {\n    let x = 1\n}\n\
        func find(_ id: Int /* id */) -> Item // one\n";
    let colors = read(named("swift"), code);
    for (piece, is) in [
        ("get", Kind::Function),
        ("\"*/*\"", Kind::String),
        ("let", Kind::Keyword),
        ("find", Kind::Function),
        ("/* id */", Kind::Comment),
        ("// one", Kind::Comment),
    ] {
        assert_eq!(kind(&colors, piece), Some(is), "{piece}");
    }
}

// A Markdown file's code has the line breaks of the file.
#[test]
fn a_code_of_windows_line_breaks_has_the_colors_it_has_without() {
    for (name, code) in [
        ("toml", "members = [\n    \"a\",\n    1,\n]\n"),
        ("css", "@import \"a\";\n.b {\n  color: red;\n}\n"),
        ("sh", "cat <<EOF\na\nEOF\ncurl \\\n  -H \"b\"\n"),
    ] {
        let in_windows = read(named(name), &code.replace('\n', "\r\n"));
        assert_eq!(found(&in_windows), found(&read(named(name), code)), "{name}");
    }
}

#[test]
fn a_php_block_is_read_as_php_with_and_without_its_opening_tag() {
    for code in [
        "$name = \"text\"; // a note\n",
        "<?php\n$name = \"text\"; // a note\n",
        "<p><?php echo \"text\"; // a note\n?></p>\n",
    ] {
        let colors = read(named("php"), code);
        assert_eq!(kind(&colors, "\"text\""), Some(Kind::String), "{code}");
        assert_eq!(kind(&colors, "// a note"), Some(Kind::Comment), "{code}");
    }
}

#[test]
fn the_lines_a_diff_removes_and_adds_have_colors_of_their_own() {
    // A comment of SQL's removed, and a line of `++ ` added, are as the files' names above.
    let code = "--- a/a\n+++ b/a\n@@ -1,3 +1,3 @@\n-let a = 1;\n+let a = 2;\n--- note\n+++ c\n same\n";
    for language in [named("diff"), of_file("a.patch")] {
        let colors = read(language, code);
        assert_eq!(kind(&colors, "-let a = 1;"), Some(Kind::Deleted));
        assert_eq!(kind(&colors, "+let a = 2;"), Some(Kind::Inserted));
        assert_eq!(kind(&colors, "--- note"), Some(Kind::Deleted));
        assert_eq!(kind(&colors, "+++ c"), Some(Kind::Inserted));
        assert_eq!(kind(&colors, " same"), None);
    }
}

#[test]
fn what_a_syntax_names_in_its_own_way_has_its_color_too() {
    let swift = "func main() {\n    do { try a() } catch { }\n}\n";
    let json = "{\"key\": \"text\"}\n";
    let yaml = "on: text\n\"a b\": true\nc: \"d\"\n";
    let toml = "\"a b\" = \"c\"\n";
    let rust = "macro_rules! mine { () => {} }\nfn main() { println!(\"{}\", String::new()); }\n";
    let ts = "class Dog extends Animal {}\nrun(new Map(), Math.PI, `a ${name} b`);\n";
    let python = "class Dog(Animal):\n    def run(self): print(1)\n";
    let css = "a:hover { color: red; width: 1.5px; }\n";
    let names = "a { margin-inline: 1px; display: inline-grid; -webkit-line-clamp: 2; }\n";
    let html = "<p title=\"a\">&amp;</p>\n";
    let doc = "/** @param {string} name a */\n";
    for (extension, code, piece, is) in [
        ("swift", swift, "main", Some(Kind::Function)),
        ("swift", swift, "do", Some(Kind::Keyword)),
        ("swift", swift, "catch", Some(Kind::Keyword)),
        ("go", "func (f *Foo) Do() {}\n", "Foo", Some(Kind::Type)),
        ("go", "func f() { a.Do() }\n", "Do", Some(Kind::Function)),
        ("sh", "cat <<END\nsome text\nEND\n", "some text", Some(Kind::String)),
        ("json", json, "\"key\"", Some(Kind::Tag)),
        ("json", json, "\"text\"", Some(Kind::String)),
        // A key is a key whatever it is written as, and its value has no color but by what it is.
        ("yml", yaml, "on", Some(Kind::Tag)),
        ("yml", yaml, "text", None),
        ("yml", yaml, "\"a b\"", Some(Kind::Tag)),
        ("yml", yaml, "true", Some(Kind::Constant)),
        ("yml", yaml, "\"d\"", Some(Kind::String)),
        ("toml", toml, "\"a b\"", Some(Kind::Tag)),
        ("toml", toml, "\"c\"", Some(Kind::String)),
        ("rs", rust, "mine", Some(Kind::Function)),
        ("rs", rust, "main", Some(Kind::Function)),
        ("rs", rust, "println!", Some(Kind::Function)),
        ("rs", rust, "String", Some(Kind::Type)),
        ("ts", ts, "Dog", Some(Kind::Type)),
        ("ts", ts, "Animal", Some(Kind::Type)),
        ("ts", ts, "run", Some(Kind::Function)),
        ("ts", ts, "Map", Some(Kind::Type)),
        ("ts", ts, "PI", Some(Kind::Constant)),
        ("ts", ts, "name", None),
        ("py", python, "Animal", Some(Kind::Type)),
        ("py", python, "run", Some(Kind::Function)),
        ("py", python, "print", Some(Kind::Function)),
        ("css", css, "hover", Some(Kind::Tag)),
        ("css", css, "color", Some(Kind::Tag)),
        ("css", css, "red", Some(Kind::Constant)),
        ("css", css, "1.5", Some(Kind::Constant)),
        // The names it knows only parts of.
        ("css", names, "margin-inline", Some(Kind::Tag)),
        ("css", names, "inline-grid", Some(Kind::Constant)),
        ("css", names, "-webkit-line-clamp", Some(Kind::Tag)),
        ("html", html, "title", Some(Kind::Tag)),
        // The signs and the names in a constant and in a comment are of it.
        ("html", html, "&amp;", Some(Kind::Constant)),
        ("py", "a = 0x1f\n", "0x1f", Some(Kind::Constant)),
        ("ts", doc, "@param", Some(Kind::Keyword)),
        ("ts", doc, "{string}", Some(Kind::Type)),
        ("ts", doc, " name a */", Some(Kind::Comment)),
    ] {
        let colors = read(of_file(&format!("a.{extension}")), code);
        assert_eq!(kind(&colors, piece), is, "{extension}: {piece}");
    }
}

#[test]
fn an_operator_written_as_a_word_is_a_keyword_and_one_of_signs_is_not() {
    for (extension, code, word, signs) in [
        ("py", "a = not b == c\n", "not", "=="),
        ("fs", "let f (x: int) = x\n", "let", "("),
        ("c", "#include <a.h>\nint a = b == c;\n", "#include", "=="),
    ] {
        let colors = read(of_file(&format!("a.{extension}")), code);
        assert_eq!(kind(&colors, word), Some(Kind::Keyword), "{extension}");
        assert_eq!(kind(&colors, signs), None, "{extension}");
    }
}

// Condition 4: no step is long, however long the text is.
#[test]
fn a_long_text_is_read_a_few_lines_at_a_time_from_its_top() {
    let line = "key = \"text\"\n";
    let text = line.repeat(1024 * 1024 / line.len());
    let mut colors = Colors::new(of_file("a.toml"), text.into());
    assert_eq!(colors.line(0).count(), 0, "in one color until it is read");
    let mut from = 0;
    for _ in 0..4 {
        let read = colors.next_step().expect("there is more to read").run();
        assert_eq!(read.from, from);
        assert!(read.to - read.from <= from.clamp(FIRST_STEP, LONGEST_STEP) + line.len());
        from = read.to;
        assert!(colors.take(read));
        assert_eq!(colors.line(from / line.len() - 1).count(), 2, "its last line read");
        assert_eq!(colors.line(from / line.len()).count(), 0, "the line after it");
    }
}

// On the web, where the screens wait for each step.
#[test]
fn a_step_out_of_time_ends_after_the_line_it_is_at() {
    let text = "# a note\nkey = \"text\"\na = 1\n".repeat(4);
    let mut colors = Colors::new(of_file("a.toml"), text.clone().into());
    let mut lines = 0;
    while let Some(mut step) = colors.next_step() {
        step.time = Some(Duration::ZERO);
        let read = step.run();
        assert_eq!(text[read.from..read.to].matches('\n').count(), 1);
        colors.take(read);
        lines += 1;
    }
    assert_eq!(lines, 12);
    assert_eq!(found(&colors), found(&read(of_file("a.toml"), &text)));
}

#[test]
fn a_line_too_long_stays_in_one_color_and_those_around_it_do_not() {
    let long = format!("a = \"{}\"", "x".repeat(LONGEST_LINE));
    let colors = read(of_file("a.toml"), &format!("# a\n{long}\n# b\n"));
    let kinds = |line: usize| colors.line(line).map(|(_, kind)| kind).collect::<Vec<_>>();
    assert_eq!(kinds(0), [Kind::Comment]);
    assert_eq!(kinds(1), []);
    assert_eq!(kinds(2), [Kind::Comment]);
}

// Condition 5: what is written so far keeps its colors as more of it comes, and is not read again.
#[test]
fn a_code_still_being_written_keeps_its_colors_and_is_read_on_from_its_last_line() {
    let whole = "# a note\nkey = \"text\"\n[table]\nother = 'more' # b\n".repeat(8);
    let mut colors = Colors::new(named("toml"), "".into());
    for end in (0..=whole.len()).step_by(7).chain([whole.len()]) {
        let before = found(&colors);
        colors.set_text(whole[..end].to_owned().into());
        assert_eq!(found(&colors), before, "kept as {end} bytes are written");
        if let Some(step) = colors.next_step() {
            let last_line = whole[..end].rfind('\n').map_or(0, |at| at + 1);
            assert!(
                last_line.saturating_sub(step.at) <= 40,
                "read on from {} at {end}",
                step.at
            );
        }
        read_on(&mut colors);
    }
    assert_eq!(found(&colors), found(&read(named("toml"), &whole)));
    assert!(colors.marks.len() < 4, "the places to go on from do not pile up");
}

// A reply's code grows more often than a step ends, at first.
#[test]
fn a_step_is_taken_though_the_text_went_on_meanwhile() {
    let mut colors = Colors::new(named("toml"), "# a note\nkey = \"te".into());
    let step = colors.next_step().expect("not read yet");
    colors.set_text("# a note\nkey = \"text\"\n# under".into());
    assert!(colors.take(step.run()));
    assert_eq!(kind(&colors, "# a note"), Some(Kind::Comment));
    // Another like it is read before the rest of it is.
    colors.fill(&[&read(named("toml"), "key = 1\n# under")]);
    assert_eq!(colors.line(2).collect::<Vec<_>>(), [(0..7, Kind::Comment)]);
    read_on(&mut colors);
    assert_eq!(kind(&colors, "\"text\""), Some(Kind::String));
}

#[test]
fn a_step_of_a_text_that_became_another_is_not_taken() {
    let mut colors = Colors::new(named("toml"), "# a note\n".into());
    let step = colors.next_step().expect("not read yet");
    colors.set_text("a = 'b'\n".into());
    assert!(!colors.take(step.run()));
    assert_eq!(found(&colors), []);
    read_on(&mut colors);
    assert_eq!(found(&colors), found(&read(named("toml"), "a = 'b'\n")));
}

#[test]
fn a_file_changed_in_its_middle_keeps_the_colors_above_and_is_read_from_there() {
    let line = "key = \"text\"\n";
    let text = line.repeat(8000);
    let mut colors = read(of_file("a.toml"), &text);
    let at = 3000 * line.len();
    let changed = format!("{}a = '''\n{}", &text[..at], &text[at..]);
    let of_line = |colors: &Colors, line: usize| colors.line(line).collect::<Vec<_>>();
    let as_before = [(0..3, Kind::Tag), (6..12, Kind::String)];
    colors.set_text(changed.clone().into());
    assert_eq!(of_line(&colors, 2999), as_before, "above the change");
    assert_eq!(of_line(&colors, 3000), [], "the line that is new");
    // Those under it have the colors they had, until they are read again.
    assert_eq!(of_line(&colors, 3001), as_before);
    assert_eq!(of_line(&colors, 8000), as_before);
    assert_eq!(colors.all().count(), 16_000);
    let step = colors.next_step().expect("more to read");
    assert!(step.at > 0);
    assert!(colors.take(step.run()));
    assert_eq!(of_line(&colors, 3001), [(0..12, Kind::String)], "read again");
    assert_eq!(of_line(&colors, 8000), as_before, "not yet");
    // Two lines less, before all of it is read.
    colors.set_text(changed[2 * line.len()..].to_owned().into());
    assert_eq!(of_line(&colors, 2999), [(0..12, Kind::String)]);
    assert_eq!(of_line(&colors, 7998), as_before);
    colors.set_text(changed.clone().into());
    read_on(&mut colors);
    assert_eq!(found(&colors), found(&read(of_file("a.toml"), &changed)));
    // Cut in the middle of a letter of three bytes, which the two texts start alike.
    let mut colors = read(of_file("a.toml"), "# 日\n");
    colors.set_text("# 旦\n".into());
    read_on(&mut colors);
    assert_eq!(found(&colors), [("# 旦".to_owned(), Kind::Comment)]);
}

#[test]
fn the_lines_between_two_changes_of_a_text_keep_their_colors() {
    for (before, now) in [
        ("a = 1\n# two\nb = 2\n", "a = 3\nc = 4\n# two\nb = 5\n"),
        // One line more, which starts as the one under it does.
        ("# one\n# two\n", "# one\n# on it\n# two\n"),
    ] {
        let mut colors = read(of_file("a.toml"), before);
        colors.set_text(now.into());
        assert_eq!(colors.line(2).collect::<Vec<_>>(), [(0..5, Kind::Comment)], "{now:?}");
        read_on(&mut colors);
        assert_eq!(found(&colors), found(&read(of_file("a.toml"), now)));
    }
    // A comment, and a line of a string written as it is.
    let mut colors = read(of_file("a.toml"), "a = 1\n# two\nb = '''\n# two\n'''\nc = 2\n");
    colors.set_text("a = 3\n# two\nb = '''\n# two\n'''\nc = 4\n".into());
    assert_ne!(colors.line(1).collect::<Vec<_>>(), [(0..5, Kind::String)]);
}
