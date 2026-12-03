//! The accessibility tree as the platform adapters see it: egui's tree updates fed through
//! AccessKit's own consumer, with the filter that the Android, Windows and macOS adapters use.
//! An accessibility service reads only nodes with real bounds (Marionet drops empty ones),
//! and the consumer panics on an invalid update (a focus that isn't in the tree), which ended
//! the Android app once.

use super::layout_tests::{SCREENS, Screen, frame, settled};
use super::*;
use accesskit_consumer::{Node, Tree, TreeChangeHandler as ChangeHandler, common_filter};
use egui::accesskit::{self, Role};

/// The equations of the Graphing tests, as typed.
const EQUATIONS: [&str; 3] = ["x^2", "2x+1", "sin(x)"];

/// One frame with `events` (pointer taps) on `screen`.
fn frame_with(
    ctx: &Context,
    app: &mut CalculatorApp,
    screen: &Screen,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let [left, top, right, bottom] = screen.insets;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen.size)),
        safe_area_insets: Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
            left,
            right,
            top,
            bottom,
        })),
        events,
        ..Default::default()
    };
    let mut frame = eframe::Frame::_new_kittest();
    let mut output = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
    output.textures_delta.clear();
    output
}

/// The tree update of one more frame, with AccessKit on.
fn update(ctx: &Context, app: &mut CalculatorApp, screen: &Screen) -> accesskit::TreeUpdate {
    ctx.enable_accesskit();
    frame(ctx, app, screen, None)
        .platform_output
        .accesskit_update
        .expect("AccessKit is on")
}

/// The nodes a platform adapter shows: what AccessKit's filter includes, under the root.
fn shown<'a>(node: &Node<'a>, out: &mut Vec<Node<'a>>) {
    for child in node.filtered_children(common_filter) {
        out.push(child);
        shown(&child, out);
    }
}

/// The Graphing mode with `EQUATIONS` graphed, its equations or its graph in view.
fn graphing(ctx: &Context, screen: &Screen, equations: bool) -> CalculatorApp {
    let mut app = settled(ctx, Mode::Graphing, screen);
    for (i, text) in EQUATIONS.iter().enumerate() {
        if i >= app.graphing.rows.len() {
            app.graphing.add_row();
        }
        app.graphing.rows[i].text = text.to_string();
        app.graphing.submit(i, graphing_view::region_syntax());
    }
    app.graphing.show_equations = equations;
    for _ in 0..3 {
        frame(ctx, &mut app, screen, None);
    }
    app
}

/// Every node of the Graphing mode that an adapter shows has finite bounds that aren't
/// empty, and the graph is a canvas named with its equations' count that lists them.
#[test]
fn graphing_nodes_have_bounds_and_the_graph_names_its_equations() {
    for screen in &SCREENS {
        for equations in [false, true] {
            let ctx = Context::default();
            let mut app = graphing(&ctx, screen, equations);
            let tree = Tree::new(update(&ctx, &mut app, screen), true);
            let root = tree.state().root();
            let mut nodes = Vec::new();
            shown(&root, &mut nodes);
            let page = format!("{}: equations {equations}", screen.name);
            assert!(nodes.len() > 5, "{page}: only {} nodes", nodes.len());
            for node in &nodes {
                let bounds = node.bounding_box();
                let fine = bounds.is_some_and(|b| {
                    [b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite())
                        && b.width() > 0.0
                        && b.height() > 0.0
                });
                assert!(
                    fine,
                    "{page}: {:?} {:?} has the bounds {bounds:?}",
                    node.role(),
                    node.label()
                );
            }
            // The graph is on screen in both views but the narrow equations view.
            let graph = nodes.iter().find(|node| node.role() == Role::Canvas);
            if let Some(graph) = graph {
                let label = graph.label().unwrap_or_default();
                assert!(label.contains("displaying 3 equations"), "{page}: {label}");
                assert_eq!(
                    graph.value().as_deref(),
                    Some(EQUATIONS.join("\n").as_str())
                );
            } else {
                assert!(equations, "{page}: no graph node");
            }
        }
    }
}

/// The Standard mode's display and expression line have their rectangles, so that an
/// accessibility service can read the result from the tree.
#[test]
fn the_display_and_the_expression_line_have_bounds() {
    let screen = &SCREENS[2];
    let ctx = Context::default();
    let mut app = settled(&ctx, Mode::Standard, screen);
    for command in [
        Command::Digit(1),
        Command::Digit(2),
        Command::Operator(Op::Multiply),
        Command::Digit(3),
        Command::Equals,
    ] {
        app.calc.execute(command);
    }
    frame(&ctx, &mut app, screen, None);
    let update = update(&ctx, &mut app, screen);
    let tree = Tree::new(update, true);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    let text = |prefix: &str| {
        nodes
            .iter()
            .find(|n| n.role() == Role::Label && n.value().is_some_and(|v| v.starts_with(prefix)))
            .unwrap_or_else(|| panic!("no text {prefix}"))
            .bounding_box()
            .unwrap_or_else(|| panic!("{prefix} has no bounds"))
    };
    let display = text("Display is 36");
    let expression = text("Expression is 12");
    for rect in [display, expression] {
        assert!(rect.width() > 20.0 && rect.height() > 10.0, "{rect:?}");
    }
    // The expression line is at the top of the display.
    assert!(expression.y0 < display.y1, "{expression:?} {display:?}");
}

/// Marionet keeps a node's first 50 children (`MAX_CHILDREN` in its compactor) and 400 nodes.
const MAX_CHILDREN: usize = 50;
const MAX_NODES: usize = 400;

/// The tree of one more frame on `screen`, as an adapter sees it.
fn tree(ctx: &Context, app: &mut CalculatorApp, screen: &Screen) -> Tree {
    Tree::new(update(ctx, app, screen), true)
}

/// A node's name as Android shows it: its label (`content-desc`), else its value (`text`).
fn name(node: &Node) -> String {
    node.label()
        .filter(|label| !label.is_empty())
        .or_else(|| node.value())
        .unwrap_or_default()
}

/// The shown node named `name`, if any.
fn find<'a>(nodes: &[Node<'a>], name_of: &str) -> Option<Node<'a>> {
    nodes.iter().find(|node| name(node) == name_of).copied()
}

/// What Marionet and uiautomator need of every node an adapter shows on `page`: finite bounds
/// that aren't empty, a name, at most `MAX_CHILDREN` children, and at most `MAX_NODES` nodes.
fn check_nodes(page: &str, tree: &Tree) {
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    // The fewest measured: 4, the Settings page of the 780 × 360 phone where the Regional
    // format card is left out (Linux, macOS; `show_region_card`; CI run 44462040358).
    assert!(nodes.len() >= 4, "{page}: only {} nodes", nodes.len());
    assert!(nodes.len() <= MAX_NODES, "{page}: {} nodes", nodes.len());
    let root = tree.state().root();
    for node in std::iter::once(&root).chain(&nodes) {
        let children = node.filtered_children(common_filter).count();
        assert!(
            children <= MAX_CHILDREN,
            "{page}: {:?} {:?} has {children} children",
            node.role(),
            name(node)
        );
    }
    for node in &nodes {
        let bounds = node.bounding_box();
        let fine = bounds.is_some_and(|b| {
            [b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite())
                && b.width() > 0.0
                && b.height() > 0.0
        });
        assert!(
            fine,
            "{page}: {:?} {:?} has the bounds {bounds:?}",
            node.role(),
            name(node)
        );
        // egui's own scroll bars have no name; nothing taps them by one.
        let scroll_bar = node.role() == Role::ScrollBar;
        assert!(
            scroll_bar || !name(node).trim().is_empty(),
            "{page}: a {:?} node at {bounds:?} has no name",
            node.role()
        );
    }
}

/// A pointer tap at the center of the shown node named `name`.
fn tap(ctx: &Context, app: &mut CalculatorApp, screen: &Screen, name_of: &str) {
    let tree = tree(ctx, app, screen);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    let node = find(&nodes, name_of)
        .unwrap_or_else(|| panic!("{}: no node named {name_of:?}", screen.name));
    let b = node.bounding_box().unwrap();
    let at = pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
    tap_at(ctx, app, screen, at);
}

/// A pointer tap at `at`, then a frame to settle.
fn tap_at(ctx: &Context, app: &mut CalculatorApp, screen: &Screen, at: Pos2) {
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame_with(
        ctx,
        app,
        screen,
        vec![egui::Event::PointerMoved(at), press(true)],
    );
    frame_with(ctx, app, screen, vec![press(false)]);
    frame(ctx, app, screen, None);
}

