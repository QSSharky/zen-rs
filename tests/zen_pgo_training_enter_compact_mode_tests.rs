// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#enterCompactMode()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:379` (Q0899 — size 5):
// `if (!this.#window.gZenCompactModeManager.preference) { await
// this.#toggleCompactMode(); }` — the NEGATION guard. Citation:
// ZenPGOTraining.sys.mjs:379 — the queue row Q0899 (own line, exact,
// no range). Pins from probe b205_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::enter_compact_mode;
use std::cell::Cell;

/// The IN-TEST reference — an independent negation-guard model.
fn ref_enter(preference: bool, toggled: &mut Cell<bool>) {
    // JS: if (!preference) { await toggle(); }
    if !preference {
        toggled.set(true);
    }
}

#[test]
fn unit_preference_off_toggles() {
    // P4: the manager NOT compact (preference false) — the guard
    // admits the toggle leg (entering compact mode).
    let toggled = Cell::new(false);
    enter_compact_mode(false, || toggled.set(true));
    assert!(toggled.get());
}

#[test]
fn unit_preference_on_silent() {
    // P4 witness: the manager ALREADY compact (preference true) —
    // the guard holds; the toggle seam NEVER runs.
    let calls = Cell::new(0);
    enter_compact_mode(true, || calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_toggle_called_exactly_once_when_admitted() {
    // One admitted call — one toggle (no duplication).
    let calls = Cell::new(0);
    enter_compact_mode(false, || calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_both_guard_values_covered() {
    // The guard admits EXACTLY the false case — across both values
    // the witness matches the reference.
    for preference in [true, false] {
        let mut expect = Cell::new(false);
        ref_enter(preference, &mut expect);
        let actual = Cell::new(false);
        enter_compact_mode(preference, || actual.set(true));
        assert_eq!(actual.get(), expect.get(), "preference={preference}");
    }
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port is pure guard orchestration (the
    // awaited toggle is host-resolved) — no panic surface.
    enter_compact_mode(false, || ());
    enter_compact_mode(true, || ());
    // no panic — the port carries no input-dependent logic beyond
    // the guard.
}

#[test]
fn family_pair_mirror_leave_shape() {
    // Family pin (Q0900 — leave_compact_mode): the MIRROR — leave
    // toggles on preference TRUE (the opposite guard); enter on
    // FALSE (witness: the two guards are exact opposites — the same
    // input yields the opposite outcome).
    let enter_on_true = Cell::new(0);
    enter_compact_mode(true, || enter_on_true.set(enter_on_true.get() + 1));
    assert_eq!(enter_on_true.get(), 0); // enter(true) -> silent
    let leave_on_true = Cell::new(0);
    rewritten_rust::zen::common::leave_compact_mode(true, || {
        leave_on_true.set(leave_on_true.get() + 1)
    });
    assert_eq!(leave_on_true.get(), 1); // leave(true) -> toggle
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every guard value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let preference = i % 2 == 0;
        let mut expect = Cell::new(false);
        ref_enter(preference, &mut expect);
        let actual = Cell::new(false);
        enter_compact_mode(preference, || actual.set(true));
        assert_eq!(actual.get(), expect.get(), "case {i}");
    }
}
