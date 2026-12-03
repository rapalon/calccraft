//! The copy of accesskit_winit in `vendor/` (android/README.md, "Accessibility") must be the
//! one Cargo builds. When eframe moves to a newer accesskit_winit, Cargo only warns that the
//! `[patch.crates-io]` entry is unused and builds the release instead, and the Android app
//! would silently lose its accessibility tree: the copy has to be re-applied to the new
//! release first. These tests make that a failure.

use accesskit::{Affine, Node, NodeId, Rect, Role, Tree, TreeId, TreeUpdate};

// The Android adapter's root bounds, which build only for Android in the crate itself.
#[path = "../vendor/accesskit_winit/src/platform_impl/root_bounds.rs"]
mod root_bounds;

// The Android adapter's focus guard, likewise.
#[path = "../vendor/accesskit_winit/src/platform_impl/focus_guard.rs"]
mod focus_guard;

// The patched accesskit_android's panic guard (std only), which its JNI entry points use.
#[path = "../vendor/accesskit_android/src/guard.rs"]
mod guard;

const LOCK: &str = include_str!("../Cargo.lock");
const MANIFEST: &str = include_str!("../vendor/accesskit_winit/Cargo.toml");
const ANDROID: &str = include_str!("../vendor/accesskit_winit/src/platform_impl/android.rs");
const ADAPTER_MANIFEST: &str = include_str!("../vendor/accesskit_android/Cargo.toml");
const INJECT: &str = include_str!("../vendor/accesskit_android/src/inject.rs");
const EVENT: &str = include_str!("../vendor/accesskit_android/src/event.rs");
const ADAPTER: &str = include_str!("../vendor/accesskit_android/src/adapter.rs");

/// The `[[package]]` entry of `name` in the lockfile `lock`. Lines are trimmed: a Windows
/// checkout may have turned the line ends into CRLF.
fn locked_package<'a>(lock: &'a str, name: &str) -> &'a str {
    let header = format!("name = \"{name}\"");
    lock.split("[[package]]")
        .find(|entry| {
            entry.lines().map(str::trim).find(|line| !line.is_empty()) == Some(header.as_str())
        })
        .unwrap_or_else(|| panic!("Cargo.lock has no package {name}"))
}

/// The value of the first `version = "…"` line in `text`.
fn version(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("a version line")
}

#[test]
fn vendored_accesskit_winit_matches_the_lockfile() {
    let locked = locked_package(LOCK, "accesskit_winit");
    // A crate taken from `[patch]` has no `source`; one from crates.io has
    // `source = "registry+…"`, and then the copy in vendor/ isn't what is built.
    assert!(
        !locked.contains("source = "),
        "Cargo builds accesskit_winit from crates.io, not from vendor/accesskit_winit: \
         re-apply the copy to the version egui-winit asks for\n{locked}"
    );
    assert_eq!(version(locked), version(MANIFEST));
}

#[test]
fn lockfile_with_crlf_line_ends_is_read_too() {
    // CI's Windows checkout converts the line ends (core.autocrlf).
    let crlf = LOCK.replace('\n', "\r\n");
    let locked = locked_package(&crlf, "accesskit_winit");
    assert_eq!(version(locked), version(MANIFEST));
    // A crates.io entry, for the shape of a `source` line.
    assert!(locked_package(&crlf, "accesskit").contains("source = \"registry+"));
}

#[test]
fn vendored_accesskit_android_matches_the_lockfile() {
    // The patched adapter (docs/play-rejection-1.4.6.md) must be what Cargo builds: when
    // accesskit_winit moves to a newer accesskit_android, the patch goes unused and the crash
    // that Google Play rejected 1.4.5 and 1.4.6 for comes back.
    let locked = locked_package(LOCK, "accesskit_android");
    assert!(
        !locked.contains("source = "),
        "Cargo builds accesskit_android from crates.io, not from vendor/accesskit_android: \
         re-apply the copy to the version accesskit_winit asks for\n{locked}"
    );
    assert_eq!(version(locked), version(ADAPTER_MANIFEST));
}

#[test]
fn vendored_accesskit_android_names_its_changes() {
    let upstream = format!("accesskit_android {}", version(ADAPTER_MANIFEST));
    for (file, text) in [
        ("inject.rs", INJECT),
        ("event.rs", EVENT),
        ("adapter.rs", ADAPTER),
    ] {
        assert!(
            text.contains(&upstream) && text.contains("Changed by Rapalon Labs"),
            "{file}'s header must name the release it was changed from ({upstream})"
        );
    }
    // Events wait for accessibility to be on, and a JNI error doesn't panic.
    assert!(EVENT.contains("\"isEnabled\""));
    assert!(
        !EVENT.contains(".unwrap()"),
        "event.rs unwraps a JNI result"
    );
    // Every entry point Java calls is guarded.
    for entry in [
        "fn run_callback",
        "fn create_accessibility_node_info",
        "fn find_focus",
        "fn perform_action",
        "fn on_hover_event",
    ] {
        let body = INJECT
            .split(&format!("extern \"system\" {entry}"))
            .nth(1)
            .unwrap_or_else(|| panic!("inject.rs has no {entry}"));
        let body = body.split("\nextern \"system\"").next().unwrap();
        let body = body.split("\nfn ").next().unwrap();
        assert!(body.contains("guarded_jni("), "{entry} isn't guarded");
    }
    assert_eq!(
        INJECT.matches("extern \"system\" fn").count(),
        5,
        "a new JNI entry point needs guarded_jni"
    );
    // No lock that a panic poisoned turns into another panic.
    assert!(!INJECT.contains(".lock().unwrap()"));
    assert!(!INJECT.contains(".lock()\n"));
    // No stale id reaches an unwrap.
    assert!(!ADAPTER.contains("tree_state.node_by_id(id).unwrap()"));
    assert!(!ADAPTER.contains("tree_state.node_by_id(target).unwrap()"));
    // The winit adapter creates it inside catch_unwind.
    assert!(ANDROID.contains("creating the adapter panicked"));
}

