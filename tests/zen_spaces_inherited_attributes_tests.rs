// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static get inheritedAttributes()` —
// `src/zen/spaces/ZenSpace.mjs:120` (Q2524): the VERBATIM
// attribute-inheritance mapping. Pins from probe b121_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::inherited_attributes;

#[test]
fn unit_single_entry() {
    // P2a: the object has EXACTLY one key.
    assert_eq!(inherited_attributes().len(), 1);
}

#[test]
fn unit_selector_verbatim() {
    // The selector key — VERBATIM ".zen-workspace-tabs-section".
    let attrs = inherited_attributes();
    assert_eq!(attrs[0].0, ".zen-workspace-tabs-section");
}

#[test]
fn unit_mapping_verbatim() {
    // The mapping value — VERBATIM "zen-workspace-id=id".
    let attrs = inherited_attributes();
    assert_eq!(attrs[0].1, "zen-workspace-id=id");
}

#[test]
fn unit_mapping_shape_attr_equals_id() {
    // P2c: the mapping shape is "attr=id" — the inherited attribute
    // (zen-workspace-id) takes the element's id value.
    let (selector, mapping) = inherited_attributes()[0];
    let mut parts = mapping.split('=');
    let attr = parts.next().unwrap_or_default();
    let value = parts.next().unwrap_or_default();
    assert_eq!(attr, "zen-workspace-id");
    assert_eq!(value, "id");
    assert!(selector.starts_with(".zen-"));
}

#[test]
fn unit_key_order_single() {
    // The single key — the order witness is trivial but pinned
    // (the pair order (selector, mapping) is the port's contract).
    let attrs = inherited_attributes();
    assert_eq!(
        attrs[0],
        (".zen-workspace-tabs-section", "zen-workspace-id=id")
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — the constant mapping (static getter).
    for _ in 0..1000 {
        assert_eq!(
            inherited_attributes(),
            vec![(".zen-workspace-tabs-section", "zen-workspace-id=id")]
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is EMPTY (a pure constant): no injection surface;
    // the mapping cannot be altered from outside.
    let attrs = inherited_attributes();
    assert_eq!(attrs.len(), 1);
    assert!(!attrs[0].1.contains('\n'));
}
