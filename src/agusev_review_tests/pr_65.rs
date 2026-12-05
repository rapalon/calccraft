//! PR #65 "Exclude the zeros of a root's order from the domain": root(a, n) is a^(1/n),
//! so n = 0 is out of the domain, as x = 0 is for 2^(1/x). On main 7d648a6,
//! `boundary_functions` lists only the radicand of a root (src/graphing/analysis.rs:782-790),
//! and `y=root(2,x)` gets the domain {x ∈ ℝ}.
use super::graphing::analyze_text;

#[test]
#[ignore = "evidence for PR #65: fails on main 7d648a6"]
fn variable_root_order_is_out_of_the_domain() {
    let f = analyze_text("y=root(2,x)");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ 0}"));
    assert_eq!(f.range.as_deref(), Some("{y ∈ (0, 1) ∪ (1, ∞)}"));
    assert_eq!(f.vertical_asymptotes, vec!["x = 0"]);
    assert_eq!(f, analyze_text("y=2^(1/x)"));
    let f = analyze_text("y=root(0.5,x)");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ 0}"));
    let f = analyze_text("y=root(1,x)");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ 0}"));
    let f = analyze_text("y=root(1,x^2-2)");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ −√2, x ≠ √2}"));
    let f = analyze_text("y=root(0.5,x^2-2)");
    assert_eq!(f.domain.as_deref(), Some("{x ≠ −√2, x ≠ √2}"));
}

#[test]
#[ignore = "evidence for PR #65: fails on main 7d648a6"]
fn root_order_zero_at_its_own_edge_is_out() {
    let f = analyze_text("y=root(0.5,sqrt(x))");
    assert_eq!(f.domain.as_deref(), Some("{x > 0}"));
    assert_eq!(f.y_intercept, None);
    let f = analyze_text("y=root(0.5,sqrt(1-x^2))");
    assert_eq!(f.domain.as_deref(), Some("{x ∈ (−1, 1)}"));
}

/// Near misses keep their domain, on main and with the fix.
#[test]
fn root_order_near_misses_stay_in_the_domain() {
    let f = analyze_text("y=root(1,x^2+0.00000000000001)");
    assert_eq!(f.domain.as_deref(), Some("{x ∈ ℝ}"));
    assert_eq!(f.y_intercept.as_deref(), Some("1"));
    let f = analyze_text("y=root(1,e^(-x^2))");
    assert_eq!(f.domain.as_deref(), Some("{x ∈ ℝ}"));
    let f = analyze_text("y=root(1,e^(-x^2))+sqrt(x-30)");
    assert_eq!(f.domain.as_deref(), Some("{x ≥ 30}"));
    let f = analyze_text("y=root(1,e^(x/100000000)-1)+sqrt(x-0.00000001)");
    assert_eq!(f.domain.as_deref(), Some("{x ≥ 0.00000001}"));
}
