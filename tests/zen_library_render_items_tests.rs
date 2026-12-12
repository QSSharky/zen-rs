// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::render_items;

#[test]
fn unit_base_returns_none() {
    // The base contract (`ZenLibrarySearchSection.mjs:73-75`):
    // `renderItems() { return null; }` — JS null ⇔ Rust None.
    assert!(render_items().is_none());
    assert_eq!(render_items(), None::<String>);
}

#[test]
fn unit_js_null_maps_to_rust_none_directly() {
    // Modeling choice (recorded in FINDINGS): direct value modeling —
    // `null` ⇒ `None`; distinct from the SectionHookDisposition enum,
    // which models the empty-body hooks returning `undefined`.
    let value: Option<String> = render_items();
    assert!(value.is_none());
    assert_eq!(value, None);
    assert_eq!(value, Option::<String>::None);
}

#[test]
fn behavioral_matches_independent_reference_over_repeated_calls() {
    // Independent reference: the base contract is a constant `None` —
    // no state, no arguments, no input to vary.
    for _ in 0..16 {
        assert_eq!(render_items(), None::<String>);
    }
}

#[test]
fn purity_repeated_calls_stable() {
    let first = render_items();
    for _ in 0..64 {
        assert_eq!(render_items(), first);
    }
    assert!(first.is_none());
}

#[test]
fn edge_never_yields_some() {
    // The entire base contract: `return null;` — the `Some` branch never
    // occurs at this position; the subclasses' real render output lives
    // at their own positions (module-prefixed, B038 rule).
    assert_eq!(render_items(), Option::<String>::None);
    assert!(render_items().is_none());
}

#[test]
fn security_no_arguments_no_injection_surface() {
    // No arguments — no injection surface; the result is a constant.
    let a = render_items();
    let b = render_items();
    assert_eq!(a, b);
    assert!(a.is_none());
}

#[test]
fn family_base_null_sisters_are_separate_positions() {
    // Divergent family ×5 (B038 rule — canonical name at the queue head,
    // sisters module-prefixed when their own rows reach the head): Boosts
    // :281 (Q1497), Downloads :807 (Q1555), History :758 (Q1597),
    // Media :436 (Q1623), SpaceRouting :499 (Q1682). The base contract
    // pinned here: always None.
    for _ in 0..8 {
        assert!(render_items().is_none());
    }
}