#[test]
fn a_guarded_panic_gives_the_neutral_answer_and_logs_once() {
    use std::sync::atomic::AtomicBool;
    let flag = AtomicBool::new(false);
    let answer = guard::guarded("findFocus", &flag, || -1, || panic!("a stale id"));
    assert_eq!(answer, -1);
    assert!(
        !guard::first_failure(&flag),
        "the first panic used up the one log line"
    );
    // A second panic gives the neutral answer again; a body that returns is untouched.
    assert!(!guard::guarded(
        "performAction",
        &flag,
        || false,
        || panic!("again")
    ));
    assert_eq!(guard::guarded("findFocus", &flag, || -1, || 7), 7);
}

#[test]
fn first_failure_is_true_once() {
    use std::sync::atomic::AtomicBool;
    let flag = AtomicBool::new(false);
    assert!(guard::first_failure(&flag));
    assert!(!guard::first_failure(&flag));
    assert!(!guard::first_failure(&flag));
}

#[test]
fn a_poisoned_lock_is_taken_all_the_same() {
    use std::sync::Mutex;
    let mutex = Mutex::new(vec![1]);
    let poisoned = std::panic::catch_unwind(|| {
        let mut values = mutex.lock().unwrap();
        values.push(2);
        panic!("an update panicked halfway");
    });
    assert!(poisoned.is_err());
    assert!(mutex.is_poisoned());
    // Upstream's `lock().unwrap()` panics here; the guard's `lock` goes on with the data.
    assert!(std::panic::catch_unwind(|| mutex.lock().unwrap().len()).is_err());
    assert_eq!(*guard::lock(&mutex), vec![1, 2]);
}

#[test]
fn vendored_android_adapter_names_its_upstream_version() {
    let upstream = format!("accesskit_winit {}", version(MANIFEST));
    assert!(
        ANDROID.contains(&upstream),
        "android.rs's header must name the release it was changed from ({upstream})"
    );
    // The two changes the header promises.
    assert!(ANDROID.contains("android/R$id"), "hooks the content view");
    assert!(
        ANDROID.contains("const FIRST_SDK: i32 = 26;"),
        "skips Android before 8.0"
    );
    assert!(
        ANDROID.contains("fill_root_bounds(&mut update"),
        "fills the root's bounds"
    );
    assert!(
        ANDROID.contains("the accessibility delegate goes on"),
        "logs the view the delegate goes on"
    );
    assert!(
        ANDROID.contains("guard.check(&mut update)"),
        "checks every update's focus"
    );
    assert!(
        ANDROID.contains("catch_unwind"),
        "turns the adapter off on a panic"
    );
}

/// A full update like egui's: the root window (1) with the keys `keys`, focus on `focus`.
fn full_update(keys: &[u64], focus: u64) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    for key in keys {
        root.push_child(NodeId(*key));
    }
    let mut nodes = vec![(NodeId(1), root)];
    nodes.extend(
        keys.iter()
            .map(|key| (NodeId(*key), Node::new(Role::Button))),
    );
    TreeUpdate {
        nodes,
        tree: Some(Tree::new(NodeId(1))),
        tree_id: TreeId::ROOT,
        focus: NodeId(focus),
    }
}

/// Whether accesskit_consumer takes `update` after `first` without panicking.
fn consumer_takes(first: TreeUpdate, update: TreeUpdate) -> bool {
    std::panic::catch_unwind(move || {
        let mut tree = accesskit_consumer::Tree::new(first, true);
        tree.update_and_process_changes(update, &mut NoChanges);
    })
    .is_ok()
}

struct NoChanges;

impl accesskit_consumer::TreeChangeHandler for NoChanges {
    fn node_added(&mut self, _: &accesskit_consumer::Node) {}
    fn node_updated(&mut self, _: &accesskit_consumer::Node, _: &accesskit_consumer::Node) {}
    fn focus_moved(
        &mut self,
        _: Option<&accesskit_consumer::Node>,
        _: Option<&accesskit_consumer::Node>,
    ) {
    }
    fn node_removed(&mut self, _: &accesskit_consumer::Node) {}
}

