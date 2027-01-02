// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images of the conversation, from what asks for them to what is drawn, and freed once it is not
//! (4rtofl/Gasho.Epic#2030). Whom an answer to `file.get` goes to is in [`super::file_reads_tests`].

use std::cell::RefCell;
use std::sync::{Arc, Weak, mpsc};
use std::time::Duration;

use gasho_gpui::media_controller::{Media, Outcome};
use gasho_gpui::ws;
use gpui::{
    Entity, Image, ImageFormat, ImageId, Pixels, RenderImage, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px,
};
use serde_json::{Value, json};

use super::file_reads_tests::{
    asked, file_answer, file_in, get, picture, told, window, working_server, working_server_told,
};
use super::parts::run_until;
use super::test_hub::{Reply, Request, Server, not_found};
use super::tests::{bmp, hub_event};
use super::{Detail, Page, Root, Screen};

/// Sent by Claude, and read through gasho-hub's `/media/`.
const SENT: &str = "/tmp/sent.svg";
/// Another, sent with it.
const ALSO_SENT: &str = "/tmp/also-sent.svg";
/// Of a reply, in the session's folder, and read with `file.get`.
const REPLIED: &str = "docs/a.png";
const REPLIED_KEY: &str = "/repo/docs/a.png";

thread_local! {
    static FREED: RefCell<Vec<ImageId>> = const { RefCell::new(Vec::new()) };
}

/// GPUI is told to drop `image`.
pub(super) fn freed(image: &RenderImage) {
    FREED.with_borrow_mut(|freed| freed.push(image.id));
}

/// The images GPUI was told to drop since this was last asked.
pub(super) fn freed_since() -> Vec<ImageId> {
    let mut freed = FREED.take();
    freed.sort_by_key(|id| id.0);
    freed
}

/// What a conversation has of an image.
#[derive(Debug, PartialEq)]
pub(super) enum Shown {
    Unasked,
    Reading,
    Drawn,
    Unsupported(String),
    Failed,
}

pub(super) fn shown_in(detail: &Detail, key: &str) -> Shown {
    match detail.media.get(key) {
        None => Shown::Unasked,
        Some(Media::Reading(_)) => Shown::Reading,
        Some(Media::Done(Outcome::Loaded(_))) => Shown::Drawn,
        Some(Media::Done(Outcome::Unsupported(mime))) => Shown::Unsupported(mime.clone()),
        Some(Media::Done(Outcome::Failed)) => Shown::Failed,
    }
}

/// The picture a conversation draws, without holding it.
pub(super) fn drawn_in(detail: &Detail, key: &str) -> Weak<RenderImage> {
    match detail.media.get(key) {
        Some(Media::Done(Outcome::Loaded(image))) => Arc::downgrade(image),
        _ => panic!("{key} is not drawn"),
    }
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> Shown {
    root.read_with(cx, |root, _| {
        shown_in(root.detail_ref().expect("a session is open"), key)
    })
}

fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> Weak<RenderImage> {
    root.read_with(cx, |root, _| {
        drawn_in(root.detail_ref().expect("a session is open"), key)
    })
}

/// The ids of `pictures`, as [`freed_since`] gives them.
pub(super) fn ids(pictures: &[&Weak<RenderImage>]) -> Vec<ImageId> {
    let held = |picture: &&Weak<RenderImage>| picture.upgrade().expect("it is held").id;
    let mut ids: Vec<_> = pictures.iter().map(held).collect();
    ids.sort_by_key(|id| id.0);
    ids
}

fn image(mime: &str, body: &str) -> Reply {
    Reply {
        status: 200,
        headers: vec![("content-type".into(), mime.into())],
        body: body.into(),
    }
}

/// A gasho-hub, and a web server, with an image at each path but those named for what comes of them.
fn images(request: &Request) -> Reply {
    let path = &request.path;
    if path.contains("gone") {
        not_found()
    } else if path.contains("broken") {
        image("image/png", "not a picture")
    } else if path.contains("heic") {
        image("image/heic", "a photo")
    } else {
        image(
            "image/svg+xml",
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30"/></svg>"#,
        )
    }
}

/// [`window`], signed in at `server`.
fn window_at<'a>(
    app: &'a mut TestAppContext,
    server: &Server,
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (root, cx, next) = window(app);
    let url = server.url.clone();
    root.update(cx, |root, _| root.connection.move_for_test(url));
    freed_since();
    (root, cx, next)
}