/// A finger drawn across the shown node whose name starts with `prefix`, through its middle
/// from 30 % to 70 % of its width, as `input swipe` does on the phone: egui-winit reports a
/// finger as a touch and as the pointer. Returns the node's name before the drag.
fn finger_drag(
    ctx: &Context,
    app: &mut CalculatorApp,
    screen: &Screen,
    prefix: &str,
) -> Result<String, String> {
    let tree = tree(ctx, app, screen);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    let node = nodes
        .iter()
        .find(|n| name(n).starts_with(prefix))
        .ok_or_else(|| format!("no node named {prefix:?}…"))?;
    let before = name(node);
    let b = node.bounding_box().unwrap();
    let y = ((b.y0 + b.y1) / 2.0) as f32;
    let x = |t: f64| (b.x0 + (b.x1 - b.x0) * t) as f32;
    let touch = |pos, phase| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(0),
        phase,
        pos,
        force: None,
    };
    let press = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let from = pos2(x(0.3), y);
    frame_with(
        ctx,
        app,
        screen,
        vec![
            egui::Event::PointerMoved(from),
            press(from, true),
            touch(from, egui::TouchPhase::Start),
        ],
    );
    for i in 1..=8 {
        let at = pos2(x(0.3 + 0.4 * i as f64 / 8.0), y);
        let events = vec![
            egui::Event::PointerMoved(at),
            touch(at, egui::TouchPhase::Move),
        ];
        frame_with(ctx, app, screen, events);
    }
    let to = pos2(x(0.7), y);
    let end = vec![
        press(to, false),
        touch(to, egui::TouchPhase::End),
        egui::Event::PointerGone,
    ];
    frame_with(ctx, app, screen, end);
    frame(ctx, app, screen, None);
    Ok(before)
}

/// A screen reader's or an accessibility service's click (AccessKit's `Click` action, which
/// Android's `ACTION_CLICK` becomes) on the shown node named `name`, then a frame to settle.
fn click(ctx: &Context, app: &mut CalculatorApp, screen: &Screen, name_of: &str) {
    let update = update(ctx, app, screen);
    let tree = Tree::new(update.clone(), true);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    assert!(
        find(&nodes, name_of).is_some(),
        "{}: no node named {name_of:?} in {:?}",
        screen.name,
        nodes.iter().map(name).collect::<Vec<_>>()
    );
    let (id, _) = update
        .nodes
        .iter()
        .find(|(_, node)| node.label().filter(|l| !l.is_empty()).or(node.value()) == Some(name_of))
        .unwrap();
    let request = accesskit::ActionRequest {
        action: accesskit::Action::Click,
        target_tree: accesskit::TreeId::ROOT,
        target_node: *id,
        data: None,
    };
    frame_with(
        ctx,
        app,
        screen,
        vec![egui::Event::AccessKitActionRequest(request)],
    );
    frame(ctx, app, screen, None);
}

/// Every mode on every Android screen size: every node an adapter shows has bounds and a
/// name, and no node has more children than Marionet keeps.
#[test]
fn every_mode_fits_an_accessibility_service() {
    for screen in &SCREENS {
        for mode in super::layout_tests::all_modes() {
            let ctx = Context::default();
            let mut app = settled(&ctx, mode, screen);
            let page = format!("{}: {mode:?}", screen.name);
            check_nodes(&page, &tree(&ctx, &mut app, screen));
        }
        for equations in [false, true] {
            let ctx = Context::default();
            let mut app = graphing(&ctx, screen, equations);
            let page = format!("{}: Graphing, equations {equations}", screen.name);
            check_nodes(&page, &tree(&ctx, &mut app, screen));
        }
        // The navigation menu, and the Settings page it opens.
        let ctx = Context::default();
        let mut app = settled(&ctx, Mode::Standard, screen);
        tap(&ctx, &mut app, screen, "Open Navigation");
        check_nodes(
            &format!("{}: navigation", screen.name),
            &tree(&ctx, &mut app, screen),
        );
        tap(&ctx, &mut app, screen, tr("SettingsHeader.Text"));
        check_nodes(
            &format!("{}: Settings", screen.name),
            &tree(&ctx, &mut app, screen),
        );
    }
}

/// Every popup menu, opened by a tap on its button: its items are a group named as the button,
/// all of them in the tree with their bounds, and the rest of the tree still fits.
#[test]
fn open_popup_menus_list_their_items() {
    let trig = tr("trigButton.AutomationName");
    let functions = tr("funcButton.AutomationName");
    let inequalities = tr("inequalityButton.AutomationName");
    let bitwise = tr("bitwiseButton.AutomationName");
    let bit_shift = tr("bitShiftButton.AutomationName");
    let menus = [
        (Mode::Scientific, trig, 8, tr("sinButton.AutomationName")),
        (
            Mode::Scientific,
            functions,
            6,
            tr("absButton.AutomationName"),
        ),
        (Mode::Graphing, trig, 8, tr("sinButton.AutomationName")),
        (Mode::Graphing, inequalities, 5, ""),
        (Mode::Graphing, functions, 3, tr("absButton.AutomationName")),
        (Mode::Programmer, bitwise, 6, ""),
        (Mode::Programmer, bit_shift, 4, ""),
    ];
    for screen in &SCREENS {
        for (mode, menu, items, item) in menus {
            let ctx = Context::default();
            let mut app = if mode == Mode::Graphing {
                graphing(&ctx, screen, true)
            } else {
                settled(&ctx, mode, screen)
            };
            tap(&ctx, &mut app, screen, menu);
            let page = format!("{}: {mode:?} {menu}", screen.name);
            let tree = tree(&ctx, &mut app, screen);
            check_nodes(&page, &tree);
            let mut nodes = Vec::new();
            shown(&tree.state().root(), &mut nodes);
            let group = nodes
                .iter()
                .find(|node| node.role() == Role::Group && name(node) == menu)
                .unwrap_or_else(|| panic!("{page}: no group"));
            let names: Vec<String> = group
                .filtered_children(common_filter)
                .map(|n| name(&n))
                .collect();
            assert_eq!(names.len(), items, "{page}: {names:?}");
            assert!(
                item.is_empty() || names.iter().any(|n| n == item),
                "{page}: {names:?}"
            );
        }
    }
}

/// The Programmer mode's bit toggling keypad: 64 bits in four groups of 16 under the keypad's
/// group, so that no node has more than 50 children.
#[test]
fn the_bit_toggling_keypad_is_grouped_by_rows() {
    for screen in &SCREENS {
        let ctx = Context::default();
        let mut app = settled(&ctx, Mode::Programmer, screen);
        tap(&ctx, &mut app, screen, tr("bitFlip.AutomationName"));
        let page = format!("{}: bit toggling keypad", screen.name);
        let tree = tree(&ctx, &mut app, screen);
        check_nodes(&page, &tree);
        let mut nodes = Vec::new();
        shown(&tree.state().root(), &mut nodes);
        let panel = nodes
            .iter()
            .find(|n| n.role() == Role::Group && name(n) == tr("bitFlip.AutomationName"))
            .unwrap_or_else(|| panic!("{page}: no group"));
        let rows: Vec<usize> = panel
            .filtered_children(common_filter)
            .map(|row| row.filtered_children(common_filter).count())
            .collect();
        assert_eq!(rows, [16; 4], "{page}");
    }
}

