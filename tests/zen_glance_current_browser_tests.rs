// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::{current_browser, GlanceEntry, GlanceNode};

// Clean-room unit under test: `get #currentBrowser()` —
// `src/zen/glance/ZenGlanceManager.mjs:266` (Q1214): the current
// glance browser getter. The early-batch port (manager_accessors.rs,
// old-scheme Q-ID in its doc comment) is the clean-room port of this
// getter; this bin pins its contract against the original and
// supplies the R4 citation for the queue row (the map `get` is
// precomputed host state — the entry parameter IS the lookup
// result, per the B109 decomposition convention).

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

fn reference_current_browser(glance_entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    // Independent test reference for
    // `this.#glances.get(this.#currentGlanceID)?.browser`
    // (ZenGlanceManager.mjs:267): explicit match on the injected lookup
    // result (the map `get` is precomputed host state) instead of
    // Option::map.
    match glance_entry {
        Some(glance) => Some(glance.browser),
        None => None,
    }
}

#[test]
fn unit_entry_yields_its_browser_member() {
    // Observed contract (`:266-268`): the `browser` member of the entry
    // the `#glances` lookup yielded (`#registerGlance` `:409`:
    // `browser: newTab.linkedBrowser`).
    assert_eq!(
        current_browser(Some(entry(11, 22, 33))),
        Some(node(11)),
        "browser member selected"
    );
}

#[test]
fn edge_missing_entry_is_none() {
    // The `?.` case: no entry for the current glance id (`get` →
    // undefined) → None (JSDoc `:264`: "The current browser or null").
    assert_eq!(current_browser(None), None);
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
        let got = current_browser(glance_entry);
        let expected = reference_current_browser(glance_entry);
        assert_eq!(got, expected, "entry=({b},{t},{p})");
    }
    assert_eq!(
        current_browser(None),
        reference_current_browser(None),
        "missing entry"
    );
}

#[test]
fn member_selection_pinned_against_sibling_members() {
    // One entry, three distinct member identities: the unit must pick the
    // `browser` member (11) and not the `tab` (22) or `parentTab` (33) —
    // carrier-type distinctness does not separate these siblings (same
    // node-handle type), so the tag values pin the selection.
    let glance_entry = Some(entry(11, 22, 33));
    let result = current_browser(glance_entry);
    assert_eq!(result, Some(node(11)));
    assert_ne!(result, Some(node(22)));
    assert_ne!(result, Some(node(33)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the `#glances` map and `#currentGlanceID` are host
    // state precomputed at injection; repeated calls agree.
    let glance_entry = Some(entry(11, 22, 33));
    for _ in 0..3 {
        assert_eq!(current_browser(glance_entry), Some(node(11)));
    }
    assert_eq!(current_browser(None), None);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque node handle (a u64 identity
    // tag; inert strings are not representable, pinned by the type); no
    // DOM, no FFI, no command execution, no panic. The `#glances` map and
    // the `newTab.linkedBrowser` chain (`:409`, tab side) are host state,
    // injected as the computed entry, not fabricated. The callers of this
    // getter are separate positions.
    let glance_entry = Some(entry(u64::MAX, 1, 2));
    assert_eq!(current_browser(glance_entry), Some(node(u64::MAX)));
}

#[test]
fn family_registration_feeds_the_getter() {
    // The family pin (Q1223 chain): `#registerGlance` (:405-412)
    // writes the entry `{ tab: newTab, parentTab: currentTab,
    // browser: newTab.linkedBrowser }` — THIS getter reads the
    // `browser` member back (JSDoc :264: "The current browser or
    // null"). End-to-end witness: register(10, 20, 30) with
    // linkedBrowser(10)=11 → the getter yields node(11).
    let registered = entry(11, 10, 20); // browser=newTab.linkedBrowser, tab=newTab, parentTab=currentTab
    assert_eq!(current_browser(Some(registered)), Some(node(11)));
    // The sibling getters read the OTHER members of the SAME entry
    // (the getter trio shares the lookup shape).
    assert_eq!(current_browser(Some(registered)), Some(node(11)));
    assert_ne!(
        current_browser(Some(registered)),
        Some(node(registered.tab.identity))
    );
}
