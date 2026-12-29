// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What waits for a server does not hold the thread that polls it (4rtofl/Gasho.Epic#1859): GPUI's background threads
//! poll these requests, and one held is one fewer for all else the app does.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use gasho_gpui_core::config::Device;
use gasho_gpui_core::http::{block_on, on_worker};
use gasho_gpui_core::hub;
use gasho_gpui_test_support::temp_dir;

/// What a held part of an answer waits for at most: a request that holds its thread is seen, and the test ends.
const HELD: Duration = Duration::from_secs(3);

/// Tells the test that it was woken.
struct Woken(Sender<()>);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.send(()).ok();
    }
}

/// A server that answers one request with `parts`, each once the test lets it.
fn held(parts: &'static [&'static str]) -> (String, Sender<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (let_go, go) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        read_head(&stream);
        for part in parts {
            go.recv_timeout(HELD).ok();
            stream.write_all(part.as_bytes()).ok();
        }
    });
    (url, let_go)
}

fn read_head(stream: &TcpStream) {
    let lines = BufReader::new(stream).lines().map_while(Result::ok);
    lines.take_while(|line| !line.is_empty()).for_each(drop);
}

/// Polls `future` to its end on this thread, letting a part of the answer go each time it is pending, and how many
/// times it was.
fn polled<F: Future>(future: F, let_go: &Sender<()>) -> (F::Output, usize) {
    let (woken, wakes): (_, Receiver<()>) = mpsc::channel();
    let waker = Waker::from(Arc::new(Woken(woken)));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    let mut pending = 0;
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return (output, pending),
            Poll::Pending => {
                pending += 1;
                let_go.send(()).ok();
                wakes.recv_timeout(HELD * 2).expect("woken once there is more");
            }
        }
    }
}

fn device() -> Device {
    Device {
        device_id: "dev1".into(),
        token: "tok1".into(),
        name: "desk".into(),
    }
}

const HEAD: &str = "HTTP/1.1 200 X\r\ncontent-type: image/png\r\ncontent-length: 5\r\nconnection: close\r\n\r\n";

#[test]
fn a_request_waits_for_the_head_and_the_body_of_its_answer_off_the_thread_that_polls_it() {
    let (url, let_go) = held(&[HEAD, "bytes"]);
    let agent = hub::agent();
    let (media, pending) = polled(hub::fetch_web_image(&agent, &url), &let_go);
    assert_eq!(media.unwrap().bytes, b"bytes");
    assert_eq!(pending, 2, "once for the head, once for the body");
}

#[test]
fn a_file_is_downloaded_off_the_thread_that_polls_it() {
    let (url, let_go) = held(&[HEAD, "bytes"]);
    let dir = temp_dir("held-download");
    let dest = dir.join("a.png");
    let (agent, device) = (hub::download_agent(), device());
    let download = hub::download_media(&agent, &url, &device, "m1", "s1", "a.png", &dest);
    let (written, pending) = polled(download, &let_go);
    assert_eq!(written, Ok(5));
    assert_eq!(pending, 2, "once for the head, once for the body");
    assert_eq!(std::fs::read(&dest).unwrap(), b"bytes");
    std::fs::remove_dir_all(dir).unwrap();
}

/// Of more requests than there are threads for, the rest wait for their turn, and each is answered.
#[test]
fn many_requests_at_once_are_sent_by_a_bounded_number_of_threads() {
    const ASKED: usize = 60;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let most = Arc::new(Mutex::new(0));
    let seen = most.clone();
    thread::spawn(move || {
        let open = Arc::new(AtomicUsize::new(0));
        for mut stream in listener.incoming().flatten() {
            let now = open.fetch_add(1, Ordering::SeqCst) + 1;
            let mut most = seen.lock().unwrap();
            *most = now.max(*most);
            let open = open.clone();
            thread::spawn(move || {
                read_head(&stream);
                thread::sleep(Duration::from_millis(30));
                // Before the answer: the next request may come as soon as it is read.
                open.fetch_sub(1, Ordering::SeqCst);
                stream.write_all(format!("{HEAD}bytes").as_bytes()).ok();
            });
        }
    });
    let agent = hub::agent();
    let (woken, wakes) = mpsc::channel();
    let waker = Waker::from(Arc::new(Woken(woken)));
    let mut cx = Context::from_waker(&waker);
    let mut asked: Vec<_> = (0..ASKED)
        .map(|_| Box::pin(hub::fetch_web_image(&agent, &url)))
        .collect();
    loop {
        asked.retain_mut(|request| match request.as_mut().poll(&mut cx) {
            Poll::Ready(media) => {
                assert_eq!(media.unwrap().bytes, b"bytes");
                false
            }
            Poll::Pending => true,
        });
        if asked.is_empty() {
            break;
        }
        wakes.recv_timeout(HELD).expect("woken once there is more");
    }
    let most = *most.lock().unwrap();
    assert!((2..=16).contains(&most), "{most} at once");
}

/// As a panic in a task: whoever waits for it has it, and the threads go on. More of them than there are threads.
#[test]
fn a_panic_on_a_worker_is_the_caller_s_and_leaves_the_workers_as_they_were() {
    for _ in 0..40 {
        let panicked = thread::spawn(|| block_on(on_worker(|| panic!("of the work")))).join();
        assert_eq!(panicked.unwrap_err().downcast_ref(), Some(&"of the work"));
    }
    assert_eq!(block_on(on_worker(|| 1)), 1);
}
