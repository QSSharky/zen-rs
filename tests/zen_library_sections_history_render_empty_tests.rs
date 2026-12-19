// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderEmpty()` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:745-756
// (Q1625 — size 12): the div.zen-library-empty placeholder with the
// showingClosed-chosen data-l10n-id (both literals VERBATIM). Pins
// from probe b346_probe.js EM1-EM7 (Node v24 host-language
// reimplementation; NOT original-code runs). FAMILY: the B346 render
// template trio (decision 6 — QUESTIONS.md:205; the RenderNode
// descriptor is the B343 anchor downloads.rs:1079, sibling-module
// reference — the B344 style). HOST-EXTRACT: the showing_closed bool
// (the DONE getter Q1596 is composed host-side — the B344 has_groups
// precedent).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::history::render_empty;

/// The run_-helper MIRRORS the port signature argument-for-argument
/// (the B270 convention — the argument order is structurally pinned).
fn run_render_empty(showing_closed: bool) -> RenderNode {
    render_empty(showing_closed)
}

fn attrs_of(node: &RenderNode) -> Vec<(&'static str, String)> {
    match node {
        RenderNode::Element { attrs, .. } => attrs.clone(),
        RenderNode::Text(_) => vec![],
    }
}

/// IN-TEST independent reference for the original body (:745-756):
/// the ternary and the attr list re-derived with explicit branches
/// and push-style building (NOT the port's if-let/vec! form).
fn reference_empty(showing_closed: bool) -> RenderNode {
    let mut l10n = String::new();
    if showing_closed {
        l10n = "library-history-closed-empty".to_string();
    } else {
        l10n = "library-history-empty".to_string();
    }
    let mut attrs: Vec<(&'static str, String)> = Vec::new();
    attrs.push(("class", "zen-library-empty".to_string()));
    attrs.push(("data-l10n-id", l10n));
    RenderNode::Element {
        tag: "div",
        attrs,
        children: Vec::new(),
    }
}

#[test]
fn unit_closed_true() {
    // EM1 (probe): showingClosed TRUE — the closed-empty literal.
    let out = run_render_empty(true);
    assert_eq!(
        attrs_of(&out),
        vec![
            ("class", "zen-library-empty".to_string()),
            ("data-l10n-id", "library-history-closed-empty".to_string()),
        ]
    );
}

#[test]
fn unit_closed_false() {
    // EM2 (probe): showingClosed FALSE — the plain-empty literal.
    let out = run_render_empty(false);
    assert_eq!(
        attrs_of(&out),
        vec![
            ("class", "zen-library-empty".to_string()),
            ("data-l10n-id", "library-history-empty".to_string()),
        ]
    );
}

#[test]
fn unit_tag_and_class_verbatim() {
    // EM3 (probe): the div tag + the class literal VERBATIM (B227).
    let out = run_render_empty(false);
    match &out {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "div"),
        RenderNode::Text(_) => panic!("element expected"),
    }
    assert!(attrs_of(&out)
        .iter()
        .any(|(name, value)| *name == "class" && value == "zen-library-empty"));
}

#[test]
fn unit_attrs_insertion_order() {
    // EM4 (probe): the attrs ride in TEMPLATE order — class FIRST,
    // data-l10n-id SECOND (the whole-value equality pins the order).
    let out = run_render_empty(true);
    let names: Vec<&str> = attrs_of(&out).iter().map(|(name, _)| *name).collect();
    assert_eq!(names, vec!["class", "data-l10n-id"]);
}

#[test]
fn unit_children_empty() {
    // EM5 (probe): the div is void in the template — children EMPTY.
    let out = run_render_empty(false);
    match &out {
        RenderNode::Element { children, .. } => assert!(children.is_empty()),
        RenderNode::Text(_) => panic!("element expected"),
    }
}

#[test]
fn unit_attrs_exactly_two() {
    // EM6 (probe): EXACTLY two attrs — no extras (the whole-value
    // equality in EM1/EM2 already pins this; the count leg is the
    // explicit pin).
    assert_eq!(attrs_of(&run_render_empty(true)).len(), 2);
    assert_eq!(attrs_of(&run_render_empty(false)).len(), 2);
}

#[test]
fn unit_literals_distinct() {
    // Family leg (the B168 pairwise-distinct lesson): the two l10n
    // literals NEVER share a value (the closed/plain distinction is
    // the whole point of the ternary).
    let closed = attrs_of(&run_render_empty(true));
    let plain = attrs_of(&run_render_empty(false));
    assert_ne!(closed[1].1, plain[1].1);
    assert_eq!(closed[0], plain[0]);
}

#[test]
fn unit_reference_agreement() {
    // The independent reference agrees with the port on BOTH flag
    // values (the oracle leg — EM1/EM2 re-derived).
    assert_eq!(run_render_empty(true), reference_empty(true));
    assert_eq!(run_render_empty(false), reference_empty(false));
}

#[test]
fn unit_x1000_determinism() {
    // EM7 (probe): deterministic per flag over 1000 inputs.
    for i in 0..1000i64 {
        let closed = i % 2 == 0;
        assert_eq!(run_render_empty(closed), run_render_empty(closed), "i {i}");
    }
}
