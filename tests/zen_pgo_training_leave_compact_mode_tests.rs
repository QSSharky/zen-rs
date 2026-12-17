// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#leaveCompactMode()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:385` (Q0900 — size 5):
// `if (this.#window.gZenCompactModeManager.preference) { await
// this.#toggleCompactMode(); }` — the EXACT MIRROR of enter
// (positive guard). Citation: ZenPGOTraining.sys.mjs:385 — the
// queue row Q0900 (own line, exact, no range). Pins from probe
// b205_probe.js P5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::common::leave_compact_mode;
use std::cell::Cell;

/// The IN-TEST reference — an independent positive-guard model.
fn ref_leave(preference: bool, toggled: &mut Cell<bool>) {
    // JS: if (preference) { await toggle(); }
    if preference {
        toggled.set(true);
    }
}

#[test]
fn unit_preference_on_toggles() {
    // P5: the manager IS compact (preference true) — the guard
    // admits the toggle leg (leaving compact mode).
    let toggled = Cell::new(false);
    leave_compact_mode(true, || toggled.set(true));
    assert!(toggled.get());
}

#[test]
fn unit_preference_off_silent() {
    // P5 witness: the manager NOT compact (preference false) — the
    // guard holds; the toggle seam NEVER runs.
    let calls = Cell::new(0);
    leave_compact_mode(false, || calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_toggle_called_exactly_once_when_admitted() {
    // One admitted call — one toggle (no duplication).
    let calls = Cell::new(0);
    leave_compact_mode(true, || calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_both_guard_values_covered() {
    // The guard admits EXACTLY the true case — across both values
    // the witness matches the reference.
    for preference in [true, false] {
        let mut expect = Cell::new(false);
        ref_leave(preference, &mut expect);
        let actual = Cell::new(false);
        leave_compact_mode(preference, || actual.set(true));
        assert_eq!(actual.get(), expect.get(), "preference={preference}");
    }
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port is pure guard orchestration (the
    // awaited toggle is host-resolved) — no panic surface.
    leave_compact_mode(true, || ());
    leave_compact_mode(false, || ());
    // no panic — the port carries no input-dependent logic beyond
    // the guard.
}

#[test]
fn family_pair_mirror_enter_shape() {
    // Family pin (Q0899 — enter_compact_mode): the MIRROR — enter
    // toggles on preference FALSE (the opposite guard); leave on
    // TRUE (witness: the same input yields the opposite outcome).
    let leave_on_false = Cell::new(0);
    leave_compact_mode(false, || leave_on_false.set(leave_on_false.get() + 1));
    assert_eq!(leave_on_false.get(), 0); // leave(false) -> silent
    let enter_on_false = Cell::new(0);
    rewritten_rust::zen::common::enter_compact_mode(false, || {
        enter_on_false.set(enter_on_false.get() + 1)
    });
    assert_eq!(enter_on_false.get(), 1); // enter(false) -> toggle
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every guard value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let preference = i % 2 == 0;
        let mut expect = Cell::new(false);
        ref_leave(preference, &mut expect);
        let actual = Cell::new(false);
        leave_compact_mode(preference, || actual.set(true));
        assert_eq!(actual.get(), expect.get(), "case {i}");
    }
}