/// The expression line's numbers and operators are nodes of their own under the line's node,
/// in order, with bounds inside the line, and a click on one edits it as a tap does: 12 + 7 × 3
/// is 33, 7 → 9 makes it 39, and + → − then −15 (the device scenario `token-edit`).
#[test]
fn expression_parts_are_nodes_that_a_click_edits() {
    let screen = &SCREENS[2];
    let ctx = Context::default();
    let mut app = settled(&ctx, Mode::Scientific, screen);
    for key in [
        "One",
        "Two",
        "Plus",
        "Seven",
        "Multiply by",
        "Three",
        "Equals",
    ] {
        click(&ctx, &mut app, screen, key);
    }
    assert_eq!(app.scientific.calc.display(), "33");
    let parts = |app: &mut CalculatorApp| {
        let tree = tree(&ctx, app, screen);
        let mut nodes = Vec::new();
        shown(&tree.state().root(), &mut nodes);
        let line = nodes
            .iter()
            .find(|n| n.role() == Role::Label && name(n).starts_with("Expression is"))
            .expect("the expression line");
        let line_box = line.bounding_box().unwrap();
        line.filtered_children(common_filter)
            .map(|part| {
                let b = part.bounding_box().unwrap();
                assert!(b.width() > 0.0 && b.height() > 0.0, "{b:?}");
                assert!(
                    b.x0 >= line_box.x0 - 1.0 && b.x1 <= line_box.x1 + 1.0,
                    "{b:?} outside {line_box:?}"
                );
                name(&part)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        parts(&mut app),
        [
            "Number 12",
            "Operator +",
            "Number 7",
            "Operator ×",
            "Number 3"
        ]
    );
    click(&ctx, &mut app, screen, "Number 7");
    assert!(app.scientific.calc.number_edit().is_some());
    for key in ["Backspace", "Nine", "Equals"] {
        click(&ctx, &mut app, screen, key);
    }
    assert_eq!(app.scientific.calc.display(), "39");
    click(&ctx, &mut app, screen, "Operator +");
    assert!(app.scientific.calc.selected_operator().is_some());
    click(&ctx, &mut app, screen, "Minus");
    click(&ctx, &mut app, screen, "Equals");
    assert_eq!(app.scientific.calc.display(), "-15");
}

/// Marionet's path to a part of the expression line: its node says `clickable="false"`, so it
/// taps the centre of the node's bounds (rounded to the phone's pixels) instead of clicking it.
/// A tap anywhere on the one-digit `Number 7` puts the caret after the 7, so ⌫ and 9 make it
/// 9 and the result 39 (on the Pixel the caret went before it: `97`). A longer number keeps the
/// nearest digit boundary. docs/research/editable-expression.md, "Where a tap puts the caret".
#[test]
fn a_tap_on_a_one_digit_number_puts_the_caret_after_it() {
    // The Pixel's 2.625 physical pixels a point: Marionet's integer pixels, back in points.
    let pixel = |v: f64| ((v * 2.625).floor() / 2.625) as f32;
    for screen in &SCREENS {
        for (where_, fraction) in [
            ("left", 0.1),
            ("centre", 0.5),
            ("pixel centre", -1.0),
            ("right", 0.9),
        ] {
            let ctx = Context::default();
            let mut app = settled(&ctx, Mode::Scientific, screen);
            for key in [
                "One",
                "Two",
                "Plus",
                "Seven",
                "Multiply by",
                "Three",
                "Equals",
            ] {
                click(&ctx, &mut app, screen, key);
            }
            let page = format!("{}: a tap at the {where_} of Number 7", screen.name);
            let node_box = |app: &mut CalculatorApp, name_of: &str| {
                let tree = tree(&ctx, app, screen);
                let mut nodes = Vec::new();
                shown(&tree.state().root(), &mut nodes);
                find(&nodes, name_of)
                    .unwrap_or_else(|| panic!("{page}: no {name_of:?}"))
                    .bounding_box()
                    .unwrap()
            };
            let b = node_box(&mut app, "Number 7");
            let y = ((b.y0 + b.y1) / 2.0) as f32;
            let x = if fraction < 0.0 {
                pixel((b.x0 + b.x1) / 2.0)
            } else {
                (b.x0 + (b.x1 - b.x0) * fraction) as f32
            };
            tap_at(&ctx, &mut app, screen, pos2(x, y));
            let edit = app.scientific.calc.number_edit().expect(&page);
            assert_eq!(edit.text, "7", "{page}");
            assert_eq!(edit.caret.index, 1, "{page}: the caret is before the 7");
            for key in ["Backspace", "Nine"] {
                click(&ctx, &mut app, screen, key);
            }
            assert!(
                names(&ctx, &mut app, screen).iter().any(|n| n
                    .starts_with("Expression is 12 + 9 × 3 =")
                    && n.ends_with("Editing 9")),
                "{page}: {:?}",
                names(&ctx, &mut app, screen)
            );
            click(&ctx, &mut app, screen, "Equals");
            assert_eq!(app.scientific.calc.display(), "39", "{page}");
        }
        // A longer number keeps the nearest boundary: its left edge is before the 1 of 12.
        let ctx = Context::default();
        let mut app = settled(&ctx, Mode::Scientific, screen);
        for key in ["One", "Two", "Plus", "Seven", "Equals"] {
            click(&ctx, &mut app, screen, key);
        }
        let tree = tree(&ctx, &mut app, screen);
        let mut nodes = Vec::new();
        shown(&tree.state().root(), &mut nodes);
        let b = find(&nodes, "Number 12").unwrap().bounding_box().unwrap();
        let at = pos2((b.x0 + 1.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
        tap_at(&ctx, &mut app, screen, at);
        let edit = app.scientific.calc.number_edit().unwrap();
        assert_eq!(
            (edit.text.as_str(), edit.caret.index),
            ("12", 0),
            "{}",
            screen.name
        );
        // A click on its node puts the caret at its end.
        click(&ctx, &mut app, screen, "Number 12");
        let edit = app.scientific.calc.number_edit().unwrap();
        assert_eq!(edit.caret.index, 2, "{}", screen.name);
    }
}

// ------------------------------------------------------------------ device scenarios

/// A JSON value, as far as the device scenarios (`tests/device/scenarios/*.json`) need one.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

/// Reads JSON: the scenarios' little of it, without a dependency for the tests.
struct JsonReader<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl JsonReader<'_> {
    fn parse(text: &str) -> Result<Json, String> {
        let mut reader = JsonReader {
            chars: text.chars().peekable(),
        };
        let value = reader.value()?;
        reader.space();
        match reader.chars.next() {
            None => Ok(value),
            Some(c) => Err(format!("unexpected {c:?} after the value")),
        }
    }

    fn space(&mut self) {
        while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
    }

    fn expect(&mut self, wanted: char) -> Result<(), String> {
        self.space();
        match self.chars.next() {
            Some(c) if c == wanted => Ok(()),
            other => Err(format!("expected {wanted:?}, found {other:?}")),
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.chars.peek().copied() {
            Some('{') => {
                self.chars.next();
                let mut fields = Vec::new();
                self.space();
                if self.chars.next_if_eq(&'}').is_some() {
                    return Ok(Json::Object(fields));
                }
                loop {
                    self.space();
                    let Json::Text(key) = self.value()? else {
                        return Err("an object key isn't a string".into());
                    };
                    self.expect(':')?;
                    fields.push((key, self.value()?));
                    self.space();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some('}') => return Ok(Json::Object(fields)),
                        other => {
                            return Err(format!("expected , or }} in an object, found {other:?}"));
                        }
                    }
                }
            }
            Some('[') => {
                self.chars.next();
                let mut items = Vec::new();
                self.space();
                if self.chars.next_if_eq(&']').is_some() {
                    return Ok(Json::List(items));
                }
                loop {
                    items.push(self.value()?);
                    self.space();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some(']') => return Ok(Json::List(items)),
                        other => return Err(format!("expected , or ] in a list, found {other:?}")),
                    }
                }
            }
            Some('"') => {
                self.chars.next();
                let mut text = String::new();
                loop {
                    match self.chars.next().ok_or("an unterminated string")? {
                        '"' => return Ok(Json::Text(text)),
                        '\\' => match self.chars.next().ok_or("an unterminated escape")? {
                            'n' => text.push('\n'),
                            't' => text.push('\t'),
                            'u' => {
                                let hex: String =
                                    (0..4).filter_map(|_| self.chars.next()).collect();
                                let code =
                                    u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
                                text.push(char::from_u32(code).ok_or("a surrogate escape")?);
                            }
                            c => text.push(c),
                        },
                        c => text.push(c),
                    }
                }
            }
            Some(c) if c == '-' || c.is_ascii_digit() => {
                let mut number = String::new();
                while let Some(c) = self
                    .chars
                    .next_if(|c| "+-.eE".contains(*c) || c.is_ascii_digit())
                {
                    number.push(c);
                }
                number
                    .parse()
                    .map(Json::Number)
                    .map_err(|e| format!("{number}: {e}"))
            }
            Some(_) => {
                let mut word = String::new();
                while let Some(c) = self.chars.next_if(|c| c.is_ascii_alphabetic()) {
                    word.push(c);
                }
                match word.as_str() {
                    "true" => Ok(Json::Bool(true)),
                    "false" => Ok(Json::Bool(false)),
                    "null" => Ok(Json::Null),
                    _ => Err(format!("unexpected {word:?}")),
                }
            }
            None => Err("the text ends before the value".into()),
        }
    }
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }
}

/// A displayed number or expression without its digit groups and decimal separator, so that
/// the scenarios' en-US numbers match the phone's regional format (`1,000`, `1’000`, `6,25`):
/// what `tests/device/run.ps1` and the README's agent compare too.
fn loose(text: &str) -> String {
    text.chars()
        .filter(|c| !",.'’ \u{a0}\u{202f}".contains(*c))
        .collect()
}

/// The names of the shown nodes.
fn names(ctx: &Context, app: &mut CalculatorApp, screen: &Screen) -> Vec<String> {
    let tree = tree(ctx, app, screen);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    nodes.iter().map(name).collect()
}

/// The navigation list's swipe of an `open` step whose item isn't shown: a finger drawn up from
/// the center of the lowest item shown (named `… Calculator` or `… Converter`) to the center of
/// the highest, as the device runners do. Returns whether there was a list to swipe.
fn swipe_navigation(ctx: &Context, app: &mut CalculatorApp, screen: &Screen) -> bool {
    let tree = tree(ctx, app, screen);
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    let centers: Vec<Pos2> = nodes
        .iter()
        .filter(|n| {
            let name = name(n);
            name.ends_with(" Calculator") || name.ends_with(" Converter")
        })
        .filter_map(|n| n.bounding_box())
        .map(|b| pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        .collect();
    let (Some(from), Some(to)) = (
        centers.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y)),
        centers.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)),
    ) else {
        return false;
    };
    // The phone gets a finger's drag; here the wheel scrolls the list as far, over the list
    // (egui's drag-to-scroll needs a pointer's timing that these frames don't have).
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, to.y - from.y),
        phase: egui::TouchPhase::Move,
        modifiers: Default::default(),
    };
    frame_with(
        ctx,
        app,
        screen,
        vec![egui::Event::PointerMoved(from), wheel],
    );
    for _ in 0..3 {
        frame(ctx, app, screen, None);
    }
    true
}

