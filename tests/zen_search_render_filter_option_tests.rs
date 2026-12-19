// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderFilterOption(group, option)` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:178` (Q1671 —
// size 17): the chip template + the conditional children. Citation:
// ZenLibrarySearchSection.mjs:178 — the queue row Q1671 (own line, exact,
// no range). Pins from probe b344_probe.js FC1-FC9 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::search::render_filter_option;
use rewritten_rust::zen::library::sections::search::FilterClickBinding;
use rewritten_rust::zen::library::sections::search::FilterOption;

fn opt(
    id: &str,
    icon: Option<&str>,
    l10n: Option<&str>,
    label: Option<&str>,
    disabled: Option<bool>,
) -> FilterOption {
    FilterOption {
        id: id.to_string(),
        l10n_id: l10n.map(|s| s.to_string()),
        label: label.map(|s| s.to_string()),
        icon: icon.map(|s| s.to_string()),
        disabled,
    }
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
    // FC1: the button tag + the static class attr (VERBATIM — B227).
    let render = render_filter_option("g", &opt("o", Some("x"), Some("L"), None, None), true);
    match &render.node {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "button"),
        _ => panic!("root must be button"),
    }
    assert_eq!(
        attr(&render.node, "class"),
        Some("zen-library-filter-chip".to_string())
    );
}

#[test]
fn edge_active_binding() {
    // FC2: the ?active binding rides the is_active value.
    let on = render_filter_option("g", &opt("o", None, Some("L"), None, None), true);
    let off = render_filter_option("g", &opt("o", None, Some("L"), None, None), false);
    assert!(on.active);
    assert!(!off.active);
}

#[test]
fn edge_disabled_binding() {
    // FC3: the ?disabled binding — option.disabled coerced (None -> false).
    let none = render_filter_option("g", &opt("o", None, Some("L"), None, None), false);
    let true_d = render_filter_option("g", &opt("o", None, Some("L"), None, Some(true)), false);
    let false_d = render_filter_option("g", &opt("o", None, Some("L"), None, Some(false)), false);
    assert!(!none.disabled);
    assert!(true_d.disabled);
    assert!(!false_d.disabled);
}

#[test]
fn edge_click_binding() {
    // FC4: the @click binding — group_id + option_id (the toggle target).
    let render = render_filter_option(
        "my-group",
        &opt("my-opt", None, Some("L"), None, None),
        false,
    );
    assert_eq!(
        render.click,
        FilterClickBinding::Toggle {
            group_id: "my-group".to_string(),
            option_id: "my-opt".to_string(),
        }
    );
}

#[test]
fn edge_icon_truthy() {
    // FC5: the icon conditional — TRUTHY icon renders the img (src + alt-empty).
    let render = render_filter_option(
        "g",
        &opt("o", Some("icon.svg"), Some("L"), None, None),
        false,
    );
    let kids = children(&render.node);
    assert_eq!(kids.len(), 2); // img + l10n span
    match &kids[0] {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "img"),
        _ => panic!("img expected"),
    }
    assert_eq!(attr(&kids[0], "src"), Some("icon.svg".to_string()));
    assert_eq!(attr(&kids[0], "alt"), Some(String::new()));
}

#[test]
fn edge_icon_falsy_empty() {
    // FC6: the icon conditional — FALSY icon (empty string) renders NO img
    // (the JS empty-string-is-FALSY truthiness).
    let render = render_filter_option("g", &opt("o", Some(""), Some("L"), None, None), false);
    assert_eq!(children(&render.node).len(), 1); // only the l10n span
                                                 // None icon — also no img.
    let none = render_filter_option("g", &opt("o", None, Some("L"), None, None), false);
    assert_eq!(children(&none.node).len(), 1);
}

#[test]
fn edge_l10n_branch() {
    // FC7: the l10nId branch — the span with data-l10n-id (NO text child).
    let render = render_filter_option("g", &opt("o", None, Some("L10N"), None, None), false);
    let span = &children(&render.node)[0];
    assert_eq!(attr(span, "data-l10n-id"), Some("L10N".to_string()));
    assert!(children(span).is_empty());
    // Empty l10nId is FALSY — the label branch.
    let empty = render_filter_option("g", &opt("o", None, Some(""), Some("Lbl"), None), false);
    let span2 = &children(&empty.node)[0];
    assert_eq!(attr(span2, "data-l10n-id"), None);
    assert_eq!(children(span2).len(), 1);
}

#[test]
fn edge_label_branch() {
    // FC8: the label branch (NO l10nId) — the span with the label TEXT.
    let render = render_filter_option("g", &opt("o", None, None, Some("My Label"), None), false);
    let span = &children(&render.node)[0];
    assert_eq!(children(span).len(), 1);
    match &children(span)[0] {
        RenderNode::Text(t) => assert_eq!(t, "My Label"),
        _ => panic!("label text expected"),
    }
    // None label — the empty text (unwrap_or_default).
    let none = render_filter_option("g", &opt("o", None, None, None, None), false);
    let span2 = &children(&none.node)[0];
    match &children(span2)[0] {
        RenderNode::Text(t) => assert_eq!(t, ""),
        _ => panic!("empty text expected"),
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the conditional domain.
    for icon in [None, Some(""), Some("ic.svg")] {
        for l10n in [None, Some(""), Some("L")] {
            let render =
                render_filter_option("g", &opt("o", icon, l10n, Some("Lbl"), Some(true)), true);
            // The img child present iff icon truthy.
            let icon_truthy = icon.map(|s| !s.is_empty()).unwrap_or(false);
            let l10n_truthy = l10n.map(|s| !s.is_empty()).unwrap_or(false);
            let expected_kids = if icon_truthy { 2 } else { 1 };
            assert_eq!(children(&render.node).len(), expected_kids);
            let last = children(&render.node).last().expect("span");
            if l10n_truthy {
                assert!(attr(last, "data-l10n-id").is_some());
            } else {
                assert_eq!(children(last).len(), 1);
            }
            assert!(render.active);
            assert!(render.disabled);
        }
    }
}

#[test]
fn purity_1000_calls() {
    // FC9: x1000 — deterministic.
    for i in 0..1000 {
        let icon = if i % 2 == 0 { Some("x") } else { Some("") };
        let l10n = if i % 3 == 0 { Some("L") } else { None };
        let a = render_filter_option("g", &opt("o", icon, l10n, Some("L"), None), i % 2 == 0);
        let b = render_filter_option("g", &opt("o", icon, l10n, Some("L"), None), i % 2 == 0);
        assert_eq!(a, b);
    }
}
