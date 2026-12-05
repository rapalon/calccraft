//! PR #67 "Avoid aliased limits at infinity in degrees and gradians": the powers of ten
//! that `limit_at_infinity` samples (src/graphing/analysis.rs:1195-1198 on main 7d648a6)
//! are whole turns of 400 grad and all 280° past a whole turn of 360°, so sin x has one
//! value at all of them, and a large offset makes `limit_of`'s relative tolerance pass an
//! oscillation of thousands.
use super::graphing::analyze_in;
use crate::engine::Angle;

#[test]
#[ignore = "evidence for PR #67: fails on main 7d648a6"]
fn periodic_terms_have_no_oblique_asymptote() {
    for (text, angle) in [
        ("y=x+sin(x)", Angle::Degrees),
        ("y=x+cos(x)", Angle::Degrees),
        ("y=x+sin(x)", Angle::Gradians),
        ("y=2x+3cos(x)", Angle::Gradians),
        ("y=x+sin(πx)", Angle::Radians),
    ] {
        let f = analyze_in(text, angle).unwrap();
        assert_eq!(
            f.oblique_asymptotes,
            Vec::<String>::new(),
            "{text} in {angle:?}"
        );
    }
}

#[test]
#[ignore = "evidence for PR #67: fails on main 7d648a6"]
fn x_sin_x_in_degrees_has_no_bounded_range() {
    // x·sin(x) is unbounded both ways; main gives {y ∈ (−∞, 812.017]}.
    let f = analyze_in("y=x sin(x)", Angle::Degrees).unwrap();
    assert_ne!(f.range.as_deref(), Some("{y ∈ (−∞, 812.017]}"));
}

#[test]
#[ignore = "evidence for PR #67: fails on main 7d648a6"]
fn large_offset_does_not_hide_an_oscillation() {
    for angle in [Angle::Radians, Angle::Degrees, Angle::Gradians] {
        let f = analyze_in("y=1000000000000+2000sin(x)+1/x", angle).unwrap();
        assert_eq!(
            f.horizontal_asymptotes,
            Vec::<String>::new(),
            "in {angle:?}"
        );
        let f = analyze_in("y=x+1000000000000+2000sin(x)", angle).unwrap();
        assert_eq!(f.oblique_asymptotes, Vec::<String>::new(), "in {angle:?}");
    }
}

/// True limits that a fix must keep; they pass on main.
#[test]
fn true_limits_at_infinity_stay() {
    let f = analyze_in("y=sin(x)/x", Angle::Degrees).unwrap();
    assert_eq!(f.horizontal_asymptotes, vec!["y = 0"]);
    let f = analyze_in("y=x+sin(x)/x", Angle::Gradians).unwrap();
    assert_eq!(f.oblique_asymptotes, vec!["y = x"]);
    let f = analyze_in("y=1/root(x,5)", Angle::Radians).unwrap();
    assert_eq!(f.horizontal_asymptotes, vec!["y = 0"]);
    let f = analyze_in("y=x^2 sin(1/x)", Angle::Gradians).unwrap();
    assert_eq!(f.oblique_asymptotes, vec!["y = 0.015708x"]);
}