/// Runs one scenario on `screen` as the device runners do: by the nodes' names, with pointer
/// taps at their centers. Returns the first failed step.
fn run_scenario(scenario: &Json, screen: &Screen) -> Result<(), String> {
    let steps = match scenario.get("steps") {
        Some(Json::List(steps)) => steps,
        _ => return Err("no steps".into()),
    };
    let ctx = Context::default();
    let mut app = settled(&ctx, Mode::Standard, screen);
    // The app's edition for `edition` steps: the free Play app, or one with every colour theme
    // unlocked (CalcCraft Pro, and the open-source default build).
    let edition = if crate::channel::CHANNEL == crate::channel::Channel::PlayFree {
        "free"
    } else {
        "pro"
    };
    let mut skipping = false;
    let mut android_only = false;
    // The name of the node the last `drag` drew a finger across, before the drag.
    let mut dragged = String::new();
    for (number, step) in steps.iter().enumerate() {
        let Json::Object(fields) = step else {
            return Err(format!("step {}: not an object", number + 1));
        };
        let [(op, arg)] = fields.as_slice() else {
            return Err(format!("step {}: not one key", number + 1));
        };
        // `edition`: the steps up to the next one run only in that edition ("any": in all).
        if op == "edition" {
            let wanted = arg.text().unwrap_or_default();
            skipping = wanted != "any" && wanted != edition;
            continue;
        }
        // `platform`: the steps up to the next one need a phone ("android": the Key vibration
        // card, which the host's Settings leave out) or run everywhere ("any").
        if op == "platform" {
            android_only = arg.text() == Some("android");
            continue;
        }
        if skipping || android_only {
            continue;
        }
        let fail = |what: String| Err(format!("step {} ({op}): {what}", number + 1));
        let present = |ctx: &Context, app: &mut CalculatorApp, name: &str| {
            names(ctx, app, screen).iter().any(|n| n == name)
        };
        let tap_named = |ctx: &Context, app: &mut CalculatorApp, name: &str| {
            if present(ctx, app, name) {
                tap(ctx, app, screen, name);
                Ok(())
            } else {
                Err(format!("no node named {name:?}"))
            }
        };
        let text = arg.text().unwrap_or_default();
        let shown = names(&ctx, &mut app, screen);
        let result = match op.as_str() {
            // A fresh start (the device runners stop the app and start it again).
            "launch" => {
                app = settled(&ctx, Mode::Standard, screen);
                Ok(())
            }
            // Android-only lifecycle steps (the `lifecycle` scenario): starting the running
            // activity again must leave it as it is, in the same process. The app here has
            // no activity, so it stays as it is.
            "start_again" | "same_process" => Ok(()),
            // The `accessibility-off` scenario: on a phone these wait for accessibility to turn
            // off before they touch the app, and `alive` checks its process; here a tap is a
            // tap and the app can't end.
            "alive" => Ok(()),
            "tap_after_off" => tap_named(&ctx, &mut app, text),
            "open" => tap_named(&ctx, &mut app, "Open Navigation").and_then(|()| {
                for _ in 0..4 {
                    if present(&ctx, &mut app, text) || !swipe_navigation(&ctx, &mut app, screen) {
                        break;
                    }
                }
                tap_named(&ctx, &mut app, text)
            }),
            "tap" => tap_named(&ctx, &mut app, text),
            // A finger drawn across a node (the graph, whose name holds its window), and
            // whether that moved it: the node's name is the same, or another.
            "drag" => finger_drag(&ctx, &mut app, screen, text).map(|name| dragged = name),
            "expect_name_kept" | "expect_name_changed" => {
                let now = shown.iter().find(|n| n.starts_with(text));
                let kept = op == "expect_name_kept";
                match now {
                    None => Err(format!("no node named {text:?}…")),
                    Some(now) if (*now == dragged) == kept => Ok(()),
                    Some(now) => Err(format!("{dragged:?} became {now:?}")),
                }
            }
            // Scrolls the page up until the node shows (Settings on a low screen): the phone
            // gets a finger drawn up the middle of the screen, here the wheel scrolls as far.
            "scroll_to" => {
                let center = screen.safe_rect().center();
                for _ in 0..6 {
                    if present(&ctx, &mut app, text) {
                        break;
                    }
                    let wheel = egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, -0.35 * screen.safe_rect().height()),
                        phase: egui::TouchPhase::Move,
                        modifiers: Default::default(),
                    };
                    frame_with(
                        &ctx,
                        &mut app,
                        screen,
                        vec![egui::Event::PointerMoved(center), wheel],
                    );
                    for _ in 0..3 {
                        frame(&ctx, &mut app, screen, None);
                    }
                }
                present(&ctx, &mut app, text)
                    .then_some(())
                    .ok_or_else(|| format!("no node named {text:?} after scrolling"))
            }
            // A checked radio button or switch (uiautomator's `checked="true"`).
            "expect_checked" => {
                let tree = tree(&ctx, &mut app, screen);
                let mut nodes = Vec::new();
                self::shown(&tree.state().root(), &mut nodes);
                match find(&nodes, text) {
                    Some(node) if node.toggled() == Some(accesskit::Toggled::True) => Ok(()),
                    Some(node) => Err(format!("{text:?} is {:?}, not checked", node.toggled())),
                    None => Err(format!("no node named {text:?}")),
                }
            }
            "taps" => match arg {
                Json::List(keys) => keys
                    .iter()
                    .try_for_each(|key| tap_named(&ctx, &mut app, key.text().unwrap_or_default())),
                _ => Err("not a list".into()),
            },
            "tap_if_present" => {
                if present(&ctx, &mut app, text) {
                    tap(&ctx, &mut app, screen, text);
                }
                Ok(())
            }
            "expect" => shown
                .iter()
                .any(|n| n == text)
                .then_some(())
                .ok_or_else(|| format!("no node named {text:?}")),
            "expect_absent" => (!shown.iter().any(|n| n == text))
                .then_some(())
                .ok_or_else(|| format!("a node named {text:?}")),
            "expect_prefix" => shown
                .iter()
                .any(|n| n.starts_with(text))
                .then_some(())
                .ok_or_else(|| format!("no node named {text:?}…")),
            "expect_contains" => shown
                .iter()
                .any(|n| n.contains(text))
                .then_some(())
                .ok_or_else(|| format!("no node named …{text:?}…")),
            "display" => {
                let wanted = loose(&format!("Display is {text}"));
                shown
                    .iter()
                    .any(|n| loose(n) == wanted)
                    .then_some(())
                    .ok_or_else(|| format!("no \"Display is {text}\""))
            }
            "expression" => {
                let wanted = loose(&format!("Expression is {text}"));
                shown
                    .iter()
                    .any(|n| loose(n).starts_with(&wanted))
                    .then_some(())
                    .ok_or_else(|| format!("no \"Expression is {text}\""))
            }
            _ => Err("an unknown step".into()),
        };
        if let Err(what) = result {
            let shown = names(&ctx, &mut app, screen);
            return fail(format!("{what}; the screen has {shown:?}"));
        }
    }
    Ok(())
}

/// The device scenarios (`tests/device/scenarios/*.json`) pass on the host, on every Android
/// screen size, through the same accessibility tree the phone gets: their names and expected
/// values are right before anyone takes them to a phone.
#[test]
fn device_scenarios_pass_on_the_host() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/device/scenarios");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    assert!(files.len() >= 6, "{files:?}");
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let scenario =
            JsonReader::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        assert_eq!(
            scenario.get("name").and_then(Json::text),
            Some(stem.as_str())
        );
        for screen in &SCREENS {
            if let Err(what) = run_scenario(&scenario, screen) {
                panic!("{stem} on {}: {what}", screen.name);
            }
        }
    }
}

