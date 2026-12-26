// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B228 (2026-12-27): backs queue Q2807 isGestureActive —
// original src/zen/spaces/ZenSpacesSwipe.mjs:329. Ground truth:
// probe b228_probe.js 19/19 (pins P2.1-P2.5). The commit sibling
// (Q2803 decideAction) is covered by
// zen_spaces_swipe_decide_action_tests.rs. Complexity 3 <= 20 —
// the floor-7 test set (the GOAL §3 rule); the 5 P2 pins fold into
// 7 tests (the ?. quirk gets the strongest witnesses). Cell/
// RefCell/Rc not needed (pure projection); bind-first discipline
// holds (b224/b225/b226/b227 lessons).
use rewritten_rust::zen::spaces::spaces_swipe::{is_gesture_active, SwipeStateFlag};

const ACTIVE: SwipeStateFlag = SwipeStateFlag {
    is_gesture_active: true,
};
const IDLE: SwipeStateFlag = SwipeStateFlag {
    is_gesture_active: false,
};

// P2.1: state present, flag true -> Some(true).
#[test]
fn t1_flag_true() {
    assert_eq!(is_gesture_active(Some(&ACTIVE)), Some(true));
}

// P2.2: state present, flag false -> Some(false) (NOT undefined).
#[test]
fn t2_flag_false() {
    assert_eq!(is_gesture_active(Some(&IDLE)), Some(false));
}

// P2.3: NULLISH state -> None — the OPTIONAL CHAIN propagates
// undefined, NOT Some(false).
#[test]
fn t3_nullish_propagates_none() {
    assert_eq!(is_gesture_active(None), None);
}

// P2.4: None and Some(false) are DISTINCT witnesses — the port
// must never collapse them.
#[test]
fn t4_none_distinct_from_false() {
    assert_ne!(is_gesture_active(None), Some(false));
    assert_eq!(is_gesture_active(None), None);
    assert_eq!(is_gesture_active(Some(&IDLE)), Some(false));
}

// P2.5: PURE — two identical calls equal.
#[test]
fn t5_pure_determinism() {
    let r1 = is_gesture_active(Some(&ACTIVE));
    let r2 = is_gesture_active(Some(&ACTIVE));
    assert_eq!(r1, r2);
    assert_eq!(r1, Some(true));
}

// The MINIMAL-SLICE design witness: the port PROJECTS the flag
// through the optional chain — both values map to themselves.
#[test]
fn t6_projection_identity() {
    for flag in [true, false] {
        let state = SwipeStateFlag {
            is_gesture_active: flag,
        };
        assert_eq!(is_gesture_active(Some(&state)), Some(flag));
    }
}

// The STRONGEST form of the ?. quirk: the port NEVER fabricates
// Some(false) from a nullish state — None stays None (the
// defensive chain is recorded, NOT fixed).
#[test]
fn t7_no_fabrication_under_none() {
    let r = is_gesture_active(None);
    assert!(
        r.is_none(),
        "nullish state must stay None — not Some(false)"
    );
}
