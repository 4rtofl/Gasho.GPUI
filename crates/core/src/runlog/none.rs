// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of the run log (`../runlog.rs`, docs/run-log.md), which is Gasho Canary's alone: nothing is written.

use crate::ws::Event;

pub fn start() {}

pub fn stopped() {}

pub fn hide(_secret: &str) {}

pub fn link(_event: &Event) {}

pub fn lost(_why: &str) {}

#[cfg(target_family = "wasm")]
pub fn panicked(_info: &std::panic::PanicHookInfo) {}
