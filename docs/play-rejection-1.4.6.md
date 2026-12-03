# Google Play's rejection of 1.4.6 (and 1.4.5): a native crash in the accessibility bridge

Google Play rejected CalcCraft 1.4.6 (versionCode 10406), as it had rejected 1.4.5, under the
Broken Functionality policy ("UI elements are causing crashes"). Its evidence was two
screenshots: the last screen its crawler saw (Settings, the Key vibration slider at 1 %) and the
dialog "Clear cache for CalcCraft? CalcCraft closed because this app has a bug. Try clearing the
app's cache first, and then reopen the app." (Cancel | Clear cache). That dialog is Samsung
Device Care's (`com.samsung.android.lool/…iafd.dialog.AppErrorDialogActivity`): One UI shows it
after a **native crash** (`SIGABRT`). So Google's device runs One UI, and the app aborted.

1.4.6's fixes (`docs/play-rejection-1.4.5.md`: one activity per process, `singleTask`, ending
on `onDestroy`) were real but were about the lifecycle; this crash is elsewhere. Mission
Control tasks 1bacdcbd (the repro), 19119002 (the code audit) and a4d92c93 (the follow-up on
the Samsung) found it; task e2d386ff (2026-12-02) fixed it. This file is the record.

## The recipe

1. Start CalcCraft.
2. Let any accessibility client read the tree once and disconnect: `adb shell uiautomator dump`
   (a crawler does this), or TalkBack turned off while CalcCraft is in front.
3. Wait until accessibility is off again (`settings get secure accessibility_enabled` reads 0;
   a second or two).
4. Change anything on the screen: tap a digit, open the menu, drag the Key vibration slider.

The process aborts at once. With no client ever connected, or with TalkBack kept on, nothing
happens. The device runner's `accessibility-off` scenario is this recipe (below).

## The stack

```
E CalcCraft: calculator: panicked at …/accesskit_android-0.7.5/src/event.rs:64:6:
E CalcCraft: called `Result::unwrap()` on an `Err` value: JavaException
I RustStdoutStderr: fatal runtime error: failed to initiate panic, error 5, aborting
F libc    : Fatal signal 6 (SIGABRT), code -1 (SI_QUEUE) in tid <main> (alccraft.rej146)
backtrace (main thread):
  #00 libc.so (abort+160)
  #01–#12 libcalculator.so (stripped)
  #13 art_jni_trampoline
  #15 dev.accesskit.android.Delegate.access$000      ← runCallback (native)
  #17 dev.accesskit.android.Delegate$1.run           ← the Runnable post_to_ui_thread posted
  #18 android.os.Handler.dispatchMessage … Looper.loop … ActivityThread.main
exit-info: reason=5 (APP CRASH(NATIVE)) status=6
```

Once a client has asked for the tree, accesskit_android's adapter stays active, and every frame
that changes the tree posts `QueuedEvents::raise` to Android's main thread
(`InjectingAdapter::update_if_active` → `post_to_ui_thread` → `run_callback`). With no client
connected any more, `requestSendAccessibilityEvent` ends in `AccessibilityManager.
sendAccessibilityEvent`, which on the main thread throws `IllegalStateException("Accessibility
off. Did you forget to check that?")`. The exception isn't printed (jni-rs doesn't describe it);
the message is AOSP's for exactly this state, so it is inferred, not seen. `event.rs:64` unwraps
the `JavaException`, the panic is inside an `extern "system"` function, which can't unwind, and
the runtime aborts the process: CalcCraft's `catch_unwind`s (`android_main`, the winit
adapter's) are on the app's thread and never see it.

## Why the earlier checks missed it

