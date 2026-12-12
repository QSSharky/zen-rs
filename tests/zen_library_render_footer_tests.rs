// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::render_footer;

#[test]
fn unit_base_returns_none() {
    // The base contract (`ZenLibrarySearchSection.mjs:221-223`):
    // `renderFooter() { return null; }` — JS null ⇔ Rust None.
    assert!(render_footer().is_none());
    assert_eq!(render_footer(), None::<String>);
}

#[test]
fn unit_js_null_maps_to_rust_none_directly() {
    // Modeling choice (recorded in FINDINGS): direct value modeling —
    // `null` ⇒ `None`; the same convention as `render_items` (B041),
    // distinct from the SectionHookDisposition enum.
    let value: Option<String> = render_footer();
    assert!(value.is_none());
    assert_eq!(value, None);
    assert_eq!(value, Option::<String>::None);
}

#[test]
fn behavioral_matches_independent_reference_over_repeated_calls() {
    // Independent reference: the base contract is a constant `None` —
    // no state, no arguments, no input to vary.
    for _ in 0..16 {
        assert_eq!(render_footer(), None::<String>);
    }
}

#[test]
fn purity_repeated_calls_stable() {
    let first = render_footer();
    for _ in 0..64 {
        assert_eq!(render_footer(), first);
    }
    assert!(first.is_none());
}

#[test]
fn edge_never_yields_some() {
    // The entire base contract: `return null;` — the `Some` branch never
    // occurs at this position; the subclass's real lit template (sister
    // SpaceRouting `:580`, Q1684) lives at its own position.
    assert_eq!(render_footer(), Option::<String>::None);
    assert!(render_footer().is_none());
}

#[test]
fn security_no_arguments_no_injection_surface() {
    // No arguments — no injection surface; the result is a constant.
    let a = render_footer();
    let b = render_footer();
    assert_eq!(a, b);
    assert!(a.is_none());
}

#[test]
fn family_base_null_sisters_are_separate_positions() {
    // Divergent family (B038 rule — canonical name at the queue head):
    // sister SpaceRouting `:580` (Q1684, rank 932) returns an html
    // template at its own position — separate queue row. Consumer `:312`:
    // `${this.renderFooter()}` (lit renders `null` as nothing). The base
    // contract pinned here: always None.
    for _ in 0..8 {
        assert!(render_footer().is_none());
    }
}
