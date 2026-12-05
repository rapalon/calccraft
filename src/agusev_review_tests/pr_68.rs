//! PR #68 "Find the domains of x^x and of fast-growing functions": `domain` probes a
//! half-line at 1, 10 and 100 from its end (src/graphing/analysis.rs `defined_between`
//! on main 7d648a6), where `real_pow` gives x^x real values (odd denominators), and
//! `Fun::defined` rejects every value beyond 1e14, so e^(x²) has no piece at all.
use super::graphing::analyze_in;
use super::graphing::analyze_text;
use crate::engine::Angle;

#[test]
#[ignore = "evidence for PR #68: fails on main 7d648a6"]
fn x_to_the_x_is_defined_for_positive_x_only() {
    assert_eq!(analyze_text("y=x^x").domain.as_deref(), Some("{x > 0}"));
    assert_eq!(analyze_text("y=x^(2x)").domain.as_deref(), Some("{x > 0}"));
    assert_eq!(analyze_text("y=x^x^x").domain.as_deref(), Some("{x > 0}"));
}

#[test]
#[ignore = "evidence for PR #68: fails on main 7d648a6"]
fn fast_growing_functions_are_analyzed() {
    // main: AnalysisError::NotSupported for all three.
    let f = analyze_text("y=e^(x^2)/x");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ 0}"));
    assert_eq!(analyze_text("y=e^(x^2)").domain.as_deref(), Some("{x ∈ ℝ}"));
    assert_eq!(analyze_text("y=x^(x^2)").domain.as_deref(), Some("{x > 0}"));
}

#[test]
#[ignore = "evidence for PR #68: fails on main 7d648a6"]
fn polynomial_times_decay_is_defined_everywhere() {
    // main: {x ≥ 0}, as x^10·e^(−x) passes 1e14 left of 0.
    let f = analyze_text("y=x^10e^(-x)");
    assert_eq!(f.domain.as_deref(), Some("{x ∈ ℝ}"));
}

#[test]
#[ignore = "evidence for PR #68: fails on main 7d648a6"]
fn negative_constant_base_to_a_real_power_is_not_real() {
    // main: {x ∈ ℝ} from probes at whole numbers.
    assert!(analyze_in("y=(-2)^x", Angle::Radians).is_err());
}
