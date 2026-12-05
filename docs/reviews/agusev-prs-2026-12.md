# Review of agusev's 21 open pull requests (December 2026)

These are the 21 pull requests from `agusev/calccraft` that were still open (all opened
2026-10-17). Each was checked against `main` at **7d648a6** (v1.4.7). This is a report only:
nothing was merged, closed, commented on or pushed to anyone else's branch (decision #9ac8ad25).

How the checks were done:

- **Fetching:** the PR texts came from `gh pr view <n> -R rapalon/calccraft`, and the heads from
  `git fetch origin refs/pull/<n>/head` into local refs.
- **Applies cleanly?** `git merge-tree --write-tree --name-only 7d648a6 <head>`.
- **Evidence:** each bug was checked on 7d648a6 with a test in the evidence module (see the
  end of this report), or with a reference to the current code.
- **Test merges:** a PR that applies, or whose conflict is small, was test-merged onto 7d648a6 in a
  throwaway local branch (conflicts resolved by hand). Its own tests then ran there, with
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. Those
  branches were deleted afterwards.
- **Windows:** "match Windows" claims were checked against AGENTS.md, the repository's docs and
  tests, and the Windows source the PR cites. calc.exe itself wasn't run for this review.

## Summary

| PR | Title | Bug still on main? | Applies cleanly? | Verdict | Reason |
| --- | --- | --- | --- | --- | --- |
| #18 | Copy the error message that the display shows with Ctrl+C | yes | no (`src/app.rs`) | REWORK (rebase only) | Fix is right; the three conflicts are side-by-side additions |
| #22 | Decide overflow on the number as the display rounds it | yes | no (`src/engine.rs`, 1 hunk) | REWORK (rebase only) | Resolved merge passes all checks (506 tests) |
| #27 | Ignore Shift, Alt and Ctrl+Alt chords of the keyboard shortcuts | yes | no (`FEATURES.md`, `src/app.rs`) | REWORK | Fix is right; re-apply after main's AltGr, `latin_letters` and caret code |
| #28 | Keep the keys typed right after an Alt chord in the same frame | yes | no (`src/app.rs`) | REWORK | The idea is right, but the PR as written would break main's macOS Option rule |
| #32 | Keep the focused day when Page Up or Page Down flips the calendar | yes | no (`README.md`, `src/app/date_view.rs`) | REWORK | Main already has the cell helpers (4d7b268); needs about 20 lines modeled on `arrow_keys` |
| #34 | Keep the last character typed in a graph options box on Esc | yes | no (`src/app/graphing_view.rs`) | REWORK | Main rewrote the range boxes; redo the fix on `update_range` |
| #36 | Let variable sliders move in steps smaller than 1e-12 | yes | yes | MERGE AS IS | Small fix; all checks pass |
| #38 | Draw steep curves instead of breaking them as asymptotes | yes | yes | MERGE AS IS | Keeps the asymptote breaks; all checks pass (slower where poles are dense) |
| #39 | Show a recalled history entry as the history logged it | yes (narrow) | no (`src/engine.rs`) | REWORK | Main now recalls history by replaying its tape; needs a new implementation |
| #40 | Drop the weekday's words and separators from the date pickers | yes | yes | MERGE AS IS | Narrow, well tested; all checks pass, wasm clippy included |
| #49 | Make M˅ and the memory list match Windows in the error state | yes | no (`src/app.rs`, 1 line) | REWORK (rebase only) | Resolved merge passes (507 tests); add `commit_edit()` to `memory_clear_all` |
| #52 | Don't pick a translation in another script for a display language | partly | no (`FEATURES.md`, `src/app/strings.rs`) | REWORK (low priority) | zh/az/sr fixed by #31; the stale diff would revert web and Android language code |
| #55 | Show large numbers as decimals instead of nearby fractions | yes | no (`src/graphing/analysis.rs`) | REWORK (trivial) | #61 already has the `analysis.rs` half; only the `exact.rs` hunk remains |
| #56 | Draw implicit curves that touch zero without changing sign | yes | yes | MERGE AS IS | Contained; all checks pass; about 280 lines of heuristics, worth a careful read |
| #58 | Find discontinuities hidden inside functions in the graph analysis | partly | no (`AGENTS.md`, `expr.rs`, `analysis.rs`; 20 hunks) | REWORK | #62 and #63 fixed the headline cases; 11 leftovers need a fresh fix on `boundary_functions` |
| #59 | Show a point's limit as its value at a vertical tangent | yes | no (`analysis.rs`, `exact.rs`) | REWORK | Correct once `value_at` is merged with #63's; the `exact.rs` hunk is obsolete |
| #60 | Find zeros of high-order roots between two signs | yes | no (`analysis.rs`, 2 hunks) | REWORK (small) | Add `\|\| vertical_zero(g, c)` to #63's zero test; passes everything |
| #64 | Don't list a line as its own oblique asymptote | no | no (`analysis.rs`) | CLOSE – FIXED | Fixed by #62 (3768479, `is_line` / `line_here`); the PR's own test passes on main |
| #65 | Exclude the zeros of a root's order from the domain | yes | no (`analysis.rs`, 8 hunks) | REWORK | Main has `divisions`; a one-line fix covers most of it, but an order that is exactly 0 at its own domain edge needs more |
| #67 | Avoid aliased limits at infinity in degrees and gradians | yes | no (`analysis.rs`, tests only) | REWORK (small) | Rename `shrinks`, keep `v`; then all checks pass |
| #68 | Find the domains of x^x and of fast-growing functions | yes | no (`analysis.rs`, 7 hunks) | REWORK | About 800 lines, conflicts in core functions, entangled with #58; split it |