/// An entry that sends the images at `paths`.
fn sending(uuid: &str, paths: &[&str]) -> Value {
    let files: Vec<_> = paths
        .iter()
        .map(|path| json!({"path": path, "kind": "image"}))
        .collect();
    json!({"uuid": uuid, "role": "assistant", "blocks": [
        {"type": "tool_use", "id": uuid, "name": "SendUserFile", "sent": {"files": files}}
    ]})
}

fn replying(uuid: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": "assistant", "blocks": [{"type": "text", "text": text}]})
}

/// gasho-hub's answer with the whole conversation of `session`.
fn page_told(session: &str, entries: &[Value]) -> Value {
    json!({"type": "transcript.page", "machine": "m1", "sessionId": session, "start": 0,
        "total": entries.len(), "entries": entries})
}

/// The whole conversation of `session` is asked for, and answered.
fn page(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str, entries: &[Value]) {
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        // A page is taken only once it was asked for.
        live.load(Page::Latest);
    });
    told(root, cx, page_told(session, entries));
    redraw(root, cx);
}

fn append(root: &Entity<Root>, cx: &mut VisualTestContext, entry: Value) {
    let message = json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": [entry]});
    told(root, cx, message);
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.redraw_conversation(cx);
        cx.notify();
    });
    cx.run_until_parked();
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str) {
    root.update(cx, |root, cx| root.open_session("m1", session, cx));
    redraw(root, cx);
}

/// Waits until none of `keys` is being read, and draws what came.
fn until_read(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &[&str]) {
    run_until(cx, |cx| {
        let waits = |key: &&str| matches!(shown(root, cx, key), Shown::Unasked | Shown::Reading);
        !keys.iter().any(waits)
    });
    redraw(root, cx);
}

/// The conversation of s1 with an image of each kind, all drawn: one sent, one of the folder, and one of the web at
/// `web`.
fn three_drawn(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    next: &impl Fn() -> Value,
    web: &str,
) -> [Weak<RenderImage>; 3] {
    let reply = replying("r", &format!("![図]({REPLIED})\n\n![絵]({web})"));
    page(root, cx, "s1", &[sending("a", &[SENT]), reply]);
    assert_eq!(asked(next), get("file.get", "s1", REPLIED));
    file_in(root, cx, "s1", REPLIED, picture());
    let keys = [SENT, REPLIED_KEY, web];
    until_read(root, cx, &keys);
    keys.map(|key| {
        assert_eq!(shown(root, cx, key), Shown::Drawn, "{key}");
        drawn(root, cx, key)
    })
}

// Condition 1.
#[test]
fn another_conversation_frees_the_pictures_of_the_one_before_each_once() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    let web = format!("{}/web.svg", server.url);
    let pictures = three_drawn(&root, cx, &next, &web);
    let of_the_first = ids(&pictures.each_ref());
    for _ in 0..3 {
        redraw(&root, cx);
    }
    assert_eq!(freed_since(), [], "those drawn stay");

    open(&root, cx, "s3");
    assert_eq!(freed_since(), of_the_first);
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(
        pictures.iter().all(|picture| picture.strong_count() == 0),
        "none is held"
    );
    assert_eq!(freed_since(), []);

    // Back in it, they are read again.
    open(&root, cx, "s1");
    let again = three_drawn(&root, cx, &next, &web);
    assert_ne!(ids(&again.each_ref()), of_the_first);
    assert_eq!(freed_since(), []);
}

