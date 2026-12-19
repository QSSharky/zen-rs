// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::should_restore_from_crash;

#[test]
fn both_true_answers_true() {
    // Observed contract (`ZenSessionManager.sys.mjs:342`): the
    // conjunction `previousSessionCrashed && resume_from_crash
    // pref` — both legs true answers true (probe `srfc:tt`).
    assert!(should_restore_from_crash(true, true));
}

#[test]
fn crashed_without_pref_answers_false() {
    // The crash alone is not enough — the resume pref must also be
    // on (probe `srfc:tf`).
    assert!(!should_restore_from_crash(true, false));
}

#[test]
fn pref_without_crash_answers_false() {
    // The pref alone is not enough — without a crash there is
    // nothing to restore from (probe `srfc:ft`; the `&&`
    // short-circuit would skip the pref read, but both operands are
    // pure host-extracted bools — unobservable).
    assert!(!should_restore_from_crash(false, true));
}

#[test]
fn both_false_answers_false() {
    // The baseline corner (probe `srfc:ff`).
    assert!(!should_restore_from_crash(false, false));
}

#[test]
fn full_truth_table_exhaustive() {
    // All four combinations in one sweep — the port is exactly the
    // boolean conjunction, no extra leg hides in it (adversarial:
    // the truth table exhausts the input space).
    for crashed in [false, true] {
        for pref in [false, true] {
            let expected = crashed && pref;
            assert_eq!(
                should_restore_from_crash(crashed, pref),
                expected,
                "crashed={crashed} pref={pref}"
            );
        }
    }
}

#[test]
fn repeat_calls_are_stable() {
    // Pure conjunction: repeating a call yields the same answer —
    // no hidden state between invocations (adversarial: the getter
    // reads pure ambient values at every evaluation).
    for _ in 0..3 {
        assert!(should_restore_from_crash(true, true));
        assert!(!should_restore_from_crash(true, false));
    }
}

#[test]
fn adversarial_first_operand_dominates_symmetry() {
    // `&&` is symmetric in RESULT but the family bond matters:
    // onCrashCheckpoints (:432-433) consumes `SROP && !SRFC` — the
    // negated form answers true exactly when this port answers
    // false (distinct witness direction over the full table).
    for crashed in [false, true] {
        for pref in [false, true] {
            assert_eq!(
                !should_restore_from_crash(crashed, pref),
                !(crashed && pref)
            );
        }
    }
}
