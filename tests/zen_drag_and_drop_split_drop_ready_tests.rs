// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::drag_and_drop::{split_drop_ready, DragOverSplit};

/// Build the injected state carrier with the projected `canDrop` member.
fn carrier(can_drop: bool) -> DragOverSplit {
    DragOverSplit { can_drop }
}

/// Independent reference model: the `!!` projection as a table lookup over
/// the value domain. Distinct code path from the unit.
fn reference_projected(can_drop: bool) -> bool {
    [false, true][usize::from(can_drop)]
}

#[test]
fn unit_answers_the_projected_member() {
    // Observed contract (`ZenDragAndDrop.js:909-911`): the getter answers
    // the `!!`-projected `canDrop` member of the `#dragOverSplit` state.
    assert!(split_drop_ready(&carrier(true)));
    assert!(!split_drop_ready(&carrier(false)));
}

#[test]
fn edge_full_value_domain() {
    // The carrier's domain is the projection — exactly two values; both
    // extremes answer themselves, and the carrier is `Copy` (no state).
    for can_drop in [false, true] {
        assert_eq!(
            split_drop_ready(&carrier(can_drop)),
            can_drop,
            "can_drop={can_drop}"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the value domain: the answer equals the reference
    // projection in every cell.
    for can_drop in [false, true] {
        assert_eq!(
            split_drop_ready(&carrier(can_drop)),
            reference_projected(can_drop),
            "can_drop={can_drop}"
        );
    }
}

#[test]
fn member_selection_pin() {
    // Distinct carriers differing in the single modeled member: each answer
    // follows its own carrier (never cross-wired, never a fixed value) —
    // the unit reads `canDrop` and nothing else.
    assert!(split_drop_ready(&carrier(true)));
    assert!(!split_drop_ready(&carrier(false)));
    assert!(split_drop_ready(&carrier(true)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier survives the call untouched.
    let first = carrier(true);
    for _ in 0..3 {
        assert!(split_drop_ready(&first));
    }
    assert!(first.can_drop);
    let other = carrier(false);
    assert!(!split_drop_ready(&other));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: the carrier is a single
    // `bool` (payloads not representable — pinned by the type), and the
    // `#dragOverSplit` object's other members (`data`/`timer`/`fakeTab`)
    // are host state outside this position. Nothing is interpreted, no DOM,
    // no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        assert!(split_drop_ready(&carrier(true)), "payload={payload:?}");
        assert!(!split_drop_ready(&carrier(false)), "payload={payload:?}");
    }
}
