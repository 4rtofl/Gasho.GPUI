// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_primitives::text_edit::TextBuffer;

fn single(text: &str) -> TextBuffer {
    let mut buffer = TextBuffer::new(false);
    buffer.set_text(text);
    buffer
}

fn multi(text: &str) -> TextBuffer {
    let mut buffer = TextBuffer::new(true);
    buffer.set_text(text);
    buffer
}

#[test]
fn file_editor_preserves_indentation_in_existing_and_pasted_text() {
    let mut buffer = TextBuffer::file();
    buffer.set_text("\t既存の行\r\n");
    buffer.paste("\t追加した行\r");
    assert_eq!(buffer.text(), "\t既存の行\n\t追加した行\n");
}

// --- UTF-8 ⇔ UTF-16 ---

#[test]
fn ascii_offsets_are_the_same_in_utf8_and_utf16() {
    let buffer = single("abc");
    for i in 0..=3 {
        assert_eq!(buffer.offset_to_utf16(i), i);
        assert_eq!(buffer.offset_from_utf16(i), i);
    }
}

#[test]
fn japanese_takes_three_bytes_and_one_utf16_unit() {
    let buffer = single("日本語");
    assert_eq!(buffer.offset_to_utf16(3), 1);
    assert_eq!(buffer.offset_to_utf16(9), 3);
    assert_eq!(buffer.offset_from_utf16(1), 3);
    assert_eq!(buffer.offset_from_utf16(2), 6);
    assert_eq!(buffer.range_from_utf16(&(1..3)), 3..9);
    assert_eq!(buffer.range_to_utf16(&(3..9)), 1..3);
}

#[test]
fn emoji_takes_four_bytes_and_two_utf16_units() {
    let buffer = single("a😀b");
    assert_eq!(buffer.offset_to_utf16(1), 1);
    assert_eq!(buffer.offset_to_utf16(5), 3);
    assert_eq!(buffer.offset_from_utf16(3), 5);
    assert_eq!(buffer.offset_from_utf16(4), 6);
}

#[test]
fn every_offset_round_trips_through_utf16_on_a_char_boundary() {
    let text = "aあ😀\nb語🎉c";
    let buffer = multi(text);
    let utf16_len = text.encode_utf16().count();
    for utf16 in 0..=utf16_len + 2 {
        let utf8 = buffer.offset_from_utf16(utf16);
        assert!(text.is_char_boundary(utf8), "{utf16} → {utf8}");
    }
    for (utf8, _) in text.char_indices().chain([(text.len(), ' ')]) {
        let utf16 = buffer.offset_to_utf16(utf8);
        assert_eq!(buffer.offset_from_utf16(utf16), utf8);
    }
}

#[test]
fn an_offset_inside_a_surrogate_pair_goes_back_to_the_emoji() {
    let buffer = single("a😀b");
    // 2 is between the halves of 😀.
    assert_eq!(buffer.offset_from_utf16(2), 1);
    // 3 is inside 😀's bytes.
    assert_eq!(buffer.offset_to_utf16(3), 1);
}

#[test]
fn an_offset_past_the_end_stops_at_the_end() {
    let buffer = single("あ😀");
    assert_eq!(buffer.offset_from_utf16(100), 7);
    assert_eq!(buffer.offset_to_utf16(100), 3);
    assert_eq!(buffer.range_from_utf16(&(1..100)), 3..7);
}

#[test]
fn a_reversed_range_is_put_in_order() {
    let buffer = single("abc");
    let reversed = std::ops::Range { start: 2, end: 1 };
    assert_eq!(buffer.range_from_utf16(&reversed), 1..2);
}

#[test]
fn text_for_range_tells_the_range_it_took() {
    let buffer = single("a😀b");
    let (text, actual) = buffer.text_for_range(&(2..4));
    assert_eq!(text, "😀b");
    assert_eq!(actual, 1..4);
}

// --- editing ---

