// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-daemon's direct way is on Windows (4rtofl/Gasho.Epic#2169): a named pipe, whose name is in the file that is
//! a socket elsewhere. Any program of the machine may make a pipe of any name, one that was gasho-daemon's too: it is
//! connected to only where the file and the pipe are this user's own, and it learns who connects, and no more.
//!
//! What is read and written goes through buffers of the pipe's own ([`Lane`]), which Windows fills and empties as it can:
//! an event tells when it has. They are what the poller and a wait with a time wait for.

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use polling::os::iocp::PollerIocpExt;
use polling::{Event, Events, PollMode, Poller};
use windows::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_OPERATION_ABORTED, ERROR_PIPE_BUSY,
    ERROR_PIPE_NOT_CONNECTED, HANDLE, HLOCAL, LocalFree, WAIT_OBJECT_0, WAIT_TIMEOUT, WIN32_ERROR,
};
use windows::Win32::Security::Authorization::{GetSecurityInfo, SE_FILE_OBJECT, SE_KERNEL_OBJECT, SE_OBJECT_TYPE};
use windows::Win32::Security::{
    EqualSid, GetTokenInformation, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, TOKEN_INFORMATION_CLASS,
    TOKEN_OWNER, TOKEN_QUERY, TOKEN_USER, TokenOwner, TokenUser,
};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_OVERLAPPED, ReadFile, SECURITY_IDENTIFICATION, WriteFile};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
};
use windows::core::PCWSTR;

use crate::ws::polled::{Polled, SOCKET, wait};

/// Names the person's home.
pub(crate) const HOME_VAR: &str = "USERPROFILE";

/// What gasho-daemon's pipes are called, before 32 digits in hex.
const PIPE: &str = r"\\.\pipe\gasho-";
/// How long every end of the pipe may be taken, until gasho-daemon has made one more.
const FREE_WITHIN: Duration = Duration::from_secs(5);
const LOOK_EVERY: Duration = Duration::from_millis(10);
const BUFFER: usize = 64 * 1024;

/// The name of the pipe in the file at `path`, where both the name is as gasho-daemon gives it and this user wrote it.
fn pipe_of(path: &Path) -> io::Result<String> {
    let mut file = OpenOptions::new().read(true).open(path)?;
    if !owned_by_this_user(&file, SE_FILE_OBJECT)? {
        return Err(not_ours(path));
    }
    let mut text = String::new();
    // A name is shorter: of anything longer, the rest is not read.
    (&mut file).take(256).read_to_string(&mut text)?;
    let name = text.trim_end_matches(['\r', '\n']);
    let digits = name.strip_prefix(PIPE).unwrap_or_default();
    let is_hex = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
    if digits.len() == 32 && digits.bytes().all(is_hex) {
        return Ok(name.to_owned());
    }
    Err(not_ours(path))
}

fn not_ours(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!("{}: not of this user's gasho-daemon", path.display()),
    )
}

/// Whether the file of this very user's gasho-daemon is at `path`. Whose the pipe is, is seen once it is connected to.
pub(super) fn is_ours(path: &Path) -> bool {
    pipe_of(path).is_ok()
}

/// Connects to the pipe the file at `path` names.
pub(crate) fn connect(path: &Path) -> io::Result<Stream> {
    let name = pipe_of(path)?;
    let asked = Instant::now();
    let pipe = loop {
        // SECURITY_IDENTIFICATION: whatever listens there cannot act as this user.
        let opened = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OVERLAPPED.0)
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(&name);
        match opened {
            Err(e) if is(&e, ERROR_PIPE_BUSY) && asked.elapsed() < FREE_WITHIN => std::thread::sleep(LOOK_EVERY),
            opened => break opened?,
        }
    };
    if !owned_by_this_user(&pipe, SE_KERNEL_OBJECT)? {
        return Err(not_ours(path));
    }
    Ok(Stream {
        reads: Lane::new()?,
        writes: Lane::new()?,
        nonblocking: AtomicBool::new(false),
        read_timeout: Mutex::default(),
        write_timeout: Mutex::default(),
        pipe,
    })
}

