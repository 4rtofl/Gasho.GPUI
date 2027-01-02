// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::selectable_list::{Ends, Key, Outcome, SelectableList, Start, step_row, step_row_where};

fn list(start: Start, rows: usize) -> SelectableList<&'static str> {
    SelectableList::new(start, "", rows)
}

#[test]
fn up_and_down_go_through_the_rows_and_round_the_ends() {
    let mut list = list(Start::First, 3);
    assert_eq!(list.highlighted(), Some(0));
    for at in [1, 2, 0, 1] {
        assert_eq!(list.press(Key::Down), Outcome::Moved(at));
        assert_eq!(list.highlighted(), Some(at));
    }
    for at in [0, 2, 1] {
        assert_eq!(list.press(Key::Up), Outcome::Moved(at));
        assert_eq!(list.highlighted(), Some(at));
    }
}

#[test]
fn with_no_row_highlighted_down_takes_the_first_and_up_the_last() {
    for (key, at) in [(Key::Down, 0), (Key::Up, 2)] {
        let mut list = list(Start::Unpicked, 3);
        assert_eq!(list.highlighted(), None);
        assert_eq!(list.press(key), Outcome::Moved(at));
        assert_eq!(list.highlighted(), Some(at));
    }
}

#[test]
fn a_new_query_starts_the_highlight_over() {
    for (start, first) in [(Start::First, Some(0)), (Start::Unpicked, None)] {
        let mut list = list(start, 5);
        list.press(Key::Up);
        assert_eq!(list.highlighted(), Some(4));
        // As many rows as before: it is the query that starts it over.
        list.show("a", 5);
        assert_eq!(list.highlighted(), first, "{start:?}");
    }
}

#[test]
fn showing_rows_says_whether_the_query_is_a_new_one() {
    let mut list = list(Start::First, 5);
    assert!(!list.show("", 5));
    assert!(!list.show("", 2), "other rows of the same query");
    assert!(list.show("a", 2));
    assert!(!list.show("a", 0));
    list.press(Key::Escape);
    assert!(!list.show("a", 3), "closed");
    assert!(list.show("", 5), "back at one before");
}

#[test]
fn rows_that_come_and_go_under_the_same_query_leave_the_highlight_at_its_place() {
    let mut list = list(Start::First, 5);
    list.press(Key::Up);
    list.show("", 7);
    assert_eq!(list.highlighted(), Some(4));
    // Fewer than its place: the last one, until there are as many again.
    list.show("", 2);
    assert_eq!(list.highlighted(), Some(1));
    list.show("", 0);
    assert_eq!(list.highlighted(), None);
    list.show("", 5);
    assert_eq!(list.highlighted(), Some(4));
    // The keys go on from the row shown highlighted.
    list.show("", 3);
    assert_eq!(list.press(Key::Up), Outcome::Moved(1));
    list.show("", 5);
    assert_eq!(list.highlighted(), Some(1));
}

#[test]
fn enter_picks_the_row_highlighted_and_leaves_the_list_as_it_is() {
    let mut list = list(Start::First, 4);
    list.press(Key::Down);
    list.press(Key::Down);
    let before = list.clone();
    assert_eq!(list.press(Key::Enter), Outcome::Picked(2));
    assert_eq!(list, before);
    // The row shown highlighted, not the place it had among more rows.
    list.show("", 2);
    assert_eq!(list.press(Key::Enter), Outcome::Picked(1));
}

#[test]
fn enter_is_not_the_lists_while_no_row_is_highlighted() {
    assert_eq!(list(Start::Unpicked, 3).press(Key::Enter), Outcome::Ignored);
    assert_eq!(list(Start::First, 0).press(Key::Enter), Outcome::Ignored);
}

#[test]
fn an_empty_list_takes_no_key_but_esc() {
    for start in [Start::First, Start::Unpicked] {
        let mut list = list(start, 0);
        for key in [Key::Up, Key::Down, Key::Enter] {
            assert_eq!(list.press(key), Outcome::Ignored);
        }
        assert_eq!(list.press(Key::Escape), Outcome::Closed);
    }
}