#[test]
fn typing_inserts_at_the_cursor() {
    let mut buffer = TextBuffer::new(false);
    buffer.replace_text_in_range(None, "a");
    buffer.replace_text_in_range(None, "あ");
    buffer.replace_text_in_range(None, "😀");
    assert_eq!(buffer.text(), "aあ😀");
    assert_eq!(buffer.cursor(), 8);
    buffer.move_left(false);
    buffer.replace_text_in_range(None, "b");
    assert_eq!(buffer.text(), "aあb😀");
}

#[test]
fn backspace_deletes_one_character_before() {
    let mut buffer = single("aあ😀");
    buffer.backspace();
    assert_eq!(buffer.text(), "aあ");
    buffer.backspace();
    assert_eq!(buffer.text(), "a");
    buffer.backspace();
    buffer.backspace();
    assert_eq!(buffer.text(), "");
    assert_eq!(buffer.cursor(), 0);
}

#[test]
fn delete_deletes_one_character_after() {
    let mut buffer = single("😀あb");
    buffer.move_home(false);
    buffer.delete();
    assert_eq!(buffer.text(), "あb");
    buffer.delete();
    assert_eq!(buffer.text(), "b");
    buffer.move_end(false);
    buffer.delete();
    assert_eq!(buffer.text(), "b");
}

#[test]
fn backspace_and_delete_take_the_selection_when_there_is_one() {
    let mut buffer = single("abcd");
    buffer.move_left(true);
    buffer.move_left(true);
    buffer.backspace();
    assert_eq!(buffer.text(), "ab");
    buffer.select_all();
    buffer.delete();
    assert_eq!(buffer.text(), "");
}

#[test]
fn moving_steps_over_whole_characters() {
    let mut buffer = single("a😀あ");
    buffer.move_home(false);
    assert_eq!(buffer.cursor(), 0);
    buffer.move_right(false);
    assert_eq!(buffer.cursor(), 1);
    buffer.move_right(false);
    assert_eq!(buffer.cursor(), 5);
    buffer.move_right(false);
    assert_eq!(buffer.cursor(), 8);
    buffer.move_right(false);
    assert_eq!(buffer.cursor(), 8);
    buffer.move_left(false);
    assert_eq!(buffer.cursor(), 5);
    buffer.move_end(false);
    assert_eq!(buffer.cursor(), 8);
}

#[test]
fn shift_moves_extend_the_selection_both_ways() {
    let mut buffer = single("abcd");
    buffer.move_left(false);
    buffer.move_left(true);
    assert_eq!(buffer.selected_range(), 2..3);
    assert!(buffer.selection_reversed());
    assert_eq!(buffer.cursor(), 2);
    buffer.move_right(true);
    buffer.move_right(true);
    assert_eq!(buffer.selected_range(), 3..4);
    assert!(!buffer.selection_reversed());
    buffer.move_home(true);
    assert_eq!(buffer.selected_range(), 0..3);
    assert!(buffer.selection_reversed());
    assert_eq!(buffer.selected_text(), Some("abc"));
}

#[test]
fn moving_without_shift_ends_the_selection_at_its_side() {
    let mut buffer = single("abcd");
    buffer.select_all();
    buffer.move_left(false);
    assert_eq!(buffer.selected_range(), 0..0);
    buffer.select_all();
    buffer.move_right(false);
    assert_eq!(buffer.selected_range(), 4..4);
}

#[test]
fn moving_to_an_offset_inside_a_character_goes_to_its_start() {
    let mut buffer = single("a😀b");
    buffer.move_to(3, false);
    assert_eq!(buffer.cursor(), 1);
    buffer.move_to(100, true);
    assert_eq!(buffer.selected_range(), 1..6);
}

#[test]
fn select_all_takes_everything() {
    let mut buffer = single("あい");
    buffer.select_all();
    assert_eq!(buffer.selected_range(), 0..6);
    assert_eq!(buffer.selected_text(), Some("あい"));
}

#[test]
fn typing_replaces_the_selection() {
    let mut buffer = single("hello");
    buffer.move_left(true);
    buffer.move_left(true);
    buffer.replace_text_in_range(None, "p!");
    assert_eq!(buffer.text(), "help!");
    assert_eq!(buffer.selected_range(), 5..5);
}