**Counts:**

- **MERGE AS IS (4):** #36, #38, #40, #56
- **REWORK (16):** #18, #22, #27, #28, #32, #34, #39, #49, #52, #55, #58, #59, #60, #65, #67, #68
  - **Rebase only:** #18, #22 and #49. The fix stays as it is; the resolved merge was checked.
  - **Small or trivial:** #55, #60 and #67.
- **CLOSE – FIXED (1):** #64
- **CLOSE – NOT A BUG / NOT WANTED:** none

The four MERGE AS IS PRs also merge cleanly with each other; #38 and #56 were checked together.

## Per pull request

### #18 — Copy the error message that the display shows with Ctrl+C

- **Head:** e4badd9e17bd9521dfef7f8004688c4fad57a567. **Applies cleanly:** no, conflicts in
  `src/app.rs`: the `use crate::engine` import, the helpers next to `semibold()`, and the end of
  the test module. All three are side-by-side additions.
- **Bug:** in Standard, `1 ÷ 0 =` makes the display show "Cannot divide by zero". `Ctrl+C`
  then leaves the clipboard unchanged. The same happens after `0 ln` (Scientific) and
  `1 Lsh 64 =` (Programmer).
- **On main:** present.
  - `src/app.rs:1528-1531` copies only `engine().copy_text()`, which is `None` in the error state
    (`src/engine.rs:1242-1248`). There is no other copy path.
  - Evidence: `agusev_review_tests::pr_18::engine_gives_nothing_to_copy_in_the_error_state`
    passes on main. It pins the engine side; the UI handler is private to `app`.
- **Fix:** correct and minimal. `error_message` and `clipboard_text` copy the translated
  message the display shows. With the conflicts resolved on 7d648a6, the PR's
  `copy_takes_the_error_message_as_shown` passes, and fmt and clippy are clean. The full
  `cargo test` was not run on that merge.
- **Windows:** `OnCopyCommand` → `GetRawDisplayValue` returns `DisplayValue` in the error state,
  as the PR cites.
- **Verdict: REWORK (rebase only).** Rebase the same diff onto main, adding `CalcError` to
  main's longer engine import.

### #22 — Decide overflow on the number as the display rounds it

- **Head:** a36e7197ee18ae5c8dcb865a33c38b46bb0a2e21. **Applies cleanly:** no, one hunk in
  `src/engine.rs` `begin`, where main added `self.current_source = self.typing_item.take();`.
- **Bug:** the overflow check looks at the exact value, but the display shows it rounded.
  - Paste `9.999999999999999e9999+9e9983=` in Standard: it shows and logs `1.e+10000`.
  - Scientific `10 − 1 exp 35 ± = × 1 exp 9999 =` shows `1.e+10000`.
  - Scientific `1 − 1 exp 35 ± = × 1 exp 9999 ± =` shows Overflow, where Windows' rule gives
    `1.e-9999`.
- **On main:** present. Three tests in `agusev_review_tests::pr_22` fail on 7d648a6:
  - `standard_result_that_rounds_past_e9999_is_overflow` and
    `scientific_result_that_rounds_past_e9999_is_overflow` give `1.e+10000` instead of Overflow.
  - `scientific_result_that_rounds_up_to_e_minus_9999_is_shown` gives Overflow instead of
    `1.e-9999`.
- **Fix:** it moves the check into `display_num`, on the rounded text. `normalize`, `finish` and
  `power` then refuse only exponents that overflow however the result rounds. The conflict was
  resolved by keeping main's `current_source` line before the PR's `display_num()`. With that:
  - `cargo test` passes: 506 passed, 9 ignored. This includes the PR's
    `overflow_is_decided_on_the_rounded_number`, the tape property tests and `ms_oracle`.
  - fmt and clippy are clean.
- **Windows:** this follows `DisplayNum`, `NumberToString` and `IsNumberInvalid` with
  `MAX_EXPONENT = 4`. The low end (`1.e-9999`) comes from the source; it wasn't checked on
  calc.exe, as the PR itself says.
- **Verdict: REWORK (rebase only).** After that one-line rebase it is ready to merge.

### #27 — Ignore Shift, Alt and Ctrl+Alt chords of the keyboard shortcuts

- **Head:** 66b33fbddce6d6be8c01eeed9041aa8a413a6e8d. **Applies cleanly:** no (`FEATURES.md`,
  `src/app.rs`).
- **Bug:** in Standard, Scientific and Programmer, the plain-key shortcuts fire whatever
  modifier is held. After `12 + 3`:
  - `Shift+Esc` clears.
  - `Shift+F9` negates.
  - `Shift+Enter` and `Alt+Enter` give 15.
  - `Alt+Delete` does CE.
  - `Shift+Backspace` deletes.
  - Left `Ctrl+Alt+M/P/Q/R/L/H` run the memory and history shortcuts.
  - In Standard, `Shift+R` and `Shift+Q` run 1/x and x².
