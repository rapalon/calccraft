//! PR #64 "Don't list a line as its own oblique asymptote": its own test's inputs, run on
//! main. They pass on 7d648a6: `asymptotes`' grid-wide `is_line` (3768479, PR #62) and its
//! `line_here` check within `LOOSE` already leave lines without an asymptote.
use super::graphing::analyze_text;

#[test]
fn a_line_is_not_its_own_asymptote() {
    for text in [
        "y=x-0.123",
        "y=x+0.001",
        "y=x-0.789",
        "y=x+0.999",
        "y=x-0.12345",
        "y=3x+2.718",
        "y=3x-0.123",
        "y=-x+0.001",
        "y=-x-0.777",
        "y=2(x-0.123)",
        "y=(x^3-1)/(x^2+x+1)+0.123",
    ] {
        let f = analyze_text(text);
        assert_eq!(f.oblique_asymptotes, Vec::<String>::new(), "{text}");
    }
    // What only comes close to a line keeps its asymptote.
    for (text, asymptote) in [
        ("y=x+1/x", "y = x"),
        ("y=x+e^(-x^2)", "y = x"),
        ("y=x+1000000000e^(-x^2)", "y = x"),
        ("y=1000000000x+0.00001/(x^2+1)", "y = 1000000000x"),
        ("y=1000000000x+0.0000001/(x^2+1)", "y = 1000000000x"),
        ("y=1000000x+0.00000001/(x^2+1)", "y = 1000000x"),
    ] {
        assert_eq!(
            analyze_text(text).oblique_asymptotes,
            vec![asymptote],
            "{text}"
        );
    }
}