#[test]
fn going_to_and_fro_reads_each_image_once_a_time_and_holds_those_of_one_conversation() {
    const IMAGES: usize = 24;
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, _next) = window_at(&mut app, &server);
    let paths = |session: &str| -> Vec<String> { (0..IMAGES).map(|n| format!("/tmp/{session}-{n}.svg")).collect() };
    let mut before: Vec<Weak<RenderImage>> = Vec::new();
    for turn in 0..6 {
        let session = if turn % 2 == 0 { "s1" } else { "s3" };
        let of_the_last = ids(&before.iter().collect::<Vec<_>>());
        open(&root, cx, session);
        assert_eq!(freed_since(), of_the_last, "turn {turn}");
        let paths = paths(session);
        let paths: Vec<_> = paths.iter().map(String::as_str).collect();
        // Told of twice, as when it is asked for again.
        for _ in 0..2 {
            page(&root, cx, session, &[sending("a", &paths)]);
        }
        until_read(&root, cx, &paths);
        redraw(&root, cx);
        assert_eq!(before.iter().filter(|picture| picture.strong_count() > 0).count(), 0);
        before = paths.iter().map(|path| drawn(&root, cx, path)).collect();
        assert_eq!(server.requests().len(), IMAGES * (turn + 1));
    }
}

#[test]
fn the_end_of_the_conversation_and_of_the_sign_in_frees_its_pictures() {
    for by_the_hub in [false, true] {
        let mut app = TestAppContext::single();
        let server = Server::start(images);
        let (root, cx, next) = window_at(&mut app, &server);
        let pictures = three_drawn(&root, cx, &next, &format!("{}/web.svg", server.url));
        let of_it = ids(&pictures.each_ref());
        // The connection lost and back frees nothing: what was read is drawn all along.
        for event in [ws::Event::Connecting, ws::Event::Connected] {
            root.update(cx, |root, cx| root.ws_event(event, cx));
            redraw(&root, cx);
        }
        working_server(&root, cx, false);
        working_server(&root, cx, true);
        assert_eq!(freed_since(), []);

        root.update(cx, |root, cx| match by_the_hub {
            true => root.ws_event(ws::Event::Unauthorized, cx),
            false => root.close_session(cx),
        });
        redraw(&root, cx);
        assert_eq!(freed_since(), of_it, "{by_the_hub}");
        redraw(&root, cx);
        assert!(pictures.iter().all(|picture| picture.strong_count() == 0));
    }
}

/// What came of it is let go, and it is read once more: at the end it is drawn.
#[test]
fn an_image_decoded_as_gasho_hub_is_connected_again_is_read_once_more_and_drawn() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &[replying("r", &format!("![図]({REPLIED})"))]);
    assert_eq!(asked(&next), get("file.get", "s1", REPLIED));
    root.update(cx, |root, cx| {
        root.ws_event(hub_event(file_answer("s1", REPLIED, picture())), cx);
        assert_eq!(shown_in(root.detail_ref().unwrap(), REPLIED_KEY), Shown::Reading);
        root.ws_event(ws::Event::Connected, cx);
    });
    cx.run_until_parked();
    assert_eq!(asked(&next), get("file.get", "s1", REPLIED));
    assert_eq!(shown(&root, cx, REPLIED_KEY), Shown::Reading);
    file_in(&root, cx, "s1", REPLIED, picture());
    assert_eq!(shown(&root, cx, REPLIED_KEY), Shown::Drawn);
    assert_eq!(freed_since(), []);
}

#[test]
fn an_image_sent_again_is_read_again_and_frees_the_picture_it_was_alone() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    let [sent, others @ ..] = three_drawn(&root, cx, &next, &format!("{}/web.svg", server.url));
    let before = ids(&[&sent]);
    append(&root, cx, sending("b", &[SENT]));
    until_read(&root, cx, &[SENT]);
    assert_eq!(freed_since(), before);
    assert_eq!(sent.strong_count(), 0);
    assert_ne!(ids(&[&drawn(&root, cx, SENT)]), before);
    assert!(others.iter().all(|picture| picture.strong_count() > 0));
}

