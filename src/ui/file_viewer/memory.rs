// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A limit on the memory of the process that reads a file (`reader.rs`): what a broken file has it ask for beyond the
//! limit is refused, which ends it as Rust ends a process out of memory. The app itself has no limit, and does not
//! count.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicIsize, Ordering};

/// The most bytes the process may hold; 0, any.
static LIMIT: AtomicIsize = AtomicIsize::new(0);
/// The bytes it took since it has a limit, less those it gave back.
static HELD: AtomicIsize = AtomicIsize::new(0);

/// Lets this process hold no more than `bytes` of memory from now on.
pub(super) fn limit(bytes: usize) {
    LIMIT.store(isize::try_from(bytes).unwrap_or(isize::MAX), Ordering::Relaxed);
}

/// Counts `bytes` more, or fewer when negative: false, uncounted, when that is over the limit.
fn hold(bytes: isize) -> bool {
    let limit = LIMIT.load(Ordering::Relaxed);
    if limit == 0 {
        return true;
    }
    let held = HELD.fetch_add(bytes, Ordering::Relaxed).saturating_add(bytes);
    if bytes > 0 && held > limit {
        HELD.fetch_sub(bytes, Ordering::Relaxed);
        return false;
    }
    true
}

struct Limited;

#[global_allocator]
static ALLOCATOR: Limited = Limited;

// SAFETY: each call is the system allocator's, with the arguments given, or answers null, as an allocator out of memory
// does.
unsafe impl GlobalAlloc for Limited {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !hold(layout.size() as isize) {
            return null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !hold(layout.size() as isize) {
            return null_mut();
        }
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        hold(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !hold(new_size as isize - layout.size() as isize) {
            return null_mut();
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}