- 1.4.5's investigation on the Pixel 7 Pro ran monkey with a `uiautomator dump` loop and saw no
  crash; the device scenarios weren't run on a Samsung before either release, and for 1.4.6 the
  Pixel check was skipped (adb wasn't allowed on that runner). On the Samsung the existing
  scenarios themselves crash 1.4.6: every step finds its node with a dump and then taps, and the
  first tap after `launch` already aborted it (the "before" run below failed at `open`).
- **Why the Pixel never showed it:** the Pixel 7 Pro has Marionet's accessibility service
  switched on (`enabled_accessibility_services` =
  `com.rapalon.marionet/.MarionetAccessibilityService`, `accessibility_enabled` = 1), for the
  agent-driven device tests. A connected service keeps accessibility on, so it never turns off
  after a dump, and that is the crash's precondition: 1.4.6 ran the recipe on the Pixel without
  crashing, and crashed at once, the same way as on the Samsung, with the service switched off
  (below). So the 1.4.5 investigation's monkey and `uiautomator` runs on the Pixel probably never
  reached the recipe because Marionet kept accessibility on. Google's review device had no such
  service, and neither has a normal phone.
- The host tests feed the app's trees to accesskit_consumer, not to accesskit_android's JNI
  side, which needs a JVM; nothing on the host could send an event while accessibility was off.

## Every abort path, and how it is closed

All in accesskit_android 0.7.5 unless named otherwise; line numbers are upstream's. Each is
closed in `vendor/accesskit_android` (the copy that `[patch.crates-io]` builds; each changed
file's header lists its changes) or in CalcCraft's own code.

| # | Where | Trigger | Thread | Fix |
| --- | --- | --- | --- | --- |
| 1 | `event.rs:64` `send_completed_event`, `requestSendAccessibilityEvent(…).unwrap()`, and every other `unwrap` in `event.rs` | an event raised after the client left (the crash Google saw; reproduced) | main, `run_callback` | `raise` sends nothing while `AccessibilityManager.isEnabled()` is false; every send returns the JNI error, which `raise` clears (`ExceptionClear`) and logs once (`AccessKit: an accessibility event couldn't be sent …`) before going on |
| 2 | `inject.rs:133` `run_callback`, `:145` `create_accessibility_node_info`, `:159` `find_focus`, `:173` `perform_action`, `:197` `on_hover_event`: every `extern "system"` entry point | any panic inside: a JNI `unwrap` in `node.rs`, `util.rs`, `action.rs`, `adapter.rs:332–374`, or the posted callback's `panic!("host already has an accessibility delegate")` (`inject.rs:358`) | main | `guarded_jni` (`inject.rs`, with `guard.rs`): the body runs inside `catch_unwind`, a panic gives the neutral answer (null node, `false`) and one logged error, and no Java exception is left pending |
| 3 | `adapter.rs:533` `set_text_selection_common`, `tree_state.node_by_id(id).unwrap()` | `ACTION_SET_SELECTION` or `ACTION_NEXT/PREVIOUS_AT_MOVEMENT_GRANULARITY` on a virtual id whose node left the tree (`NodeIdMap` never forgets ids: a closed list's entry) | main, `perform_action` | `node_by_id(id)?`: not performed. `adapter.rs:427` and `:449` (`ACTION_CLICK`, `ACTION_SCROLL_*`) get the same `?`, though a `locate_node` before them already makes them unreachable |
| 4 | `inject.rs:93, 112, 139, 155, 169, 188, 209, 339, 398, 467` `lock().unwrap()` | a mutex poisoned by a panic on the app thread (accesskit_consumer panics in `update_if_active`), then a call from Java before the winit adapter drops it | main and app | `guard::lock` takes the data of a poisoned mutex |
| 5 | `inject.rs:103` `post_to_ui_thread` unwraps its JNI calls | a JNI failure while posting (app thread; caught by the winit adapter, but its Java exception stayed pending and the adapter's `Drop` then called JNI again) | app | returns the error; callers clear the exception and log once |
| 6 | accesskit_winit 0.32.2 (vendored) `android.rs`, `InjectingAdapter::new` outside any `catch_unwind` (audit H2) | a failure loading the delegate class or posting its installation at start-up | app | created inside `catch_unwind`: the app runs on without a tree, with one log line (`AccessKit: no accessibility tree, creating the adapter panicked`) |
| 7 | `src/lib.rs` `android_main`, `std::process::exit` in three places | the event loop ending, a start-up error, a caught panic | app | `libc::_exit` after the log line, as `end_on_destroy` does: `exit` ran destructors and atexit handlers under Android's still-running threads. eframe's state is on disk by then (its `save_and_destroy` drops the storage, which joins the thread writing `app.ron`) |
| 8 | `event.rs:126–127` `send_text_changed`, `(old_u16.len() - 1) as jint` | a text that appears or is cleared, where overflow checks are on (debug builds) | main | signed arithmetic |

Task a4d92c93 (the Samsung follow-up) named no abort path beyond 1 and 3 (its probe for direct
accessibility actions couldn't be built on the runner). Its notes on `ACTION_ACCESSIBILITY_FOCUS`
and `_CLEAR_` accepting stale ids hold: they set the adapter's focus bookkeeping and raise events
for the id, which is harmless now that raising can't fail.

### Decision: the adapter stays active when accessibility turns off

Going back to inactive would need a signal: Android tells an app through an
`AccessibilityStateChangeListener` (new Java code in the embedded dex) or polling
`isEnabled()` from the app thread (a JNI call every frame). Resetting would also drop the map of
Java ids, which a service reconnecting with cached ids would then see reused for other nodes.
Neither is simple or free of failure modes of its own, and fix 1 already makes an active adapter
harmless with no client: it builds the tree diff and posts a callback that sends nothing. So it
stays active, as upstream.

## Tests

- `src/app/a11y_tests.rs`: `stale_ids_after_a_list_closes_are_not_performed` (was the audit's
  ignored `stale_ids_after_a_list_closes_reach_an_unwrap`) drives the patched `Adapter` itself on
  the host: hovers give a Settings list's entries Java ids, the list closes, and every action
  Android maps goes to every id. It passes, and fails with upstream's `unwrap` put back.
  `small_windows_keep_finite_nonempty_bounds` stays ignored (a display-label defect, not a crash).
- `tests/vendor.rs`: the copy matches `Cargo.lock` (built from `vendor/`, at the version
  accesskit_winit asks for), the headers name the release, every `extern "system"` function is
  guarded, no `lock().unwrap()` or stale-id `unwrap` is left, and `guard.rs` (std only) gives the
  neutral answer on a panic, logs once and takes a poisoned lock.
- `tests/device/scenarios/accessibility-off.json` (adb runner, 20 runs): the recipe, with the
  process and `dumpsys activity exit-info` checked after every step (`tests/device/README.md`).

## Verified on the phones

Samsung Galaxy S26 Ultra (SM-S948U1, R3GL10J5N6V), Android 17, One UI build
S948U1UES6BZK4_OYM6BZK4, 1080 × 2340. The Pixel 7 Pro's results follow the Samsung's.

| Build | Check | Runs | Crashes | Result |
| --- | --- | --- | --- | --- |
| 1.4.6, `com.rapalon.calccraft.rej146` (unfixed, from v1.4.6) | `accessibility-off` | 5 | 5 native (`APP CRASH(NATIVE)`, status 6, event.rs:64) | FAIL, as it must: each run aborted at its first tap after a dump; Samsung's "Clear cache for CalcCraft?" dialog came up |
| fixed, `com.rapalon.calccraft.fix147` | `accessibility-off` | 20 | 0 | PASS, 20 of 20 (300 steps); exit-info has only the runner's own force stops; no panic, no `couldn't be sent` warning in the log (the `isEnabled()` check kept every send from throwing) |
| fixed | all 10 device scenarios (`-Repeat 1`) | 1 each | 0 | PASS, 135 steps |
| fixed | monkey seed 2101, 5000 touch and motion events, no dump loop (run before `double_tap_to_sleep` was changed) | 1 | 0 | finished, same pid; the phone locked (below) |
| fixed | monkey seed 2102, the same, no dump loop | 1 | 0 | finished, same pid, unlocked and awake, no setting changed but the one below |
| fixed | monkey seed 2103, the same with `uiautomator dump` every 3 s | 1 | 0 | finished, same pid, unlocked and awake; but only 1 of the dumps succeeded (`ERROR: could not get idle state`: monkey never lets the UI go idle), and monkey reached quick settings and changed settings (below) |
| fixed | monkey seed 2104, the same with `uiautomator dump` every 3 s | 1 | 0 | finished, same pid, unlocked and awake; 2 dumps succeeded, 1 failed; one setting changed (below) |

All four seeds: 20,000 events, no crash, no ANR, no new exit record, the app in the same
process (pid 20950) throughout. **The dump loop's limit:** `uiautomator dump` waits for the UI
to go idle, which it never does while monkey sends an event every 25 ms, so in seeds 2103 and
2104 only 3 dumps succeeded in all ("ERROR: could not get idle state"). Those seeds hardly
exercised the crash's trigger; `accessibility-off` (20 of 20) is what proves the fix, since it
waits for each dump and then for accessibility to go off before it touches the app.

The fixed build is `target/fix147/CalcCraft-fix147-arm64.apk`, built from c080895 with
`android/build-apk.ps1 -Channel play-free -PaidApplicationId com.rapalon.calccraft.pro
-ApplicationId com.rapalon.calccraft.fix147` (release library, debug key), SHA-256
`16880f1b410c5e80207089022ebbf89c42691a6cef2dd201fb8826a37a8cc5b1`.

Monkey: `monkey -p com.rapalon.calccraft.fix147 -s <seed> --throttle 25 --pct-touch 70
--pct-motion 30`, every other kind (keys, navigation, system keys, app switch, trackball,
rotation, pinch, flip, any event, permission) at 0. Seed 2101 ended with the phone locked: its
touches reached the status bar, where One UI's "double tap to turn off screen"
(`settings system double_tap_to_sleep=1`) turned the screen off (`mLastSleepReason=double_tap`);
no key event was sent. No setting changed (a diff of `settings list` global, system and secure
before and after). With Konst's approval (decision 18c3810f), `double_tap_to_sleep` was set from
1 to 0 for the next seeds and put back to 1 after seed 2103 (checked with `settings get`).
During seed 2103 monkey's touches reached quick settings through the status bar and changed:
global `mode_enabled` 0 → 1 (`mode_display_name` Sleep, `mode_id` 100), `wifi_on` 1 → 0;
system `privacy_display_level` 1 → 0, `screen_brightness` 26 → 78,
`shown_max_brightness_dialog` 0 → 1; secure
`wifi_ap_is_restore_network_password_dialog_to_be_shown_once` 1 → 0 and a new
`wifi_ap_validation_check`. Wi-Fi was back on before the restore (`wifi_on` matched again); the
others were put back with `settings put` (and the new key deleted), as decision 442ad7a3 said,
and a full diff matched again. Whether Samsung's Modes app ended its Sleep mode when its keys
were put back can't be seen from adb: Konst checks it on the phone (owner action ca5f73e7).
For seed 2104 `double_tap_to_sleep` went to 0 and back to 1 again (checked); the seed changed
secure `wifi_mwips` 1 → 0, which was put back. At the end the full snapshot differs from the
one taken before the seeds only in the system-computed `wifi_wcm_qos_sharing_score_summary` and
One UI's unlock timestamp (Konst's unlock); `enabled_accessibility_services` is empty and
`accessibility_enabled` 0, as before. Monkey with `-p` still touches the status bar: a seed
needs the status bar out of reach before it can run on a personal phone.

`com.rapalon.calccraft.fix147` and `com.rapalon.calccraft.rej146` stay installed on the
Samsung for Konst's own checks; `com.rapalon.calccraft` and `.pro` weren't touched.

Pixel 7 Pro (cheetah, 28171FDH30091W), Android 16, build CP1A.260405.005, 1080 × 2340, with
Marionet's accessibility service on. For the `accessibility-off` runs only, with Konst's
approval (decision 5f1b195a), Marionet's service was switched off
(`enabled_accessibility_services` from `com.rapalon.marionet/.MarionetAccessibilityService` to
empty, `accessibility_enabled` from 1 to 0) and put back to the exact recorded strings right
after; `dumpsys accessibility` shows it bound again, and a full settings diff against the
snapshot taken just before is empty. Nothing was driving the Pixel through Marionet then (its
last log lines were its own foreground notes).
`rej146` was task 1bacdcbd's APK, installed as a new package; its installed `base.apk`, pulled
back, has SHA-256 `1a90508f5f6cadd9c20e42accaa1a4e1edd6dbce72712274a3ae8eef9a20f733`.

| Build | Check | Runs | Crashes | Result |
| --- | --- | --- | --- | --- |
| 1.4.6, `rej146`, Marionet's service on | `accessibility-off` | 1 | 0 | FAIL at the first `tap_after_off`: "accessibility stays on" after 15 s; same process, no exit record. The recipe can't reach its trigger with the service on |
| 1.4.6, `rej146`, Marionet's service off | `accessibility-off` | 2 | 2 native (`APP CRASH(NATIVE)`, status 6, pids 20080 and 20331) | FAIL, as it must: each run aborted at its first tap after a dump with the same panic as on the Samsung (`event.rs:64:6 … JavaException`, "failed to initiate panic, error 5", `SIGABRT`) |
| fixed, `fix147`, Marionet's service off | `accessibility-off` | 20 | 0 | PASS, 20 of 20 (280 steps); exit-info has only the runner's force stops; no panic or warning in the log |
| fixed, `fix147` | the other 9 device scenarios | 1 each | 0 | PASS, 121 steps |
| fixed | monkey seeds 2101–2104 (2103 and 2104 with the dump loop) | 4 × 5000 events | 0 | all finished, same pid (16879), unlocked and awake; the dump loop got 0 dumps in 6 tries ("could not get idle state") |

Monkey reached quick settings on the Pixel too: seeds 2101, 2103 and 2104 each turned airplane
mode on (Wi-Fi, Bluetooth and mobile radios with it), 2101 and 2103 moved the brightness, and
2101 edited the tile layout (Grayscale tile removed, Battery Saver tile added; Battery Saver
itself stayed off). After each seed: `cmd connectivity airplane-mode disable` (the radios back
to 1), `screen_brightness` put back to 1, the new `enable_cellular_on_boot` key deleted, the
tile lists put back. The final diff against the snapshot taken before any check differs only in
adaptive brightness's own `screen_auto_brightness_adj` and the two tile lists, which SystemUI
writes back from its own state (Konst puts the tile back by hand: owner action 28da27b9). Device
temp files deleted; `rej146` and `fix147` stay installed (amendment 2), and no other package
was touched.

## Not covered

- Phones other than the Samsung S26 Ultra (Android 17) and the Pixel 7 Pro (Android 16), and
  Android versions before 16. By the code the crash is Android's behavior on any device (the
  exception comes from AOSP's `AccessibilityManager`), and both phones showed it the same way.
- **TalkBack turned off with the app in front**: a manual step (`tests/device/README.md`, "By
  hand"); not run in this task. The fixed build takes the same path (an event after the client
  left) as the automated recipe.
- **Direct accessibility actions on stale ids on a device** (`ACTION_SET_SELECTION` through a
  UiAutomation probe): the probe couldn't be built on the runner (task a4d92c93); covered by the
  host test against the patched adapter.
- The exact Java exception text (inferred from AOSP, see above).
- Split-screen proper (a4d92c93 covered the pop-up view and resized tasks on 1.4.6 without a
  client).

## Follow-ups

- The display's label has empty bounds in windows 200 points high or lower
  (`small_windows_keep_finite_nonempty_bounds`, ignored): not a crash.
- `end_on_destroy` `_exit`s right after `onDestroy`; eframe's `Suspended` save writes `app.ron`
  on a thread (`eframe_persist`, truncating the file first) that nothing joins before that
  `_exit`. A destroy within milliseconds of the window going could leave `app.ron` empty
  (settings back to defaults). Not seen; a fix would flush and join before `_exit`.
- Upstream: `docs/upstream/accesskit-android-issue.md` is an issue for AccessKit, ready to file
  (not filed), with the defects noticed but not changed: `InjectingAdapter`'s `Drop` condition
  at `inject.rs:431` (inverted: it removes any other delegate), nodes never marked clickable.