#[test]
fn an_answer_that_comes_once_another_conversation_is_open_is_let_go() {
    let mut app = TestAppContext::single();
    let (let_through, held) = mpsc::channel();
    let (came, comes) = mpsc::channel();
    let server = Server::start(move |request| {
        came.send(request.path.clone()).ok();
        held.recv().ok();
        images(request)
    });
    let (root, cx, _next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &[sending("a", &[SENT])]);
    let wait = Duration::from_secs(5);
    assert!(comes.recv_timeout(wait).expect("it is asked for").contains("/s1?"));

    // The same path, in the other: each is asked for of its own session.
    open(&root, cx, "s3");
    page(&root, cx, "s3", &[sending("a", &[SENT])]);
    let_through.send(()).expect("the server waits");
    assert!(comes.recv_timeout(wait).expect("it is asked for").contains("/s3?"));
    for _ in 0..20 {
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(shown(&root, cx, SENT), Shown::Reading, "that was of s1");
    let_through.send(()).expect("the server waits");
    until_read(&root, cx, &[SENT]);
    assert_eq!(shown(&root, cx, SENT), Shown::Drawn);
    assert_eq!(freed_since(), [], "what came late was never drawn");
}

// Condition 2.
#[test]
fn an_image_that_cannot_be_decoded_and_one_of_a_type_not_drawn_say_so_each_in_its_words() {
    const BROKEN: &str = "/tmp/broken.png";
    const GONE: &str = "/tmp/gone.png";
    const PHOTO: &str = "/tmp/photo-heic.png";
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    let web = |name: &str| format!("{}/{name}", server.url);
    let reply = format!(
        "![壊れた]({})\n\n![写真]({})\n\n![図]({REPLIED})",
        web("broken.png"),
        web("photo-heic.png")
    );
    let sent = sending("a", &[BROKEN, GONE, PHOTO]);
    page(&root, cx, "s1", &[sent, replying("r", &reply)]);
    until_read(
        &root,
        cx,
        &[BROKEN, GONE, PHOTO, &web("broken.png"), &web("photo-heic.png")],
    );
    assert_eq!(shown(&root, cx, BROKEN), Shown::Failed);
    assert_eq!(shown(&root, cx, GONE), Shown::Failed);
    assert_eq!(shown(&root, cx, PHOTO), Shown::Unsupported("image/heic".into()));
    assert_eq!(shown(&root, cx, &web("broken.png")), Shown::Failed);
    assert_eq!(
        shown(&root, cx, &web("photo-heic.png")),
        Shown::Unsupported("image/heic".into())
    );

    // Gasho Canary says why it draws no HEIC (more-images).
    let photo = if !cfg!(feature = "canary") {
        "photo-heic.png：この形式は表示できません（image/heic）"
    } else if cfg!(target_os = "macos") {
        "photo-heic.png：画像を読めませんでした（壊れているか、対応していない画像です）"
    } else {
        "photo-heic.png：この OS では表示できません（HEIC は macOS だけ）"
    };
    for said in [
        "broken.png：表示できません（ファイルが消えたか、移された可能性があります）",
        "gone.png：表示できません（ファイルが消えたか、移された可能性があります）",
        photo,
    ] {
        let selector = format!("sent-unavailable:{said}").leak();
        assert!(cx.debug_bounds(selector).is_some(), "{said}");
    }
    // Those of a reply are their links.
    assert_eq!(asked(&next), get("file.get", "s1", REPLIED));
    file_in(
        &root,
        cx,
        "s1",
        REPLIED,
        json!({"image": {"mime": "image/png", "data": "AAAA"}}),
    );
    until_read(&root, cx, &[REPLIED_KEY]);
    assert_eq!(shown(&root, cx, REPLIED_KEY), Shown::Failed);
    for src in [web("broken.png"), web("photo-heic.png"), REPLIED.into()] {
        let selector = format!("reply-picture:{src}").leak();
        assert!(cx.debug_bounds(selector).is_none(), "{src}");
    }

    // Connected again, those that failed are read again; of a type not drawn, it stays so.
    let asked_for = |path: &str| {
        let requests = server.requests();
        let of = requests.iter().filter(|request| request.path.contains(path));
        of.count()
    };
    let before = ["broken", "gone", "heic"].map(asked_for);
    assert_eq!(before, [2, 1, 2]);
    working_server(&root, cx, false);
    working_server(&root, cx, true);
    until_read(&root, cx, &[BROKEN, GONE, &web("broken.png")]);
    assert_eq!(["broken", "gone", "heic"].map(asked_for), [4, 2, 2]);
    assert_eq!(freed_since(), [], "there was no picture");
}

#[test]
fn an_image_that_failed_is_read_again_as_the_user_opens_it_from_their_message() {
    const GONE: &str = "/tmp/gone.png";
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, _next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &[sending("a", &[GONE, SENT])]);
    until_read(&root, cx, &[GONE, SENT]);
    assert_eq!(server.requests().len(), 2);
    for (path, requests) in [(GONE, 3), (SENT, 3), (GONE, 4)] {
        root.update(cx, |root, cx| {
            root.open_attached_image(path.into(), "a.png".into(), cx);
        });
        until_read(&root, cx, &[path]);
        assert_eq!(server.requests().len(), requests, "{path}");
        root.update(cx, |root, cx| root.close_viewer(cx));
        redraw(&root, cx);
    }
    assert_eq!(freed_since(), [], "closed, it is drawn in the conversation still");
}

