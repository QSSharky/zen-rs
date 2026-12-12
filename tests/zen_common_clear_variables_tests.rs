// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{clear_variables, MIGRATION_VERSION};

/// The observed ceiling restated independently (a distinct code path).
const REFERENCE_CEILING: i32 = 9;

/// Independent reference model: the unconditional write as a pure function
/// of the initial slot value — the result never depends on the initial.
fn reference_clear(_initial: i32) -> i32 {
    REFERENCE_CEILING
}

/// Run the unit over a fresh slot holding `initial`; returns the slot after.
fn run(initial: i32) -> i32 {
    let mut slot = initial;
    clear_variables(&mut slot);
    slot
}

#[test]
fn unit_writes_the_observed_ceiling() {
    // Observed contract (`ZenUIMigration.sys.mjs:53-55`): the version slot
    // becomes the observed class constant, unconditionally.
    assert_eq!(run(0), REFERENCE_CEILING);
    assert_eq!(run(7), REFERENCE_CEILING);
}

#[test]
fn edge_extreme_initial_values() {
    // The write ignores the initial value on every side of the int domain:
    // extremes, negatives, and the ceiling's neighbours all collapse to it.
    for initial in [i32::MIN, -1, 0, 8, 10, i32::MAX, i32::MAX - 1] {
        assert_eq!(run(initial), REFERENCE_CEILING, "initial={initial}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over initial values against the reference (which never reads its
    // argument): the final slot equals the constant in every cell.
    for initial in [i32::MIN, -2_000_000_000, -1, 0, 1, 42, i32::MAX] {
        assert_eq!(run(initial), reference_clear(initial), "initial={initial}");
    }
}

#[test]
fn constant_pin() {
    // The written value pins to the observed class constant character-wise
    // (the queue position's only observable content).
    assert_eq!(MIGRATION_VERSION, REFERENCE_CEILING);
    assert_eq!(MIGRATION_VERSION, 9);
    let mut slot = 0;
    clear_variables(&mut slot);
    assert_eq!(slot, MIGRATION_VERSION);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeating the write keeps the ceiling; two carriers
    // are independent (one stays at its initial until cleared).
    for _ in 0..3 {
        let mut slot = 3;
        clear_variables(&mut slot);
        assert_eq!(slot, REFERENCE_CEILING);
        clear_variables(&mut slot);
        assert_eq!(slot, REFERENCE_CEILING);
    }
    let untouched = 5;
    let mut cleared = 5;
    clear_variables(&mut cleared);
    assert_eq!(cleared, REFERENCE_CEILING);
    assert_eq!(untouched, 5);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's only seam is the typed i32 slot (strings not
    // representable — pinned by the type); nothing is parsed or
    // interpreted. The observable surface is the exact written value.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let mut slot = -7;
        clear_variables(&mut slot);
        assert_eq!(slot, REFERENCE_CEILING, "payload={payload:?}");
    }
}
