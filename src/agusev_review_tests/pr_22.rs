//! PR #22: overflow should be decided on the number as the display rounds it.

use crate::engine::{Calculator, Command, Func, Op};

/// Presses keys given as words: digit runs, `+ - * =`, `exp`, `neg` (±).
fn press(calc: &mut Calculator, keys: &str) {
    for key in keys.split_whitespace() {
        let command = match key {
            "+" => Command::Operator(Op::Add),
            "-" => Command::Operator(Op::Subtract),
            "*" => Command::Operator(Op::Multiply),
            "=" => Command::Equals,
            "exp" => Command::Exponent,
            "neg" => Command::Function(Func::Negate),
            digits => {
                for c in digits.chars() {
                    calc.execute(Command::Digit(c.to_digit(10).unwrap() as u8));
                }
                continue;
            }
        };
        calc.execute(command);
    }
}

/// Standard: 9.999999999999999e9999 + 9e9983 rounds to 1.e+10000 at 16 digits, which
/// Windows' `IsNumberInvalid` refuses (more than four exponent digits).
#[test]
#[ignore = "evidence for PR #22: fails on main 7d648a6"]
fn standard_result_that_rounds_past_e9999_is_overflow() {
    let mut calc = Calculator::default();
    assert!(calc.paste("9.999999999999999e9999+9e9983="));
    assert_eq!(calc.display(), "Overflow");
    assert!(calc.history().is_empty());
}

/// Scientific: (10 − 1e-35) × 1e9999 rounds to 1.e+10000 at 32 digits.
#[test]
#[ignore = "evidence for PR #22: fails on main 7d648a6"]
fn scientific_result_that_rounds_past_e9999_is_overflow() {
    let mut calc = Calculator::with_precedence();
    press(&mut calc, "10 - 1 exp 35 neg = * 1 exp 9999 =");
    assert_eq!(calc.display(), "Overflow");
}

/// Scientific: (1 − 1e-35) × 1e-9999 is 9.99…9e-10000 exactly and rounds to 1.e-9999 at
/// 32 digits, which Windows shows.
#[test]
#[ignore = "evidence for PR #22: fails on main 7d648a6"]
fn scientific_result_that_rounds_up_to_e_minus_9999_is_shown() {
    let mut calc = Calculator::with_precedence();
    press(&mut calc, "1 - 1 exp 35 neg = * 1 exp 9999 neg =");
    assert_eq!(calc.display(), "1.e-9999");
}
