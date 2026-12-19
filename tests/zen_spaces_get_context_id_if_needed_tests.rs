// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B386 (2026-12-20): backs queue Q2775 getContextIdIfNeeded —
// original src/zen/spaces/ZenSpaceManager.mjs:3381-3425. Ground
// truth: probe b386_probe.js 12/12 (pins P1-P12). CARRIER: the
// read-only slice &[(uuid, container_tab_id)] (the is_bookmark_in_
// another_workspace Q2778 B382 HOUSE precedent); the active-
// workspace state rides as the host-extracted pair (the B382
// Option<&str> precedent + the B308 host-state precedent). PURE —
// no seams; the triple (Option<i64>, bool, Option<String>).
#![forbid(unsafe_code)]

// Clean-room unit under test: `get_context_id_if_needed` —
// zen/spaces/manager_getters.rs. Порядок аргументов структурно
// повторяет сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::spaces::get_context_id_if_needed;

/// Owned-shorthand helper: (uuid, container_tab_id) pairs.
fn ws(items: &[(&str, i64)]) -> Vec<(String, i64)> {
    items
        .iter()
        .map(|(uuid, ctid)| ((*uuid).to_string(), *ctid))
        .collect()
}

// P1 — G1: workspace_enabled=false -> the uc AS-PASSED + false +
// None, REGARDLESS of the rest (a unique force-match would NOT fire).
#[test]
fn behavioral_disabled_gate() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            false,
            true,
            &ws(&[("w1", 5)]),
            Some("w2"),
            Some(7)
        ),
        (Some(5), false, None)
    );
}

// P2 — G2: the addon principal + uc UNDEFINED -> (None, false, None)
// (the uc returned is None BY the gate).
#[test]
fn behavioral_addon_undefined() {
    assert_eq!(
        get_context_id_if_needed(
            None,
            false,
            true,
            true,
            false,
            &ws(&[("w1", 5)]),
            Some("w1"),
            Some(5)
        ),
        (None, false, None)
    );
}

// P3 — G2 NOT taken (the uc DEFINED) + should_force=false +
// from_external=true (G3 skipped by the bool fold) -> R1:
// (active_ctid, true, None).
#[test]
fn behavioral_addon_defined_r1() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            true,
            true,
            true,
            false,
            &ws(&[("w1", 5)]),
            Some("w1"),
            Some(7)
        ),
        (Some(7), true, None)
    );
}

// P4 — the force block FIRES: should_force + uc defined +
// !from_external + EXACTLY one match (w1: ctid 5) + the active
// DIFFERENT (w2) -> (Some(5), true, Some("w1")).
#[test]
fn behavioral_force_unique_diff_active() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            true,
            &ws(&[("w1", 5), ("w2", 7)]),
            Some("w2"),
            Some(9)
        ),
        (Some(5), true, Some("w1".to_string()))
    );
}

// P5 — the force block, unique match but the active EQUALS the
// matching uuid (w1) -> the inner if FALSE -> fall through -> G3
// (5 !== 9) -> (Some(5), false, None).
#[test]
fn behavioral_force_unique_same_active() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            true,
            &ws(&[("w1", 5), ("w2", 7)]),
            Some("w1"),
            Some(9)
        ),
        (Some(5), false, None)
    );
}

// P6 — the force block, ZERO matches (no workspace carries ctid 5;
// the EMPTY slice also lands here — the cache-gate fold) -> G3
// (5 !== 7) -> (Some(5), false, None).
#[test]
fn behavioral_force_no_match() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            true,
            &ws(&[("w1", 7)]),
            Some("w2"),
            Some(7)
        ),
        (Some(5), false, None)
    );
}

// P7 — the force block, TWO matches (both ctid 5) -> length 2 != 1
// -> skip -> G3 (5 !== 7) -> (Some(5), false, None).
#[test]
fn behavioral_force_two_matches() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            true,
            &ws(&[("w1", 5), ("w2", 5)]),
            Some("w2"),
            Some(7)
        ),
        (Some(5), false, None)
    );
}

// P8 — from_external=true -> the force block SKIPPED + G3 skipped
// (the bool fold) -> R1: (Some(7), true, None).
#[test]
fn behavioral_from_external() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            true,
            false,
            true,
            true,
            &ws(&[("w1", 5)]),
            Some("w2"),
            Some(7)
        ),
        (Some(7), true, None)
    );
}

// P9 — uc UNDEFINED + should_force=true -> the force block skipped
// (the uc-defined gate) + G3 skipped (the typeof gate) -> R1:
// (Some(7), true, None).
#[test]
fn behavioral_undefined_force() {
    assert_eq!(
        get_context_id_if_needed(
            None,
            false,
            false,
            true,
            true,
            &ws(&[("w1", 5)]),
            Some("w2"),
            Some(7)
        ),
        (Some(7), true, None)
    );
}

// P10 — G3 FIRES: !from_external + uc defined (5) + active ctid
// DIFFERENT (7) -> (Some(5), false, None).
#[test]
fn behavioral_g3_fires() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            false,
            &ws(&[("w1", 5)]),
            Some("w2"),
            Some(7)
        ),
        (Some(5), false, None)
    );
}

// P11 — G3 NOT fired: uc EQUALS the active ctid (5 === 5) -> R1:
// (Some(5), true, None) (the active uc AS the first element).
#[test]
fn behavioral_g3_equal() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            false,
            &ws(&[("w1", 5)]),
            Some("w1"),
            Some(5)
        ),
        (Some(5), true, None)
    );
}

// P12 — the A1 CRASH-LEG FOLD: the unique match + the active uuid
// ABSENT (None) -> the fold TRUE (DIFFERENT) -> (Some(5), true,
// Some("w1")) (the JS leg throws TypeError — RECORDED, QUESTIONS
// B386).
#[test]
fn behavioral_crash_leg_fold() {
    assert_eq!(
        get_context_id_if_needed(
            Some(5),
            false,
            false,
            true,
            true,
            &ws(&[("w1", 5)]),
            None,
            None
        ),
        (Some(5), true, Some("w1".to_string()))
    );
}