- **On main:** present.
  - `src/app.rs:1595-1618` reads Enter, Esc, Delete, Backspace and F9 without checking the
    modifiers, and `:1567-1588` runs the Ctrl table with Alt held. `:5391-5392` sends `R` and
    `Q` text to 1/x and x².
  - Evidence: `app::tests::agusev_review_tests::pr27_chords_run_no_shortcut` drives the whole app
    and fails on 7d648a6 (Shift+Esc → 0, Shift+F9 → −3, Shift+Enter → 15, Shift+R → 0.25,
    Ctrl+Alt+M stores).
- **Fix:** correct and fairly minimal.
  - The plain keys move into `key_command(key, modifiers)`, which answers only when no
    modifier is held.
  - The Ctrl table is skipped while Alt is held.
  - Enter is taken from egui unless a non-calculator control has the focus.
  - In Standard, letters typed with Shift are dropped.

  Resolved on 7d648a6, with `remove_shifted_letters` after main's `remove_alt_gr_keys` and
  `latin_letters`, and the Enter block before main's `caret_key` check: the PR's 3 tests and the
  evidence test pass, fmt and clippy are clean, and `cargo test` passes (508 passed).
- **Windows:** `KeyboardShortcutManager` has one table per modifier set and none for Ctrl+Alt.
  This agrees with AGENTS.md (AltGr has no shortcuts; R and Q have no Shift chords).
- **Verdict: REWORK.** Re-apply the PR on main as resolved above. Optionally also make
  `caret_key` (`src/app.rs:2316`, new since the PR) ignore Esc and Delete with modifiers.

### #28 — Keep the keys typed right after an Alt chord in the same frame

- **Head:** 5782929a2223ade6ed322b13528bcbf062fe89b6. **Applies cleanly:** no (`src/app.rs`).
- **Bug:** in `take_mode_shortcut`, the first Alt chord of a frame sets `consumed` and nothing
  resets it, so every later text event of that frame is dropped. `9`, `Alt+6`, `7` in one frame
  shows 9 instead of 97. `Alt+2`, `7` opens Scientific with 0 instead of 7.
- **On main:** present. `src/app.rs:5156` (`let mut consumed`), `:5168` (set, never reset) and
  `:5186` (`Event::Text(_) if consumed => false`). Evidence:
  `app::tests::agusev_review_tests::pr28_alt_chords_take_only_their_own_text` (the PR's own
  test) fails on 7d648a6.
- **Fix:** drop a text event only right after a pressed Alt chord. The idea is right, but taking
  the PR's side of the conflict would drop main's newer macOS rule: on a Mac only the mode
  keys' text goes, because Option types characters there (`option_chords_type_on_a_mac`).
  - Resolved on 7d648a6 with the condition `pressed Alt chord && (Mode::for_alt_key(key).is_some() || !cfg!(target_os = "macos"))`.
  - The PR's test, `mode_shortcuts`, `mode_shortcuts_leave_other_keys` and
    `option_chords_type_on_a_mac` pass, fmt and clippy are clean, and `cargo test` passes
    (506 passed).
  - The macOS variant wasn't run (Windows host only).
- **Windows:** an Alt chord types nothing, but the keys typed after it do.
- **Verdict: REWORK.** Use the resolution above plus the PR's test.

### #32 — Keep the focused day when Page Up or Page Down flips the calendar

- **Head:** ccaa6cb8aca796e9f6b3338a95b3e11487bdf38c. **Applies cleanly:** no (`README.md`, 1 hunk;
  `src/app/date_view.rs`, 7 hunks).
- **Bug:** open a date picker's calendar on October 28, 2026, then press `Page Down` and `Enter`.
  It picks December 2, 2026 instead of November 28. The year and decade views do the same: June
  9999 + `Page Down` keeps June instead of December 9999.
- **On main:** present, shown by the code.
  - `src/app/date_view.rs:733-739`: Page Up and Page Down only call `step_page`. The cell ids
    depend only on the position on the page (`cell_id`, `:1251`; `focused_cell`, `:1261`), so the
    focus stays on the same cell number, which on the new page is another date.
  - The arrow keys were fixed the date-based way in 4d7b268 (agusev's merged PR; `arrow_keys`,
    `:1151-1184`), but Page Up and Page Down weren't.
- **Fix:** move the focused date by one page (1, 12 or 120 months), clamped. The approach is
  right, but the PR re-adds the `cell_id`, `cell_date` and `cell_index` helpers that 4d7b268
  already put on main, hence the conflicts.
- **Windows:** WinUI `CalendarView` (`AddScopes`, `CoerceDate`, `FocusItem`), as the PR cites.
- **Verdict: REWORK.** A fresh fix on main is small:
  1. Before `step_page` (`:733`), take the focused cell's date with `cell_date`.
  2. Move it with `checked_add_months` / `checked_sub_months`, which clamp to the month end, and
     keep it within `MIN_DATE..=MAX_DATE`.
  3. Show `first_of_month(date)` and request the focus on that date's cell, as `arrow_keys`
     does.
  4. Bring the PR's three tests and its README and FEATURES line.