fn is(e: &io::Error, code: WIN32_ERROR) -> bool {
    e.raw_os_error() == Some(code.0 as i32)
}

/// As std tells it: what Windows said is in the code of `e`.
fn told(e: &windows::core::Error) -> io::Error {
    match WIN32_ERROR::from_error(e) {
        Some(code) => io::Error::from_raw_os_error(code.0 as i32),
        None => io::Error::other(e.message()),
    }
}

/// Whether `e` tells that the other end is gone.
fn is_end(e: &io::Error) -> bool {
    [ERROR_BROKEN_PIPE, ERROR_PIPE_NOT_CONNECTED, ERROR_NO_DATA]
        .into_iter()
        .any(|code| is(e, code))
}

/// Whether the owner of `of` is this user, or what this user makes is given to: the administrators, for one who runs
/// with their rights.
fn owned_by_this_user(of: &File, kind: SE_OBJECT_TYPE) -> io::Result<bool> {
    /// Freed by LocalFree.
    struct Descriptor(PSECURITY_DESCRIPTOR);
    impl Drop for Descriptor {
        fn drop(&mut self) {
            // SAFETY: GetSecurityInfo gave it, and nothing else frees it.
            unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
        }
    }

    let mut owner = PSID::default();
    let mut descriptor = Descriptor(PSECURITY_DESCRIPTOR::default());
    let mut token = HANDLE::default();
    // SAFETY: the handle is open; what is pointed to outlives the calls. `owner` points into `descriptor`, which is there to
    // the end. The token is closed by the OwnedHandle alone.
    unsafe {
        GetSecurityInfo(
            raw(of),
            kind,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            Some(&mut descriptor.0),
        )
        .ok()
        .map_err(|e| told(&e))?;
        if owner.0.is_null() {
            return Ok(false);
        }
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(|e| told(&e))?;
        let token = OwnedHandle::from_raw_handle(token.0);
        let user = of_token(&token, TokenUser)?;
        let gives_to = of_token(&token, TokenOwner)?;
        let user = (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let gives_to = (*gives_to.as_ptr().cast::<TOKEN_OWNER>()).Owner;
        Ok([user, gives_to].into_iter().any(|sid| EqualSid(owner, sid).is_ok()))
    }
}

/// What `class` of `token` is: a structure, and what it points to behind it.
fn of_token(token: &OwnedHandle, class: TOKEN_INFORMATION_CLASS) -> io::Result<Vec<u64>> {
    let token = HANDLE(token.as_raw_handle());
    let mut length = 0;
    // SAFETY: the first call writes the length alone. The second writes no more than it, in numbers that are aligned as the
    // structures are.
    unsafe {
        GetTokenInformation(token, class, None, 0, &mut length).ok();
        let mut told_of = vec![0u64; (length as usize).div_ceil(size_of::<u64>()).max(2)];
        let length = size_of_val(&told_of[..]) as u32;
        GetTokenInformation(
            token,
            class,
            Some(told_of.as_mut_ptr().cast::<c_void>()),
            length,
            &mut 0,
        )
        .map_err(|e| told(&e))?;
        Ok(told_of)
    }
}

fn raw(handle: &impl AsRawHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

/// One way of the pipe: a buffer that Windows fills or empties, one operation at a time.
struct Lane {
    /// Set while there is nothing to wait for: the operation has ended, or there is none.
    idle: OwnedHandle,
    overlapped: Box<OVERLAPPED>,
    buffer: Box<[u8]>,
    /// Whether Windows has `overlapped` and `buffer`, which nothing else may touch until it has given them back.
    under_way: bool,
    /// What was read and is not taken yet.
    from: usize,
    to: usize,
}

// SAFETY: the raw pointers in OVERLAPPED are its event's handle and nothing else, and both may be used on any thread.
unsafe impl Send for Lane {}
// SAFETY: as above; nothing is changed through a shared reference.
unsafe impl Sync for Lane {}

impl Lane {
    fn new() -> io::Result<Self> {
        // SAFETY: the handle is new, and owned by what is returned alone.
        let idle = unsafe {
            let event = CreateEventW(None, true, true, PCWSTR::null()).map_err(|e| told(&e))?;
            OwnedHandle::from_raw_handle(event.0)
        };
        Ok(Self {
            overlapped: Box::new(OVERLAPPED {
                hEvent: raw(&idle),
                ..OVERLAPPED::default()
            }),
            idle,
            buffer: vec![0; BUFFER].into_boxed_slice(),
            under_way: false,
            from: 0,
            to: 0,
        })
    }

    /// Starts a read into the whole buffer.
    fn start_read(&mut self, pipe: &File) -> io::Result<()> {
        // SAFETY: none is under way. The buffer and the OVERLAPPED are on the heap, and stay until `ended` or Drop has seen
        // the operation end.
        let started = unsafe { ReadFile(raw(pipe), Some(&mut self.buffer), None, Some(&mut *self.overlapped)) };
        self.started(started)
    }

    /// Starts to write the first `length` bytes of the buffer.
    fn start_write(&mut self, pipe: &File, length: usize) -> io::Result<()> {
        let buffer = &self.buffer[..length];
        // SAFETY: as in `start_read`.
        let started = unsafe { WriteFile(raw(pipe), Some(buffer), None, Some(&mut *self.overlapped)) };
        self.started(started)
    }

    /// One that ended at once has set the event too, and is taken by `ended` as any other.
    fn started(&mut self, started: windows::core::Result<()>) -> io::Result<()> {
        match started.map_err(|e| told(&e)) {
            Err(e) if !is(&e, ERROR_IO_PENDING) => Err(e),
            _ => {
                self.under_way = true;
                Ok(())
            }
        }
    }

    /// Waits for the end of the operation under way: how many bytes it moved. Err of the kind `late` where it takes longer
    /// than `patience`: it goes on, to be waited for again.
    fn ended(&mut self, pipe: &File, patience: Option<Duration>, late: io::ErrorKind) -> io::Result<usize> {
        // Not less than it was asked to wait; INFINITE is the largest number.
        let wait = patience.map_or(INFINITE, |time| {
            u32::try_from(time.as_nanos().div_ceil(1_000_000)).map_or(INFINITE - 1, |ms| ms.min(INFINITE - 1))
        });
        let mut bytes = 0;
        // SAFETY: the event is open. The OVERLAPPED is of an operation on this pipe, which has ended where it is asked.
        unsafe {
            match WaitForSingleObject(raw(&self.idle), wait) {
                WAIT_OBJECT_0 => {}
                WAIT_TIMEOUT => return Err(late.into()),
                _ => return Err(io::Error::last_os_error()),
            }
            let ended = GetOverlappedResult(raw(pipe), &*self.overlapped, &mut bytes, false);
            self.under_way = false;
            ended.map_err(|e| told(&e))?;
        }
        Ok(bytes as usize)
    }

    /// Ends what is under way, and waits until Windows has let go of the buffer.
    fn give_up(&mut self, pipe: &File) {
        if !self.under_way {
            return;
        }
        // SAFETY: as in `ended`, which this waits for: a cancelled operation ends at once.
        unsafe {
            CancelIoEx(raw(pipe), Some(&*self.overlapped)).ok();
            GetOverlappedResult(raw(pipe), &*self.overlapped, &mut 0, true).ok();
        }
        self.under_way = false;
    }
}

/// A connection to gasho-daemon's pipe, used as a socket is. What is written is under way once `write` returns, and on its
/// way whole once `flush` does: dropped before that, it may be lost.
pub(crate) struct Stream {
    reads: Lane,
    writes: Lane,
    nonblocking: AtomicBool,
    read_timeout: Mutex<Option<Duration>>,
    write_timeout: Mutex<Option<Duration>>,
    pipe: File,
}

fn set(timeout: &Mutex<Option<Duration>>, to: Option<Duration>) -> io::Result<()> {
    *timeout.lock().unwrap_or_else(PoisonError::into_inner) = to;
    Ok(())
}

impl Stream {
    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        self.nonblocking.store(on, Ordering::SeqCst);
        Ok(())
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        set(&self.read_timeout, timeout)
    }

    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        set(&self.write_timeout, timeout)
    }

    /// How long an operation with this `timeout` is waited for, and what it is told as once that is over.
    fn patience(&self, timeout: &Mutex<Option<Duration>>) -> (Option<Duration>, io::ErrorKind) {
        if self.nonblocking.load(Ordering::SeqCst) {
            return (Some(Duration::ZERO), io::ErrorKind::WouldBlock);
        }
        let timeout = *timeout.lock().unwrap_or_else(PoisonError::into_inner);
        (timeout, io::ErrorKind::TimedOut)
    }

    /// Waits until what was written is out of the buffer.
    fn written(&mut self) -> io::Result<()> {
        if self.writes.under_way {
            let (patience, late) = self.patience(&self.write_timeout);
            self.writes.ended(&self.pipe, patience, late)?;
        }
        Ok(())
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let (patience, late) = self.patience(&self.read_timeout);
        let lane = &mut self.reads;
        // A write of nothing at the other end is a read of nothing here, and no end.
        while lane.from == lane.to {
            let came = if lane.under_way {
                Ok(())
            } else {
                lane.start_read(&self.pipe)
            };
            match came.and_then(|()| lane.ended(&self.pipe, patience, late)) {
                Ok(read) => (lane.from, lane.to) = (0, read),
                Err(e) if is_end(&e) => return Ok(0),
                // Windows ends the reads of a thread with it: ureq looks whether a connection is open on one, and goes on
                // with it on another. Nothing was read.
                Err(e) if is(&e, ERROR_OPERATION_ABORTED) => {}
                Err(e) => return Err(e),
            }
        }
        let taken = buf.len().min(lane.to - lane.from);
        buf[..taken].copy_from_slice(&lane.buffer[lane.from..lane.from + taken]);
        lane.from += taken;
        Ok(taken)
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written()?;
        let taken = buf.len().min(BUFFER);
        if taken > 0 {
            self.writes.buffer[..taken].copy_from_slice(&buf[..taken]);
            self.writes.start_write(&self.pipe, taken)?;
        }
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.written()
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.reads.give_up(&self.pipe);
        self.writes.give_up(&self.pipe);
    }
}

/// Both events stay registered: each wait that is taken out of the poller before its event is set leaves something behind.
impl Polled for Stream {
    unsafe fn add_to(&self, poller: &Poller) -> io::Result<()> {
        for idle in [&self.reads.idle, &self.writes.idle] {
            // SAFETY: it is removed before it is closed, as the caller sees to.
            unsafe { poller.add_waitable(idle, Event::none(SOCKET), PollMode::Oneshot)? };
        }
        Ok(())
    }

    fn wait_in(
        &self,
        poller: &Poller,
        interest: Event,
        deadline: Option<Instant>,
        events: &mut Events,
    ) -> io::Result<()> {
        let (read, write) = (
            Event::new(interest.key, interest.readable, false),
            Event::new(interest.key, false, interest.writable),
        );
        poller.modify_waitable(&self.reads.idle, read, PollMode::Oneshot)?;
        poller.modify_waitable(&self.writes.idle, write, PollMode::Oneshot)?;
        wait(poller, deadline, events)
    }

    fn delete_from(&self, poller: &Poller) -> io::Result<()> {
        poller.remove_waitable(&self.reads.idle)?;
        poller.remove_waitable(&self.writes.idle)
    }
}