#[test]
fn copy_cut_and_paste() {
    let mut buffer = single("日本語");
    assert_eq!(buffer.selected_text(), None);
    assert_eq!(buffer.cut(), None);
    buffer.move_left(true);
    assert_eq!(buffer.selected_text(), Some("語"));
    assert_eq!(buffer.cut().as_deref(), Some("語"));
    assert_eq!(buffer.text(), "日本");
    buffer.move_home(false);
    buffer.paste("語");
    assert_eq!(buffer.text(), "語日本");
    assert_eq!(buffer.cursor(), 3);
}

#[test]
fn set_text_and_clear_put_the_cursor_at_the_end() {
    let mut buffer = single("");
    buffer.replace_and_mark_text_in_range(None, "か", None);
    buffer.set_text("abc");
    assert_eq!(buffer.cursor(), 3);
    assert!(!buffer.is_composing());
    buffer.clear();
    assert_eq!(buffer.text(), "");
    assert_eq!(buffer.selected_range(), 0..0);
}

#[test]
fn replacing_a_utf16_range_replaces_those_characters() {
    let mut buffer = single("a😀b");
    buffer.replace_text_in_range(Some(1..3), "x");
    assert_eq!(buffer.text(), "axb");
    assert_eq!(buffer.cursor(), 2);
}

// --- IME ---

#[test]
fn composing_then_committing() {
    let mut buffer = single("私は");
    buffer.replace_and_mark_text_in_range(None, "に", None);
    assert!(buffer.is_composing());
    assert_eq!(buffer.marked_range(), Some(6..9));
    buffer.replace_and_mark_text_in_range(None, "にほ", None);
    assert_eq!(buffer.text(), "私はにほ");
    assert_eq!(buffer.marked_range(), Some(6..12));
    buffer.replace_and_mark_text_in_range(None, "日本", Some(0..2));
    assert_eq!(buffer.text(), "私は日本");
    assert_eq!(buffer.selected_range(), 6..12);
    buffer.replace_text_in_range(None, "日本");
    assert!(!buffer.is_composing());
    assert_eq!(buffer.text(), "私は日本");
    assert_eq!(buffer.cursor(), 12);
}

#[test]
fn the_selection_in_the_composed_text_is_counted_in_utf16() {
    let mut buffer = single("x");
    buffer.replace_and_mark_text_in_range(None, "😀あ", Some(2..3));
    assert_eq!(buffer.marked_range(), Some(1..8));
    assert_eq!(buffer.selected_range(), 5..8);
}

#[test]
fn composing_replaces_the_selection() {
    let mut buffer = single("abc");
    buffer.select_all();
    buffer.replace_and_mark_text_in_range(None, "か", None);
    assert_eq!(buffer.text(), "か");
    assert_eq!(buffer.marked_range(), Some(0..3));
}

#[test]
fn unmark_keeps_the_composed_text() {
    let mut buffer = single("");
    buffer.replace_and_mark_text_in_range(None, "かな", None);
    buffer.unmark_text();
    assert!(!buffer.is_composing());
    assert_eq!(buffer.text(), "かな");
}

#[test]
fn cancelling_the_composition_removes_its_text() {
    let mut buffer = single("ab");
    buffer.replace_and_mark_text_in_range(None, "かな", None);
    buffer.replace_and_mark_text_in_range(None, "", None);
    assert!(!buffer.is_composing());
    assert_eq!(buffer.text(), "ab");
    assert_eq!(buffer.cursor(), 2);
}

#[test]
fn a_marked_utf16_range_is_replaced_on_delete_text() {
    let mut buffer = single("ab");
    buffer.replace_and_mark_text_in_range(None, "😀", None);
    let marked = buffer.marked_range().map(|r| buffer.range_to_utf16(&r));
    assert_eq!(marked, Some(2..4));
    buffer.replace_text_in_range(marked, "");
    assert_eq!(buffer.text(), "ab");
    assert!(!buffer.is_composing());
}

