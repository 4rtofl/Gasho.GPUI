// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::file_router::{Answered, FileKey, FileResponseRouter, FileSource};
use gasho_gpui_core::state::{ClientToHub, HubToClient};
use serde_json::json;

/// Who reads files in the app: the files panel, and an image of a reply.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reader {
    Panel,
    Image(usize),
}
use Reader::{Image, Panel};

fn key(machine: &str, session_id: &str, path: &str) -> FileKey {
    FileKey {
        machine: machine.into(),
        session_id: session_id.into(),
        path: path.into(),
    }
}

fn file(path: &str) -> FileSource {
    FileSource::File(key("m1", "s1", path))
}

fn folder(path: &str) -> FileSource {
    FileSource::Folder(key("m1", "s1", path))
}

fn get(path: &str) -> ClientToHub {
    get_in(path, None)
}

fn get_in(path: &str, encoding: Option<&str>) -> ClientToHub {
    ClientToHub::FileGet {
        machine: "m1".into(),
        session_id: "s1".into(),
        path: path.into(),
        encoding: encoding.map(Into::into),
    }
}

/// `reader` asks for `source`, which nothing is reading yet.
fn read(router: &mut FileResponseRouter<Reader>, source: FileSource, reader: Reader) {
    assert!(router.ask(source, reader).is_some());
}

/// gasho-hub's answer to a get of `source`: that it cannot be read, as what was read does not matter to the router.
fn answer(source: &FileSource) -> HubToClient {
    let (kind, key) = match source {
        FileSource::Folder(key) => ("dir", key),
        FileSource::File(key) => ("file", key),
    };
    serde_json::from_value(json!({
        "type": kind, "machine": key.machine, "sessionId": key.session_id, "path": key.path, "error": "missing"
    }))
    .unwrap()
}

#[test]
fn a_read_is_asked_once_and_its_answer_goes_to_all_who_asked() {
    let mut router = FileResponseRouter::default();
    assert_eq!(router.ask(file("a.png"), Image(1)), Some(get("a.png")));
    assert_eq!(router.ask(file("a.png"), Panel), None);
    // The panel reading again while it is being read.
    assert_eq!(router.ask(file("a.png"), Panel), None);

    assert_eq!(
        router.receive(&answer(&file("a.png"))),
        Answered::Current(vec![Image(1), Panel])
    );
    assert_eq!(router.ask(file("a.png"), Panel), Some(get("a.png")), "read again");
}

#[test]
fn answers_go_by_the_working_server_the_session_and_the_path_in_any_order() {
    let mut router = FileResponseRouter::default();
    let sources = [
        file("docs"),
        folder("docs"),
        file("docs/a.md"),
        FileSource::File(key("m2", "s1", "docs")),
        FileSource::File(key("m1", "s2", "docs")),
    ];
    for (i, source) in sources.iter().enumerate() {
        assert!(router.ask(source.clone(), Image(i)).is_some(), "{source:?}");
    }
    for (i, source) in sources.iter().enumerate().rev() {
        assert_eq!(
            router.receive(&answer(source)),
            Answered::Current(vec![Image(i)]),
            "{source:?}"
        );
    }
}

#[test]
fn a_folder_is_asked_for_with_dir_get() {
    let mut router = FileResponseRouter::default();
    assert_eq!(
        router.ask(folder("docs"), Panel),
        Some(ClientToHub::DirGet {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: "docs".into(),
        })
    );
}

// gasho-daemon reads and writes at once, each in a task of its own: a read asked before the file was written may hold
// the text from before, whichever answer comes first.
#[test]
fn a_file_saved_while_it_is_read_is_read_again_once_the_old_answer_came() {
    let mut router = FileResponseRouter::default();
    read(&mut router, file("a.md"), Image(1));
    router.written(&key("m1", "s1", "a.md"));
    // The panel reads it again just after the save: not beside the old read, whose answer could not be told from it.
    assert_eq!(router.ask(file("a.md"), Panel), None);

    assert_eq!(
        router.receive(&answer(&file("a.md"))),
        Answered::Outdated(Some(Box::new(get("a.md"))))
    );
    assert_eq!(
        router.receive(&answer(&file("a.md"))),
        Answered::Current(vec![Image(1), Panel])
    );
}

