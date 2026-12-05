//! Evidence for the review of agusev's PRs #27 and #28 (docs/reviews/agusev-prs-2026-12.md),
//! on main 7d648a6. They need `app`'s private keyboard code and the test helpers of
//! `app::tests`, so they live here rather than in `crate::agusev_review_tests`. Each asserts the
//! behaviour the PR asks for and is ignored while it fails on main.

use super::*;

/// PR #27: chords that Windows ignores (Shift, Alt, Ctrl+Alt with the plain-key shortcuts)
/// run the shortcut here. After `12+3` every chord should leave the display at 3; Shift+R after
/// `4` should leave 4 (Standard has no Shift+R); left Ctrl+Alt+M should store nothing.
#[test]
#[ignore = "evidence for PR #27: fails on main 7d648a6"]
fn pr27_chords_run_no_shortcut() {
    let typed =
        |text: &str| -> Vec<Event> { text.chars().map(|c| Event::Text(c.to_string())).collect() };
    let check = |name: &str, chord: Vec<Event>| -> String {
        let ctx = Context::default();
        let mut app = start_in(&ctx);
        run(&ctx, &mut app, MIN_SIZE, vec![]);
        run(&ctx, &mut app, MIN_SIZE, typed("12+3"));
        run(&ctx, &mut app, MIN_SIZE, chord);
        format!("{name}: {}", app.engine().display())
    };
    let mut wrong = Vec::new();
    for (name, k, m) in [
        ("Shift+Esc", Key::Escape, Modifiers::SHIFT),
        ("Shift+F9", Key::F9, Modifiers::SHIFT),
        ("Shift+Enter", Key::Enter, Modifiers::SHIFT),
        ("Alt+Enter", Key::Enter, Modifiers::ALT),
        ("Alt+Delete", Key::Delete, Modifiers::ALT),
        ("Shift+Backspace", Key::Backspace, Modifiers::SHIFT),
    ] {
        let shown = check(name, vec![key(k, m)]);
        if !shown.ends_with(": 3") {
            wrong.push(shown);
        }
    }
    // Standard: 4 then Shift+R (types "R").
    let ctx = Context::default();
    let mut app = start_in(&ctx);
    run(&ctx, &mut app, MIN_SIZE, vec![]);
    run(&ctx, &mut app, MIN_SIZE, typed("4"));
    run(
        &ctx,
        &mut app,
        MIN_SIZE,
        vec![key(Key::R, Modifiers::SHIFT), Event::Text("R".into())],
    );
    let shown = format!("Shift+R: {}", app.engine().display());
    if !shown.ends_with(": 4") {
        wrong.push(shown);
    }
    // Left Ctrl+Alt+M after 5: Windows doesn't store it.
    let ctx = Context::default();
    let mut app = start_in(&ctx);
    run(&ctx, &mut app, MIN_SIZE, vec![]);
    run(&ctx, &mut app, MIN_SIZE, typed("5"));
    let ctrl_alt = Modifiers::CTRL | Modifiers::ALT | Modifiers::COMMAND;
    run(&ctx, &mut app, MIN_SIZE, vec![key(Key::M, ctrl_alt)]);
    let shown = format!("Ctrl+Alt+M memory: {:?}", app.engine().memory().len());
    if !shown.ends_with(": 0") {
        wrong.push(shown);
    }
    assert!(wrong.is_empty(), "chords that ran a shortcut: {wrong:?}");
}

/// PR #28: an Alt chord should take only its own text, not the keys typed after it in the
/// same frame (`9`, Alt+6, `7` should give 97; Alt+2, `7` should open Scientific with 7).
#[test]
#[ignore = "evidence for PR #28: fails on main 7d648a6"]
fn pr28_alt_chords_take_only_their_own_text() {
    let seven = [key(Key::Num7, Modifiers::NONE), Event::Text("7".into())];
    let mut events = vec![key(Key::Num2, Modifiers::ALT), Event::Text("2".into())];
    events.extend(seven.clone());
    assert_eq!(take_mode_shortcut(&mut events), Some(Mode::Scientific));
    assert_eq!(events, seven);
    let mut events = vec![key(Key::Num6, Modifiers::ALT), Event::Text("6".into())];
    events.extend(seven.clone());
    assert_eq!(take_mode_shortcut(&mut events), None);
    assert!(events.ends_with(&seven));
}