#[test]
fn enter_is_left_to_the_ime_while_it_composes() {
    // TextInput sends on Enter only when `is_composing` is false.
    let mut buffer = multi("");
    buffer.replace_and_mark_text_in_range(None, "へんかん", None);
    assert!(buffer.is_composing());
    buffer.replace_text_in_range(None, "変換");
    assert!(!buffer.is_composing());
}

// --- one line and many ---

#[test]
fn a_single_line_buffer_drops_line_breaks_and_controls() {
    let mut buffer = single("a\r\nb\rc\nd\te");
    assert_eq!(buffer.text(), "abcde");
    buffer.paste("x\ny");
    assert_eq!(buffer.text(), "abcdexy");
    buffer.insert("\n");
    assert_eq!(buffer.text(), "abcdexy");
    buffer.replace_text_in_range(None, "\r\n");
    assert_eq!(buffer.text(), "abcdexy");
    buffer.paste("A1\tB1\u{1b}");
    assert_eq!(buffer.text(), "abcdexyA1B1");
}

#[test]
fn a_multiline_buffer_keeps_line_breaks_as_newlines_and_tabs() {
    let mut buffer = multi("a\r\nb\rc\nd\te\u{7}");
    assert_eq!(buffer.text(), "a\nb\nc\nd\te");
    buffer.paste("x\r\ny");
    assert_eq!(buffer.text(), "a\nb\nc\nd\tex\ny");
}

// Two cells of a spreadsheet, and lines indented with tabs.
#[test]
fn a_multiline_buffer_takes_pasted_tabs_as_they_are() {
    let mut buffer = multi("");
    buffer.paste("A1\tB1");
    assert_eq!(buffer.text(), "A1\tB1");
    buffer.paste("\nall:\n\tgo build\u{1b}\u{7f}");
    assert_eq!(buffer.text(), "A1\tB1\nall:\n\tgo build");
}

#[test]
fn shift_enter_inserts_a_newline_in_a_multiline_buffer() {
    let mut buffer = multi("ab");
    buffer.move_left(false);
    buffer.insert("\n");
    assert_eq!(buffer.text(), "a\nb");
    assert_eq!(buffer.cursor(), 2);
}

#[test]
fn home_and_end_go_to_the_ends_of_the_line() {
    let mut buffer = multi("ab\ncde\nf");
    buffer.move_left(false);
    buffer.move_left(false);
    buffer.move_left(false);
    assert_eq!(buffer.cursor(), 5);
    buffer.move_home(false);
    assert_eq!(buffer.cursor(), 3);
    buffer.move_end(false);
    assert_eq!(buffer.cursor(), 6);
    buffer.move_home(true);
    assert_eq!(buffer.selected_text(), Some("cde"));
}

fn multi_at(text: &str, cursor: usize) -> TextBuffer {
    let mut buffer = multi(text);
    buffer.set_text_at(text, cursor);
    buffer
}

// NSTextView's `moveToBeginningOfParagraph:` and `moveToEndOfParagraph:` (Ctrl+A and Ctrl+E on macOS): from the
// selection's start or end, and with Shift the selection grows to the line's start or end, keeping its other end.
#[test]
fn ctrl_a_and_ctrl_e_go_to_the_ends_of_the_line_from_the_selection() {
    let mut buffer = multi_at("ab\ncde\nf", 5);
    buffer.move_to_paragraph_start(false);
    assert_eq!(buffer.cursor(), 3);
    buffer.move_to_paragraph_end(false);
    assert_eq!(buffer.cursor(), 6);
    buffer.select(1..4, false);
    buffer.move_to_paragraph_start(false);
    assert_eq!(buffer.selected_range(), 0..0);
    buffer.select(1..4, false);
    buffer.move_to_paragraph_end(false);
    assert_eq!(buffer.selected_range(), 6..6);
    buffer.select(4..5, false);
    buffer.move_to_paragraph_start(true);
    assert_eq!(buffer.selected_range(), 3..5);
    assert!(buffer.selection_reversed());
    buffer.move_to_paragraph_end(true);
    assert_eq!(buffer.selected_text(), Some("cde"));
    assert!(!buffer.selection_reversed());
}

