// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B366 (2026-12-20): backs queue Q0913 clearBoost — original
// ZenPGOTraining.sys.mjs:518. Ground truth: probe b366_probe.js
// 18/18 (pins C1-C6). The boost sibling (Q0912) is name-only
// (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{clear_boost, ZenBoostsState};

fn dirty_state() -> ZenBoostsState {
    ZenBoostsState {
        zen_boosts_data: 3368581200,
        zen_boosts_complementary_rotation: 259,
        is_zen_boosts_inverted: true,
    }
}

fn clean_state() -> ZenBoostsState {
    ZenBoostsState {
        zen_boosts_data: 0,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    }
}

#[test]
fn unit_guard_skip() {
    // C1 — the guard skip: hasBc=false on a DIRTY state -> NO
    // writes (state untouched — :520-522), the return None.
    let mut state = dirty_state();
    let out = clear_boost(false, &mut state);
    assert!(out.is_none());
    assert_eq!(state.zen_boosts_data, 3368581200);
    assert_eq!(state.zen_boosts_complementary_rotation, 259);
    assert!(state.is_zen_boosts_inverted);
}

#[test]
fn unit_guard_pass() {
    // C2 — the guard pass: hasBc=true on a clean state -> the
    // writes run (idempotent — :523-525), the return the
    // written zero state.
    let mut state = clean_state();
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(clean_state()));
    assert_eq!(state, clean_state());
}

#[test]
fn behavioral_dirty_reset() {
    // C3 — the dirty reset: all three fields reset to 0/0/
    // false; the return mirrors the writes.
    let mut state = dirty_state();
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(clean_state()));
    assert_eq!(state.zen_boosts_data, 0);
    assert_eq!(state.zen_boosts_complementary_rotation, 0);
    assert!(!state.is_zen_boosts_inverted);
}

#[test]
fn purity_deterministic() {
    // C4 — purity: identical inputs, identical outputs (x2).
    let run = || {
        let mut state = ZenBoostsState {
            zen_boosts_data: 123,
            zen_boosts_complementary_rotation: 0,
            is_zen_boosts_inverted: false,
        };
        let out = clear_boost(true, &mut state);
        (out, state)
    };
    assert_eq!(run(), run());
}

#[test]
fn unit_three_writes() {
    // C5 — the three writes are ALL unconditional after the
    // guard (no partial write path exists — :523-525); the
    // return equals the written state.
    let mut state = dirty_state();
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(state));
    assert_eq!(
        (
            state.zen_boosts_data,
            state.zen_boosts_complementary_rotation,
            state.is_zen_boosts_inverted
        ),
        (0, 0, false)
    );
}

#[test]
fn edge_guard_repeats() {
    // C6 — the guard repeats: false, false skip (None, no
    // writes); then true writes (the guard is per-call, not
    // sticky).
    let mut state = ZenBoostsState {
        zen_boosts_data: 7,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    };
    assert!(clear_boost(false, &mut state).is_none());
    assert!(clear_boost(false, &mut state).is_none());
    assert_eq!(state.zen_boosts_data, 7);
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(clean_state()));
    assert_eq!(state, clean_state());
}

#[test]
fn edge_u32_max_reset() {
    // C7 — the u32 honesty: the accent values exceed i32::MAX
    // (:510 — the packed nscolor); the dirty data at the u32
    // ceiling resets to 0 like any other value.
    let mut state = ZenBoostsState {
        zen_boosts_data: u32::MAX,
        zen_boosts_complementary_rotation: i32::MAX,
        is_zen_boosts_inverted: true,
    };
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(clean_state()));
    assert_eq!(state.zen_boosts_data, 0);
}
