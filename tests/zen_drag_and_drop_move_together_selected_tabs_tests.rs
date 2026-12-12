// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::drag_and_drop::{
    move_together_selected_tabs, ZenDragAndDropMoveTogetherDisposition,
};

/// Independent reference model: the single-variant witness, constructed
/// independently. Distinct code path from the unit.
fn reference_suppressed() -> ZenDragAndDropMoveTogetherDisposition {
    ZenDragAndDropMoveTogetherDisposition::Suppressed
}

#[test]
fn unit_answers_the_suppressed_disposition() {
    // Observed contract (`ZenDragAndDrop.js:1597-1599`): the empty-body
    // override suppresses the base's default behavior — the disposition is
    // the suppression witness.
    assert_eq!(
        move_together_selected_tabs(),
        ZenDragAndDropMoveTogetherDisposition::Suppressed
    );
}

#[test]
fn edge_single_variant_domain() {
    // The disposition enum is a single variant: every call answers the same
    // witness (the domain's only value), and the value is `Copy`.
    for _ in 0..3 {
        let disposition = move_together_selected_tabs();
        assert!(matches!(
            disposition,
            ZenDragAndDropMoveTogetherDisposition::Suppressed
        ));
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Nullary unit: the equivalence grid degenerates to the single-variant
    // domain — the unit's answer equals the independent witness in every
    // repetition.
    for _ in 0..3 {
        assert_eq!(move_together_selected_tabs(), reference_suppressed());
    }
}

#[test]
fn value_pin() {
    // The returned value equals a freshly constructed variant value and
    // itself across repetitions (`Copy`, no hidden state).
    let first = move_together_selected_tabs();
    let second = move_together_selected_tabs();
    assert_eq!(first, second);
    assert_eq!(first, ZenDragAndDropMoveTogetherDisposition::Suppressed);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls agree on the same witness.
    for _ in 0..3 {
        assert_eq!(
            move_together_selected_tabs(),
            ZenDragAndDropMoveTogetherDisposition::Suppressed
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit takes no arguments at all (no string seam:
    // pinned by the signature) and touches no receiver, no DOM, no FFI, no
    // command execution. Nothing is interpreted; no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the signature pins the surface away.
        assert_eq!(
            move_together_selected_tabs(),
            ZenDragAndDropMoveTogetherDisposition::Suppressed,
            "payload={payload:?}"
        );
    }
}