#[test]
fn saves_while_one_read_is_awaited_make_one_read_and_a_save_during_that_one_makes_another() {
    let mut router = FileResponseRouter::default();
    let saved = key("m1", "s1", "a.md");
    read(&mut router, file("a.md"), Panel);
    router.written(&saved);
    router.written(&saved);
    assert_eq!(
        router.receive(&answer(&file("a.md"))),
        Answered::Outdated(Some(Box::new(get("a.md"))))
    );

    router.written(&saved);
    assert_eq!(
        router.receive(&answer(&file("a.md"))),
        Answered::Outdated(Some(Box::new(get("a.md"))))
    );
    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Current(vec![Panel]));
}

#[test]
fn a_file_read_after_it_was_saved_is_read_at_once() {
    let mut router = FileResponseRouter::default();
    router.written(&key("m1", "s1", "a.md"));
    assert_eq!(router.ask(file("a.md"), Panel), Some(get("a.md")));
    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Current(vec![Panel]));
}

// Its row says when it was written and its size, and a file made has a new one.
#[test]
fn a_save_outdates_the_listing_of_its_folder_being_read_and_nothing_else() {
    let mut router = FileResponseRouter::default();
    let others = [file("docs/b.md"), folder("docs/a.md"), folder(""), file("docs")];
    for source in others.iter().chain([&folder("docs")]) {
        read(&mut router, source.clone(), Panel);
    }
    router.written(&key("m1", "s1", "docs/a.md"));

    assert!(matches!(
        router.receive(&answer(&folder("docs"))),
        Answered::Outdated(Some(_))
    ));
    for source in &others {
        assert_eq!(
            router.receive(&answer(source)),
            Answered::Current(vec![Panel]),
            "{source:?}"
        );
    }
}

#[test]
fn who_left_is_not_handed_the_answer_which_still_ends_the_read() {
    let mut router = FileResponseRouter::default();
    read(&mut router, file("a.md"), Panel);
    router.forget(&Panel);
    // Opened again before the answer came: the read on its way is the one waited for.
    assert_eq!(router.ask(file("a.md"), Panel), None);
    router.forget(&Panel);

    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Current(vec![]));
    assert_eq!(router.ask(file("a.md"), Panel), Some(get("a.md")));
}

#[test]
fn an_outdated_read_no_one_waits_for_is_not_asked_again() {
    let mut router = FileResponseRouter::default();
    read(&mut router, file("a.md"), Panel);
    router.written(&key("m1", "s1", "a.md"));
    router.forget(&Panel);
    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Outdated(None));
    assert_eq!(router.ask(file("a.md"), Panel), Some(get("a.md")));
}

// The answers of a connection end with it, so each read is asked for afresh on the next one.
#[test]
fn a_lost_connection_gives_back_who_waited_and_ends_all_reads() {
    let mut router = FileResponseRouter::default();
    read(&mut router, file("b.png"), Image(1));
    read(&mut router, folder("docs"), Panel);
    router.written(&key("m1", "s1", "b.png"));

    let mut waited = router.connection_lost();
    waited.sort_by_key(|reader| *reader == Panel);
    assert_eq!(waited, [Image(1), Panel]);
    assert!(router.connection_lost().is_empty());

    assert_eq!(router.ask(file("b.png"), Image(2)), Some(get("b.png")));
    assert_eq!(
        router.receive(&answer(&file("b.png"))),
        Answered::Current(vec![Image(2)])
    );
}