### #34 — Keep the last character typed in a graph options box on Esc

- **Head:** 7eb12184ab9eb148429085049785b1c02bd30ed4. **Applies cleanly:** no
  (`src/app/graphing_view.rs`).
- **Bug:** with no equations, open Graph options, type `30` in X-Max and press Esc right away.
  The view ends at x = 3. If the `0` and the Esc arrive in the same frame, x stays at 10.
- **On main:** present, shown by the code (these items are private to `app`).
  - `update_range` reads the boxes (`src/app/graphing_view.rs:2150-2151`) before the `TextEdit`s
    take this frame's typing (`:2163`, `:2424-2435`).
  - Esc closes the popup in `handle_graphing_keyboard` (`:927-942`, `close_popup` at `:441`)
    before the flyout is drawn again, so the last key is never read.
  - Main rewrote this area since the PR (`update_range`, `range_kept`, errors computed in
    `GraphingState`) but kept the order that reads the boxes before they take the typing.
- **Fix:** the approach is right: run the `TextEdit`s first, close on Esc after the boxes, and
  keep the focus through Esc. But it is written against the old `range_box`.
- **Windows:** the boxes are `x:Bind TwoWay`, which updates on LostFocus, and closing the flyout
  makes them lose the focus, so Windows keeps `30`.
- **Verdict: REWORK.** A fresh fix on main needs to:
  1. Draw the four boxes, then call `update_range`, and paint the box backgrounds afterwards (the
     PR's `Shape::Noop` + `painter.set` trick).
  2. Leave `Popup::Settings` out of `handle_graphing_keyboard`'s Esc and close it after the
     boxes.
  3. Give the range `TextEdit`s `event_filter(escape: true)`.
  4. Port the PR's two tests to `update_range`.

### #36 — Let variable sliders move in steps smaller than 1e-12

- **Head:** be0415a4954fbbda94e1e181b09842ecb5678380. **Applies cleanly:** yes
  (`src/app/graphing_view.rs`).
- **Bug:** graph `y=ax` and give `a` Min 0, Max 1e-12, Step 1e-14 and value 5e-13. Dragging
  reaches only 0 and 1e-12, and the arrow keys stick at 1e-12.
- **On main:** present. `clean` rounds every slider value to 12 decimals
  (`src/app/graphing_view.rs:219-221`), and both dragging (`:206`) and the arrow keys (`:1887`,
  `:1890`) go through it: 5.2e-13 printed with `{:.12}` becomes 0.000000000001.
- **Fix:** round each sum to the decimals of its inputs. Small and correct: 0.1 + 0.2 still gives
  0.3, and `huge_sliders` still passes.
- **Checks on 7d648a6 + #36:** `small_slider_steps` passes, and so do `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, the wasm32 clippy and `cargo test` (506 passed,
  9 ignored, plus 3 + 13 integration tests).
- **Windows:** the slider works on doubles with `StepFrequency` = step, so small steps work there.
- **Verdict: MERGE AS IS.**

### #38 — Draw steep curves instead of breaking them as asymptotes

- **Head:** 0cf7da99176f26115b523dab811290fffc99b30d. **Applies cleanly:** yes (`AGENTS.md`,
  `src/graphing/plot.rs`).
- **Bug:** `y=1000000x` in the default view shows no line at all, and neither does `y=x` with x
  from −1e6 to 1e6 and y from −1 to 1. After 10 halvings every step is still taller than a
  quarter of the graph, so it is taken for an asymptote.
- **On main:** present. The break is at `src/graphing/plot.rs:309-315`. Evidence:
  `agusev_review_tests::pr_38::steep_line_crosses_the_default_view` and
  `plain_line_in_a_wide_flat_view` fail on 7d648a6 (no crossing, where `[400.0]` is expected).
- **Fix:** before breaking, `Sampler::steep` keeps halving down to 1 px. It connects the step
  only if every midpoint lies strictly between its ends, within a budget of evaluations.
  - The pinned behaviour holds: `functions_break_at_asymptotes` (1/x gives 2 lines, tan x gives 7)
    passes unchanged, and the PR's own test covers jumps and poles next to steep lines.
  - Cost: where poles are denser than pixels, the PR reports up to 3.5× the work (tan x at ±1e6:
    0.76 s instead of 0.27 s in a release build).
- **Checks on 7d648a6 + #38 + evidence:** fmt, clippy, the wasm32 clippy and `cargo test` pass
  (507 passed); the evidence tests pass.
- **Windows:** its graphing engine is proprietary; it draws `y=1000000x` as a line.
- **Verdict: MERGE AS IS.**

### #39 — Show a recalled history entry as the history logged it

- **Head:** f04ad99c39857b885e5a8842692f7beded5977e3. **Applies cleanly:** no (`src/engine.rs`: the
  struct fields, `Default` and `recall_history`).
- **Bug:** in Scientific, turn F-E on and enter `2 + 3 =`, which is logged as `5.e+0`. Turn F-E
  off and click the entry: the display shows `5`. Windows' `SelectHistoryItem` shows the logged
  `5.e+0` until a key redraws the number.
