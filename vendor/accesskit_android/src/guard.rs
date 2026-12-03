// Copyright 2026 Rapalon Labs. Licensed under the Apache License, Version 2.0 (found in the
// LICENSE-APACHE file) or the MIT license (found in the LICENSE-MIT file), at your option.

//! CalcCraft's addition to accesskit_android 0.7.5 (not in the release): what keeps a panic in
//! the adapter from ending the app (docs/play-rejection-1.4.6.md).
//!
//! Android calls the adapter through JNI (`inject.rs`: the posted callbacks, node info, find
//! focus, perform action, hover). Those are `extern "system"` functions, which can't unwind: a
//! panic in one aborts the process ("failed to initiate panic"). `guarded` runs their bodies
//! inside `catch_unwind` and gives Java a neutral answer instead. `lock` takes a mutex whether
//! or not a panic poisoned it. This file uses only `std` and `log`, so `tests/vendor.rs`
//! includes it and tests it on every system, without a JVM.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

/// Whether this is the first failure `flag` sees: true once, then always false.
pub(crate) fn first_failure(flag: &AtomicBool) -> bool {
    !flag.swap(true, Ordering::Relaxed)
}

/// `mutex`'s guard, also when a panic poisoned it. The adapter's state is a tree and a map of
/// ids that every update replaces or extends, so a half-applied update leaves it usable; and
/// one that isn't makes the next call panic, which `guarded` catches again.
pub(crate) fn lock<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `body`, the body of the JNI entry point `name`. On a panic, logs one error the first
/// time `flag` sees one (the panic hook has logged the panic's message) and returns
/// `neutral()`: no node, `false`, not handled.
pub(crate) fn guarded<R>(
    name: &str,
    flag: &AtomicBool,
    neutral: impl FnOnce() -> R,
    body: impl FnOnce() -> R,
) -> R {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(_) => {
            if first_failure(flag) {
                log::error!(
                    "AccessKit: {name} panicked; Android gets a neutral answer and the app goes \
                     on (this is logged once)"
                );
            }
            neutral()
        }
    }
}