#[test]
fn json_reader_reads_the_scenarios_json() {
    let value = JsonReader::parse(r#" { "a": [1, -2.5e1, "x\"×", true, null], "b": {} } "#);
    assert_eq!(
        value,
        Ok(Json::Object(vec![
            (
                "a".into(),
                Json::List(vec![
                    Json::Number(1.0),
                    Json::Number(-25.0),
                    Json::Text("x\"×".into()),
                    Json::Bool(true),
                    Json::Null
                ])
            ),
            ("b".into(), Json::Object(vec![])),
        ]))
    );
    assert!(JsonReader::parse("[1, 2").is_err());
    assert!(JsonReader::parse("{} x").is_err());
    assert_eq!(loose("Display is 1,000.5"), loose("Display is 1’000,5"));
}

/// Keeps nothing of the consumer's changes.
struct NoChanges;

impl ChangeHandler for NoChanges {
    fn node_added(&mut self, _: &Node) {}
    fn node_updated(&mut self, _: &Node, _: &Node) {}
    fn focus_moved(&mut self, _: Option<&Node>, _: Option<&Node>) {}
    fn node_removed(&mut self, _: &Node) {}
}

/// The Graphing keypad's ↵ (Submit) adds a box and gives it the focus. With AccessKit on,
/// every frame's tree must name a focus that is one of its nodes: AccessKit's consumer
/// panicked on the frame of the tap ("Focused ID #812028608375119981 is not in the node
/// list": the new box's text edit, the id in the Pixel's log), which ended the Android app.
/// The new box still gets the focus, a frame later (`access::settle_focus`).
#[test]
fn submit_keeps_the_focus_in_the_tree() {
    for screen in &SCREENS {
        let ctx = Context::default();
        let mut app = settled(&ctx, Mode::Graphing, screen);
        app.graphing.show_equations = true;
        app.graphing.rows[0].text = "x^2".into();
        let mut tree = Tree::new(update(&ctx, &mut app, screen), true);
        let submit = {
            let mut nodes = Vec::new();
            shown(&tree.state().root(), &mut nodes);
            let node = nodes
                .iter()
                .find(|n| n.label().as_deref() == Some(tr("submitButton.AutomationName")))
                .unwrap_or_else(|| panic!("{}: no Submit key", screen.name));
            let b = node.bounding_box().unwrap();
            pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
        };
        let rows = app.graphing.rows.len();
        let press = |pressed| egui::Event::PointerButton {
            pos: submit,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let taps = [
            vec![egui::Event::PointerMoved(submit), press(true)],
            vec![press(false)],
            vec![],
            vec![],
        ];
        for events in taps {
            let output = frame_with(&ctx, &mut app, screen, events);
            let update = output.platform_output.accesskit_update.unwrap();
            let focus = update.focus;
            assert!(
                update.nodes.iter().any(|(id, _)| *id == focus),
                "{}: the focus {focus:?} isn't in the tree",
                screen.name
            );
            tree.update_and_process_changes(update, &mut NoChanges);
        }
        assert_eq!(
            app.graphing.rows.len(),
            rows + 1,
            "{}: no new box",
            screen.name
        );
        assert!(
            app.graphing.rows[0].equation.is_some(),
            "{}: x^2 isn't graphed",
            screen.name
        );
        let new_box = graphing_view::edit_id(app.graphing.rows[rows].id);
        assert_eq!(access::focused(&ctx), Some(new_box), "{}", screen.name);
    }
}

// ------------------------------------------------- the Android adapter's main thread (H1)
//
// Google Play rejected 1.4.6 with a crash dialog in or right after Settings. accesskit_android
// 0.7.5 answers Android's main thread through `extern "system"` functions (`inject.rs`:
// `create_accessibility_node_info`, `find_focus`, `perform_action`, `on_hover_event` and the
// posted `run_callback`): a panic there can't unwind into Java, so it aborts the process, which
// Android reports as a native crash. Our `catch_unwind` (vendor/accesskit_winit, android.rs)
// covers only the app thread's `update_if_active`. `Shadow` replays, on the host and without
// JNI, every lookup those functions make in accesskit_consumer, with the adapter's map of Java
// ids (which never forgets an id), and records each place where the adapter's `unwrap` would
// panic instead of panicking itself, so that a test can name all of them.

use accesskit_consumer::{FilterResult, NodeId as ConsumerId};
use egui::Vec2;
use std::collections::HashMap;

/// The consumer side of accesskit_android 0.7.5's `Adapter`, as the app's frames reach it.
struct Shadow {
    tree: Option<Tree>,
    /// `NodeIdMap`: Java's virtual view ids, never removed (util.rs).
    java: HashMap<ConsumerId, i32>,
    ids: HashMap<i32, ConsumerId>,
    next: i32,
    /// Every abort the replays found, with the call that hit it.
    aborts: Vec<String>,
}

/// `HOST_VIEW_ID`: the root.
const HOST: i32 = -1;

/// accesskit_android's `filters::filter`.
fn android_filter(node: &Node) -> FilterResult {
    common_filter(node)
}

/// A caught panic's message.
fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

impl Shadow {
    fn new() -> Self {
        Self {
            tree: None,
            java: HashMap::new(),
            ids: HashMap::new(),
            next: 0,
            aborts: Vec::new(),
        }
    }

    /// `NodeIdMap::get_or_create_java_id`.
    fn java_id(&mut self, node: &Node) -> i32 {
        if node.is_root() {
            return HOST;
        }
        if let Some(id) = self.java.get(&node.id()) {
            return *id;
        }
        let id = self.next;
        self.next += 1;
        self.java.insert(node.id(), id);
        self.ids.insert(id, node.id());
        id
    }

    /// The app thread's `update_if_active`. A panic here is caught by our `catch_unwind`, but it
    /// poisons the adapter's mutex, which Android's main thread may be waiting on: recorded as
    /// an abort too.
    fn update(&mut self, update: accesskit::TreeUpdate) {
        let tree = &mut self.tree;
        let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match tree {
            None => *tree = Some(Tree::new(update, true)),
            Some(tree) => tree.update_and_process_changes(update, &mut AndroidChanges),
        }));
        if let Err(panic) = applied {
            self.aborts.push(format!(
                "update_if_active panicked (the mutex is poisoned): {}",
                panic_text(&*panic)
            ));
            self.tree = None;
        }
    }

    fn record(&mut self, call: &str, abort: Option<String>) {
        if let Some(why) = abort {
            self.aborts.push(format!("{call}: {why}"));
        }
    }

    /// `create_accessibility_node_info` with `NodeWrapper::populate_node_info`.
    fn node_info(&mut self, java_id: i32) {
        let Some(tree) = self.tree.take() else {
            return;
        };
        let state = tree.state();
        let node = if java_id == HOST {
            Some(state.root())
        } else {
            self.ids.get(&java_id).and_then(|id| state.node_by_id(*id))
        };
        let mut abort = None;
        if let Some(node) = node {
            let children: Vec<_> = node.filtered_children(android_filter).collect();
            for child in &children {
                self.java_id(child);
            }
            if let Some(parent) = node.filtered_parent(&android_filter) {
                self.java_id(&parent);
            }
            let _ = (node.bounding_box(), node.label(), node.toggled());
            let _ = node.is_clickable(&android_filter) || node.is_focusable(&android_filter);
            abort = text_checks(&node);
        }
        self.tree = Some(tree);
        self.record("createAccessibilityNodeInfo", abort);
    }

    /// `find_focus(FOCUS_INPUT)`: the consumer's `focus_in_tree()` unwraps the focus's node.
    fn find_focus(&mut self) {
        let Some(tree) = self.tree.take() else {
            return;
        };
        let state = tree.state();
        let abort = if state.node_by_id(state.focus_id_in_tree()).is_some() {
            let focus = state.focus_in_tree();
            self.java_id(&focus);
            None
        } else {
            Some("focus_in_tree() unwrap: the focus isn't a node".to_string())
        };
        self.tree = Some(tree);
        self.record("findFocus", abort);
    }

    /// `on_hover_event`: a mouse's, a stylus's or a touch-exploring finger's hover, with or
    /// without a screen reader (the delegate is the view's hover listener, and the first hover
    /// even asks the app for its tree).
    fn hover(&mut self, at: Pos2) {
        let Some(tree) = self.tree.take() else {
            return;
        };
        let state = tree.state();
        let root = state.root();
        let point = root.transform().inverse() * accesskit::Point::new(at.x.into(), at.y.into());
        if let Some(node) = root.node_at_point(point, &android_filter) {
            self.java_id(&node);
        }
        self.tree = Some(tree);
    }

    /// `perform_simple_action`'s ACTION_CLICK, ACTION_FOCUS and ACTION_SCROLL_*: the request
    /// egui gets, if any. (Its `node_by_id(target).unwrap()` follows a `locate_node` that found
    /// the node, so it can't fail.)
    fn simple_action(
        &mut self,
        java_id: i32,
        android: AndroidAction,
    ) -> Option<accesskit::ActionRequest> {
        use accesskit::Action;
        let tree = self.tree.as_ref()?;
        let state = tree.state();
        let target = if java_id == HOST {
            state.root_id()
        } else {
            *self.ids.get(&java_id)?
        };
        let (target_node, target_tree) = state.locate_node(target)?;
        let node = state.node_by_id(target)?;
        let supports = |action| node.supports_action(action, &android_filter);
        let (action, data) = match android {
            AndroidAction::Click => {
                let focus_instead = node.is_focusable(&android_filter)
                    && !node.is_focused()
                    && !node.is_clickable(&android_filter);
                let action = if focus_instead {
                    Action::Focus
                } else {
                    Action::Click
                };
                (action, None)
            }
            AndroidAction::Focus => (Action::Focus, None),
            AndroidAction::ScrollForward | AndroidAction::ScrollBackward => {
                let forward = matches!(android, AndroidAction::ScrollForward);
                let action = match (
                    forward,
                    supports(Action::ScrollDown),
                    supports(Action::ScrollUp),
                ) {
                    (true, true, _) => Action::ScrollDown,
                    (true, false, _) => Action::ScrollRight,
                    (false, _, true) => Action::ScrollUp,
                    (false, _, false) => Action::ScrollLeft,
                };
                let page = accesskit::ActionData::ScrollUnit(accesskit::ScrollUnit::Page);
                (action, Some(page))
            }
        };
        Some(accesskit::ActionRequest {
            action,
            target_tree,
            target_node,
            data,
        })
    }

    /// The Java ids whose nodes are no longer in the tree.
    fn stale_ids(&self) -> Vec<i32> {
        let Some(tree) = &self.tree else {
            return Vec::new();
        };
        let mut stale: Vec<i32> = self
            .ids
            .iter()
            .filter(|(_, id)| tree.state().node_by_id(**id).is_none())
            .map(|(java, _)| *java)
            .collect();
        stale.sort_unstable();
        stale
    }

    /// One accessibility service's pass over the frame, as TalkBack or uiautomator make it:
    /// the root, every node it has named, the focus, and hovers at `points`.
    fn crawl(&mut self, points: &[Pos2]) {
        self.node_info(HOST);
        let mut known: Vec<i32> = self.ids.keys().copied().collect();
        known.sort_unstable();
        for id in known {
            self.node_info(id);
        }
        self.find_focus();
        for point in points {
            self.hover(*point);
        }
    }

    /// The aborts found. (The text actions on stale ids aren't replayed here: the patched
    /// adapter itself takes them, `stale_ids_after_a_list_closes_are_not_performed`.)
    fn other_aborts(&self) -> Vec<&String> {
        self.aborts.iter().collect()
    }
}

/// The Android actions the adapter turns into AccessKit requests.
#[derive(Clone, Copy, Debug)]
enum AndroidAction {
    Click,
    Focus,
    ScrollForward,
    ScrollBackward,
}

