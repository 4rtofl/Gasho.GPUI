// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-daemon's direct way (4rtofl/Gasho.Epic#2164) stood in for: a Unix socket before a [`crate::Server`].

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

/// What comes to the socket goes to the server, and back. Dropped, the socket is gone and its connections are cut, as
/// where gasho-daemon ends.
pub struct DirectWay {
    socket: PathBuf,
    over: Arc<AtomicBool>,
    open: Arc<Mutex<Vec<UnixStream>>>,
}

impl DirectWay {
    /// Opens the way at `socket` to the server at `url`.
    pub fn open(socket: &Path, url: &str) -> Self {
        let listener = UnixListener::bind(socket).unwrap();
        let (over, open) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let to = url.trim_start_matches("http://").to_owned();
        let (ended, connections) = (over.clone(), open.clone());
        thread::spawn(move || {
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let (Ok(here), Ok(there)) = (stream, TcpStream::connect(&to)) else {
                    continue;
                };
                connections.lock().unwrap().push(here.try_clone().unwrap());
                let (back_from, back_to) = (there.try_clone().unwrap(), here.try_clone().unwrap());
                thread::spawn(move || {
                    pass(here, &there);
                    there.shutdown(Shutdown::Write).ok();
                });
                thread::spawn(move || {
                    pass(back_from, &back_to);
                    back_to.shutdown(Shutdown::Both).ok();
                });
            }
        });
        Self {
            socket: socket.to_owned(),
            over,
            open,
        }
    }
}

impl Drop for DirectWay {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        // The listener waits for one more.
        UnixStream::connect(&self.socket).ok();
        std::fs::remove_file(&self.socket).ok();
        for stream in self.open.lock().unwrap().drain(..) {
            stream.shutdown(Shutdown::Both).ok();
        }
    }
}

/// Passes on what `from` brings as it comes, until either end is closed.
fn pass(mut from: impl Read, mut to: impl Write) {
    let mut bytes = [0; 16 * 1024];
    while let Ok(read @ 1..) = from.read(&mut bytes) {
        if to.write_all(&bytes[..read]).is_err() {
            return;
        }
    }
}
