// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::{get_focused_tab, GlanceEntry, GlanceNode};

/// Build the injected node carrier with a distinct identity tag.
fn node(identity: u64) -> GlanceNode {
    GlanceNode { identity }
}

/// Build the injected `#glances` entry carrier with distinct `tab` and
/// `parentTab` tags (the `browser` member is never read by the unit —
/// any tag; model-level carriers, recorded).
fn entry(tab_id: u64, parent_id: u64) -> GlanceEntry {
    GlanceEntry {
        browser: node(tab_id.wrapping_add(7)),
        tab: node(tab_id),
        parent_tab: node(parent_id),
    }
}

/// Independent reference model: the branch selection as a pure predicate
/// of the direction — a distinct code path (sign-bit-and-nonzero test)
/// agreeing with the original `<` comparison over the whole JS number
/// domain (`NaN` → not sign-negative → the current side; `±0.0` → equal
/// to zero → the current side).
fn reference_selects_parent(a_dir: f64) -> bool {
    a_dir.is_sign_negative() && a_dir != 0.0
}

#[test]
fn unit_direction_selects_the_branch() {
    // Observed contract (`ZenGlanceManager.mjs:2010-2012`): `aDir < 0`
    // answers the `#currentParentTab` projection, otherwise the
    // `#currentTab` projection. Distinct member tags make the routing
    // observable.
    let e = entry(11, 22);
    let parent_answer = get_focused_tab(Some(e), -1.0);
    let current_answer = get_focused_tab(Some(e), 1.0);
    assert_eq!(parent_answer.map(|n| n.identity), Some(22));
    assert_eq!(current_answer.map(|n| n.identity), Some(11));
}

#[test]
fn edge_number_domain_boundaries() {
    // The whole JS number domain over the `<` comparison: negatives
    // (incl. the extremes and infinity) select the parent side; zero,
    // negative zero, NaN, positives and infinity select the current side
    // — exact `<` semantics, no fold.
    let e = entry(11, 22);
    for (dir, want) in [
        (-1.0f64, 22u64),
        (-2.5, 22),
        (f64::MIN, 22),
        (f64::NEG_INFINITY, 22),
        (0.0, 11),
        (-0.0, 11),
        (f64::NAN, 11),
        (1.0, 11),
        (2.5, 11),
        (f64::MAX, 11),
        (f64::INFINITY, 11),
    ] {
        let answer = get_focused_tab(Some(e), dir);
        assert_eq!(answer.map(|n| n.identity), Some(want), "dir={dir}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over directions and distinct entries: the selected side equals
    // the reference predicate in every cell.
    for (tab_id, parent_id) in [(1u64, 2u64), (7, u64::MAX), (u64::MAX / 2, 3)] {
        let e = entry(tab_id, parent_id);
        for dir in [-2.0f64, -1.0, -0.0, 0.0, 1.0, 2.0, f64::NAN] {
            let answer = get_focused_tab(Some(e), dir);
            let want = if reference_selects_parent(dir) {
                parent_id
            } else {
                tab_id
            };
            assert_eq!(answer.map(|n| n.identity), Some(want), "dir={dir}");
        }
    }
}

#[test]
fn missing_entry_answers_none_on_both_sides() {
    // The map lookup missed (the entry `undefined` folds into `None` —
    // the `?.` chain of both getters): both directions answer `None`.
    for dir in [-1.0f64, 0.0, 1.0, f64::NAN] {
        let answer = get_focused_tab(None, dir);
        assert_eq!(answer, None, "dir={dir}");
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carriers agree; the
    // entry is `Copy` and survives the call untouched.
    let e = entry(42, 43);
    for _ in 0..3 {
        assert_eq!(get_focused_tab(Some(e), -1.0).map(|n| n.identity), Some(43));
        assert_eq!(get_focused_tab(Some(e), 1.0).map(|n| n.identity), Some(42));
    }
    assert_eq!(e.tab.identity, 42);
    assert_eq!(e.parent_tab.identity, 43);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: the carriers are u64
    // tags and the direction an `f64` (payloads not representable —
    // pinned by the signature); the direction is compared, never used in
    // arithmetic or interpreted (the NaN payload is inert). No DOM, no
    // command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let e = entry(5, 6);
        assert_eq!(
            get_focused_tab(Some(e), -1.0).map(|n| n.identity),
            Some(6),
            "payload={payload:?}"
        );
        assert_eq!(
            get_focused_tab(Some(e), 1.0).map(|n| n.identity),
            Some(5),
            "payload={payload:?}"
        );
    }
}
