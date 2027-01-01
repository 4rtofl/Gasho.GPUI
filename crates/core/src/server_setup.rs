// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Setting Gasho up on the person's own machines over SSH, from the app opened for the first time
//! (4rtofl/Gasho.Epic#2166): the trial feature server-setup, Gasho Canary's alone (docs/canary.md), and neither on the
//! web nor on Android, which have no `ssh`.
//!
//! The app runs the `ssh` of this machine ([`ssh`]), which asks what it needs of the app itself ([`askpass`]). The
//! machines and the relay picked among them are in [`machines`], what goes on them and in what order in [`install`], and
//! the software beside Gasho, which each gasho-daemon installs, in [`software`]. What ssh connects to is kept on this
//! device alone ([`kept`]); a password is kept nowhere.

pub mod askpass;
pub mod hosts;
pub mod install;
pub mod kept;
pub mod machines;
pub mod software;
pub mod ssh;