- **On main:** present, but narrow (only when F-E changes between logging and recalling).
  Evidence: `agusev_review_tests::pr_39::recalled_entry_shows_its_logged_text` fails on 7d648a6
  (`5` instead of `5.e+0`).
- **Fix:** it no longer fits. Main now recalls by replaying the entry's tape (`recall_tape` →
  `settle_recall`, `src/engine/tape.rs:420-453`), and the tape-less path is `recall_entry`
  (`src/engine.rs:2103`). The PR sets its `recalled` field only in the old `recall_history`
  body, so it would miss every entry that has a tape, which is every new entry.
- **Windows:** as cited. The PR notes that Windows also turns F-E off on a recall, which it
  doesn't port.
- **Verdict: REWORK.** A fresh fix needs to:
  1. Set the recalled text in `settle_recall` and in `recall_entry`.
  2. Carry it in the tape items (`Item::Recalled`, `Item::HistoryRecall`), so replays and edits
     reproduce it.
  3. Clear it on the PR's list of keys.
  4. Make the display's caret, its edit taps and `copy_text` use the text shown.
  5. Keep the tape property tests green.

### #40 — Drop the weekday's words and separators from the date pickers

- **Head:** 52189a3d07c3a36757ee08311cc34c9ffc2149a2. **Applies cleanly:** yes (`AGENTS.md`,
  `src/locale.rs`).
- **Bug:** the date picker shows the region's long date without the day of the week, but leaves
  the words and separators that belonged to it:
  - mn-MN: `yyyy 'оны' MMMM'ын' d, 'гараг'`
  - se-FI: a leading `', '`
  - rm-CH: `'ils' d MMMM yyyy`
  - da-GL: `'den' d. MMMM yyyy`
- **On main:** present. `src/locale.rs:174-191` counts only unquoted `,`, space, `،` and `、` as
  separators; this pattern is used on Windows only (`src/app/region.rs:472`). Evidence:
  `agusev_review_tests::pr_40::weekday_words_and_quoted_separators_go_with_the_weekday` fails on
  7d648a6.
- **Fix:** it also drops quoted separators, the Ethiopic, Mongolian and Myanmar commas, and a
  short list of weekday words. Words that CLDR's long dates keep stay. It is narrow and well
  tested.
- **Checks on 7d648a6 + #40:** fmt, clippy, the wasm32 clippy and `cargo test` pass (507
  passed); the PR's `date_picker_patterns_drop_weekday_words` and the evidence test pass.
- **Windows:** the spec is "long date without the day of the week" (AGENTS.md, "Regional
  formats"). The targets are CLDR's long dates; not checked on calc.exe in those regions.
- **Verdict: MERGE AS IS.**

### #49 — Make M˅ and the memory list match Windows in the error state

- **Head:** c05e009d930bc9942c31d175d40ac009937ed71e. **Applies cleanly:** no, one line in
  `src/app.rs`: main's `draw_list` ScrollArea now uses `access::scroll_source`.
- **Bug:** in a window under 560 px, press `5 MS`, then `1 ÷ 0 =`. M˅ is disabled, so the memory
  can't be viewed. In the docked list the items stay live while the clear-all button does
  nothing. The same happens in Scientific and Programmer.
- **On main:** present.
  - M˅ requires `!has_error` (`src/app.rs:2427`, `src/app/programmer_view.rs:551`).
  - The clear-all button sends `Command::MemoryClear` (`src/app.rs:2718`), which `is_enabled`
    refuses in the error state.
  - `memory_item` (`:2792`) has no disabled state.
  - Evidence: `agusev_review_tests::pr_49::clear_all_button_empties_the_memory_in_the_error_state`
    fails on 7d648a6. `memory_keys_are_disabled_in_the_error_state` passes, which confirms that
    MC, MR, M+, M− and MS are rightly disabled.
- **Fix:** correct. Resolved as
  `.scroll_source(access::scroll_source(ui, list_scroll_source(items_enabled)))`:
  - `cargo test` passes (507 passed), including the PR's tests and the a11y tests; fmt and
    clippy are clean.
  - Two small gaps against main's tape rules: the new public `Calculator::memory_clear_all`
    doesn't call `commit_edit()` first, and its error branch clears `shown` outside the tape.
- **Windows:** `Calculator.xaml`'s `ErrorLayout` leaves `MemoryButton` (M˅) enabled, plus
  `Memory.xaml`'s `ErrorLayout` and `MemorizedNumberClearAll`.
- **Verdict: REWORK (rebase only).** Rebase with that one-line resolution, and preferably add
  `commit_edit()` to `memory_clear_all`.

### #52 — Don't pick a translation in another script for a display language

- **Head:** a8951922a70b233f901c1a4b72302c8083a3038d. **Applies cleanly:** no (`FEATURES.md`,
  `src/app/strings.rs`). Its base predates #31.
- **Bug:** some display languages get a translation in another script:
  - `ms-Arab-MY` gets the Latin `ms-MY`.
  - `kk-Latn-KZ` gets the Cyrillic `kk-KZ`.
  - `zh-Hans-HK` gets `zh-TW`.
  - `en-Dsrt-US` gets `en-US`.
- **On main:** partly present, shown by the code (`match_language` is private).
  - Fixed by #31 (6b20a2a, merged in 25b4aa5): Chinese is matched by script before region
    (`src/app/strings.rs:278-284`), and az and sr script mismatches give no match.
  - Still present: the fallback at `:297-302` compares scripts only when both tags have a script
    subtag (`ms-Arab-MY` → `ms-MY`, `kk-Latn-KZ` → `kk-KZ`), and the `es`, `pt`, `fr` and `en`
    rules (`:286-293`) ignore the script.
  - Impact is small: Windows has no ms-Arab or kk-Latn culture, so these tags can come only from
    `CALCCRAFT_LANGUAGE` or from the browser's and Android's language lists.
- **Fix:** `suppress_script` and `in_script` are the right idea. But the stale diff would
  delete main's `drawable` (the web and Android font gate), the web and Android
  `preferred_languages`, #31's `script_font` fix, and several tests.
- **Windows:** Microsoft's resource lookup treats a script mismatch as no match, and
  Suppress-Script fills in a missing script.
- **Verdict: REWORK (low priority).** A fresh fix needs to:
  1. Add `suppress_script` and `in_script` to `match_language`.
  2. Use `(in_script(chosen) && drawable(chosen)).then_some(chosen)`.
  3. Bring the PR's ms, kk and en-Dsrt test cases and its "every translation has a script" check.

### #55 — Show large numbers as decimals instead of nearby fractions

- **Head:** 3cbe30f8afa8440afe8ccee932d7bea787585a5f. **Applies cleanly:** no
  (`src/graphing/analysis.rs`; `exact.rs` merges).
- **Bug:** `exact::rational` accepts any p/q (q ≤ 12) within a relative tolerance, so large
  numbers become fractions they are only near. For example, `y=12345.678+1/x` gets the asymptote
  `y = 37037/3`.
- **On main:** present (`src/graphing/exact.rs:47`, used at `:139`). Evidence:
  `agusev_review_tests::pr_55_to_60::pr_55::large_numbers_are_no_fractions` fails on 7d648a6 with
  11 mismatches, among them:
  - `99999.9+1/x` gets the asymptote `399999/4` but the range `ℝ∖{599999/6}`.
  - `x+12345678.123` gets the y-intercept `98765425/8`.
- **Fix:** p/q must also be within 10⁻³/q² (`FRACTION_MARGIN`).
  - The conflict exists only because #61 already brought the PR's `analysis.rs` half to main,
    so the resolution keeps main's `analysis.rs`.
  - With that, the evidence test, the PR's `exact.rs` test and `real_fractions_stay` (22/7,
    7/2 and 2000001/2 stay fractions) pass, `cargo test` passes (510 passed), and fmt and clippy
    are clean.
