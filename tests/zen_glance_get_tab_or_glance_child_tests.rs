// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::glance::{get_tab_or_glance_child, GlanceNode};

/// Build the injected node carrier with a distinct identity tag.
fn node(identity: u64) -> GlanceNode {
    GlanceNode { identity }
}

/// Run the unit; records the answer's identity, the receiver the injected
/// `glanceTab` member read saw, and the read's call count (the `?.`
/// short-circuit is observable: the read fires only for a non-nullish
/// `tab`). The member's answer is the injected precomputed value.
fn run(tab: Option<GlanceNode>, child: Option<GlanceNode>) -> (Option<u64>, Option<u64>, u64) {
    let seen_receiver: Cell<Option<u64>> = Cell::new(None);
    let fired: Cell<u64> = Cell::new(0);
    let answer = get_tab_or_glance_child(tab, |receiver| {
        seen_receiver.set(Some(receiver.identity));
        fired.set(fired.get() + 1);
        child
    });
    (answer.map(|n| n.identity), seen_receiver.get(), fired.get())
}

/// Independent reference model: the `?.`-guard + `||`-fallback routing as
/// a pure function of the injected carriers — a distinct code path
/// (match-based) from the unit's combinators. The falsy side of `||`
/// folds exactly into `None` here (the member's domain is `Element |
/// null`; an element is always truthy — recorded).
fn reference(tab_id: Option<u64>, child_id: Option<u64>) -> (Option<u64>, u64) {
    match (tab_id, child_id) {
        (Some(_), Some(child)) => (Some(child), 1),
        (Some(tab), None) => (Some(tab), 1),
        (None, _) => (None, 0),
    }
}

#[test]
fn unit_child_answer_wins_when_present() {
    // Observed contract (`ZenGlanceManager.mjs:2084-2086`): a non-nullish
    // `tab` with a truthy `glanceTab` member answer returns the child —
    // the read fired once over the tab receiver.
    let (answer, seen_receiver, fired) = run(Some(node(5)), Some(node(9)));
    assert_eq!(answer, Some(9));
    assert_eq!(seen_receiver, Some(5));
    assert_eq!(fired, 1);
}

#[test]
fn unit_fallback_and_shortcircuit() {
    // Falsy member answer (`querySelector` miss folds into `None`): the
    // `||` falls back to the tab, the read fired once. Nullish `tab`:
    // the `?.` short-circuits — no member read (count 0), the answer
    // stays nullish.
    let (answer, seen_receiver, fired) = run(Some(node(5)), None);
    assert_eq!(answer, Some(5));
    assert_eq!(seen_receiver, Some(5));
    assert_eq!(fired, 1);
    let (answer, seen_receiver, fired) = run(None, Some(node(9)));
    assert_eq!(answer, None);
    assert_eq!(seen_receiver, None);
    assert_eq!(fired, 0);
}

#[test]
fn edge_domain_grid_and_identity_extremes() {
    // The full two-carrier domain over extreme identity tags: each cell's
    // answer follows its own carrier (child wins when both present; the
    // tab survives the falsy member; nullish tab short-circuits).
    for tab_id in [0u64, u64::MAX] {
        for child_id in [0u64, u64::MAX] {
            let (answer, seen_receiver, fired) = run(Some(node(tab_id)), Some(node(child_id)));
            assert_eq!(answer, Some(child_id), "tab={tab_id} child={child_id}");
            assert_eq!(seen_receiver, Some(tab_id), "tab={tab_id}");
            assert_eq!(fired, 1, "tab={tab_id} child={child_id}");
        }
    }
    let (answer, seen_receiver, fired) = run(Some(node(u64::MAX)), None);
    assert_eq!(answer, Some(u64::MAX));
    assert_eq!(seen_receiver, Some(u64::MAX));
    assert_eq!(fired, 1);
    let (answer, seen_receiver, fired) = run(None, None);
    assert_eq!(answer, None);
    assert_eq!(seen_receiver, None);
    assert_eq!(fired, 0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the carriers: the unit's answer and the read count equal
    // the reference routing in every cell.
    for tab_id in [None, Some(0u64), Some(3), Some(u64::MAX)] {
        for child_id in [None, Some(1u64), Some(42)] {
            let (answer, _seen, fired) = run(tab_id.map(node), child_id.map(node));
            let (want_answer, want_fired) = reference(tab_id, child_id);
            assert_eq!(answer, want_answer, "tab={tab_id:?} child={child_id:?}");
            assert_eq!(fired, want_fired, "tab={tab_id:?} child={child_id:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carriers agree; the
    // per-call read count is exactly the short-circuit predicate
    // (tab present → 1, nullish → 0) in every repetition.
    for _ in 0..3 {
        let (answer, _seen, fired) = run(Some(node(7)), Some(node(8)));
        assert_eq!(answer, Some(8));
        assert_eq!(fired, 1);
        let (answer, _seen, fired) = run(None, Some(node(8)));
        assert_eq!(answer, None);
        assert_eq!(fired, 0);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: the carriers are u64
    // identity tags (payloads not representable — pinned by the type),
    // and the member read's host body (the patched `Tab.glanceTab`
    // `querySelector`) is host state at the seam boundary. Nothing is
    // interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let (answer, seen_receiver, fired) = run(Some(node(3)), Some(node(4)));
        assert_eq!(answer, Some(4), "payload={payload:?}");
        assert_eq!(seen_receiver, Some(3), "payload={payload:?}");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
