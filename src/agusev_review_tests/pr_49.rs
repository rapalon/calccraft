//! PR #49: in the error state M˅ stays enabled and the list's clear-all button empties the
//! memory (Windows' `MemorizedNumberClearAll`); MC, MR, M+, M− and MS stay disabled.

use crate::engine::{Calculator, Command};

/// The list's clear-all button should empty the memory in the error state. On main the button
/// sends exactly `Command::MemoryClear` (src/app.rs:2718), which `is_enabled` refuses there
/// (MC is rightly disabled, see below), so the button does nothing. A fix needs its own entry
/// point (the PR's `Calculator::memory_clear_all`).
#[test]
#[ignore = "evidence for PR #49: fails on main 7d648a6"]
fn clear_all_button_empties_the_memory_in_the_error_state() {
    let mut calc = Calculator::default();
    calc.execute(Command::Digit(5));
    calc.execute(Command::MemoryStore);
    assert!(calc.paste("1/0="));
    assert!(calc.error().is_some());
    // What main's clear-all button does:
    calc.execute(Command::MemoryClear);
    assert!(calc.memory().is_empty(), "the memory isn't cleared");
}

/// The other half, which main already gets right: MC and the other memory keys are disabled
/// in the error state (Windows' `ErrorLayout`).
#[test]
fn memory_keys_are_disabled_in_the_error_state() {
    let mut calc = Calculator::default();
    calc.execute(Command::Digit(5));
    calc.execute(Command::MemoryStore);
    assert!(calc.paste("1/0="));
    for command in [
        Command::MemoryClear,
        Command::MemoryRecall,
        Command::MemoryAdd,
        Command::MemorySubtract,
        Command::MemoryStore,
    ] {
        assert!(!calc.is_enabled(command), "{command:?} is enabled");
    }
}
