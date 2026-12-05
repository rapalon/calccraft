//! PR #18: Ctrl+C in the error state should copy the message the display shows.

use crate::engine::{CalcError, Calculator};

/// The fix belongs in the UI (src/app.rs:1528-1531 copies only `copy_text()`, which is `None`
/// in the error state), which a test outside `app` can't reach. This pins the engine side the
/// UI relies on: after `1 ÷ 0 =` there is an error and nothing to copy, so main's handler
/// leaves the clipboard unchanged.
#[test]
fn engine_gives_nothing_to_copy_in_the_error_state() {
    let mut calc = Calculator::default();
    assert!(calc.paste("1/0="));
    assert_eq!(calc.error(), Some(CalcError::DivideByZero));
    assert_eq!(calc.copy_text(), None);
}
