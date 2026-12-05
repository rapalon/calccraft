//! Evidence for PR #56 ("Draw implicit curves that touch zero without changing sign").
//! On main 7d648a6, `contour` connects only edges where F = left − right changes sign
//! (src/graphing/plot.rs, `contour`), and (x² + y² − 25)² never does, so the circle that
//! x² + y² = 25 draws is missing.

use crate::graphing::plot::{View, plot};
use crate::graphing::{Env, Equation, Syntax};

fn lines(text: &str, w: f32) -> usize {
    let equation = Equation::parse(text, Syntax::default()).unwrap();
    plot(&equation, &Env::RADIANS, &View::DEFAULT, w, 600.0)
        .lines
        .len()
}

#[test]
fn the_plain_circle_is_drawn_on_main() {
    // The control: the same curve without the square.
    assert_eq!(lines("x^2+y^2=25", 804.0), 1);
}

#[test]
#[ignore = "evidence for PR #56: fails on main 7d648a6"]
fn a_squared_circle_is_drawn() {
    assert_eq!(lines("(x^2+y^2-25)^2=0", 804.0), 1);
}

#[test]
#[ignore = "evidence for PR #56: fails on main 7d648a6"]
fn a_squared_axis_is_drawn_at_any_width() {
    assert_eq!(lines("x^2=0", 804.0), 1);
}