#[test]
fn esc_closes_the_list_for_the_query_it_shows() {
    let mut list = SelectableList::new(Start::First, "a", 3);
    list.press(Key::Down);
    assert!(list.is_open());
    assert_eq!(list.press(Key::Escape), Outcome::Closed);
    assert!(!list.is_open());
    assert_eq!(list.highlighted(), None);
    for key in [Key::Up, Key::Down, Key::Enter, Key::Escape] {
        assert_eq!(list.press(key), Outcome::Ignored);
    }
    // Other rows do not open it again; another query does, from its start.
    list.show("a", 5);
    assert!(!list.is_open());
    list.show("ab", 2);
    assert!(list.is_open());
    assert_eq!(list.highlighted(), Some(0));
    // Back at the query it was closed for.
    list.show("a", 3);
    assert!(!list.is_open());
}

#[test]
fn a_list_closed_at_another_query_than_the_one_it_shows_stays_open_until_that_one_is_shown() {
    let mut list = SelectableList::new(Start::Unpicked, "a", 3);
    list.press(Key::Up);
    list.close_at("ab");
    assert!(list.is_open());
    assert_eq!(list.highlighted(), Some(2));
    list.show("ab", 2);
    assert!(!list.is_open());
    assert_eq!(list.press(Key::Down), Outcome::Ignored);
    list.show("a", 3);
    assert!(list.is_open());
    list.show("ab", 2);
    assert!(!list.is_open(), "back at it");
}

#[test]
fn a_list_closed_at_the_query_it_shows_is_closed_as_by_esc() {
    let mut list = SelectableList::new(Start::First, "a", 3);
    let mut by_esc = list.clone();
    by_esc.press(Key::Escape);
    list.close_at("a");
    assert_eq!(list, by_esc);
    // One query at a time: closed at another, it is open again.
    list.close_at("b");
    assert!(list.is_open());
}

#[test]
fn the_pointer_highlights_the_row_it_is_over() {
    let mut list = list(Start::Unpicked, 4);
    list.point_at(2);
    assert_eq!(list.highlighted(), Some(2));
    assert_eq!(list.press(Key::Down), Outcome::Moved(3));
}

