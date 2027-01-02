// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-daemon's direct way on Windows (4rtofl/Gasho.Epic#2169) stood in for: a named pipe before a [`crate::Server`],
//! and the file that has its name.

use std::ffi::c_void;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_NOT_ALL_ASSIGNED, ERROR_PIPE_CONNECTED, GetLastError, HANDLE, HLOCAL, LUID,
    LocalFree, WAIT_OBJECT_0,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, CreateWellKnownSid, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, SE_PRIVILEGE_ENABLED, SE_RESTORE_NAME, SECURITY_ATTRIBUTES, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY, WinLocalSystemSid,
};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, OpenProcessToken, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
};
use windows::core::{HSTRING, PCWSTR};

const BUFFER: u32 = 64 * 1024;

/// What comes to the pipe goes to the server, and back. Dropped, the pipe and the file are gone and its connections are
/// cut, as where gasho-daemon ends.
pub struct DirectWay {
    file: PathBuf,
    over: Arc<OwnedHandle>,
    accepts: Option<thread::JoinHandle<()>>,
}

impl DirectWay {
    /// Opens the way whose file is `file` to the server at `url`.
    pub fn open(file: &Path, url: &str) -> Self {
        Self::open_named(file, &pipe_name(), url)
    }

    /// [`Self::open`], at a pipe of this `name`.
    pub fn open_named(file: &Path, name: &str, url: &str) -> Self {
        let way = Self::listen(file, name, url, None);
        std::fs::write(file, format!("{name}\n")).unwrap();
        way
    }

    /// [`Self::open`], at a pipe that is the system's and not this user's, though this user may open it. None where
    /// this process may not make one: it takes an administrator's rights.
    pub fn open_of_another(file: &Path, url: &str) -> Option<Self> {
        may_give_away()?;
        let name = pipe_name();
        let way = Self::listen(file, &name, url, Some("O:SYD:(A;;GA;;;WD)"));
        std::fs::write(file, format!("{name}\n")).unwrap();
        Some(way)
    }

    fn listen(file: &Path, name: &str, url: &str, security: Option<&str>) -> Self {
        let over = Arc::new(event());
        let to = url.trim_start_matches("http://").to_owned();
        let (name, security) = (name.to_owned(), security.map(str::to_owned));
        let ended = over.clone();
        let mut next = Pipe::new(&name, security.as_deref(), ended.clone());
        let accepts = thread::spawn(move || {
            loop {
                if next.accept().is_err() {
                    return;
                }
                // There is always one to connect to.
                let here = Arc::new(std::mem::replace(
                    &mut next,
                    Pipe::new(&name, security.as_deref(), ended.clone()),
                ));
                let Ok(there) = TcpStream::connect(&to) else {
                    continue;
                };
                let (back_from, back_to) = (there.try_clone().unwrap(), here.clone());
                thread::spawn(move || {
                    pass(&*here, &there);
                    here.disconnect_once_over();
                    there.shutdown(Shutdown::Both).ok();
                });
                thread::spawn(move || {
                    pass(back_from, &*back_to);
                    // What was written is still there to be read, once the other thread has let go of it too.
                    back_to.cut();
                });
            }
        });
        Self {
            file: file.to_owned(),
            over,
            accepts: Some(accepts),
        }
    }
}

impl Drop for DirectWay {
    fn drop(&mut self) {
        std::fs::remove_file(&self.file).ok();
        // SAFETY: the event is this way's own. Every wait of its pipes ends with it.
        unsafe { SetEvent(raw(&self.over)) }.unwrap();
        self.accepts.take().map(thread::JoinHandle::join);
    }
}

/// The name of a pipe as gasho-daemon makes one up, which no pipe has yet.
pub fn pipe_name() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    let (process, count) = (u64::from(std::process::id()), COUNT.fetch_add(1, Ordering::SeqCst));
    format!(r"\\.\pipe\gasho-{now:016x}{:016x}", process << 32 | count)
}

/// Makes the file at `path` the system's. Whether it could: it takes an administrator's rights.
pub fn give_away(path: &Path) -> bool {
    let Some(_allowed) = may_give_away() else {
        return false;
    };
    let mut sid = [0u8; 68];
    let mut length = sid.len() as u32;
    let system = PSID(sid.as_mut_ptr().cast::<c_void>());
    // SAFETY: a SID is 68 bytes at most, and `system` is not used beyond `sid`.
    unsafe {
        CreateWellKnownSid(WinLocalSystemSid, None, Some(system), &mut length).unwrap();
        let ended = SetNamedSecurityInfoW(
            &HSTRING::from(path),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(system),
            None,
            None,
            None,
        );
        ended.ok().unwrap();
    }
    true
}

/// Lets this process make another the owner of what it makes, which an administrator may: it is theirs from then on.
fn may_give_away() -> Option<()> {
    let mut token = HANDLE::default();
    // SAFETY: the token is closed once, by the OwnedHandle; the structures outlive the calls.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).unwrap();
        let _token = OwnedHandle::from_raw_handle(token.0);
        let mut luid = LUID::default();
        LookupPrivilegeValueW(PCWSTR::null(), SE_RESTORE_NAME, &mut luid).unwrap();
        let privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None).unwrap();
        // It succeeds where the token has no such privilege, too.
        (GetLastError() != ERROR_NOT_ALL_ASSIGNED).then_some(())
    }
}

fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

/// An event set by hand, not set yet.
fn event() -> OwnedHandle {
    // SAFETY: the handle is new, and owned by what is returned alone.
    unsafe { OwnedHandle::from_raw_handle(CreateEventW(None, true, false, PCWSTR::null()).unwrap().0) }
}

/// One end of a connection, read and written at once by two threads.
struct Pipe {
    handle: OwnedHandle,
    /// Set once the way is closed, or this connection alone.
    over: Arc<OwnedHandle>,
    cut: OwnedHandle,
}

impl Pipe {
    fn new(name: &str, security: Option<&str>, over: Arc<OwnedHandle>) -> Self {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the descriptor is freed once the pipe is made, which copies it. The handle is owned by what is returned.
        let handle = unsafe {
            if let Some(security) = security {
                ConvertStringSecurityDescriptorToSecurityDescriptorW(
                    &HSTRING::from(security),
                    SDDL_REVISION_1,
                    &mut descriptor,
                    None,
                )
                .unwrap();
            }
            let attributes = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor.0,
                bInheritHandle: false.into(),
            };
            let handle = CreateNamedPipeW(
                &HSTRING::from(name),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                BUFFER,
                BUFFER,
                0,
                security.map(|_| &raw const attributes),
            );
            let made = io::Error::last_os_error();
            LocalFree(Some(HLOCAL(descriptor.0)));
            assert!(!handle.is_invalid(), "{name}: {made}");
            OwnedHandle::from_raw_handle(handle.0)
        };
        Self {
            handle,
            over,
            cut: event(),
        }
    }

    fn accept(&self) -> io::Result<()> {
        // SAFETY: as `wait` asks.
        self.wait(
            |pipe, overlapped| match unsafe { ConnectNamedPipe(pipe, Some(overlapped)) } {
                // It connected between the pipe's making and this, and may have gone again.
                Err(e)
                    if [ERROR_PIPE_CONNECTED, ERROR_NO_DATA]
                        .map(|code| code.to_hresult())
                        .contains(&e.code()) =>
                {
                    Ok(false)
                }
                ended => ended.map(|()| true),
            },
        )
        .map(|_| ())
    }

    /// Ends the reads and the writes of this connection.
    fn cut(&self) {
        // SAFETY: the event is this pipe's own.
        unsafe { SetEvent(raw(&self.cut)) }.unwrap();
    }

    /// Lets go of the app where the way is closed: the other thread has this end open for as long as it waits for the
    /// server, and the app would not see it. Not where this connection alone has ended: what the app has not read yet
    /// would be lost.
    fn disconnect_once_over(&self) {
        // SAFETY: the handles are open. What is under way on the pipe ends.
        unsafe {
            if WaitForSingleObject(raw(&self.over), 0) == WAIT_OBJECT_0 {
                DisconnectNamedPipe(raw(&self.handle)).ok();
            }
        }
    }

    /// Runs what `start` starts to its end, or until the way is over. `start` gives its OVERLAPPED to one operation on the
    /// pipe, whose buffer outlives this call; false where there is nothing to wait for.
    fn wait(&self, start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> windows::core::Result<bool>) -> io::Result<usize> {
        let done = event();
        let mut overlapped = OVERLAPPED {
            hEvent: raw(&done),
            ..OVERLAPPED::default()
        };
        let pipe = raw(&self.handle);
        match start(pipe, &mut overlapped) {
            Ok(true) => {}
            Ok(false) => return Ok(0),
            Err(e) if e.code() == ERROR_IO_PENDING.to_hresult() => {}
            Err(e) => return Err(e.into()),
        }
        let events = [raw(&done), raw(&self.over), raw(&self.cut)];
        let mut bytes = 0;
        // SAFETY: the events and the OVERLAPPED are there until the operation has ended, which the last call waits for.
        unsafe {
            if WaitForMultipleObjects(&events, false, INFINITE) != WAIT_OBJECT_0 {
                CancelIoEx(pipe, Some(&overlapped)).ok();
            }
            GetOverlappedResult(pipe, &overlapped, &mut bytes, true)?;
        }
        Ok(bytes as usize)
    }
}

impl Read for &Pipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // SAFETY: as `wait` asks.
        self.wait(|pipe, overlapped| unsafe { ReadFile(pipe, Some(buf), None, Some(overlapped)) }.map(|()| true))
    }
}

impl Write for &Pipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // SAFETY: as `wait` asks.
        self.wait(|pipe, overlapped| unsafe { WriteFile(pipe, Some(buf), None, Some(overlapped)) }.map(|()| true))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    // Who looks whether the way is open connects, and is gone at once. The next is accepted all the same.
    #[test]
    fn one_who_is_gone_before_it_is_accepted_does_not_end_the_way() {
        let name = pipe_name();
        let pipe = Pipe::new(&name, None, Arc::new(event()));
        let looks = || std::fs::OpenOptions::new().read(true).write(true).open(&name);
        drop(looks().unwrap());
        pipe.accept().unwrap();
        let next = Pipe::new(&name, None, Arc::new(event()));
        let _stays = looks().unwrap();
        next.accept().unwrap();
    }
}
