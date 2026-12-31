// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The diffs plugins' views show (crates/core/src/unified_diff.rs): 4rtofl/Gasho.GPUI#840 (4).

#![cfg(feature = "canary")]

use gasho_gpui_core::unified_diff::{File, LineKind, read};

const GIT: &str = "diff --git a/src/a.rs b/src/a.rs
index 1234567..89abcde 100644
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,3 +1,4 @@ fn main() {
 one
-two
--- not a header
+2
++++ nor is this
+3
@@ -10 +12 @@
-ten
+TEN
diff --git a/old.md b/new.md
similarity index 100%
rename from old.md
rename to new.md
diff --git a/x.png b/x.png
index 1..2 100644
Binary files a/x.png and b/x.png differ
diff --git a/gone.txt b/gone.txt
deleted file mode 100644
--- a/gone.txt
+++ /dev/null
@@ -1 +0,0 @@
-bye
\\ No newline at end of file
";

fn numbers(file: &File) -> Vec<(LineKind, Option<u32>, Option<u32>, &str)> {
    (file.lines.iter())
        .map(|line| (line.kind, line.old, line.new, line.text.as_str()))
        .collect()
}

/// (4) Each file with its path, and its lines with their numbers; `---` and `+++` that say the file are none of its
/// lines, and a line removed that starts with `--` is one.
#[test]
fn a_diff_is_read_into_its_files_and_their_numbered_lines() {
    use LineKind::{Added, Context, Hunk, Note, Removed};
    let files = read(GIT);
    let paths: Vec<_> = files.iter().map(|f| f.path.as_deref().unwrap()).collect();
    assert_eq!(paths, ["src/a.rs", "new.md", "x.png", "gone.txt"]);
    assert_eq!(
        numbers(&files[0]),
        [
            (Hunk, None, None, "@@ -1,3 +1,4 @@ fn main() {"),
            (Context, Some(1), Some(1), "one"),
            (Removed, Some(2), None, "two"),
            (Removed, Some(3), None, "-- not a header"),
            (Added, None, Some(2), "2"),
            (Added, None, Some(3), "+++ nor is this"),
            (Added, None, Some(4), "3"),
            (Hunk, None, None, "@@ -10 +12 @@"),
            (Removed, Some(10), None, "ten"),
            (Added, None, Some(12), "TEN"),
        ]
    );
    assert_eq!((files[0].added, files[0].removed), (4, 3));
    assert_eq!(files[0].last_number(), Some(12));
    assert_eq!(files[1].from.as_deref(), Some("old.md"));
    assert_eq!(files[2].lines[0].kind, Note);
    assert_eq!(
        numbers(&files[3])[1..],
        [
            (Removed, Some(1), None, "bye"),
            (Note, None, None, "\\ No newline at end of file")
        ]
    );
}

/// What GitHub gives of one file starts at its first hunk; and a few lines alone have no numbers.
#[test]
fn a_patch_with_no_header_and_lines_alone_are_read_too() {
    let patch = read("@@ -5,2 +5,2 @@\n a\n-b\n+c");
    assert_eq!((patch.len(), patch[0].path.as_deref()), (1, None));
    assert_eq!(
        (patch[0].lines[3].kind, patch[0].lines[3].new),
        (LineKind::Added, Some(6))
    );

    let lines = read("--- a/x\n+++ b/x\n-a\n+b");
    assert_eq!(lines[0].path.as_deref(), Some("x"));
    assert_eq!(
        numbers(&lines[0]),
        [(LineKind::Removed, None, None, "a"), (LineKind::Added, None, None, "b")]
    );
    assert!(read("").is_empty());
}

/// A diff cut short in a hunk still names the file after it.
#[test]
fn a_file_after_a_hunk_cut_short_is_one_of_its_own() {
    let files = read(
        "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,9 +1,9 @@\n a\n-b\ndiff --git a/y b/y\n--- a/y\n+++ b/y\n@@ -1 +1 @@\n-c\n+d\n",
    );
    let said: Vec<_> = (files.iter())
        .map(|file| (file.path.as_deref().unwrap(), file.added, file.removed))
        .collect();
    assert_eq!(said, [("x", 0, 1), ("y", 1, 1)]);
}

/// The lines after the last number there is have none, on either side, and are still there.
#[test]
fn a_line_past_the_last_number_has_none() {
    let last = Some(u32::MAX);
    let both = |line: &str| {
        let files = read(&format!("@@ -4294967295,2 +4294967295,2 @@\n{line}one\n{line}two\n"));
        assert_eq!((files.len(), files[0].last_number()), (1, last), "{line:?}");
        let lines = &files[0].lines[1..];
        let texts: Vec<_> = lines.iter().map(|line| line.text.clone()).collect();
        assert_eq!(texts, ["one", "two"], "{line:?}");
        lines.iter().map(|line| (line.old, line.new)).collect::<Vec<_>>()
    };
    assert_eq!(both("+"), [(None, last), (None, None)]);
    assert_eq!(both("-"), [(last, None), (None, None)]);
    assert_eq!(both(" "), [(last, last), (None, None)]);
}

#[test]
fn a_path_git_quotes_is_read_as_it_is() {
    let files = read("--- \"a/\\346\\226\\207.md\"\n+++ \"b/\\346\\226\\207.md\"\n@@ -1 +1 @@\n-a\n+b");
    assert_eq!(files[0].path.as_deref(), Some("文.md"));
    assert_eq!(files[0].from, None);
}