// NSTextView's `deleteToEndOfParagraph:` (Ctrl+K on macOS): to the end of the line, then its line break, or the
// selection when there is one.
#[test]
fn ctrl_k_deletes_to_the_end_of_the_line_then_its_line_break() {
    let mut buffer = multi_at("abcd\nef", 1);
    assert_eq!(buffer.delete_to_paragraph_end().as_deref(), Some("bcd"));
    assert_eq!(buffer.text(), "a\nef");
    assert!(buffer.undo());
    assert_eq!(buffer.text(), "abcd\nef");
    assert!(buffer.redo());
    assert_eq!(buffer.delete_to_paragraph_end().as_deref(), Some("\n"));
    assert_eq!(buffer.text(), "aef");
    assert_eq!(buffer.cursor(), 1);
    buffer.move_to_paragraph_end(false);
    assert_eq!(buffer.delete_to_paragraph_end(), None, "nothing after the cursor");
    buffer.select(0..2, false);
    assert_eq!(buffer.delete_to_paragraph_end().as_deref(), Some("ae"));
    assert_eq!(buffer.text(), "f");
}

// NSTextView's `transpose:` (Ctrl+T on macOS): the characters around the cursor, the cursor going past them; at the
// end of a line the two before it; nothing with a selection.
#[test]
fn ctrl_t_swaps_the_characters_around_the_cursor() {
    let swapped = |text: &str, cursor: usize| {
        let mut buffer = multi_at(text, cursor);
        buffer.transpose();
        (buffer.text().to_owned(), buffer.cursor())
    };
    assert_eq!(swapped("abcd", 2), ("acbd".into(), 3));
    assert_eq!(swapped("abcd", 4), ("abdc".into(), 4));
    assert_eq!(swapped("abcd\nef", 4), ("abdc\nef".into(), 4));
    assert_eq!(
        swapped("ab\ncd", 3),
        ("abc\nd".into(), 4),
        "the line break before the cursor"
    );
    assert_eq!(swapped("あいう", 3), ("いあう".into(), 6));
    assert_eq!(swapped("abcd", 0), ("abcd".into(), 0));
    assert_eq!(
        swapped("a\nb", 1),
        ("a\nb".into(), 1),
        "one character before the line's end"
    );
    let mut buffer = multi("abcd");
    buffer.select(1..3, false);
    buffer.transpose();
    assert_eq!(buffer.text(), "abcd");
    assert_eq!(buffer.selected_range(), 1..3);
}

// NSTextView's Ctrl+O (`insertNewlineIgnoringFieldEditor:` then `moveBackward:`): a line break after the cursor, in
// place of the selection.
#[test]
fn ctrl_o_puts_a_line_break_after_the_cursor() {
    let mut buffer = multi_at("abcd", 2);
    buffer.open_line();
    assert_eq!(buffer.text(), "ab\ncd");
    assert_eq!(buffer.cursor(), 2);
    buffer.select(1..4, false);
    buffer.open_line();
    assert_eq!(buffer.text(), "a\nd");
    assert_eq!(buffer.cursor(), 1);
}

#[test]
fn moving_and_deleting_cross_line_breaks() {
    let mut buffer = multi("あ\nい");
    buffer.move_home(false);
    buffer.move_left(false);
    assert_eq!(buffer.cursor(), 3);
    buffer.move_right(false);
    assert_eq!(buffer.cursor(), 4);
    buffer.backspace();
    assert_eq!(buffer.text(), "あい");
    assert_eq!(buffer.cursor(), 3);
    buffer.insert("\n");
    buffer.move_left(false);
    buffer.delete();
    assert_eq!(buffer.text(), "あい");
}

// --- characters of several `char`s ---

