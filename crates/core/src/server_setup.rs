// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Setting Gasho up on the person's own machines over SSH, from the app opened for the first time
//! (4rtofl/Gasho.Epic#2166), and one more of them from 設定 › 端末 (4rtofl/Gasho.Epic#2165): the trial feature
//! server-setup, Gasho Canary's alone (docs/canary.md). On the web and on Android, which have no `ssh`, only [`software`]
//! is used.
//!
//! The app runs the `ssh` of this machine ([`ssh`]), which asks what it needs of the app itself ([`askpass`]). The
//! machines and the relay picked among them are in [`machines`], what goes on them and in what order in [`install`], and
//! the software beside Gasho, which each gasho-daemon installs, in [`software`]. What ssh connects to is kept on this
//! device alone ([`kept`]); a password is kept nowhere.
//!
//! The quick setup (4rtofl/Gasho.Epic#2167) uses this machine alone: its own gasho-daemon is made ready in `this_machine`,
//! with no ssh.

pub mod askpass;
pub mod hosts;
pub mod install;
pub mod kept;
pub mod machines;
#[cfg(windows)]
pub mod msi;
pub mod software;
pub mod ssh;
#[cfg(all(any(unix, windows), not(target_os = "android")))]
pub mod this_machine;
