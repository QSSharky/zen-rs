// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderTopButton()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:196` (Q1672 —
// size 20): the null branch + the button template. Citation:
// ZenLibrarySearchSection.mjs:196 — the queue row Q1672 (own line, exact,
// no range). Pins from probe b344_probe.js TB1-TB7 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::search::render_top_button;
use rewritten_rust::zen::library::sections::search::FilterClickBinding;

fn attr(node: &RenderNode, name: &str) -> Option<String> {
    match node {
        RenderNode::Element { attrs, .. } => attrs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone()),
        RenderNode::Text(_) => None,
    }
}

fn children(node: &RenderNode) -> &[RenderNode] {
    match node {
        RenderNode::Element { children, .. } => children,
        RenderNode::Text(_) => &[],
    }
}

#[test]
fn unit_null_branch() {
    // TB1: the NULL branch — no filter groups.
    assert!(render_top_button(false).is_none());
}

#[test]
fn unit_main_behavior() {
    // TB2: the button tag + the static class attr (VERBATIM — B227).
    let render = render_top_button(true).expect("button expected");
    match &render.node {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "button"),
        _ => panic!("root must be button"),
    }
    assert_eq!(
        attr(&render.node, "class"),
        Some("zen-library-filter-button".to_string())
    );
}

#[test]
fn edge_img_literals() {
    // TB3: the img literals (src + draggable="false" STRING + alt-empty).
    let render = render_top_button(true).expect("button expected");
    let img = &children(&render.node)[0];
    match img {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "img"),
        _ => panic!("img expected"),
    }
    assert_eq!(
        attr(img, "src"),
        Some("chrome://browser/skin/zen-icons/circle-bars-filter.svg".to_string())
    );
    // draggable="false" — the STRING (byte-pin — NOT a bool).
    assert_eq!(attr(img, "draggable"), Some("false".to_string()));
    assert_eq!(attr(img, "alt"), Some(String::new()));
}

#[test]
fn edge_span_literal() {
    // TB4: the span data-l10n-id literal (VERBATIM).
    let render = render_top_button(true).expect("button expected");
    let span = &children(&render.node)[1];
    match span {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "span"),
        _ => panic!("span expected"),
    }
    assert_eq!(
        attr(span, "data-l10n-id"),
        Some("library-filter-button".to_string())
    );
    assert!(children(span).is_empty());
}

#[test]
fn edge_click_binding() {
    // TB5: the @click binding — OpenPanel (filtersOpen = true — host writes).
    let render = render_top_button(true).expect("button expected");
    assert_eq!(render.click, FilterClickBinding::OpenPanel);
}

#[test]
fn edge_attr_order() {
    // The img attr INSERTION order (src, draggable, alt — template order).
    let render = render_top_button(true).expect("button expected");
    match &children(&render.node)[0] {
        RenderNode::Element { attrs, .. } => {
            assert_eq!(attrs[0].0, "src");
            assert_eq!(attrs[1].0, "draggable");
            assert_eq!(attrs[2].0, "alt");
            assert_eq!(attrs.len(), 3);
        }
        _ => panic!(),
    }
    // The button has ONE attr (class) — the @click is a binding, not an attr.
    match &render.node {
        RenderNode::Element { attrs, .. } => assert_eq!(attrs.len(), 1),
        _ => panic!(),
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the branch domain.
    for has_groups in [true, false] {
        let render = render_top_button(has_groups);
        if has_groups {
            let r = render.expect("button");
            assert_eq!(children(&r.node).len(), 2); // TB6: img + span
            match &r.node {
                RenderNode::Element { tag, .. } => assert_eq!(*tag, "button"),
                _ => panic!(),
            }
        } else {
            assert!(render.is_none());
        }
    }
}

#[test]
fn purity_1000_calls() {
    // TB7: x1000 — deterministic per branch.
    for i in 0..1000 {
        let has = i % 2 == 0;
        let a = render_top_button(has);
        let b = render_top_button(has);
        assert_eq!(a, b);
        if has {
            assert_eq!(a.expect("button").click, FilterClickBinding::OpenPanel);
        }
    }
}