- **Verdict: REWORK (trivial).** Keep only the `exact.rs` hunk and re-add the PR's
  `large_values_are_no_fractions` test.

### #56 — Draw implicit curves that touch zero without changing sign

- **Head:** 8e2c555eaab01c8e0f600e370fb81cdf294b597f. **Applies cleanly:** yes (`AGENTS.md`,
  `src/graphing/plot.rs`).
- **Bug:** `(x^2+y^2-25)^2=0` draws nothing, while `x^2+y^2=25` draws the circle. `x^2=0` shows
  at 800 px but not at 804 px. Marching squares only connects sign changes.
- **On main:** present (`contour`, `src/graphing/plot.rs:346` onwards). Evidence:
  `agusev_review_tests::pr_56::a_squared_circle_is_drawn` and
  `a_squared_axis_is_drawn_at_any_width` fail on 7d648a6. The control test
  `the_plain_circle_is_drawn_on_main` passes.
- **Fix:** `crossing_zeros` traces the base G instead of F when F is c·Gⁿ (n even) or c·|G|, with
  fallbacks. `implicit_box` is fixed the same way, and the inequality lines are handled. Every
  other equation runs exactly as on main, and the rejection of poles is unchanged.
- **Checks on 7d648a6 + #56 + evidence:** fmt, clippy, the wasm32 clippy and `cargo test` pass
  (507 passed); the evidence tests and the PR's `implicit_curves_that_touch_zero` pass.
- **Windows:** a proprietary engine; drawing the equation's zero set is the obvious intent.
- **Verdict: MERGE AS IS.** It adds about 280 lines of heuristics, so a careful read before
  merging is worth it.

### #58 — Find discontinuities hidden inside functions in the graph analysis

- **Head:** 22336e6a714a173c7c645505e74ee26150c7b7be. **Applies cleanly:** no (`AGENTS.md`, 1 hunk;
  `src/graphing/expr.rs`, 2; `src/graphing/analysis.rs`, 17). The diff is +879/−86.
- **Bug:** in doubles, 1/0 is ∞, and atan, tanh and e^ turn it back into a number, so hidden poles
  count as defined. `y=atan(1/x)` got the domain `{x ∈ ℝ}` and the range `{y = 0}`.