/// The consumer calls `NodeWrapper` makes for a node's text. `text_selection()` unwraps the
/// upgrade of its selection's ends, which must be text runs of the tree: the abort if not.
fn text_checks(node: &Node) -> Option<String> {
    if let Some(selection) = node.raw_text_selection() {
        let state = node.tree_state;
        let run = |position: accesskit::TextPosition| {
            state
                .node_by_tree_local_id(position.node, accesskit::TreeId::ROOT)
                .is_some_and(|run| run.role() == Role::TextRun)
        };
        if !run(selection.anchor) || !run(selection.focus) {
            return Some(format!(
                "text_selection() unwrap: an end of {:?} {:?}'s selection isn't a text run",
                node.role(),
                name(node)
            ));
        }
    }
    if node.supports_text_ranges() {
        let _ = node.document_range().text();
        if node.is_focused()
            && let Some(range) = node.text_selection()
        {
            let _ = (
                range.start().to_global_utf16_index(),
                range.end().to_global_utf16_index(),
            );
        }
    }
    None
}

/// `AdapterChangeHandler`: the consumer calls the app thread's `update_if_active` makes.
struct AndroidChanges;

impl ChangeHandler for AndroidChanges {
    fn node_added(&mut self, _: &Node) {}
    fn node_updated(&mut self, old: &Node, new: &Node) {
        if android_filter(new) != FilterResult::Include {
            return;
        }
        for node in [old, new] {
            let _ = node.value();
            if let Some(abort) = text_checks(node) {
                panic!("{abort}");
            }
            let _ = (node.scroll_x(), node.scroll_y(), node.numeric_value());
        }
    }
    fn focus_moved(&mut self, _: Option<&Node>, _: Option<&Node>) {}
    fn node_removed(&mut self, _: &Node) {}
}

/// A frame of the app with AccessKit on in a window of `size` points at `pixels_per_point`,
/// with `events`; its tree update.
fn frame_sized(
    ctx: &Context,
    app: &mut CalculatorApp,
    size: Vec2,
    pixels_per_point: f32,
    events: Vec<egui::Event>,
) -> accesskit::TreeUpdate {
    ctx.enable_accesskit();
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        events,
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(pixels_per_point);
    let mut frame = eframe::Frame::_new_kittest();
    let mut output = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
    output.textures_delta.clear();
    output
        .platform_output
        .accesskit_update
        .expect("AccessKit is on")
}

/// The nodes an adapter shows whose bounds aren't finite or are empty, by role and name.
fn bad_bounds(tree: &Tree) -> Vec<String> {
    let mut nodes = Vec::new();
    shown(&tree.state().root(), &mut nodes);
    nodes
        .iter()
        .filter(|node| {
            !node.bounding_box().is_some_and(|b| {
                [b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite())
                    && b.width() > 0.0
                    && b.height() > 0.0
            })
        })
        .map(|node| {
            format!(
                "{:?} {:?} {:?}",
                node.role(),
                name(node),
                node.bounding_box()
            )
        })
        .collect()
}

/// The request for `action` on the node of `update` named `name_of`, if there is one.
fn request_for(
    update: &accesskit::TreeUpdate,
    name_of: &str,
    action: accesskit::Action,
    data: Option<accesskit::ActionData>,
) -> Option<egui::Event> {
    let (id, _) = update.nodes.iter().find(|(_, node)| {
        node.label().filter(|l| !l.is_empty()).or(node.value()) == Some(name_of)
    })?;
    Some(egui::Event::AccessKitActionRequest(
        accesskit::ActionRequest {
            action,
            target_tree: accesskit::TreeId::ROOT,
            target_node: *id,
            data,
        },
    ))
}

/// The lists Settings can open. Only Expression size is chosen from in these tests: the others
/// set process-wide state (the language, the vibration style, the orientation) that the tests
/// running beside them read.
const SETTINGS_LISTS: [SettingsList; 5] = [
    SettingsList::ExpressionSize,
    SettingsList::Language,
    SettingsList::Orientation,
    SettingsList::VibrationStyle,
    SettingsList::Region,
];

fn key_event(key: egui::Key, pressed: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Default::default(),
    }
}

fn escape() -> egui::Event {
    key_event(egui::Key::Escape, true)
}

/// A Settings list's popup as its box opens it, from a box at `anchor`.
fn open_list(list: SettingsList, anchor: Rect) -> Option<SettingsPopup> {
    Some(SettingsPopup {
        list,
        anchor,
        scroll_pending: true,
        jump: None,
    })
}

/// Settings on every Android screen, with each of its drop-down lists open in turn (the Android
/// app's Screen orientation and Key vibration style lists too, opened as their boxes open them)
/// and closed with Esc. Every frame goes to one consumer tree, incrementally, as the Android
/// adapter applies it, and an accessibility service reads each frame in between: the shown
/// nodes keep finite, non-empty bounds, and nothing the adapter does would abort (but the text
/// actions on stale ids, `stale_ids_after_a_list_closes_reach_an_unwrap`).
#[test]
fn settings_lists_feed_the_android_adapter() {
    for screen in &SCREENS {
        let ctx = Context::default();
        let mut app = settled(&ctx, Mode::Standard, screen);
        app.page = Page::Settings;
        let mut shadow = Shadow::new();
        let size = screen.size;
        let points = [pos2(size.x / 2.0, size.y / 2.0), pos2(30.0, 60.0)];
        let anchor = Rect::from_min_size(pos2(60.0, size.y / 3.0), vec2(160.0, 32.0));
        for list in SETTINGS_LISTS {
            app.settings_popup = open_list(list, anchor);
            for _ in 0..3 {
                shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![]));
                shadow.crawl(&points);
            }
            let bad = bad_bounds(shadow.tree.as_ref().expect("a tree"));
            assert!(bad.is_empty(), "{}: {list:?} open: {bad:?}", screen.name);
            shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![escape()]));
            shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![]));
            shadow.crawl(&points);
            assert!(
                app.settings_popup.is_none(),
                "{}: {list:?} stays open",
                screen.name
            );
        }
        // Expression size: an entry chosen by an accessibility service's click.
        app.settings_popup = open_list(SettingsList::ExpressionSize, anchor);
        let update = frame_sized(&ctx, &mut app, size, 2.625, vec![]);
        shadow.update(update.clone());
        let large = tr(ExpressionSize::Large.label_key());
        let click = request_for(&update, large, accesskit::Action::Click, None)
            .unwrap_or_else(|| panic!("{}: no {large} entry", screen.name));
        shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![click]));
        shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![]));
        shadow.crawl(&points);
        assert_eq!(
            app.expression_size,
            ExpressionSize::Large,
            "{}",
            screen.name
        );
        let aborts = shadow.other_aborts();
        assert!(aborts.is_empty(), "{}: {aborts:?}", screen.name);
    }
}

/// The activation handler Android's first request gets: the frame's tree.
struct InitialTree(Option<accesskit::TreeUpdate>);

impl accesskit::ActivationHandler for InitialTree {
    fn request_initial_tree(&mut self) -> Option<accesskit::TreeUpdate> {
        self.0.take()
    }
}

/// The action handler: the requests the adapter would send egui.
#[derive(Default)]
struct Requests(Vec<accesskit::ActionRequest>);

impl accesskit::ActionHandler for Requests {
    fn do_action(&mut self, request: accesskit::ActionRequest) {
        self.0.push(request);
    }
}

