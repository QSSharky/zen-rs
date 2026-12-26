// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B228 (2026-12-27): backs queue Q2803 decideAction —
// original src/zen/spaces/ZenSpacesSwipe.mjs:251. Ground truth:
// probe b228_probe.js 19/19 (pins P1.1-P1.14). The commit sibling
// (Q2807 isGestureActive) is covered by
// zen_spaces_swipe_is_gesture_active_tests.rs. Complexity 17 <= 20
// — the floor-7 test set (the GOAL §3 rule); the 14 P1 pins fold
// into 7 tests. Cell/RefCell/Rc + join-discipline + bind-first
// applied from the start (b224/b225/b226/b227 lessons).
use rewritten_rust::zen::spaces::spaces_swipe::{decide_action, SwipeAction, SwipeAllowedActions};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

const BOTH: SwipeAllowedActions = SwipeAllowedActions {
    library: true,
    add_space: true,
};
const LIB_ONLY: SwipeAllowedActions = SwipeAllowedActions {
    library: true,
    add_space: false,
};
const ADD_ONLY: SwipeAllowedActions = SwipeAllowedActions {
    library: false,
    add_space: true,
};
const NONE_ALLOWED: SwipeAllowedActions = SwipeAllowedActions {
    library: false,
    add_space: false,
};

// The leg harness: set_action pushes the action name (as_str), the
// two start legs push their markers — ONE shared ordered log (the
// order witness: set BEFORE start, probe P1.14).
fn run(
    log: &Log,
    translate_x: f64,
    allowed: &SwipeAllowedActions,
    library_on_right: bool,
) -> Option<SwipeAction> {
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    decide_action(
        translate_x,
        allowed,
        library_on_right,
        move |a| l1.borrow_mut().push(a.as_str().to_string()),
        move || l2.borrow_mut().push("start-library".to_string()),
        move || l3.borrow_mut().push("start-add".to_string()),
    )
}

// P1.1 + P1.2 + P1.3: the FALSY gate — 0 / NaN / -0 -> None, NO
// legs (JS truthiness, NOT a strict == 0 compare).
#[test]
fn t1_falsy_zero_nan_negzero() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&log, 0.0, &BOTH, true), None, "0 is falsy");
    assert_eq!(run(&log, f64::NAN, &BOTH, true), None, "NaN is falsy");
    assert_eq!(run(&log, -0.0, &BOTH, true), None, "-0 is falsy");
    assert!(log.borrow().is_empty(), "the falsy gate fires NO legs");
}

// P1.4: INFINITY is TRUTHY — proceeds into the branch logic
// (towardsLibrary=false with library_on_right=true -> the addSpace
// branch fires).
#[test]
fn t2_infinity_truthy() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let r = run(&log, f64::INFINITY, &ADD_ONLY, true);
    assert_eq!(r, Some(SwipeAction::AddSpace));
    let entries = log.borrow().clone();
    assert_eq!(
        entries,
        vec!["add-space".to_string(), "start-add".to_string()]
    );
}

// P1.5 + P1.14: the LIBRARY branch — (-5, library, on_right=true)
// -> Some(Library); the set leg rides BEFORE the start leg (the
// original's write-then-call order preserved).
#[test]
fn t3_library_branch_order() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let r = run(&log, -5.0, &LIB_ONLY, true);
    assert_eq!(r, Some(SwipeAction::Library));
    let entries = log.borrow().clone();
    assert_eq!(
        entries,
        vec!["library".to_string(), "start-library".to_string()],
        "set_action rides BEFORE the start leg"
    );
}

// P1.6: the LIBRARY branch INVERTED — library_on_right=false flips
// the comparison (+5 is towards the library).
#[test]
fn t4_library_inverted() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let r = run(&log, 5.0, &LIB_ONLY, false);
    assert_eq!(r, Some(SwipeAction::Library));
    let entries = log.borrow().clone();
    assert_eq!(
        entries,
        vec!["library".to_string(), "start-library".to_string()]
    );
}

// P1.7: the ADD_SPACE branch — (+5, add_space, on_right=true) ->
// Some(AddSpace); set BEFORE start-add.
#[test]
fn t5_addspace_branch() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let r = run(&log, 5.0, &ADD_ONLY, true);
    assert_eq!(r, Some(SwipeAction::AddSpace));
    let entries = log.borrow().clone();
    assert_eq!(
        entries,
        vec!["add-space".to_string(), "start-add".to_string()]
    );
}

// P1.8 + P1.11: DIRECTION MISMATCH — allowed.addSpace BUT
// towardsLibrary -> the addSpace branch demands !towardsLibrary ->
// NO branch, NO fallback, NO legs; and nothing-allowed -> None.
#[test]
fn t6_direction_mismatch() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&log, -5.0, &ADD_ONLY, true), None, "mismatch -> None");
    assert_eq!(run(&log, -5.0, &NONE_ALLOWED, true), None, "none -> None");
    assert!(log.borrow().is_empty(), "mismatch/none fire NO legs");
}

// P1.9 + P1.10 + P1.12 + P1.13: branch PRECEDENCE (LIBRARY checked
// FIRST), VERBATIM literals (independent copy), PURE determinism.
#[test]
fn t7_precedence_literals_pure() {
    let log_a: Log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(
        run(&log_a, -5.0, &BOTH, true),
        Some(SwipeAction::Library),
        "both allowed + towards -> LIBRARY wins"
    );
    let log_b: Log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(
        run(&log_b, 5.0, &BOTH, true),
        Some(SwipeAction::AddSpace),
        "both allowed + !towards -> AddSpace"
    );
    assert_eq!(SwipeAction::Library.as_str(), "library");
    assert_eq!(SwipeAction::AddSpace.as_str(), "add-space");
    let r1 = run(&log_a, -5.0, &BOTH, true);
    let r2 = run(&log_a, -5.0, &BOTH, true);
    assert_eq!(r1, r2, "PURE — two identical runs equal");
    assert_eq!(r1, Some(SwipeAction::Library));
}