/// Every run of six events, from every start: a row there is none of is never highlighted nor picked, and a key does what
/// its outcome says and nothing else.
#[test]
fn no_run_of_events_leaves_the_rows() {
    #[derive(Debug, Clone, Copy)]
    enum Event {
        Press(Key),
        Show(&'static str, usize),
        PointAt(usize),
        CloseAt(&'static str),
    }
    const EVENTS: [Event; 10] = [
        Event::Press(Key::Up),
        Event::Press(Key::Down),
        Event::Press(Key::Enter),
        Event::Press(Key::Escape),
        Event::Show("a", 0),
        Event::Show("a", 2),
        Event::Show("b", 1),
        Event::Show("b", 3),
        Event::PointAt(2),
        Event::CloseAt("b"),
    ];

    fn run(list: &SelectableList<&'static str>, rows: usize, left: usize) {
        if left == 0 {
            return;
        }
        for event in EVENTS {
            let mut next = list.clone();
            let mut rows = rows;
            match event {
                Event::Show(query, shown) => {
                    next.show(query, shown);
                    rows = shown;
                }
                Event::PointAt(row) => next.point_at(row),
                Event::CloseAt(query) => next.close_at(query),
                Event::Press(key) => match next.press(key) {
                    Outcome::Moved(to) => {
                        assert!(matches!(key, Key::Up | Key::Down));
                        assert_eq!(next.highlighted(), Some(to), "{list:?} {event:?}");
                    }
                    Outcome::Picked(row) => {
                        assert_eq!(key, Key::Enter);
                        assert_eq!(list.highlighted(), Some(row), "{list:?} {event:?}");
                        assert_eq!(&next, list);
                    }
                    Outcome::Closed => {
                        assert_eq!(key, Key::Escape);
                        assert!(list.is_open() && !next.is_open(), "{list:?} {event:?}");
                    }
                    Outcome::Ignored => assert_eq!(&next, list, "{event:?}"),
                },
            }
            assert!(next.highlighted().is_none_or(|at| at < rows), "{list:?} {event:?}");
            assert!(next.is_open() || next.highlighted().is_none(), "{list:?} {event:?}");
            run(&next, rows, left - 1);
        }
    }

    for start in [Start::First, Start::Unpicked] {
        run(&SelectableList::new(start, "a", 2), 2, 6);
    }
}

#[test]
fn step_row_wraps_or_stops_at_ends() {
    assert_eq!(step_row(None, 0, "down", Ends::Wrap), None);
    assert_eq!(step_row(Some(0), 3, "left", Ends::Wrap), None);

    // Wrapping navigation.
    assert_eq!(step_row(None, 3, "down", Ends::Wrap), Some(0));
    assert_eq!(step_row(None, 3, "up", Ends::Wrap), Some(2));
    assert_eq!(step_row(Some(2), 3, "down", Ends::Wrap), Some(0));
    assert_eq!(step_row(Some(0), 3, "up", Ends::Wrap), Some(2));
    assert_eq!(step_row(Some(1), 3, "home", Ends::Wrap), Some(0));
    assert_eq!(step_row(Some(1), 3, "end", Ends::Wrap), Some(2));
    assert_eq!(step_row(Some(9), 3, "down", Ends::Wrap), Some(0));

    // Clamping (stop at ends) navigation.
    assert_eq!(step_row(None, 3, "down", Ends::Stop), Some(0));
    assert_eq!(step_row(None, 3, "up", Ends::Stop), Some(2));
    assert_eq!(step_row(Some(2), 3, "down", Ends::Stop), Some(2));
    assert_eq!(step_row(Some(0), 3, "up", Ends::Stop), Some(0));
    assert_eq!(step_row(Some(1), 3, "down", Ends::Stop), Some(2));
    assert_eq!(step_row(Some(1), 3, "up", Ends::Stop), Some(0));
    assert_eq!(step_row(Some(1), 3, "home", Ends::Stop), Some(0));
    assert_eq!(step_row(Some(1), 3, "end", Ends::Stop), Some(2));
}

#[test]
fn step_row_where_skips_disabled_rows() {
    let enabled = [false, true, false, true, false];
    let ok = |i: usize| enabled[i];

    assert_eq!(step_row_where(None, 5, "down", Ends::Wrap, ok), Some(1));
    assert_eq!(step_row_where(None, 5, "up", Ends::Wrap, ok), Some(3));
    assert_eq!(step_row_where(Some(1), 5, "down", Ends::Wrap, ok), Some(3));
    assert_eq!(step_row_where(Some(3), 5, "down", Ends::Wrap, ok), Some(1));
    assert_eq!(step_row_where(Some(1), 5, "up", Ends::Wrap, ok), Some(3));
    assert_eq!(step_row_where(Some(1), 5, "home", Ends::Wrap, ok), Some(1));
    assert_eq!(step_row_where(Some(1), 5, "end", Ends::Wrap, ok), Some(3));

    assert_eq!(step_row_where(Some(1), 5, "down", Ends::Stop, ok), Some(3));
    assert_eq!(step_row_where(Some(3), 5, "down", Ends::Stop, ok), Some(3));
    assert_eq!(step_row_where(Some(1), 5, "up", Ends::Stop, ok), Some(1));
    assert_eq!(step_row_where(Some(0), 5, "up", Ends::Stop, ok), None);
    assert_eq!(step_row_where(None, 5, "down", Ends::Wrap, |_| false), None);
}