// gasho-hub still answers what it was asked for a working server that went away, by an error: it may come after the
// working server is back and the file is asked for again.
#[test]
fn the_late_answer_from_before_a_working_server_went_away_is_not_taken_for_the_new_one() {
    let mut router = FileResponseRouter::default();
    let elsewhere = FileSource::File(key("m2", "s1", "a.md"));
    read(&mut router, file("a.md"), Panel);
    read(&mut router, elsewhere.clone(), Image(1));
    assert_eq!(router.machine_lost("m1"), [Panel]);

    assert_eq!(router.ask(file("a.md"), Panel), None);
    assert_eq!(
        router.receive(&answer(&file("a.md"))),
        Answered::Outdated(Some(Box::new(get("a.md"))))
    );
    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Current(vec![Panel]));
    assert_eq!(router.receive(&answer(&elsewhere)), Answered::Current(vec![Image(1)]));
}

// The answer does not say which encoding was asked for: `auto` is answered by the name of the text's own, and an error by
// none.
#[test]
fn a_file_asked_for_in_another_encoding_is_read_again_in_that_one() {
    let mut router = FileResponseRouter::default();
    let key = key("m1", "s1", "a.txt");
    assert_eq!(
        router.ask_in(key.clone(), "auto", Panel),
        Some(get_in("a.txt", Some("auto")))
    );
    assert_eq!(router.ask_in(key.clone(), "auto", Panel), None);
    // Picked in the panel before the answer came, and then another.
    assert_eq!(router.ask_in(key.clone(), "EUC-JP", Panel), None);
    assert_eq!(router.ask_in(key, "Shift_JIS", Panel), None);

    assert_eq!(
        router.receive(&answer(&file("a.txt"))),
        Answered::Outdated(Some(Box::new(get_in("a.txt", Some("Shift_JIS")))))
    );
    assert_eq!(router.receive(&answer(&file("a.txt"))), Answered::Current(vec![Panel]));
}

#[test]
fn who_takes_any_encoding_leaves_the_one_asked_for() {
    let mut router = FileResponseRouter::default();
    let key = key("m1", "s1", "a.svg");
    assert!(router.ask_in(key.clone(), "UTF-16LE", Panel).is_some());
    assert_eq!(router.ask(file("a.svg"), Image(1)), None);
    assert_eq!(
        router.receive(&answer(&file("a.svg"))),
        Answered::Current(vec![Panel, Image(1)])
    );

    // The other way round, the read on its way is in none.
    read(&mut router, file("a.svg"), Image(1));
    assert_eq!(router.ask_in(key, "UTF-16LE", Panel), None);
    assert_eq!(
        router.receive(&answer(&file("a.svg"))),
        Answered::Outdated(Some(Box::new(get_in("a.svg", Some("UTF-16LE")))))
    );
}

// It may come back with an older gasho-daemon, for which gasho-hub refuses a `file.get` with an encoding.
#[test]
fn the_encoding_asked_for_goes_with_the_working_server() {
    let mut router = FileResponseRouter::default();
    assert!(router.ask_in(key("m1", "s1", "a.txt"), "auto", Panel).is_some());
    assert_eq!(router.machine_lost("m1"), [Panel]);
    assert_eq!(router.ask(file("a.txt"), Panel), None);
    assert_eq!(
        router.receive(&answer(&file("a.txt"))),
        Answered::Outdated(Some(Box::new(get("a.txt"))))
    );
}

#[test]
fn a_read_that_could_not_be_sent_gives_back_who_asked_and_is_asked_afresh() {
    let mut router = FileResponseRouter::default();
    read(&mut router, file("a.md"), Panel);
    assert_eq!(router.unsent(&file("a.md")), [Panel]);
    assert_eq!(router.ask(file("a.md"), Panel), Some(get("a.md")));
}

#[test]
fn what_was_not_asked_for_is_no_ones() {
    let mut router = FileResponseRouter::<Reader>::default();
    assert_eq!(router.receive(&answer(&file("a.md"))), Answered::Unasked);
    let pong: HubToClient = serde_json::from_value(json!({"type": "pong"})).unwrap();
    assert_eq!(router.receive(&pong), Answered::Unasked);
}
