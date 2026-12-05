//! PR #39: a recalled history entry should show its result as the history logged it.

use crate::engine::{Calculator, Command, Op};

/// F-E on, `2 + 3 =` (logged as `5.e+0`), F-E off, recall: Windows' `SelectHistoryItem`
/// shows `item.Result`, `5.e+0`.
#[test]
#[ignore = "evidence for PR #39: fails on main 7d648a6"]
fn recalled_entry_shows_its_logged_text() {
    let mut calc = Calculator::with_precedence();
    calc.execute(Command::ToggleNotation);
    calc.execute(Command::Digit(2));
    calc.execute(Command::Operator(Op::Add));
    calc.execute(Command::Digit(3));
    calc.execute(Command::Equals);
    assert_eq!(calc.history()[0].text, "5.e+0");
    calc.execute(Command::ToggleNotation);
    calc.recall_history(0);
    assert_eq!(calc.display(), "5.e+0");
}
