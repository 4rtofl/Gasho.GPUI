// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The socket gasho-daemon's direct way ([`crate::direct`]) is on: a Unix socket, or on Windows a named pipe. It is connected
//! to here, and what is said on it is not known here: the quick setup looks by it whether the way is open.

#[cfg_attr(unix, path = "daemon_socket/unix.rs")]
#[cfg_attr(windows, path = "daemon_socket/windows.rs")]
mod system;

pub(crate) use system::{HOME_VAR, Stream, connect, is_ours};

/// Its name, in gasho-daemon's folder of state: on Windows, that of the file that names the pipe.
pub(crate) const SOCKET: &str = "direct.sock";