/// A conversation higher than the window, which ends with images: two sent, one under the other, whose room is more than
/// what the conversation follows its end from, and one of the folder in the reply.
fn ending_with_images() -> [Value; 4] {
    [
        replying("t", &"読み返す行です。\n\n".repeat(80)),
        sending("a", &[SENT]),
        sending("b", &[ALSO_SENT]),
        replying("r", &format!("![図]({REPLIED})\n\n終わりました。")),
    ]
}

/// The image of the reply, asked for as it is drawn, comes.
fn replied_comes(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    assert_eq!(asked(next), get("file.get", "s1", REPLIED));
    file_in(root, cx, "s1", REPLIED, picture());
    until_read(root, cx, &[SENT, ALSO_SENT, REPLIED_KEY]);
    for key in [SENT, ALSO_SENT, REPLIED_KEY] {
        assert_eq!(shown(root, cx, key), Shown::Drawn, "{key}");
    }
}

/// How far the conversation is scrolled, and how far it can be.
fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("a session is open").scroll;
        (scroll.offset().y, scroll.max_offset().y)
    })
}

#[track_caller]
fn assert_at_its_end(root: &Entity<Root>, cx: &mut VisualTestContext, when: &str) {
    let (offset, max) = scrolled(root, cx);
    assert!(max > px(600.), "{when}: it is higher than the window: {max:?}");
    assert_eq!(offset, -max, "{when}");
}

/// The conversation is scrolled to `y`, and drawn there.
fn read_at(root: &Entity<Root>, cx: &mut VisualTestContext, y: Pixels) {
    root.update(cx, |root, _| {
        let detail = root.detail_ref().expect("a session is open");
        detail.scroll.set_offset(point(px(0.), y));
    });
    redraw(root, cx);
    assert_eq!(scrolled(root, cx).0, y);
}

/// The working server goes with another conversation open, and that of s1, which ends with images, is open again.
fn back_in_it_while_away(root: &Entity<Root>, cx: &mut VisualTestContext) {
    open(root, cx, "s3");
    working_server(root, cx, false);
    open(root, cx, "s1");
    page(root, cx, "s1", &ending_with_images());
    assert_eq!(
        shown(root, cx, SENT),
        Shown::Unasked,
        "nothing is asked of a server away"
    );
}

