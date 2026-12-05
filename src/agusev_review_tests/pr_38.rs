//! Evidence for PR #38 ("Draw steep curves instead of breaking them as asymptotes").
//! On main 7d648a6, `Sampler::segment` breaks every step still taller than a quarter of
//! the graph after ten halvings (src/graphing/plot.rs:309-315), so y = 1000000x has no
//! line where it crosses the default view.

use crate::graphing::plot::{View, plot};
use crate::graphing::{Env, Equation, Syntax};

/// Where the lines of `text` cross pixel row `row` of an 800 × 600 graph of `view`.
fn crossings(text: &str, view: &View, row: f32) -> Vec<f32> {
    let equation = Equation::parse(text, Syntax::default()).unwrap();
    let p = plot(&equation, &Env::RADIANS, view, 800.0, 600.0);
    p.lines
        .iter()
        .flat_map(|line| line.windows(2))
        .filter(|s| (s[0][1] - row) * (s[1][1] - row) < 0.0)
        .map(|s| (s[0][0] + (row - s[0][1]) / (s[1][1] - s[0][1]) * (s[1][0] - s[0][0])).round())
        .collect()
}

#[test]
#[ignore = "evidence for PR #38: fails on main 7d648a6"]
fn steep_line_crosses_the_default_view() {
    assert_eq!(crossings("1000000x", &View::DEFAULT, 200.0), [400.0]);
}

#[test]
#[ignore = "evidence for PR #38: fails on main 7d648a6"]
fn plain_line_in_a_wide_flat_view() {
    let wide = View {
        x_min: -1e6,
        x_max: 1e6,
        y_min: -1.0,
        y_max: 1.0,
    };
    assert_eq!(crossings("x", &wide, 200.0), [400.0]);
}