/// A flag, a heart, a family, a thumb with its skin tone, and "が" with its mark apart.
const CLUSTERS: [&str; 5] = [
    "\u{1f1ef}\u{1f1f5}",
    "\u{2764}\u{fe0f}",
    "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
    "\u{1f44d}\u{1f3fd}",
    "か\u{3099}",
];

#[test]
fn backspace_and_delete_take_a_character_of_several_chars_whole() {
    for cluster in CLUSTERS {
        let text = format!("a{cluster}b");
        let mut buffer = multi_at(&text, 1 + cluster.len());
        buffer.backspace();
        assert_eq!(buffer.text(), "ab", "Backspace after {cluster}");
        assert_eq!(buffer.cursor(), 1);
        let mut buffer = multi_at(&text, 1);
        buffer.delete();
        assert_eq!(buffer.text(), "ab", "Delete before {cluster}");
        assert_eq!(buffer.cursor(), 1);
    }
}

// Flags are pairs of the same kind of `char`: which two make one is told only from the start of their row.
#[test]
fn flags_in_a_row_are_deleted_one_at_a_time() {
    let (japan, france) = ("\u{1f1ef}\u{1f1f5}", "\u{1f1eb}\u{1f1f7}");
    let mut buffer = multi(&[japan, france, japan].concat());
    buffer.backspace();
    assert_eq!(buffer.text(), [japan, france].concat());
    buffer.move_left(false);
    assert_eq!(buffer.cursor(), japan.len());
    buffer.delete();
    assert_eq!(buffer.text(), japan);
}

#[test]
fn an_arrow_steps_over_a_character_of_several_chars_once() {
    for cluster in CLUSTERS {
        // From the end of a line to the start of the next, the line break is one step of its own.
        let text = format!("{cluster}\n{cluster}");
        let stops = [0, cluster.len(), cluster.len() + 1, text.len()];
        let mut buffer = multi_at(&text, 0);
        for stop in &stops[1..] {
            buffer.move_right(false);
            assert_eq!(buffer.cursor(), *stop, "→ over {cluster}");
        }
        for stop in stops[..3].iter().rev() {
            buffer.move_left(false);
            assert_eq!(buffer.cursor(), *stop, "← over {cluster}");
        }
        buffer.move_right(true);
        assert_eq!(buffer.selected_text(), Some(cluster), "Shift+→ over {cluster}");
    }
}

#[test]
fn undo_puts_a_deleted_character_of_several_chars_back_whole() {
    for cluster in CLUSTERS {
        let mut buffer = multi("見て :name");
        let text = format!("見て {cluster}");
        buffer.edit_text_at(&text, text.len());
        buffer.backspace();
        assert_eq!(buffer.text(), "見て ");
        assert!(buffer.undo());
        assert_eq!(buffer.text(), text);
        assert_eq!(buffer.cursor(), text.len());
        assert!(buffer.redo());
        assert_eq!(buffer.text(), "見て ");
    }
}

// --- edges ---

#[test]
fn an_empty_buffer_does_nothing_and_does_not_panic() {
    let mut buffer = TextBuffer::new(true);
    buffer.move_left(true);
    buffer.move_right(true);
    buffer.move_home(true);
    buffer.move_end(true);
    buffer.backspace();
    buffer.delete();
    buffer.select_all();
    assert_eq!(buffer.cut(), None);
    buffer.unmark_text();
    assert_eq!(buffer.offset_from_utf16(5), 0);
    assert_eq!(buffer.offset_to_utf16(5), 0);
    assert_eq!(buffer.text_for_range(&(0..5)), (String::new(), 0..0));
    buffer.replace_text_in_range(Some(3..9), "a");
    assert_eq!(buffer.text(), "a");
    assert_eq!(buffer.selected_range(), 1..1);
}

#[test]
fn ranges_out_of_bounds_or_inside_a_character_are_clamped() {
    let mut buffer = single("😀😀");
    buffer.replace_text_in_range(Some(1..3), "x");
    assert_eq!(buffer.text(), "x😀");
    buffer.replace_and_mark_text_in_range(Some(50..60), "か", Some(7..9));
    assert_eq!(buffer.text(), "x😀か");
    assert_eq!(buffer.selected_range(), 8..8);
}