- **On main:** partly fixed by #62 (removable holes; `boundary_functions` with its divides flag,
  `analysis.rs:751`) and #63.
  - `pr_55_to_60::pr_58::headline_cases_fixed_on_main` passes on 7d648a6: `atan(1/x)`,
    `e^(-1/x^2)`, `tanh(1/x)`, `x^(1/x)` and `1/tan(x)` are right.
  - `pr_58::remaining_cases` fails with 11 mismatches:
    - `acot(x)` gets the range `{y = 0}` and an inflection point at `(0, π/2)`.
    - `ln(x^2-2)` gets a closed domain, because ln's argument is marked non-dividing at `:777`.
    - `atan(root(2,x))` gets the domain `{x ∈ ℝ}`: the root's index isn't a pole candidate
      (`:782`).
    - `atan(1/0)`, `log(0,x)` and `x+atan(tan(90°))` are analyzed instead of NotSupported.
    - `atan(atanh(x))` and its relatives get closed range ends at ±π/2.
- **Fix:** a parallel mechanism (`eval_checked`, `is_exact`, `root_at`, `continuous_from`) that
  overlaps what #62 and #63 put on main. A mechanical rebase is unrealistic; it wasn't resolved.
- **Verdict: REWORK.** A fresh fix on main's `boundary_functions` needs to:
  1. Treat ln and log arguments, the ±1 of atanh, acoth and asech, and root indices as dividing.
  2. Make acot's argument a jump candidate.
  3. Make a constant with a part that has no value NotSupported.
  4. Make range ends open at absorbed poles.

  The PR's test inputs are in `remaining_cases`.

### #59 — Show a point's limit as its value at a vertical tangent

- **Head:** 6338ae8e5c383d3c2504597534a5a914c5dfd0e0. **Applies cleanly:** no (`analysis.rs`, 5
  hunks; `exact.rs`, 1).
- **Bug:** points at a vertical tangent show f at the nearest double, where the root magnifies
  rounding. `y=cbrt(x^2-2)+1` gets the inflection points `(±√2, 1.00001)`.
- **On main:** present. #63's `value_at` (`analysis.rs:1332`) writes only zeros exactly.
  Evidence: `pr_55_to_60::pr_59::vertical_tangent_values` fails on 7d648a6 with 7 mismatches,
  among them `1.99999`, `2.00001`, `0.333479` and `0.999994`.
- **Fix:** `vertical_limit` (Richardson extrapolation) plus a limit rule in `value_at`.
  - Resolved with #63's zero rule first, then the PR's limit rule.
  - The PR's `exact.rs` change is obsolete: #61's `recognize` already needs `off <= error`. Its
    `snap(2e-6, LOOSE) == 0.0` assertion fails against main and was dropped.
  - With that, the evidence test and the PR's test pass, `cargo test` passes (510 passed), and
    fmt and clippy are clean. It also passes merged together with #60.
- **Verdict: REWORK.** Merge `value_at` with #63's version and drop the `exact.rs` hunk.

### #60 — Find zeros of high-order roots between two signs

- **Head:** 6109d683eee757513b4453cd35976eeed876a61a. **Applies cleanly:** no (`analysis.rs`, 2
  hunks).
- **Bug:** `sign_changes` takes the sign change of an odd root of order 11 or more for a pole.
  `y=root(x^2-2,11)` has no x-intercepts.
- **On main:** present. #63's `shrinks` (`analysis.rs:532`) covers roots up to order 9.
  `pr_55_to_60::pr_60::high_order_root_zeros` fails on 7d648a6 with 7 mismatches (n = 11, 13, 21,
  31; `root(cos(x),11)`; `root(sin(x),11)` gives `{2πn₁}`).
  `poles_jumps_and_holes_stay_no_zeros` passes.
