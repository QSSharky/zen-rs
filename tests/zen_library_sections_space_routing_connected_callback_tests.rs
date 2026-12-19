// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `connectedCallback()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:60-63`
// (Q1682): the element-connector (the super + load hook trio). Pins
// from probe b317_probe.js (18/18 — Node v24 host-language
// reimplementation). The leading-`#` drops in the Rust names (the
// module convention).
use rewritten_rust::zen::library::sections::space_routing_lifecycle::connected_callback;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_super_first() {
    // C1: the super leg fires FIRST, the load leg SECOND.
    let calls = RefCell::new(Vec::<&'static str>::new());
    connected_callback(
        || calls.borrow_mut().push("super"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(calls.borrow().as_slice(), ["super", "load"]);
}

#[test]
fn unit_super_once() {
    // C2: the super leg fires EXACTLY ONCE.
    let n = RefCell::new(0usize);
    connected_callback(|| *n.borrow_mut() += 1, || {});
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_load_once() {
    // C2: the load leg fires EXACTLY ONCE.
    let n = RefCell::new(0usize);
    connected_callback(|| {}, || *n.borrow_mut() += 1);
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_no_guards_always_both() {
    // C2 blend: NO guards — both legs ALWAYS fire, on every call.
    for _ in 0..3 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        connected_callback(
            || calls.borrow_mut().push("super"),
            || calls.borrow_mut().push("load"),
        );
        assert_eq!(calls.borrow().as_slice(), ["super", "load"]);
    }
}

#[test]
fn unit_legs_independent() {
    // C4: the legs are independent closures — each records its own
    // event; repeat calls accumulate in order.
    let calls = RefCell::new(Vec::<&'static str>::new());
    connected_callback(
        || calls.borrow_mut().push("super"),
        || calls.borrow_mut().push("load"),
    );
    connected_callback(
        || calls.borrow_mut().push("super"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["super", "load", "super", "load"]
    );
}

#[test]
fn unit_load_leg_is_the_shared_trio_shape() {
    // G1 blend (per-function witness): the load leg carries the
    // SAME shape as the Q1686/Q1687 hooks — two zero-arg legs.
    let calls = RefCell::new(0usize);
    connected_callback(|| {}, || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_purity_x1000() {
    // C3: the hook is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        connected_callback(
            || calls.borrow_mut().push("super"),
            || calls.borrow_mut().push("load"),
        );
        assert_eq!(calls.borrow().as_slice(), ["super", "load"]);
    }
}
