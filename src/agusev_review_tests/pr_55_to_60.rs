//! Evidence for PRs #55, #58, #59 and #60 of the review of agusev's open pull requests
//! (docs/reviews/agusev-prs-2026-12.md). Each module checks one PR's inputs, taken from the PR's own tests, on main 7d648a6. A test
//! that fails on main is `#[ignore]`d with the reason, so `cargo test` stays green; run it with
//! `cargo test agusev_review_tests -- --ignored --nocapture`. Every check of a test runs and
//! the failures are listed together, so one run shows the whole state of a PR.

use crate::engine::Angle;
use crate::graphing::analysis::{AnalysisError, Features, analyze};
use crate::graphing::{Equation, Syntax};

fn analyzed(text: &str, angle: Angle) -> Result<Features, AnalysisError> {
    analyze(&Equation::parse(text, Syntax::default()).unwrap(), angle)
}

fn analyze_text(text: &str) -> Features {
    analyzed(text, Angle::Radians).unwrap()
}

/// Soft checks: every mismatch is collected, then reported at once.
#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn eq<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, got: T, want: T) {
        if got != want {
            self.0.push(format!("{what}: got {got:?}, want {want:?}"));
        }
    }

    fn finish(self) {
        for line in &self.0 {
            eprintln!("MISMATCH {line}");
        }
        assert!(self.0.is_empty(), "{} mismatches", self.0.len());
    }
}

