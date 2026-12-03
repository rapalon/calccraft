// Copyright 2025 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file) or the MIT license (found in
// the LICENSE-MIT file), at your option.

// Changed by Rapalon Labs for CalcCraft (2026-12-02) from the crates.io release
// accesskit_android 0.7.5: declares the new `guard` module (guard.rs).

mod filters;
mod guard;
mod node;
mod util;

mod action;
pub use action::PlatformAction;
mod adapter;
pub use adapter::Adapter;
mod event;
pub use event::QueuedEvents;
mod inject;
pub use inject::InjectingAdapter;

pub use jni;