/// Was the finding H1 of task 19119002 (accesskit_android 0.7.5, src/adapter.rs:533,
/// `set_text_selection_common`): the adapter never forgets a Java id (src/util.rs,
/// `NodeIdMap`), and a text action on an id whose node had left the tree called
/// `node_by_id(id).unwrap()` on Android's main thread, inside an `extern "system"` function:
/// the process aborted. Closing a Settings list removes its entries, whose ids a service that
/// read them keeps. The patched adapter (vendor/accesskit_android) treats a missing node as
/// "action not performed". This drives that adapter itself, which runs without a JVM: hovers
/// give the list's entries Java ids (as TalkBack's explore by touch does), the list closes,
/// and then every action Android maps goes to every id the map can hold.
#[test]
fn stale_ids_after_a_list_closes_are_not_performed() {
    use accesskit_android::{
        Adapter, PlatformAction,
        jni::{JNIEnv, objects::JObject},
    };
    // android.view.accessibility.AccessibilityNodeInfo's actions (accesskit_android's util.rs).
    const FOCUS: i32 = 1;
    const CLICK: i32 = 1 << 4;
    const ACCESSIBILITY_FOCUS: i32 = 1 << 6;
    const CLEAR_ACCESSIBILITY_FOCUS: i32 = 1 << 7;
    const NEXT_AT_MOVEMENT_GRANULARITY: i32 = 1 << 8;
    const SCROLL_FORWARD: i32 = 1 << 12;
    const SCROLL_BACKWARD: i32 = 1 << 13;
    const SET_SELECTION: i32 = 1 << 17;
    const HOVER_MOVE: i32 = 7;
    let ppp = 2.625;
    let screen = &SCREENS[2];
    let ctx = Context::default();
    let mut app = settled(&ctx, Mode::Standard, screen);
    app.page = Page::Settings;
    let anchor = Rect::from_min_size(pos2(60.0, 300.0), vec2(160.0, 32.0));
    app.settings_popup = open_list(SettingsList::ExpressionSize, anchor);
    let first = frame_sized(&ctx, &mut app, screen.size, ppp, vec![]);
    // The shadow gives the same ids in the same order (it replays `NodeIdMap`), so it can say
    // which of them go stale.
    let mut shadow = Shadow::new();
    shadow.update(first.clone());
    let mut adapter = Adapter::default();
    let mut activation = InitialTree(Some(first));
    let pixels = screen.size * ppp;
    let mut points = Vec::new();
    for y in (0..pixels.y as i32).step_by(12) {
        for x in (0..pixels.x as i32).step_by(12) {
            points.push(pos2(x as f32, y as f32));
        }
    }
    for point in &points {
        shadow.hover(*point);
        let _ = adapter.on_hover_event(&mut activation, HOVER_MOVE, point.x, point.y);
    }
    for events in [vec![escape()], vec![]] {
        let update = frame_sized(&ctx, &mut app, screen.size, ppp, events);
        shadow.update(update.clone());
        let _ = adapter.update_if_active(|| update);
    }
    assert!(app.settings_popup.is_none(), "the list stays open");
    let stale = shadow.stale_ids();
    assert!(!stale.is_empty(), "the list's entries left no ids behind");
    // SAFETY: never dereferenced. With no arguments (null), `PlatformAction::from_java` reads
    // no Bundle for these actions: SET_SELECTION becomes "collapse the selection", the
    // granularity actions nothing, the others a simple action. Only a JVM could give a real
    // environment, and the adapter's `perform_action` takes none.
    let mut env =
        unsafe { JNIEnv::from_raw(std::ptr::NonNull::dangling().as_ptr()) }.expect("not null");
    let none = JObject::null();
    let mut requests = Requests::default();
    let actions = [
        SET_SELECTION,
        NEXT_AT_MOVEMENT_GRANULARITY,
        CLICK,
        FOCUS,
        SCROLL_FORWARD,
        SCROLL_BACKWARD,
        ACCESSIBILITY_FOCUS,
        CLEAR_ACCESSIBILITY_FOCUS,
    ];
    for id in -1..=shadow.next {
        for action in actions {
            let Some(platform) = PlatformAction::from_java(&mut env, action, &none) else {
                continue;
            };
            let before = requests.0.len();
            let performed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                adapter
                    .perform_action(&mut requests, id, &platform)
                    .is_some()
            }));
            let performed = performed
                .unwrap_or_else(|_| panic!("action {action} on the Java id {id} panicked"));
            if stale.contains(&id)
                && action != ACCESSIBILITY_FOCUS
                && action != CLEAR_ACCESSIBILITY_FOCUS
            {
                // Accessibility focus is the adapter's own bookkeeping, which takes any id
                // (upstream's behavior); everything else on a stale id is not performed.
                assert!(
                    !performed,
                    "action {action} on the stale id {id} was performed"
                );
                assert_eq!(
                    requests.0.len(),
                    before,
                    "egui got a request for a stale id"
                );
            }
        }
    }
}

/// The Key vibration card (the Android app's; drawn on its own here, since the host's Settings
/// leave it out) at each style and at widths from a tablet's down to a split screen's and less:
/// every accessibility action a service can send reaches its two sliders and its Style box,
/// then arrow keys and drags far past both ends. Each frame goes to the consumer, and the
/// sliders never ask for a value outside their ends. The sliders support only Focus and Click
/// (accesskit_android 0.7.5 has no ACTION_SET_PROGRESS, and its scroll actions become
/// ScrollRight / ScrollLeft, which the sliders ignore): TalkBack can't move them, a finding,
/// not a crash.
#[test]
fn vibration_card_takes_every_accessibility_action() {
    use accesskit::{Action, ActionData, ScrollUnit};
    use vibration::{Capabilities, Style};
    let page = || Some(ActionData::ScrollUnit(ScrollUnit::Page));
    let actions: Vec<(Action, Option<ActionData>)> = vec![
        (Action::Focus, None),
        (Action::Click, None),
        (Action::Increment, None),
        (Action::Decrement, None),
        (Action::SetValue, Some(ActionData::NumericValue(1.0))),
        (Action::SetValue, Some(ActionData::NumericValue(0.0))),
        (Action::SetValue, Some(ActionData::NumericValue(-1e9))),
        (Action::SetValue, Some(ActionData::NumericValue(1e9))),
        (Action::SetValue, Some(ActionData::NumericValue(f64::NAN))),
        (
            Action::SetValue,
            Some(ActionData::NumericValue(f64::INFINITY)),
        ),
        (Action::SetValue, Some(ActionData::Value("-5".into()))),
        (Action::ScrollRight, page()),
        (Action::ScrollLeft, page()),
        (Action::ScrollDown, page()),
        (Action::ScrollUp, page()),
        (Action::ShowContextMenu, None),
        (Action::Blur, None),
    ];
    let names = [
        tr("CalcCraft.KeyVibration"),
        tr("CalcCraft.KeyVibrationDuration"),
        tr("CalcCraft.KeyVibrationStyle"),
    ];
    for width in [915.0_f32, 780.0, 412.0, 360.0, 280.0, 200.0, 120.0, 60.0] {
        for style in Style::ALL {
            let ctx = Context::default();
            ctx.enable_accesskit();
            let app = super::tests::start_in(&ctx);
            let mut shadow = Shadow::new();
            let size = vec2(width, 900.0);
            let run = |events: Vec<egui::Event>| {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    events,
                    ..Default::default()
                };
                let mut action = None;
                let mut output = ctx.run_ui(input, |ui| {
                    let painter = ui.painter().clone();
                    let rows = vibration::card_rows(style, &Capabilities::FULL, true);
                    let card_width = (width - 32.0).max(1.0);
                    let card = VibrationCard::new(&painter, app.palette, card_width, &rows, style);
                    let rect = Rect::from_min_size(pos2(16.0, 16.0), vec2(card_width, card.height));
                    action = app.draw_vibration_card(ui, &painter, rect, &card);
                });
                output.textures_delta.clear();
                (action, output.platform_output.accesskit_update.unwrap())
            };
            let check = |action: Option<SettingsAction>, what: &str| match action {
                Some(SettingsAction::SetVibration(value, _)) => assert!(
                    (vibration::MIN..=vibration::MAX).contains(&value),
                    "{width}: {style:?}: {what}: strength {value}"
                ),
                Some(SettingsAction::SetVibrationDuration(value, _)) => assert!(
                    (vibration::MIN_MS..=vibration::MAX_MS).contains(&value),
                    "{width}: {style:?}: {what}: duration {value}"
                ),
                _ => {}
            };
            let (_, mut update) = run(vec![]);
            shadow.update(update.clone());
            for name_of in names {
                for (action, data) in &actions {
                    let Some(request) = request_for(&update, name_of, *action, data.clone()) else {
                        continue;
                    };
                    let (result, next) = run(vec![request]);
                    check(result, &format!("{name_of} {action:?}"));
                    shadow.update(next);
                    let (result, next) = run(vec![]);
                    check(result, &format!("{name_of} {action:?}, the frame after"));
                    shadow.update(next.clone());
                    shadow.crawl(&[pos2(width / 2.0, 60.0)]);
                    update = next;
                }
                // Focused: the arrow keys, more often than the slider has steps to its ends.
                if let Some(focus) = request_for(&update, name_of, Action::Focus, None) {
                    run(vec![focus]);
                    for arrow in [egui::Key::ArrowLeft, egui::Key::ArrowRight] {
                        for _ in 0..3 {
                            let events = vec![key_event(arrow, true), key_event(arrow, false)];
                            let (result, next) = run(events);
                            check(result, &format!("{name_of} {arrow:?}"));
                            shadow.update(next);
                        }
                    }
                }
            }
            // Dragged far past both ends, as a finger leaves the track.
            let press = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            for y in [60.0, 96.0, 140.0, 200.0] {
                for to in [-500.0, width + 500.0] {
                    let from = pos2(width / 2.0, y);
                    let to = pos2(to, y);
                    for events in [
                        vec![egui::Event::PointerMoved(from), press(from, true)],
                        vec![egui::Event::PointerMoved(to)],
                        vec![press(to, false)],
                    ] {
                        let (result, next) = run(events);
                        check(result, "drag");
                        shadow.update(next);
                    }
                }
            }
            let aborts = shadow.other_aborts();
            assert!(aborts.is_empty(), "{width}: {style:?}: {aborts:?}");
        }
    }
}

/// The Graphing mode's boxes are the nodes with text runs and a selection, the ones the text
/// actions reach. Typing into one with AccessKit on: every update's selection ends are text
/// runs (`text_selection()` unwraps them), and the shadow adapter finds nothing that would
/// abort.
#[test]
fn graphing_boxes_keep_their_text_selection_in_the_tree() {
    for screen in &SCREENS {
        let ctx = Context::default();
        let mut app = graphing(&ctx, screen, true);
        let mut shadow = Shadow::new();
        let size = screen.size;
        let edit = graphing_view::edit_id(app.graphing.rows[0].id);
        ctx.memory_mut(|m| m.request_focus(edit));
        let events = [
            egui::Event::Text("+1".into()),
            egui::Event::Text("x".into()),
            key_event(egui::Key::Backspace, true),
            key_event(egui::Key::ArrowLeft, true),
            key_event(egui::Key::Home, true),
        ];
        for event in events {
            shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![event]));
            shadow.crawl(&[pos2(size.x / 2.0, size.y / 2.0)]);
        }
        for _ in 0..2 {
            shadow.update(frame_sized(&ctx, &mut app, size, 2.625, vec![]));
            shadow.crawl(&[]);
        }
        let aborts = shadow.other_aborts();
        assert!(aborts.is_empty(), "{}: {aborts:?}", screen.name);
    }
}

