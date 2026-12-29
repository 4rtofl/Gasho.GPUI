// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The threads that wait for servers, so that an executor's do not (4rtofl/Gasho.Epic#1859): ureq holds the thread it
//! is called on until it has what it waits for.

use std::collections::VecDeque;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;

/// How many threads wait at once, in the whole app. What is asked for beyond them waits for one to be done.
const MOST: usize = 16;

pub(super) type Work = Box<dyn FnOnce() + Send>;

struct Workers {
    running: usize,
    /// In the order asked for. Empty while fewer than [`MOST`] run.
    waiting: VecDeque<Work>,
}

static WORKERS: Mutex<Workers> = Mutex::new(Workers {
    running: 0,
    waiting: VecDeque::new(),
});

/// Runs `work` on a thread that may wait. It must not wait for other work given here: with every thread doing so, none
/// would be left to do it.
pub(super) fn start(work: Work) {
    {
        let mut workers = WORKERS.lock().expect("no work is run under the lock");
        if workers.running == MOST {
            workers.waiting.push_back(work);
            return;
        }
        workers.running += 1;
    }
    let run = move || {
        let mut next = Some(work);
        while let Some(work) = next {
            work();
            next = next_or_done();
        }
    };
    thread::Builder::new()
        .name("gasho-http".into())
        .spawn(run)
        .expect("the OS gives a thread for a request");
}

fn next_or_done() -> Option<Work> {
    let mut workers = WORKERS.lock().expect("no work is run under the lock");
    let next = workers.waiting.pop_front();
    if next.is_none() {
        workers.running -= 1;
    }
    next
}

/// Runs `work`, which waits for a server, on one of the requests' threads. It starts at once, and goes on to its end if
/// the answer is dropped. A panic in it is the caller's, once it waits for the answer.
pub fn on_worker<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> impl Future<Output = T> + Send {
    let (tell, told) = answer();
    start(Box::new(move || tell.of(work)));
    told
}

struct Slot<T> {
    said: Option<thread::Result<T>>,
    waker: Option<Waker>,
}

/// The two ends of what a worker says once.
pub(super) fn answer<T>() -> (Tell<T>, Told<T>) {
    let slot = Arc::new(Mutex::new(Slot {
        said: None,
        waker: None,
    }));
    (Tell(slot.clone()), Told(slot))
}

pub(super) struct Tell<T>(Arc<Mutex<Slot<T>>>);

impl<T> Tell<T> {
    /// Says what `work` returns, or that it panicked: the thread goes on to its next work.
    pub fn of(self, work: impl FnOnce() -> T) {
        let said = panic::catch_unwind(AssertUnwindSafe(work));
        let waker = {
            let mut slot = self.0.lock().expect("nothing panics under the lock");
            slot.said = Some(said);
            slot.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

pub(super) struct Told<T>(Arc<Mutex<Slot<T>>>);

impl<T> Future for Told<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let said = {
            let mut slot = self.0.lock().expect("nothing panics under the lock");
            if slot.said.is_none() {
                slot.waker = Some(cx.waker().clone());
            }
            slot.said.take()
        };
        match said {
            Some(Ok(said)) => Poll::Ready(said),
            Some(Err(panicked)) => panic::resume_unwind(panicked),
            None => Poll::Pending,
        }
    }
}