- **Fix:** `vertical_zero` (both sides' limits known to 10⁻⁹ and agreeing). Resolved by keeping
  main's `zero` closure with `|| vertical_zero(g, c)` and main's periodic filter. With that, the
  tests pass, `cargo test` passes (510 passed), and fmt and clippy are clean.
- **Verdict: REWORK (small).** A 2-hunk rebase.

### #64 — Don't list a line as its own oblique asymptote

- **Head:** cf13ed46bfd186e26519269e9a03ec7a55439f8b. **Applies cleanly:** no (`analysis.rs`).
- **Bug:** `y=x-0.123` (and most `y=mx±k/1000`) got the oblique asymptote `y = x − 0.123`: the
  tolerance was 1e-9 against a c estimated at 10⁸.
- **On main:** gone. `agusev_review_tests::pr_64::a_line_is_not_its_own_asymptote`, the PR's 11
  lines and 6 "keep" cases, passes on 7d648a6.
  - Fixed by 3768479, "Leave removable holes out of the domain and key graph features" (PR #62,
    merge dd5ab36): `is_line(m, c)` and the `line_here` check (`src/graphing/analysis.rs:1731-1752`,
    `1793-1807`).
  - The PR's `Expr::magnitude` is also on main already, from #66.
- **Windows:** ManualTests.md expects "OA: none" for `y=x`.
- **Verdict: CLOSE – FIXED.**

### #65 — Exclude the zeros of a root's order from the domain

- **Head:** be712b74a2e9d43c87e6826590873bf5193ea0f8. **Applies cleanly:** no (`analysis.rs`, 8
  hunks).
- **Bug:** `root(2,x)` is 2^(1/x), but the analysis gives the domain `{x ∈ ℝ}`, the range
  `{y = 1}` and no vertical asymptote, where `2^(1/x)` gets `{x ≠ 0}` and `x = 0`. The same
  happens to `root(1,x^2-2)`, `root(0.5,x)` and `root(1,x)`.
- **On main:** present. `boundary_functions` (`src/graphing/analysis.rs:782-790`) lists only the
  radicand. Evidence: `pr_65::variable_root_order_is_out_of_the_domain` and
  `root_order_zero_at_its_own_edge_is_out` fail on 7d648a6.
  `root_order_near_misses_stay_in_the_domain` passes.
- **Fix:** the PR adds its own "holes" mechanism, which clashes with main's `divisions`.
  - On main, the one-line change "push `((**n).clone(), true)` for `Root`" makes the main case
    and the near misses pass (`cargo test --lib graphing`: 94 passed).
  - It doesn't cover an order that is exactly 0 at its own edge with no sign change
    (`root(0.5,sqrt(x))`).
- **Windows:** `yroot` by 0 is "Cannot divide by zero", consistent with the engine's
  `math::root`.
- **Verdict: REWORK.** The one-line change, plus handling for an order that is 0 at its own
  domain edge, plus the PR's test.

### #67 — Avoid aliased limits at infinity in degrees and gradians

- **Head:** 6296223a027a740d58a44a25a52c42627c722a4d. **Applies cleanly:** no (`analysis.rs`, tests
  only).
- **Bug:** `limit_at_infinity` samples x = 10^(2k). From 10⁴ on, those are whole turns of 400 grad
  and all sit 280° past a whole turn, so periodic terms look constant.
  - In degrees, `y=x+sin(x)` gets `y = x ± 0.984808`, and `y=x sin(x)` gets the range
    `(−∞, 812.017]`.
  - In gradians, `x+sin(x)` gets `y = x`.
- **On main:** present (`src/graphing/analysis.rs:1195-1198`). Three `pr_67` tests fail on 7d648a6;
  `true_limits_at_infinity_stay` passes.
- **Fix:** `far_limit` adds a second sequence at 10^(2k)/√2. The text conflict is only between
  two new tests, but there are two semantic conflicts:
  - Main already has another `fn shrinks` (`analysis.rs:546`), so the PR's needs a new name such
    as `far_shrinks`.
  - Main's oblique branch still uses `v` (`:1811`), so it needs the `let v = …` back.

  With both fixed, `cargo test` passes (506 passed), and clippy and fmt are clean.
- **Verdict: REWORK (small).** A rebase with those two edits.

### #68 — Find the domains of x^x and of fast-growing functions

- **Head:** 629d30d834dbfda948eb968a42f672d01f57489e. **Applies cleanly:** no (`analysis.rs`, 7
  hunks: `Fun::defined`, `verified_period`, `domain` and the tests).
- **Bug:**
  - `x^x` gets `{x ∈ ℝ}`: the probes at whole negative numbers give real values.
  - `x^(2x)` and `x^x^x` get `{x ≤ 0}`, and `x^10e^(-x)` gets `{x ≥ 0}`.
  - `(-2)^x` gets `{x ∈ ℝ}`.
  - `e^(x²)`, `x^(x²)` and `x²+10^15` are "not supported", because every value of 1e14 or more
    counts as undefined.
- **On main:** present. All four `pr_68` tests fail on 7d648a6.
- **Fix:** about 800 lines of new probes and rules, overlapping `verified_period`, which main
  reworked in #66. The PR's own "Merge Danger" section lists trade-offs, and it assumes the
  still-open #58.
- **Verdict: REWORK.** Split it into small PRs on main, each with this PR's test inputs:
  1. Probes off whole numbers.
  2. A negative constant base to a varying power.
  3. Values of 1e14 or more that aren't poles.
  4. 0⁰ points.

## Evidence tests

These are only on this task branch. To find them:

- `src/agusev_review_tests.rs` (declared `#[cfg(test)]` in `src/lib.rs`) has one submodule per
  PR: `pr_18`, `pr_22`, `pr_38`, `pr_39`, `pr_40`, `pr_49`, `pr_55_to_60` (soft checks that
  list every mismatch), `pr_56`, `pr_64`, `pr_65`, `pr_67` and `pr_68`.
- `src/app/tests/agusev_review_tests.rs`, declared inside `app::tests`, has #27 and #28. Those
  tests need `app`'s private keyboard code and test helpers.

How they are written:

- Each test asserts the behaviour the PR asks for.
- A test that fails on 7d648a6 is `#[ignore = "evidence for PR #<n>: fails on main 7d648a6"]`.
  When a fix lands, the matching ignore can be removed.
- Some tests pin what main already does right, or what must not change; those aren't ignored.

Results on 7d648a6:

- `cargo test --lib agusev_review_tests`: 11 passed, 25 ignored. The full `cargo test` stays
  green: 516 passed, 34 ignored (9 of those were already ignored on main).
- `cargo test --lib agusev_review_tests -- --include-ignored`: 11 passed, 25 failed. The 25 are
  exactly the bugs listed above. Add `--nocapture` to see the `MISMATCH` lines of
  `pr_55_to_60`.

Not covered by a test:

- #32, #34, #36 and #52 are shown by code references only. The items involved are private UI
  code, or (for #52) `match_language` is private.
