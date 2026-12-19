// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B366 (2026-12-20): backs queue Q0912 boost — original
// ZenPGOTraining.sys.mjs:505. Ground truth: probe b366_probe.js
// 18/18 (pins B1-B8, W1-W3). The clearBoost sibling (Q0913) is
// name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{boost, clear_boost, ZenBoostsState, BOOST_ACCENTS};

fn clean_state() -> ZenBoostsState {
    ZenBoostsState {
        zen_boosts_data: 0,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    }
}

fn dirty_state() -> ZenBoostsState {
    ZenBoostsState {
        zen_boosts_data: 999,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    }
}

#[test]
fn edge_guard_skip() {
    // B1 — the guard skip: hasBc=false -> NO writes, settle
    // NEVER called (both legs skipped — :507-509), the clear
    // delegation never runs; the return None.
    let mut state = ZenBoostsState {
        zen_boosts_data: 55,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    };
    let calls = std::cell::Cell::new(0u32);
    let out = boost(1, false, &mut state, |_| calls.set(calls.get() + 1));
    assert!(out.is_none());
    assert_eq!(calls.get(), 0);
    assert_eq!(state.zen_boosts_data, 55);
}

#[test]
fn behavioral_zero_index() {
    // B2 — i=0: the transient accent BOOST_ACCENTS[0],
    // rotation 0, inversion false (the written-state return);
    // settle x2 (6, 6 — :513/:515); the FINAL state cleared.
    let mut state = clean_state();
    let seen = std::cell::RefCell::new(Vec::new());
    let out = boost(0, true, &mut state, |ms| seen.borrow_mut().push(ms));
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[0],
            zen_boosts_complementary_rotation: 0,
            is_zen_boosts_inverted: false,
        })
    );
    assert_eq!(*seen.borrow(), vec![6, 6]);
    assert_eq!(state, clean_state());
}

#[test]
fn behavioral_one() {
    // B3 — i=1: the transient accent[1], rotation (1*37)%360 =
    // 37, inversion 1%2===1 TRUE (:510-512 — the written-state
    // return).
    let mut state = clean_state();
    let out = boost(1, true, &mut state, |_| {});
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[1],
            zen_boosts_complementary_rotation: 37,
            is_zen_boosts_inverted: true,
        })
    );
}

#[test]
fn behavioral_two() {
    // B4 — i=2: accent[2], rotation 74, inversion false.
    let mut state = clean_state();
    let out = boost(2, true, &mut state, |_| {});
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[2],
            zen_boosts_complementary_rotation: 74,
            is_zen_boosts_inverted: false,
        })
    );
}

#[test]
fn behavioral_wrap() {
    // B5 — i=3 WRAPS: 3 % 3 = 0 -> accent[0]; rotation
    // (3*37)%360 = 111; inversion 3%2===1 TRUE.
    let mut state = clean_state();
    let out = boost(3, true, &mut state, |_| {});
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[0],
            zen_boosts_complementary_rotation: 111,
            is_zen_boosts_inverted: true,
        })
    );
}

#[test]
fn behavioral_settle_order() {
    // B6 — the settle ORDER: two calls, each with the VERBATIM
    // 6 (:513/:515); the written-state return carries the
    // TRANSIENT values while the FINAL state is the CLEARED
    // one (:514 delegation runs BETWEEN the two settles).
    let mut state = clean_state();
    let seen = std::cell::RefCell::new(Vec::new());
    let out = boost(1, true, &mut state, |ms| seen.borrow_mut().push(ms));
    assert_eq!(*seen.borrow(), vec![6, 6]);
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[1],
            zen_boosts_complementary_rotation: 37,
            is_zen_boosts_inverted: true,
        })
    );
    assert_eq!(state, clean_state());
}

#[test]
fn behavioral_formulas() {
    // B7 — the formulas: i=10 -> rotation (10*37)%360 = 10
    // (370 wraps), inversion 10%2===1 FALSE, accent index
    // 10%3 = 1 (:511/:512 VERBATIM 37/360/2).
    let mut state = clean_state();
    let out = boost(10, true, &mut state, |_| {});
    assert_eq!(
        out,
        Some(ZenBoostsState {
            zen_boosts_data: BOOST_ACCENTS[1],
            zen_boosts_complementary_rotation: 10,
            is_zen_boosts_inverted: false,
        })
    );
}

#[test]
fn purity_deterministic() {
    // B8 — purity: identical inputs, identical returns + settle
    // sequences (x2).
    let run = || {
        let mut state = clean_state();
        let seen = std::cell::RefCell::new(Vec::new());
        let out = boost(2, true, &mut state, |ms| seen.borrow_mut().push(ms));
        let seen_vec = seen.borrow().clone();
        (out, seen_vec, state)
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_delegation_equivalence() {
    // W1 — family independence: the standalone clear and the
    // boost final state produce the IDENTICAL cleared state
    // (the :514 delegation is faithful).
    let mut s1 = dirty_state();
    let alone = clear_boost(true, &mut s1);
    let mut s2 = dirty_state();
    let _ = boost(1, true, &mut s2, |_| {});
    assert_eq!(s1, s2);
    assert_eq!(alone, Some(clean_state()));
}

#[test]
fn purity_family() {
    // W2 — family purity: the whole family x2 identical on
    // fresh states (deep equal).
    let run = || {
        let mut a = clean_state();
        let mut b = clean_state();
        let oa = boost(1, true, &mut a, |_| {});
        let ob = clear_boost(true, &mut b);
        (oa, ob, a, b)
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_state_handoff() {
    // W3 — the state hand-off: boost (final cleared) followed
    // by the standalone clear -> the SAME cleared state
    // (idempotent re-clear).
    let mut state = clean_state();
    let _ = boost(3, true, &mut state, |_| {});
    assert_eq!(state, clean_state());
    let out = clear_boost(true, &mut state);
    assert_eq!(out, Some(clean_state()));
    assert_eq!(state, clean_state());
}
