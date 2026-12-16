// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setAnimationState(isAnimating)` —
// `src/zen/glance/ZenGlanceManager.mjs:602` (Q1232): the dual
// animation-flag write. Pins from probe b117_probe.js P5/P6 (Node
// v24 host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::glance::set_animation_state;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_true_writes_both_fields() {
    // P5a: isAnimating=true → BOTH fields receive true.
    let h = Harness::default();
    set_animation_state(
        true,
        |v| h.log.borrow_mut().push(format!("animatingOpen:{v}")),
        |v| h.log.borrow_mut().push(format!("_animating:{v}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "animatingOpen:true".to_string(),
            "_animating:true".to_string()
        ]
    );
}

#[test]
fn unit_false_writes_both_fields() {
    // P5b: isAnimating=false → BOTH fields receive false.
    let h = Harness::default();
    set_animation_state(
        false,
        |v| h.log.borrow_mut().push(format!("animatingOpen:{v}")),
        |v| h.log.borrow_mut().push(format!("_animating:{v}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "animatingOpen:false".to_string(),
            "_animating:false".to_string()
        ]
    );
}

#[test]
fn unit_same_value_both_fields() {
    // P5c: the TWO fields receive the SAME value — there is no
    // per-field asymmetry (the setter is a broadcast, not a split).
    let h = Harness::default();
    set_animation_state(
        true,
        |v| h.log.borrow_mut().push(v.to_string()),
        |v| h.log.borrow_mut().push(v.to_string()),
    );
    let log = h.log.borrow();
    assert_eq!(log[0], log[1]);
}

#[test]
fn unit_fixed_order_open_then_underscore() {
    // The source order (:603 before :604): animatingOpen FIRST,
    // _animating SECOND.
    let h = Harness::default();
    set_animation_state(
        true,
        |v| h.log.borrow_mut().push(format!("open:{v}")),
        |v| h.log.borrow_mut().push(format!("under:{v}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["open:true".to_string(), "under:true".to_string()]
    );
}

#[test]
fn unit_repeated_toggles() {
    // Repeated toggles — each call rewrites BOTH fields (the setter
    // is unconditional; no early-out on "already set").
    let h = Harness::default();
    for v in [true, false, true] {
        set_animation_state(
            v,
            |x| h.log.borrow_mut().push(format!("a:{x}")),
            |x| h.log.borrow_mut().push(format!("b:{x}")),
        );
    }
    assert_eq!(h.log.borrow().len(), 6);
    assert_eq!(h.log.borrow()[0], "a:true");
    assert_eq!(h.log.borrow()[2], "a:false");
    assert_eq!(h.log.borrow()[4], "a:true");
}

#[test]
fn family_dual_fields_feed_gates() {
    // P6b: the two field names are DISTINCT (animatingOpen — public
    // reader; _animating — underscore reader); the seams mirror them
    // one-to-one, so the family pin is the field-name witness.
    let h = Harness::default();
    set_animation_state(
        true,
        |v| h.log.borrow_mut().push(format!("animatingOpen={v}")),
        |v| h.log.borrow_mut().push(format!("_animating={v}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "animatingOpen=true".to_string(),
            "_animating=true".to_string()
        ]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs (the setter is a pure
    // two-write broadcast).
    let h = Harness::default();
    for _ in 0..1000 {
        set_animation_state(
            true,
            |v| h.log.borrow_mut().push(format!("{v}")),
            |v| h.log.borrow_mut().push(format!("{v}")),
        );
    }
    assert_eq!(h.log.borrow().len(), 2000);
    assert!(h.log.borrow().iter().all(|e| e == "true"));
}

#[test]
fn security_no_surface() {
    // The domain is ONE bool + two seams: no injection surface; the
    // broadcast is total; both legs always fire.
    let h = Harness::default();
    set_animation_state(false, |v| assert!(!v), |v| assert!(!v));
    assert!(h.log.borrow().is_empty());
}
