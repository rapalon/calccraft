# Draft: an issue for the AccessKit project (not filed)

Ready to file at <https://github.com/AccessKit/accesskit/issues> by Konst, if he wants to.
Nothing in it is private: it names the crate, the versions and the Android behavior only.
CalcCraft's fix is `vendor/accesskit_android` (`docs/play-rejection-1.4.6.md`).

---

**Title:** accesskit_android: process aborts when an event is raised after accessibility turned
off; panics in JNI entry points abort; stale virtual ids reach an `unwrap`

**Crate:** accesskit_android 0.7.5 (through accesskit_winit 0.32.2), Android 17 (Samsung Galaxy
S26 Ultra, One UI), app built with Rust 1.95, panic = unwind.

### 1. Events are raised while accessibility is off, and the JNI error is unwrapped

Steps:

1. Start an app that uses the `InjectingAdapter`.
2. Let any accessibility client read the tree once and disconnect: `adb shell uiautomator dump`,
   or turn TalkBack off while the app is in front.
3. Change the app's UI (a tap that changes a label, opening a menu).

The process aborts on Android's main thread:

```
E app: panicked at accesskit_android-0.7.5/src/event.rs:64:6:
E app: called `Result::unwrap()` on an `Err` value: JavaException
I RustStdoutStderr: fatal runtime error: failed to initiate panic, error 5, aborting
F libc: Fatal signal 6 (SIGABRT), code -1 (SI_QUEUE) in tid <main>
  #13 art_jni_trampoline
  #15 dev.accesskit.android.Delegate.access$000       (runCallback)
  #17 dev.accesskit.android.Delegate$1.run
  #18 android.os.Handler.dispatchMessage … Looper.loop … ActivityThread.main
```

Once a client has asked for the tree, the adapter stays `Active`, and every later
`update_if_active` posts `QueuedEvents::raise` to the UI thread. When no client is connected any
more, `ViewParent.requestSendAccessibilityEvent` ends in `AccessibilityManager.sendAccessibilityEvent`,
which on the main thread throws `IllegalStateException("Accessibility off. Did you forget to
check that?")` (the exception isn't printed; this is the AOSP source's message for that state).
`send_completed_event` unwraps the `JavaException`, and since `run_callback` is an
`extern "system"` function, the panic can't unwind and the runtime aborts. On Samsung phones
this shows a "Clear cache for <app>?" dialog; Google Play's review rejected an app for it twice.

Suggested fix: check `AccessibilityManager.isEnabled()` before raising events (or keep a
listener), and never unwrap JNI results in `event.rs`: on an error, clear the pending exception
(`ExceptionClear`) and drop the event. (Optionally return the adapter to `Inactive` when
accessibility turns off.)

### 2. Panics in the JNI entry points abort the process

`run_callback`, `create_accessibility_node_info`, `find_focus`, `perform_action` and
`on_hover_event` (`inject.rs`) are `extern "system"` and unwrap JNI results and mutex locks
throughout (`inject.rs` lines 139, 155, 169, 188, 209; `node.rs`, `util.rs`, `adapter.rs`
332–374). Any panic there (a Java exception from a framework call, a poisoned mutex after a
panic on the app's thread in `update_if_active`) aborts the process instead of failing the
accessibility request. Suggested fix: run each entry point's body in `catch_unwind` and return
the neutral value (null node, `false`), clear any pending Java exception before returning, and
take mutexes with `unwrap_or_else(PoisonError::into_inner)` or treat a poisoned one as "no
adapter".

The callback that `InjectingAdapter::new` posts also `panic!`s when the view already has an
accessibility delegate (`inject.rs` 357–359), which aborts the same way.

### 3. Stale virtual ids reach an `unwrap`

`NodeIdMap` never forgets a Java id, so a service can name a node that has left the tree (a
closed popup's item). `Adapter::set_text_selection_common` (`adapter.rs` 533) does
`tree_state.node_by_id(id).unwrap()` for such an id, reached by `ACTION_SET_SELECTION` (with or
without arguments) and `ACTION_NEXT/PREVIOUS_AT_MOVEMENT_GRANULARITY` with a granularity, on the
main thread: an abort as above. `perform_simple_action`'s lookups return `None` for the same
case (`get_accesskit_id(...)?`, `locate_node(...)?`), so `node_by_id(id)?` would match them.
This can be reproduced on the host without a JVM: hover with `Adapter::on_hover_event` over a
popup's items to give them ids, remove the popup with `update_if_active`, then
`perform_action` with `PlatformAction::from_java(env, ACTION_SET_SELECTION, null)` on those ids.

### Smaller things noticed while there

- `InjectingAdapter`'s `Drop` (`inject.rs` 431–433): `if prev_delegate.is_null() &&
  !env.is_instance_of(&prev_delegate, delegate_class)` can't be what's meant (`IsInstanceOf` of
  null is true, so the condition is always false): it removes whatever delegate the view has,
  also another library's. Probably `!prev_delegate.is_null() && !is_instance_of(...)`.
- `send_text_changed` (`event.rs` 126–127) computes `(old_u16.len() - 1) as jint`, which
  underflows for an empty text where overflow checks are on.
- `ACTION_ACCESSIBILITY_FOCUS` / `ACTION_CLEAR_ACCESSIBILITY_FOCUS` accept any id, stale ones
  included, and raise events for them (harmless once 1 is fixed).
- Nodes never set `setClickable(true)` although they offer `ACTION_CLICK`, so `uiautomator dump`
  reports `clickable="false"` for buttons.