#[test]
fn the_version_changes_with_the_text_and_only_then() {
    let mut buffer = multi("ab");
    let typed = buffer.version();
    buffer.move_to(1, false);
    buffer.select_all();
    assert_eq!(buffer.version(), typed, "moving and selecting");
    buffer.paste("ab");
    assert_eq!(buffer.version(), typed, "pasting the same text over it");
    buffer.move_to(0, false);
    buffer.backspace();
    assert_eq!(buffer.version(), typed, "Backspace at the start");
    buffer.move_to(2, false);
    buffer.delete();
    assert_eq!(buffer.version(), typed, "Delete at the end");
    let text = buffer.text().to_owned();
    buffer.set_text(&text);
    assert_eq!(buffer.version(), typed, "the same text set");

    buffer.replace_and_mark_text_in_range(None, "に", None);
    let composing = buffer.version();
    assert_ne!(composing, typed);
    buffer.unmark_text();
    assert_eq!(buffer.version(), composing, "committed as it is");
    buffer.replace_text_in_range(None, "日");
    assert_eq!(buffer.text(), "abに日");
    assert_ne!(buffer.version(), composing);
    let committed = buffer.version();
    buffer.backspace();
    assert_ne!(buffer.version(), committed);
    let deleted = buffer.version();
    buffer.set_text_at("", 0);
    assert_ne!(buffer.version(), deleted);
}

#[test]
fn utf16_end_tracks_edits_including_surrogate_pairs() {
    let mut input = multi("あ🦀b");
    input.replace_text_in_range(Some(1..3), "🐈猫");
    input.backspace();
    input.insert("語");
    assert_eq!(input.text(), "あ🐈語b");
    assert_eq!(input.offset_to_utf16(input.text().len()), 5);
    assert_eq!(input.offset_from_utf16(5), input.text().len());
    assert_eq!(input.offset_from_utf16(2), "あ".len());
    input.clear();
    assert_eq!(input.offset_to_utf16(1), 0);
}

#[test]
fn offsets_round_down_from_either_end_after_a_commit_and_an_edit() {
    let mut buffer = multi("abc日本語");
    buffer.replace_and_mark_text_in_range(None, "🦀", None);
    buffer.replace_text_in_range(None, "🌙🦀");
    buffer.replace_text_in_range(Some(2..4), "え");
    buffer.insert("字");
    let text = buffer.text();
    assert_eq!(text, "abえ字本語🌙🦀");
    let mut units = 0;
    for (i, c) in text.char_indices() {
        for byte in i..i + c.len_utf8() {
            assert_eq!(buffer.offset_to_utf16(byte), units);
        }
        for offset in units..units + c.len_utf16() {
            assert_eq!(buffer.offset_from_utf16(offset), i);
        }
        units += c.len_utf16();
    }
    assert_eq!(buffer.offset_to_utf16(text.len()), units);
    assert_eq!(buffer.offset_from_utf16(units), text.len());
}

// An input's `maxLength` (gasho-web's name fields, 60): what is typed or pasted past it is left out, counted in UTF-16
// units as a browser counts them; what is put in place of a selection has the selection's room.
#[test]
fn a_buffer_with_a_max_length_takes_no_more_than_fits() {
    let mut b = TextBuffer::new(false);
    b.set_max_len(Some(4));
    b.insert("ab");
    b.paste("cdef");
    assert_eq!(b.text(), "abcd");
    b.replace_text_in_range(None, "x");
    assert_eq!(b.text(), "abcd", "nothing more is typed once it is full");
    b.select(1..3, false);
    b.paste("😀z");
    assert_eq!(b.text(), "a😀d", "a character of two units takes the room of two");
    b.select(0..b.text().len(), false);
    b.replace_text_in_range(None, "名前を変更");
    assert_eq!(b.text(), "名前を変");
}
