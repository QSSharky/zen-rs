// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#destroyElement()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:292-299`
// (Q2583): the element-destroyer (the swipe-add family). Pins
// from probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::destroy_element;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_and_handles_verbatim() {
    // DE1: the removes PRECEDE the nullifies; the handles ride
    // VERBATIM (7/9).
    let legs = RefCell::new(Vec::<String>::new());
    destroy_element(
        7,
        9,
        |h: u64| legs.borrow_mut().push(format!("el-remove:{h}")),
        |h: u64| legs.borrow_mut().push(format!("grad-remove:{h}")),
        || legs.borrow_mut().push("nullify:element".to_string()),
        || legs.borrow_mut().push("nullify:badge".to_string()),
        || legs.borrow_mut().push("nullify:arc".to_string()),
        || legs.borrow_mut().push("nullify:gradient".to_string()),
    );
    assert_eq!(
        legs.borrow().as_slice(),
        [
            "el-remove:7",
            "grad-remove:9",
            "nullify:element",
            "nullify:badge",
            "nullify:arc",
            "nullify:gradient"
        ]
    );
}

#[test]
fn unit_zero_handles_pass_unguarded() {
    // DE2: the 0 handle passes through (the JS call is
    // UNCONDITIONAL — no optional chaining).
    let legs = RefCell::new(Vec::<String>::new());
    destroy_element(
        0,
        0,
        |h: u64| legs.borrow_mut().push(format!("el:{h}")),
        |h: u64| legs.borrow_mut().push(format!("grad:{h}")),
        || {},
        || {},
        || {},
        || {},
    );
    assert_eq!(legs.borrow().as_slice(), ["el:0", "grad:0"]);
}

#[test]
fn unit_nullify_count_four() {
    // DE3: each nullify fires EXACTLY once (four total).
    let nullifies = RefCell::new(0usize);
    destroy_element(
        1,
        2,
        |_: u64| {},
        |_: u64| {},
        || *nullifies.borrow_mut() += 1,
        || *nullifies.borrow_mut() += 1,
        || *nullifies.borrow_mut() += 1,
        || *nullifies.borrow_mut() += 1,
    );
    assert_eq!(*nullifies.borrow(), 4);
}

#[test]
fn unit_removes_before_nullifies() {
    // DE1 chain: the position witness — both removes land in the
    // FIRST two slots.
    let order = RefCell::new(Vec::<String>::new());
    destroy_element(
        3,
        4,
        |_: u64| order.borrow_mut().push("remove".to_string()),
        |_: u64| order.borrow_mut().push("remove".to_string()),
        || order.borrow_mut().push("nullify".to_string()),
        || order.borrow_mut().push("nullify".to_string()),
        || order.borrow_mut().push("nullify".to_string()),
        || order.borrow_mut().push("nullify".to_string()),
    );
    let legs = order.borrow();
    assert_eq!(legs[0], "remove");
    assert_eq!(legs[1], "remove");
    assert_eq!(legs[2], "nullify");
}

#[test]
fn unit_distinct_handles_rides() {
    // The two handles stay DISTINCT in their legs (no swap).
    let seen = RefCell::new(Vec::<u64>::new());
    destroy_element(
        11,
        22,
        |h: u64| seen.borrow_mut().push(h),
        |h: u64| seen.borrow_mut().push(h),
        || {},
        || {},
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [11u64, 22u64]);
}

#[test]
fn unit_leg_count_six() {
    // Exactly SIX legs per call (2 removes + 4 nullifies).
    let n = RefCell::new(0usize);
    destroy_element(
        1,
        2,
        |_: u64| *n.borrow_mut() += 1,
        |_: u64| *n.borrow_mut() += 1,
        || *n.borrow_mut() += 1,
        || *n.borrow_mut() += 1,
        || *n.borrow_mut() += 1,
        || *n.borrow_mut() += 1,
    );
    assert_eq!(*n.borrow(), 6);
}

#[test]
fn unit_purity_x1000() {
    // DE4: the destroyer is PURE per handles — 1000 runs.
    for _ in 0..1000 {
        let n = RefCell::new(0usize);
        destroy_element(
            7,
            9,
            |_: u64| *n.borrow_mut() += 1,
            |_: u64| *n.borrow_mut() += 1,
            || *n.borrow_mut() += 1,
            || *n.borrow_mut() += 1,
            || *n.borrow_mut() += 1,
            || *n.borrow_mut() += 1,
        );
        assert_eq!(*n.borrow(), 6);
    }
}