/// Window sizes that Android's split screen, pop-up view and freeform windows give (down to
/// 200 × 200 points, and long strips both ways), at a phone's and a large display size's pixels
/// per point and with egui zoomed (a large font scale): Settings with each list open, the
/// navigation menu over every mode, and every mode draw without a panic, and the Android
/// adapter takes and crawls every frame.
#[test]
fn small_windows_and_large_scales_do_not_panic() {
    // Each size at one scale, so that every scale meets small and narrow windows.
    let cases = [
        (vec2(200.0, 200.0), 2.625, 1.0),
        (vec2(240.0, 320.0), 4.0, 1.0),
        (vec2(320.0, 240.0), 2.625, 2.0),
        (vec2(200.0, 900.0), 4.0, 2.0),
        (vec2(900.0, 200.0), 2.625, 1.0),
        (vec2(120.0, 700.0), 2.625, 2.0),
        (vec2(700.0, 120.0), 4.0, 1.0),
        (vec2(360.0, 300.0), 1.0, 3.0),
    ];
    let mut failures = Vec::new();
    for (size, ppp, zoom) in cases {
        {
            let pages = super::layout_tests::all_modes()
                .into_iter()
                .map(Some)
                .chain([None]);
            for mode in pages {
                let result = std::panic::catch_unwind(|| {
                    let ctx = Context::default();
                    ctx.set_zoom_factor(zoom);
                    let mut app = super::tests::start_in(&ctx);
                    let mut shadow = Shadow::new();
                    let mut step = |app: &mut CalculatorApp, events| {
                        shadow.update(frame_sized(&ctx, app, size, ppp, events));
                        shadow.crawl(&[pos2(size.x / 2.0, size.y / 2.0)]);
                    };
                    match mode {
                        Some(mode) => {
                            app.set_mode(mode);
                            for _ in 0..3 {
                                step(&mut app, vec![]);
                            }
                            // The navigation menu over the mode.
                            app.flyout = Flyout::Navigation;
                            for _ in 0..2 {
                                step(&mut app, vec![]);
                            }
                        }
                        None => {
                            app.page = Page::Settings;
                            for _ in 0..2 {
                                step(&mut app, vec![]);
                            }
                            let anchor =
                                Rect::from_min_size(pos2(10.0, size.y / 2.0), vec2(160.0, 32.0));
                            for list in SETTINGS_LISTS {
                                app.settings_popup = open_list(list, anchor);
                                step(&mut app, vec![]);
                                step(&mut app, vec![escape()]);
                            }
                        }
                    }
                    shadow
                        .other_aborts()
                        .into_iter()
                        .cloned()
                        .collect::<Vec<_>>()
                });
                let page = format!("{size:?} ppp {ppp} zoom {zoom}: {mode:?}");
                match result {
                    Ok(aborts) if aborts.is_empty() => {}
                    Ok(aborts) => failures.push(format!("{page}: {aborts:?}")),
                    Err(panic) => {
                        failures.push(format!("{page}: panicked: {}", panic_text(&*panic)))
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The bounds half of the small windows: every node an adapter shows in them has finite,
/// non-empty bounds, in Settings and every mode.
///
/// FINDING (not a crash): in a window 200 points high or lower (split screen on a phone in
/// landscape), the Scientific and Programmer modes' display label ("Display is 0") gets a
/// zero-height rectangle, so services that drop empty nodes (Marionet, uiautomator) lose the
/// result. Ignored until the layout gives the display a height there.
#[test]
#[ignore = "finding: the display label has empty bounds in windows 200 points high or lower"]
fn small_windows_keep_finite_nonempty_bounds() {
    let sizes = [
        vec2(200.0, 200.0),
        vec2(320.0, 240.0),
        vec2(200.0, 900.0),
        vec2(900.0, 200.0),
        vec2(120.0, 700.0),
        vec2(700.0, 120.0),
    ];
    let mut failures = Vec::new();
    for size in sizes {
        let pages = super::layout_tests::all_modes()
            .into_iter()
            .map(Some)
            .chain([None]);
        for mode in pages {
            let ctx = Context::default();
            let mut app = super::tests::start_in(&ctx);
            match mode {
                Some(mode) => app.set_mode(mode),
                None => app.page = Page::Settings,
            }
            for _ in 0..3 {
                frame_sized(&ctx, &mut app, size, 2.625, vec![]);
            }
            let tree = Tree::new(frame_sized(&ctx, &mut app, size, 2.625, vec![]), true);
            let bad = bad_bounds(&tree);
            if !bad.is_empty() {
                failures.push(format!("{size:?} {mode:?}: {bad:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The UI's monkey (`crate::monkey`'s generator): random taps, drags, keys, accessibility
/// actions on the nodes a service has seen, hovers, window resizes (split screen, pop-up view,
/// rotation) and pixel densities, over the Standard mode, the navigation menu and Settings
/// with its lists. Every frame goes to the Android adapter's consumer and is crawled: nothing
/// panics, and the adapter finds nothing that would abort but the stale text-action ids.
/// Settings' lists other than Expression size are closed with Esc instead of chosen from (see
/// `SETTINGS_LISTS`). `CALCCRAFT_FUZZ_CASES` sets the number of seeds.
#[test]
fn ui_monkey_settings_menu_and_standard() {
    use crate::monkey::{Rng, fuzz_cases};
    let sizes = [
        vec2(412.0, 915.0),
        vec2(915.0, 412.0),
        vec2(360.0, 400.0),
        vec2(412.0, 300.0),
        vec2(200.0, 200.0),
        vec2(800.0, 1280.0),
        vec2(250.0, 700.0),
    ];
    let keys = [
        egui::Key::Escape,
        egui::Key::Tab,
        egui::Key::Enter,
        egui::Key::Space,
        egui::Key::ArrowLeft,
        egui::Key::ArrowRight,
        egui::Key::ArrowUp,
        egui::Key::ArrowDown,
        egui::Key::Num1,
        egui::Key::Backspace,
    ];
    let actions = [
        AndroidAction::Click,
        AndroidAction::Click,
        AndroidAction::Focus,
        AndroidAction::ScrollForward,
        AndroidAction::ScrollBackward,
    ];
    for seed in 1..=fuzz_cases(3) as u64 {
        let mut rng = Rng::new(0x5E77_1465 ^ seed);
        let ctx = Context::default();
        let mut app = super::tests::start_in(&ctx);
        let mut shadow = Shadow::new();
        let mut size = sizes[0];
        let mut ppp = 2.625;
        let mut log: Vec<String> = Vec::new();
        let random_point = |rng: &mut Rng, size: Vec2| {
            pos2(
                rng.below(size.x as usize) as f32,
                rng.below(size.y as usize) as f32,
            )
        };
        for step in 0..250 {
            // Process-wide choices stay as they are: a list that sets one closes with Esc.
            let guarded = app
                .settings_popup
                .is_some_and(|popup| popup.list != SettingsList::ExpressionSize);
            let mut events = Vec::new();
            let what = rng.below(100);
            if guarded {
                events.push(escape());
                log.push("Esc".into());
            } else if what < 8 {
                size = *rng.pick(&sizes);
                ppp = *rng.pick(&[1.0, 2.625, 3.5, 4.0]);
                log.push(format!("resize {size:?} ppp {ppp}"));
            } else if what < 14 {
                app.page = Page::Settings;
                log.push("Settings".into());
            } else if what < 20 {
                app.flyout = Flyout::Navigation;
                log.push("menu".into());
            } else if what < 25 {
                let list = *rng.pick(&SETTINGS_LISTS);
                if app.page == Page::Settings {
                    let anchor = Rect::from_min_size(pos2(40.0, size.y / 2.0), vec2(160.0, 32.0));
                    app.settings_popup = open_list(list, anchor);
                    log.push(format!("open {list:?}"));
                }
            } else if what < 55 {
                let at = random_point(&mut rng, size);
                let to = random_point(&mut rng, size);
                let press = |pos, pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                if rng.chance(70) {
                    events.extend([
                        egui::Event::PointerMoved(at),
                        press(at, true),
                        press(at, false),
                    ]);
                    log.push(format!("tap {at:?}"));
                } else {
                    events.extend([
                        egui::Event::PointerMoved(at),
                        press(at, true),
                        egui::Event::PointerMoved(to),
                        press(to, false),
                    ]);
                    log.push(format!("drag {at:?} {to:?}"));
                }
            } else if what < 70 {
                let key = *rng.pick(&keys);
                events.extend([key_event(key, true), key_event(key, false)]);
                log.push(format!("key {key:?}"));
            } else {
                let mut ids: Vec<i32> = shadow.ids.keys().copied().collect();
                ids.sort_unstable();
                if !ids.is_empty() {
                    let id = *rng.pick(&ids);
                    let action = *rng.pick(&actions);
                    if let Some(request) = shadow.simple_action(id, action) {
                        log.push(format!("{action:?} on {id}"));
                        events.push(egui::Event::AccessKitActionRequest(request));
                    }
                }
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                frame_sized(&ctx, &mut app, size, ppp, events)
            }));
            let update = result.unwrap_or_else(|panic| {
                panic!(
                    "seed {seed}, step {step}: the app panicked ({}) after {log:?}",
                    panic_text(&*panic)
                )
            });
            shadow.update(update);
            let point = random_point(&mut rng, size);
            shadow.crawl(&[point]);
            let aborts = shadow.other_aborts();
            assert!(
                aborts.is_empty(),
                "seed {seed}, step {step}: {aborts:?} after {log:?}"
            );
        }
    }
}
