// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B234 (2026-12-27): backs queue Q3142 createIconWrapper —
// original src/zen/welcome/ZenWelcome.mjs:135. Ground truth: probe
// b234_probe.js 14/14 (pins P1.1-P1.7). The sibling (Q3144
// unpinInstalledAddon) is covered by
// zen_welcome_unpin_installed_addon_tests.rs. Complexity 15 <= 20 —
// the floor-7 test set (the GOAL §3 rule); the 7 P1 pins fold 1:1.
// Descriptor inspection: the OptionNode tree (the B414 form); no
// panics — exhaustive matches + get() only (the lib discipline
// extends to the test helpers).
use rewritten_rust::zen::welcome::{create_icon_wrapper, OptionNode};

// VERBATIM witness literals (:137/:139/:141/:142 — pinned so they
// never drift; probe P1.5).
const WRAPPER_CLASS: &str = "engine-icon-wrapper";
const BACKDROP_CLASS: &str = "engine-icon-backdrop";
const ICON_CLASS: &str = "engine-icon";
const SIZE: &str = "40";

/// The (name, value) attrs of an Element node (exhaustive — no panic).
fn attrs(node: &OptionNode) -> Vec<(String, String)> {
    match node {
        OptionNode::Element { attrs, .. } => attrs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
        OptionNode::Extra(_) | OptionNode::Text(_) => Vec::new(),
    }
}

/// The children count of an Element node (exhaustive — no panic).
fn children_len(node: &OptionNode) -> usize {
    match node {
        OptionNode::Element { children, .. } => children.len(),
        _ => 0,
    }
}

/// The i-th child (get-based — no panic).
fn child(node: &OptionNode, i: usize) -> Option<&OptionNode> {
    match node {
        OptionNode::Element { children, .. } => children.get(i),
        _ => None,
    }
}

// P1.1: url null -> NO src on either child; wrapper attrs EXACTLY the
// class pair; children count 2 (:136-147 shape).
#[test]
fn t1_url_null_no_src() {
    let w = create_icon_wrapper(None);
    assert_eq!(
        attrs(&w),
        vec![("class".to_string(), WRAPPER_CLASS.to_string())]
    );
    assert_eq!(children_len(&w), 2, "children count");
    let backdrop = child(&w, 0).expect("child 0");
    let icon = child(&w, 1).expect("child 1");
    assert!(
        !attrs(backdrop).iter().any(|(k, _)| k == "src"),
        "backdrop src"
    );
    assert!(!attrs(icon).iter().any(|(k, _)| k == "src"), "icon src");
}

// P1.2: url "" -> FALSY (the JS string truthiness — the B344 FC6
// family): NO src on either child.
#[test]
fn t2_url_empty_falsy() {
    let w = create_icon_wrapper(Some(""));
    let backdrop = child(&w, 0).expect("child 0");
    let icon = child(&w, 1).expect("child 1");
    assert!(
        !attrs(backdrop).iter().any(|(k, _)| k == "src"),
        "backdrop src"
    );
    assert!(!attrs(icon).iter().any(|(k, _)| k == "src"), "icon src");
}

// P1.3: url truthy -> src LAST on each img (:144 icon first, :145
// backdrop); the full attr lists with the values.
#[test]
fn t3_url_truthy_src_last() {
    let w = create_icon_wrapper(Some("engine.png"));
    let backdrop = child(&w, 0).expect("child 0");
    let icon = child(&w, 1).expect("child 1");
    assert_eq!(
        attrs(icon),
        vec![
            ("class".to_string(), ICON_CLASS.to_string()),
            ("height".to_string(), SIZE.to_string()),
            ("width".to_string(), SIZE.to_string()),
            ("src".to_string(), "engine.png".to_string()),
        ],
        "icon attrs"
    );
    assert_eq!(
        attrs(backdrop),
        vec![
            ("class".to_string(), BACKDROP_CLASS.to_string()),
            ("src".to_string(), "engine.png".to_string()),
        ],
        "backdrop attrs"
    );
}

// P1.4: the CHAINED assignment :142 — icon.height = icon.width = 40:
// the inner (height) lands BEFORE the outer (width) in attr order.
#[test]
fn t4_chained_height_before_width() {
    let w = create_icon_wrapper(None);
    let icon = child(&w, 1).expect("child 1");
    let names: Vec<String> = attrs(icon).into_iter().map(|(k, _)| k).collect();
    assert_eq!(names, vec!["class", "height", "width"], "attr order");
}

// P1.5: the literals ride VERBATIM (size 40 + the three class names).
#[test]
fn t5_literals_verbatim() {
    assert_eq!(SIZE, "40");
    assert_eq!(WRAPPER_CLASS, "engine-icon-wrapper");
    assert_eq!(BACKDROP_CLASS, "engine-icon-backdrop");
    assert_eq!(ICON_CLASS, "engine-icon");
}

// P1.6: the APPEND order :147 — append(iconBackdrop, icon): backdrop
// is children[0], icon is children[1] (z-order: backdrop BEHIND).
#[test]
fn t6_append_order_backdrop_first() {
    let w = create_icon_wrapper(None);
    let backdrop = child(&w, 0).expect("child 0");
    let icon = child(&w, 1).expect("child 1");
    assert_eq!(
        attrs(backdrop)[0],
        ("class".to_string(), BACKDROP_CLASS.to_string())
    );
    assert_eq!(
        attrs(icon)[0],
        ("class".to_string(), ICON_CLASS.to_string())
    );
}

// P1.7: PURE — two identical runs equal (the descriptor carries no
// ambient state).
#[test]
fn t7_pure() {
    assert_eq!(
        create_icon_wrapper(Some("x.png")),
        create_icon_wrapper(Some("x.png")),
        "PURE truthy"
    );
    assert_eq!(
        create_icon_wrapper(None),
        create_icon_wrapper(None),
        "PURE null"
    );
}