/// A gasho-hub that gives no image until the sender it comes with is dropped.
fn images_held() -> (Server, mpsc::Sender<()>) {
    let (let_through, held) = mpsc::channel::<()>();
    let server = Server::start(move |request| {
        held.recv().ok();
        images(request)
    });
    (server, let_through)
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1. Away, its images are but their names: they take their room again as the server
// is back, whatever comes of them, and whenever.
#[test]
fn read_at_its_end_a_conversation_stays_there_as_the_working_server_is_back() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &ending_with_images());
    replied_comes(&root, cx, &next);
    assert_at_its_end(&root, cx, "read");
    for time in 0..2 {
        working_server(&root, cx, false);
        redraw(&root, cx);
        assert_at_its_end(&root, cx, &format!("away, {time}"));
        working_server(&root, cx, true);
        redraw(&root, cx);
        assert_at_its_end(&root, cx, &format!("back, {time}"));
    }
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1.
#[test]
fn read_at_its_end_a_conversation_stays_there_however_soon_its_images_come() {
    for drawn_before_they_come in [false, true] {
        let when = |then: &str| format!("drawn before they come: {drawn_before_they_come}, {then}");
        let mut app = TestAppContext::single();
        let (server, let_through) = images_held();
        let (root, cx, next) = window_at(&mut app, &server);
        back_in_it_while_away(&root, cx);
        assert_at_its_end(&root, cx, &when("away"));
        if drawn_before_they_come {
            working_server(&root, cx, true);
            assert_eq!(shown(&root, cx, SENT), Shown::Reading);
        } else {
            // A test's window is drawn after each update: that the server is back, and the images, come in one.
            root.update(cx, |root, cx| {
                root.ws_event(hub_event(working_server_told(true)), cx);
                for key in [SENT, ALSO_SENT] {
                    let Some(Media::Reading(read)) = root.detail_ref().and_then(|detail| detail.media.get(key)) else {
                        panic!("{key} is not being read")
                    };
                    let read = read.clone();
                    let image = Image::from_bytes(ImageFormat::Bmp, bmp(40, 30));
                    let image = image.to_image_data(cx.svg_renderer()).expect("an image");
                    root.media_came(&read, Outcome::Loaded(image), cx);
                }
            });
        }
        drop(let_through);
        replied_comes(&root, cx, &next);
        assert_at_its_end(&root, cx, &when("back"));
    }
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1: the end it is to stay at.
#[test]
fn a_conversation_opened_while_the_working_server_is_away_is_at_its_end_however_soon_it_is_read() {
    for drawn_before_it_comes in [true, false] {
        let mut app = TestAppContext::single();
        let server = Server::start(images);
        let (root, cx, _next) = window_at(&mut app, &server);
        if drawn_before_it_comes {
            back_in_it_while_away(&root, cx);
        } else {
            open(&root, cx, "s3");
            working_server(&root, cx, false);
            root.update(cx, |root, cx| {
                root.open_session("m1", "s1", cx);
                root.ws_event(hub_event(page_told("s1", &ending_with_images())), cx);
            });
            redraw(&root, cx);
        }
        assert_at_its_end(&root, cx, &format!("drawn before it comes: {drawn_before_it_comes}"));
    }
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 2.
#[test]
fn read_above_its_end_a_conversation_stays_as_the_working_server_is_back_and_its_images_come() {
    for place in [px(0.), px(-300.)] {
        let mut app = TestAppContext::single();
        let (server, let_through) = images_held();
        let (root, cx, next) = window_at(&mut app, &server);
        back_in_it_while_away(&root, cx);
        read_at(&root, cx, place);
        working_server(&root, cx, true);
        redraw(&root, cx);
        assert_eq!(scrolled(&root, cx).0, place, "back");
        drop(let_through);
        replied_comes(&root, cx, &next);
        assert_eq!(scrolled(&root, cx).0, place, "its images came");

        // Read, they are drawn at once as the server is back again.
        working_server(&root, cx, false);
        redraw(&root, cx);
        assert_eq!(scrolled(&root, cx).0, place, "away again");
        working_server(&root, cx, true);
        redraw(&root, cx);
        assert_eq!(scrolled(&root, cx).0, place, "back again");
    }
}

/// A window on a conversation of `count` images, all read, which is read at `place`, above its end, as the working server
/// goes. Its images but their names, it is too short to stay there, or as high as the window: it ends there.
fn read_above_as_it_goes<'a>(
    app: &'a mut TestAppContext,
    server: &Server,
    count: usize,
    place: Pixels,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx, _next) = window_at(app, server);
    let paths: Vec<_> = (0..count).map(|at| format!("/tmp/{at}.svg")).collect();
    let paths: Vec<_> = paths.iter().map(String::as_str).collect();
    let entries: Vec<_> = paths.iter().map(|path| sending(path, &[path])).collect();
    page(&root, cx, "s1", &entries);
    until_read(&root, cx, &paths);
    read_at(&root, cx, place);
    let (_, max) = scrolled(&root, cx);
    assert!(place > -max, "{count} images, {place:?}: above the end, {max:?}");
    working_server(&root, cx, false);
    redraw(&root, cx);
    let (away, max) = scrolled(&root, cx);
    assert_eq!(away, -max, "{count} images, {place:?}: it ends there");
    (root, cx)
}

