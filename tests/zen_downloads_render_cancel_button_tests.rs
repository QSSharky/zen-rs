// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderCancelButton(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:679`
// (Q1579 — size 18): the toolbarbutton tree + the recorded @click
// binding. Citation: ZenLibraryDownloadsSection.mjs:679 — the queue
// row Q1579 (own line, exact, no range). Pins from probe b343_probe.js
// RC1-RC4 (Node host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::downloads::render_cancel_button;
use rewritten_rust::zen::library::sections::downloads::ButtonRender;
use rewritten_rust::zen::library::sections::downloads::ClickBinding;
use rewritten_rust::zen::library::sections::downloads::RenderNode;

/// The IN-TEST reference — an independent re-derivation (string-shape
/// tree; a different algorithm shape from the port's enum descriptor).
fn ref_cancel() -> (&'static str, Vec<(&'static str, &'static str)>) {
    (
        "toolbarbutton",
        vec![
            ("class", "toolbarbutton-1"),
            ("data-l10n-id", "library-downloads-cancel-button"),
        ],
    )
}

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
fn unit_main_behavior() {
    // RC1: the tree — toolbarbutton + the single img child.
    let render = render_cancel_button(42);
    match &render.node {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "toolbarbutton"),
        _ => panic!("root must be toolbarbutton"),
    }
    let img = &children(&render.node)[0];
    match img {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "img"),
        _ => panic!("img expected"),
    }
    assert_eq!(children(&render.node).len(), 1);
}

#[test]
fn edge_literal_pin() {
    // RC1/RC2: the VERBATIM literals (B227 precedent — byte-pins).
    let render = render_cancel_button(42);
    assert_eq!(
        attr(&render.node, "class"),
        Some("toolbarbutton-1".to_string())
    );
    assert_eq!(
        attr(&render.node, "data-l10n-id"),
        Some("library-downloads-cancel-button".to_string())
    );
    let img = &children(&render.node)[0];
    assert_eq!(attr(img, "class"), Some("toolbarbutton-icon".to_string()));
    assert_eq!(
        attr(img, "src"),
        Some("chrome://browser/skin/zen-icons/close.svg".to_string())
    );
    // The alt is the EMPTY string (byte-pin).
    assert_eq!(attr(img, "alt"), Some(String::new()));
}

#[test]
fn edge_attr_order() {
    // The attr INSERTION order (the template order — the mirror keeps
    // it): class FIRST, data-l10n-id SECOND; img: class/src/alt.
    let render = render_cancel_button(1);
    match &render.node {
        RenderNode::Element { attrs, .. } => {
            assert_eq!(attrs[0].0, "class");
            assert_eq!(attrs[1].0, "data-l10n-id");
            assert_eq!(attrs.len(), 2);
        }
        _ => panic!(),
    }
    match &children(&render.node)[0] {
        RenderNode::Element { attrs, .. } => {
            assert_eq!(attrs[0].0, "class");
            assert_eq!(attrs[1].0, "src");
            assert_eq!(attrs[2].0, "alt");
        }
        _ => panic!(),
    }
}

#[test]
fn edge_click_binding() {
    // RC3: the recorded @click legs — stopPropagation TRUE (leg 1) +
    // the cancel_download hook target (leg 2 — the real port Q1565,
    // the host wires it; the opaque u64 handle — B238).
    let render = render_cancel_button(42);
    assert_eq!(
        render.click,
        ClickBinding {
            stop_propagation: true,
            hook_target: 42,
        }
    );
}

#[test]
fn edge_handle_passthrough() {
    // The download handle rides VERBATIM (no transform — the B238
    // opaque passthrough): 0 / u64::MAX / arbitrary values.
    for handle in [0u64, u64::MAX, 1, 999_999] {
        let render = render_cancel_button(handle);
        assert_eq!(render.click.hook_target, handle);
        assert!(render.click.stop_propagation);
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port (the tree shape).
    let (r_tag, r_attrs) = ref_cancel();
    let render = render_cancel_button(7);
    match &render.node {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, r_tag);
            assert_eq!(attrs.len(), r_attrs.len());
            for ((pn, pv), (rn, rv)) in attrs.iter().zip(r_attrs.iter()) {
                assert_eq!(pn, rn);
                assert_eq!(pv, *rv);
            }
        }
        _ => panic!("root must be an element"),
    }
}

#[test]
fn purity_1000_calls() {
    // RC4: x1000 — deterministic.
    for i in 0..1000 {
        let a = render_cancel_button(i);
        let b = render_cancel_button(i);
        assert_eq!(a, b);
        assert_eq!(a.click.hook_target, i);
    }
}