#[test]
fn a_focus_missing_from_the_update_goes_to_the_root() {
    // The Graphing keypad's Submit: egui named the new equation box (9) as the focus in the
    // frame before it drew it. accesskit_consumer panics on that ("Focused ID … is not in the
    // node list"), which ended the Android app.
    let first = full_update(&[2, 3], 2);
    let missing = full_update(&[2, 3], 9);
    assert!(!consumer_takes(
        full_update(&[2, 3], 2),
        full_update(&[2, 3], 9)
    ));
    // Through the guard the root has the focus, and the consumer takes the update.
    let mut guard = focus_guard::FocusGuard::default();
    let mut checked_first = first;
    assert_eq!(guard.check(&mut checked_first), None);
    let mut checked = missing;
    assert_eq!(guard.check(&mut checked), Some(NodeId(9)));
    assert_eq!(checked.focus, NodeId(1));
    assert!(consumer_takes(checked_first, checked));
    // The next frame draws the box and focuses it: that's kept.
    let mut next = full_update(&[2, 3, 9], 9);
    assert_eq!(guard.check(&mut next), None);
    assert_eq!(next.focus, NodeId(9));
}

#[test]
fn a_focus_kept_in_the_tree_is_left_alone() {
    let mut guard = focus_guard::FocusGuard::default();
    let mut first = full_update(&[2, 3], 1);
    guard.check(&mut first);
    // An update with only the root's changes: the focused key (3) is still in the tree.
    let mut root = Node::new(Role::Window);
    root.push_child(NodeId(2));
    root.push_child(NodeId(3));
    root.set_label("changed");
    let mut partial = TreeUpdate {
        nodes: vec![(NodeId(1), root)],
        tree: None,
        tree_id: TreeId::ROOT,
        focus: NodeId(3),
    };
    assert_eq!(guard.check(&mut partial), None);
    assert_eq!(partial.focus, NodeId(3));
    // A key that the update removes from the tree can't keep the focus.
    let mut root = Node::new(Role::Window);
    root.push_child(NodeId(2));
    let mut removing = TreeUpdate {
        nodes: vec![(NodeId(1), root)],
        tree: None,
        tree_id: TreeId::ROOT,
        focus: NodeId(3),
    };
    assert_eq!(guard.check(&mut removing), Some(NodeId(3)));
    assert_eq!(removing.focus, NodeId(1));
}

/// An update like egui's: a root window scaled by `pixels_per_point`, with a key in points.
fn egui_update(pixels_per_point: f64) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_transform(Affine::scale(pixels_per_point));
    root.push_child(NodeId(2));
    let mut key = Node::new(Role::Button);
    key.set_bounds(Rect {
        x0: 10.0,
        y0: 20.0,
        x1: 50.0,
        y1: 60.0,
    });
    TreeUpdate {
        nodes: vec![(NodeId(1), root), (NodeId(2), key)],
        tree: Some(Tree::new(NodeId(1))),
        tree_id: TreeId::ROOT,
        focus: NodeId(1),
    }
}

fn bounds(update: &TreeUpdate, id: u64) -> Option<Rect> {
    let (_, node) = update.nodes.iter().find(|(node, _)| *node == NodeId(id))?;
    node.bounds()
}

#[test]
fn the_root_gets_the_window_in_points() {
    // A Pixel 7 Pro: 1440 × 3120 pixels at 3.5 pixels per point.
    let mut update = egui_update(3.5);
    root_bounds::fill_root_bounds(&mut update, 1440.0, 3120.0);
    let root = bounds(&update, 1).expect("the root has bounds");
    assert_eq!((root.x0, root.y0), (0.0, 0.0));
    assert!((root.x1 - 1440.0 / 3.5).abs() < 1e-9);
    assert!((root.y1 - 3120.0 / 3.5).abs() < 1e-9);
    // On the screen (through the root's transform) it's the whole window.
    let (_, node) = &update.nodes[0];
    let screen = node.transform().unwrap().transform_rect_bbox(root);
    assert!((screen.x1 - 1440.0).abs() < 1e-9 && (screen.y1 - 3120.0).abs() < 1e-9);
    // The other nodes keep theirs.
    assert_eq!(bounds(&update, 2).unwrap().x1, 50.0);
}

#[test]
fn root_bounds_given_are_kept() {
    let mut update = egui_update(2.0);
    let given = Rect {
        x0: 1.0,
        y0: 2.0,
        x1: 3.0,
        y1: 4.0,
    };
    update.nodes[0].1.set_bounds(given);
    root_bounds::fill_root_bounds(&mut update, 1000.0, 2000.0);
    assert_eq!(bounds(&update, 1), Some(given));
}

#[test]
fn no_tree_or_no_window_changes_nothing() {
    // An update without `tree` doesn't name the root.
    let mut update = egui_update(2.0);
    update.tree = None;
    root_bounds::fill_root_bounds(&mut update, 1000.0, 2000.0);
    assert_eq!(bounds(&update, 1), None);
    // A window that has no size yet.
    let mut update = egui_update(2.0);
    root_bounds::fill_root_bounds(&mut update, 0.0, 2000.0);
    assert_eq!(bounds(&update, 1), None);
}
