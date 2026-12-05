//! PR #40: the date pickers' pattern (Windows' long date without the day of the week) keeps
//! words and separators that belong to the weekday. Expected values are CLDR's long dates.

use crate::locale::without_weekday;

#[test]
#[ignore = "evidence for PR #40: fails on main 7d648a6"]
fn weekday_words_and_quoted_separators_go_with_the_weekday() {
    // mn-MN: Mongolian "гараг" (day) after the weekday.
    assert_eq!(
        without_weekday("yyyy 'оны' MMMM'ын' d, dddd 'гараг'"),
        "yyyy 'оны' MMMM'ын' d"
    );
    // se-FI: a quoted separator after the weekday.
    assert_eq!(
        without_weekday("dddd', 'MMMM d'. b. 'yyyy"),
        "MMMM d'. b. 'yyyy"
    );
    // rm-CH and da-GL: an article before the day of the month.
    assert_eq!(without_weekday("dddd, 'ils' d MMMM yyyy"), "d MMMM yyyy");
    assert_eq!(without_weekday("dddd 'den' d. MMMM yyyy"), "d. MMMM yyyy");
}

/// Passes on main too: the cases the existing rule already handles stay as they are.
#[test]
fn plain_weekday_patterns_are_unchanged() {
    assert_eq!(without_weekday("dddd, MMMM d, yyyy"), "MMMM d, yyyy");
    assert_eq!(without_weekday("dddd, d. MMMM yyyy"), "d. MMMM yyyy");
}