/// The wheel is turned over the conversation: up, where `y` is more than 0.
fn wheel(root: &Entity<Root>, cx: &mut VisualTestContext, y: Pixels) {
    let over = cx.debug_bounds("conversation").expect("a conversation is drawn");
    let before = scrolled(root, cx).0;
    cx.simulate_event(ScrollEvent {
        position: over.origin + point(px(10.), px(100.)),
        delta: ScrollDelta::Pixels(point(px(0.), y)),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_ne!(scrolled(root, cx).0, before, "it scrolls");
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 2: it was not read at the end it has while the working server is away.
#[test]
fn read_above_its_end_among_images_a_conversation_does_not_go_to_its_end_as_the_working_server_is_back() {
    for (count, place, scrolled_while_away) in [
        (14, px(-2000.), None),
        (14, px(-2000.), Some(px(-20.))),
        (4, px(-60.), None),
        (4, px(0.), None),
    ] {
        let mut app = TestAppContext::single();
        let server = Server::start(images);
        let (root, cx) = read_above_as_it_goes(&mut app, &server, count, place);
        let (away, max) = scrolled(&root, cx);
        if let Some(to) = scrolled_while_away {
            assert!(to > -max);
            read_at(&root, cx, to);
        }
        working_server(&root, cx, true);
        redraw(&root, cx);
        let left = scrolled_while_away.unwrap_or(away);
        assert_eq!(scrolled(&root, cx).0, left, "{count} images, {place:?}");
    }
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 2: back and gone again before the window is drawn, it still ends there only for want
// of room.
#[test]
fn read_above_its_end_a_conversation_does_not_go_there_as_the_working_server_comes_and_goes_undrawn() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx) = read_above_as_it_goes(&mut app, &server, 14, px(-2000.));
    let (away, _) = scrolled(&root, cx);
    // A test's window is drawn after each update: both come in one.
    root.update(cx, |root, cx| {
        for connected in [true, false] {
            root.ws_event(hub_event(working_server_told(connected)), cx);
        }
    });
    redraw(&root, cx);
    working_server(&root, cx, true);
    redraw(&root, cx);
    assert_eq!(scrolled(&root, cx).0, away);

    // Where it was read then counts for nothing once it is read at its end.
    let (_, max) = scrolled(&root, cx);
    read_at(&root, cx, -max);
    for connected in [false, true] {
        working_server(&root, cx, connected);
        redraw(&root, cx);
    }
    assert_at_its_end(&root, cx, "read there");
}

/// Scrolled up and, by `to_end`, to its end again while the working server is away, the conversation is at its end as that
/// is back.
#[track_caller]
fn at_its_end_once_scrolled_there_while_away(to_end: impl Fn(&Entity<Root>, &mut VisualTestContext)) {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx) = read_above_as_it_goes(&mut app, &server, 14, px(-2000.));
    let (end, _) = scrolled(&root, cx);
    wheel(&root, cx, px(200.));
    to_end(&root, cx);
    assert_eq!(scrolled(&root, cx).0, end);
    working_server(&root, cx, true);
    redraw(&root, cx);
    assert_at_its_end(&root, cx, "back");
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1: 「最新の発言へ」.
#[test]
fn sent_to_the_latest_while_the_working_server_is_away_a_conversation_is_at_its_end_as_it_is_back() {
    at_its_end_once_scrolled_there_while_away(|root, cx| {
        root.update(cx, |root, cx| root.scroll_to_latest(cx));
        redraw(root, cx);
    });
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1.
#[test]
fn scrolled_to_its_end_while_the_working_server_is_away_a_conversation_is_there_as_it_is_back() {
    at_its_end_once_scrolled_there_while_away(|root, cx| wheel(root, cx, px(-900.)));
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1: the message box grows as what tells that the working server is back asks something.
#[test]
fn read_at_its_end_a_conversation_stays_there_as_the_working_server_is_back_with_a_question() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &ending_with_images());
    replied_comes(&root, cx, &next);
    working_server(&root, cx, false);
    redraw(&root, cx);
    assert_at_its_end(&root, cx, "away");
    let box_height =
        |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().expect("open").composer_height);
    let before = box_height(cx);
    let mut back = working_server_told(true);
    let session = &mut back["machine"]["sessions"][0];
    session["status"] = json!("waiting");
    session["permissionRequests"] = json!([{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
        {"question": "どちらにしますか？", "options": [{"label": "A"}, {"label": "B"}]}
    ]}]);
    told(&root, cx, back);
    redraw(&root, cx);
    assert!(box_height(cx) > before + px(50.), "it asks over the box");
    assert_at_its_end(&root, cx, "back");
}

