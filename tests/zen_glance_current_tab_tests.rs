// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::{current_tab, GlanceEntry, GlanceNode};

fn node(identity: u64) -> GlanceNode {
    GlanceNode { identity }
}

fn entry(browser: u64, tab: u64, parent_tab: u64) -> GlanceEntry {
    GlanceEntry {
        browser: node(browser),
        tab: node(tab),
        parent_tab: node(parent_tab),
    }
}

fn reference_current_tab(glance_entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    // Independent test reference for
    // `this.#glances.get(this.#currentGlanceID)?.tab`
    // (ZenGlanceManager.mjs:276): explicit match on the injected lookup
    // result (the map `get` is precomputed host state) instead of
    // Option::map.
    match glance_entry {
        Some(glance) => Some(glance.tab),
        None => None,
    }
}

#[test]
fn unit_entry_yields_its_tab_member() {
    // Observed contract (`:275-277`): the `tab` member of the entry the
    // `#glances` lookup yielded (`#registerGlance` `:407`:
    // `tab: newTab`).
    assert_eq!(
        current_tab(Some(entry(11, 22, 33))),
        Some(node(22)),
        "tab member selected"
    );
}

#[test]
fn edge_missing_entry_is_none() {
    // The `?.` case: no entry for the current glance id (`get` →
    // undefined) → None (JSDoc `:273`: "The current tab or null").
    assert_eq!(current_tab(None), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of three-member entries through the match-based reference.
    for &(b, t, p) in &[
        (0u64, 0, 0),
        (1, 2, 3),
        (7, 9, 11),
        (u64::MAX, u64::MAX / 2, 1),
    ] {
        let glance_entry = Some(entry(b, t, p));
        let got = current_tab(glance_entry);
        let expected = reference_current_tab(glance_entry);
        assert_eq!(got, expected, "entry=({b},{t},{p})");
    }
    assert_eq!(
        current_tab(None),
        reference_current_tab(None),
        "missing entry"
    );
}

#[test]
fn member_selection_pinned_against_sibling_members() {
    // One entry, three distinct member identities: the unit must pick the
    // `tab` member (22) and not the `browser` (11) or `parentTab` (33) —
    // the sibling `parentTab` shares the node-handle type, so the tag
    // values pin the selection.
    let glance_entry = Some(entry(11, 22, 33));
    let result = current_tab(glance_entry);
    assert_eq!(result, Some(node(22)));
    assert_ne!(result, Some(node(11)));
    assert_ne!(result, Some(node(33)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the `#glances` map and `#currentGlanceID` are host
    // state precomputed at injection; repeated calls agree.
    let glance_entry = Some(entry(11, 22, 33));
    for _ in 0..3 {
        assert_eq!(current_tab(glance_entry), Some(node(22)));
    }
    assert_eq!(current_tab(None), None);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque node handle (a u64 identity
    // tag; inert strings are not representable, pinned by the type); no
    // DOM, no FFI, no command execution, no panic. The `#glances` map and
    // the `newTab` value (`:407`, tab side) are host state, injected as
    // the computed entry, not fabricated. The callers of this getter are
    // separate positions.
    let glance_entry = Some(entry(1, u64::MAX, 2));
    assert_eq!(current_tab(glance_entry), Some(node(u64::MAX)));
}