fn s(v: &str) -> Option<String> {
    Some(v.to_string())
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

/// PR #55, "Show large numbers as decimals instead of nearby fractions".
mod pr_55 {
    use super::*;
    use crate::graphing::exact::{format, format_loose};
    use std::f64::consts::PI;

    #[test]
    #[ignore = "evidence for PR #55: fails on main 7d648a6 (large numbers shown as nearby fractions)"]
    fn large_numbers_are_no_fractions() {
        let mut c = Checks::default();
        let f = analyze_text("y=12345.678+1/x");
        c.eq(
            "12345.678+1/x asymptote",
            f.horizontal_asymptotes,
            strings(&["y = 12345.7"]),
        );
        c.eq("12345.678+1/x range", f.range, s("{y ∈ ℝ∖{12345.7}}"));
        let f = analyze_text("y=99999.9+1/x");
        c.eq(
            "99999.9+1/x asymptote",
            f.horizontal_asymptotes,
            strings(&["y = 999999/10"]),
        );
        c.eq("99999.9+1/x range", f.range, s("{y ∈ ℝ∖{999999/10}}"));
        // With #61 (spurious surds, merged on main), this is a short decimal.
        let f = analyze_text("y=992.8003+1/x");
        c.eq(
            "992.8003+1/x asymptote",
            f.horizontal_asymptotes,
            strings(&["y = 992.8"]),
        );
        let f = analyze_text("y=10^6+acot(x)");
        c.eq("10^6+acot(x) y-intercept", f.y_intercept, s("1000002"));
        let f = analyze_text("y=x+12345678.123");
        c.eq("x+12345678.123 y-intercept", f.y_intercept, s("12345678"));
        c.eq(
            "format_loose(12345.678)",
            format_loose(12345.678),
            "12345.7".into(),
        );
        c.eq(
            "format_loose(99999.9)",
            format_loose(99999.9),
            "999999/10".into(),
        );
        c.eq(
            "format(1e6 + π/2)",
            format(1e6 + PI / 2.0),
            "1000002".into(),
        );
        c.eq(
            "format(12345678.123)",
            format(12345678.123),
            "12345678".into(),
        );
        c.finish();
    }

    /// What must not change: real fractions stay fractions (passes on main).
    #[test]
    fn real_fractions_stay() {
        let mut c = Checks::default();
        let f = analyze_text("y=(22x+1)/(7x)");
        c.eq(
            "(22x+1)/(7x) asymptote",
            f.horizontal_asymptotes,
            strings(&["y = 22/7"]),
        );
        c.eq(
            "format_loose(22/7)",
            format_loose(22.0 / 7.0),
            "22/7".into(),
        );
        c.eq(
            "format_loose(3.5 + 1e-9)",
            format_loose(3.5 + 1e-9),
            "7/2".into(),
        );
        c.eq("format(1e6 + 0.5)", format(1e6 + 0.5), "2000001/2".into());
        c.finish();
    }
}

/// PR #58, "Find discontinuities hidden inside functions in the graph analysis".
mod pr_58 {
    use super::*;

    /// The headline cases: fixed on main by the removable-holes and vertical-tangent work.
    #[test]
    fn headline_cases_fixed_on_main() {
        let mut c = Checks::default();
        let f = analyze_text("y=atan(1/x)");
        c.eq("atan(1/x) domain", f.domain, s("{x ≠ 0}"));
        c.eq("atan(1/x) range", f.range, s("{y ∈ (−π/2, 0) ∪ (0, π/2)}"));
        c.eq("atan(1/x) y-intercept", f.y_intercept, None);
        let f = analyze_text("y=e^(-1/x^2)");
        c.eq("e^(-1/x^2) domain", f.domain, s("{x ≠ 0}"));
        c.eq("e^(-1/x^2) range", f.range, s("{y ∈ (0, 1)}"));
        let f = analyze_text("y=tanh(1/x)");
        c.eq("tanh(1/x) domain", f.domain, s("{x ≠ 0}"));
        c.eq("tanh(1/x) range", f.range, s("{y ∈ (−1, 0) ∪ (0, 1)}"));
        let f = analyze_text("y=x^(1/x)");
        c.eq("x^(1/x) domain", f.domain, s("{x > 0}"));
        c.eq("x^(1/x) range", f.range, s("{y ∈ (0, 1.44467]}"));
        c.eq("x^(1/x) x-intercepts", f.x_intercepts, None);
        let f = analyze_text("y=atan(1/(x^2-2))");
        c.eq("atan(1/(x^2-2)) domain", f.domain, s("{x ≠ −√2, x ≠ √2}"));
        let f = analyze_text("y=atan(2tan(x))");
        c.eq(
            "atan(2tan(x)) domain",
            f.domain,
            s("{x ≠ πn₁ + π/2, ∀n₁ ∈ ℤ}"),
        );
        c.eq("atan(2tan(x)) range", f.range, s("{y ∈ (−π/2, π/2)}"));
        for text in ["y=atan(1/(3*x-1)^2)", "y=atan(1/abs(3*x-1))"] {
            c.eq(text, analyze_text(text).domain, s("{x ≠ 1/3}"));
        }
        let f = analyze_text("y=1/tan(x)");
        c.eq("1/tan(x) domain", f.domain, s("{x ≠ πn₁/2, ∀n₁ ∈ ℤ}"));
        c.eq(
            "1/tan(x) asymptotes",
            f.vertical_asymptotes,
            strings(&["x = πn₁, n₁ ∈ ℤ"]),
        );
        c.finish();
    }

    /// What's left of the PR's tests on main.
    #[test]
    #[ignore = "evidence for PR #58: fails on main 7d648a6 (acot's jump, ln(x²−2), root index, absorbed limits)"]
    fn remaining_cases() {
        let mut c = Checks::default();
        let f = analyze_text("y=acot(x)");
        c.eq("acot(x) range", f.range, s("{y ∈ (−π/2, 0) ∪ (0, π/2]}"));
        c.eq("acot(x) inflection points", f.inflection_points, vec![]);
        let f = analyze_text("y=ln(x^2-2)");
        c.eq("ln(x^2-2) domain", f.domain, s("{x ∈ (−∞, −√2) ∪ (√2, ∞)}"));
        c.eq("ln(x^2-2) range", f.range, s("{y ∈ ℝ}"));
        let f = analyze_text("y=atan(root(2,x))");
        c.eq("atan(root(2,x)) domain", f.domain, s("{x ≠ 0}"));
        for (text, angle) in [
            ("y=atan(1/0)", Angle::Radians),
            ("y=log(0,x)", Angle::Radians),
            ("y=x+atan(tan(90))", Angle::Degrees),
        ] {
            c.eq(
                text,
                analyzed(text, angle).err(),
                Some(AnalysisError::NotSupported),
            );
        }
        for (text, range) in [
            ("y=atan(atanh(x))", "{y ∈ (−π/2, π/2)}"),
            ("y=atan(acoth(x))", "{y ∈ (−π/2, 0) ∪ (0, π/2)}"),
            ("y=atan(asech(x))", "{y ∈ [0, π/2)}"),
        ] {
            c.eq(text, analyze_text(text).range, s(range));
        }
        c.finish();
    }
}

/// PR #59, "Show a point's limit as its value at a vertical tangent".
mod pr_59 {
    use super::*;

    #[test]
    #[ignore = "evidence for PR #59: fails on main 7d648a6 (points at vertical tangents show rounding)"]
    fn vertical_tangent_values() {
        let mut c = Checks::default();
        let f = analyze_text("y=cbrt(x^2-2)+1");
        c.eq(
            "cbrt(x^2-2)+1 inflection",
            f.inflection_points,
            strings(&["(−√2, 1)", "(√2, 1)"]),
        );
        let f = analyze_text("y=cbrt(x^3-2x)+2");
        c.eq(
            "cbrt(x^3-2x)+2 inflection",
            f.inflection_points,
            strings(&["(−√2, 2)", "(0, 2)", "(√2, 2)"]),
        );
        let f = analyze_text("y=cbrt(abs(x^2-2))+1");
        c.eq(
            "cbrt(|x^2-2|)+1 minima",
            f.minima,
            strings(&["(−√2, 1)", "(√2, 1)"]),
        );
        c.eq("cbrt(|x^2-2|)+1 range", f.range, s("{y ∈ [1, ∞)}"));
        let f = analyze_text("y=root(x^2-2,4)+1/3");
        c.eq(
            "root(x^2-2,4)+1/3 minima",
            f.minima,
            strings(&["(−√2, 1/3)", "(√2, 1/3)"]),
        );
        c.eq("root(x^2-2,4)+1/3 range", f.range, s("{y ∈ [1/3, ∞)}"));
        let f = analyze_text("y=cbrt(cos(x))+1");
        c.eq(
            "cbrt(cos(x))+1 inflection",
            f.inflection_points,
            strings(&["{(πn₁ + π/2, 1), n₁ ∈ ℤ}"]),
        );
        c.finish();
    }

    /// Values without such rounding keep f's value (passes on main).
    #[test]
    fn plain_values_stay() {
        let mut c = Checks::default();
        let f = analyze_text("y=x^(1/3)+10^(-8)");
        c.eq(
            "x^(1/3)+1e-8 inflection",
            f.inflection_points,
            strings(&["(0, 0.00000001)"]),
        );
        let f = analyze_text("y=sqrt(x-1)+sqrt(3-x)");
        c.eq(
            "sqrt(x-1)+sqrt(3-x) minima",
            f.minima,
            strings(&["(1, √2)", "(3, √2)"]),
        );
        c.finish();
    }
}

/// PR #60, "Find zeros of high-order roots between two signs".
mod pr_60 {
    use super::*;

    #[test]
    #[ignore = "evidence for PR #60: fails on main 7d648a6 (no x-intercepts for odd roots of order 11 and up)"]
    fn high_order_root_zeros() {
        let mut c = Checks::default();
        for n in [11, 13, 21, 31] {
            let text = format!("y=root(x^2-2,{n})");
            c.eq(&text, analyze_text(&text).x_intercepts, s("−√2, √2"));
        }
        let f = analyze_text("y=root(x^2-2,11)+10^(-8)");
        c.eq("root(x^2-2,11)+1e-8", f.x_intercepts, s("−√2, √2"));
        let f = analyze_text("y=root(cos(x),11)");
        c.eq("root(cos(x),11)", f.x_intercepts, s("{πn₁ + π/2, n₁ ∈ ℤ}"));
        let f = analyze_text("y=root(sin(x),11)");
        c.eq("root(sin(x),11)", f.x_intercepts, s("{πn₁, n₁ ∈ ℤ}"));
        c.finish();
    }

    /// Poles, jumps and holes are no zeros (passes on main).
    #[test]
    fn poles_jumps_and_holes_stay_no_zeros() {
        let mut c = Checks::default();
        for text in [
            "y=1/root(x^2-2,11)",
            "y=(x^2-2)/abs(x^2-2)+root(x^2-2,11)",
            "y=root(x^2-2,11)^3/root(x^2-2,11)^2",
        ] {
            c.eq(text, analyze_text(text).x_intercepts, None);
        }
        let f = analyze_text("y=(x-1)/(1+10000*root(abs(x-1),32))");
        c.eq("(x-1)/(1+10000 root(|x-1|,32))", f.x_intercepts, s("1"));
        c.finish();
    }
}