// 4rtofl/Gasho.GPUI#1201, 完了の条件 1: 「最新の発言へ」, still on its way.
#[test]
fn on_its_way_to_the_latest_a_conversation_goes_to_its_end_as_the_working_server_is_back() {
    let mut app = TestAppContext::single();
    let server = Server::start(images);
    let (root, cx, next) = window_at(&mut app, &server);
    page(&root, cx, "s1", &ending_with_images());
    replied_comes(&root, cx, &next);
    working_server(&root, cx, false);
    redraw(&root, cx);
    let (_, max) = scrolled(&root, cx);
    let from = px(1000.) - max;
    read_at(&root, cx, from);
    root.update(cx, |root, cx| {
        let now = cx.background_executor().now();
        let detail = root.detail_mut().expect("a session is open");
        detail.glide_to_end(now, false);
    });
    let frame = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(100));
        redraw(&root, cx);
    };
    frame(cx);
    let (on_its_way, _) = scrolled(&root, cx);
    assert!(-max < on_its_way && on_its_way < from, "{on_its_way:?}");
    working_server(&root, cx, true);
    for _ in 0..10 {
        frame(cx);
    }
    assert_at_its_end(&root, cx, "back");
}

/// Set for the run of the test below that decodes the file.
#[cfg(feature = "canary")]
const WARNS: &str = "GASHO_TEST_SVG_WARNS";

// 4rtofl/Gasho.GPUI#1257: usvg warns of the mask by its name, which the file has.
#[cfg(feature = "canary")]
#[gpui::test]
fn what_a_file_has_is_not_in_the_log_as_its_decoder_warns_of_it(cx: &mut TestAppContext) {
    const NAME: &str = "private-project-name";
    if std::env::var_os(WARNS).is_some() {
        gasho_gpui::runlog::start();
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><mask id="{NAME}" width="0"/><rect width="40" height="30" mask="url(#{NAME})"/></svg>"##
        );
        let renderer = cx.update(|cx| cx.svg_renderer());
        super::media::decoded("a.svg", "image/svg+xml", svg.into_bytes(), renderer);
        return;
    }
    let dir = super::test_hub::temp_dir("run-log-svg");
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "ui::media_tests::what_a_file_has_is_not_in_the_log_as_its_decoder_warns_of_it",
            "--exact",
        ])
        .env(WARNS, "1")
        .env(gasho_gpui::runlog::DIR_VAR, &dir)
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    let files = dir.read_dir().unwrap().map(|file| file.unwrap().path());
    let held: String = (files.filter(|file| file.extension().is_some_and(|end| end == "jsonl")))
        .map(|file| std::fs::read_to_string(file).unwrap())
        .collect();
    let warned = |line: &str| line.contains("\"from\":\"usvg::parser::mask\"") && line.contains("mask.rs:");
    assert!(held.lines().any(warned), "it warned, and where is kept: {held}");
    assert!(!held.contains(NAME), "{held}");
}
