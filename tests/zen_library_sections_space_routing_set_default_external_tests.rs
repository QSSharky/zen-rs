// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#setDefaultExternal()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:331-335`
// (Q1705): the default-external setter (the guard-free THREE-leg
// tail of the route-ops pair). Pins from probe b316_probe.js
// (17/17 — Node v24 host-language reimplementation; pairs with
// `remove_route`). The leading-`#` drops in the Rust name (the
// module convention).
use rewritten_rust::zen::library::sections::space_routing::set_default_external;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_leg_sequence() {
    // S1: the leg order — set -> save -> requestUpdate.
    let calls = RefCell::new(Vec::<&'static str>::new());
    set_default_external(
        "little-window",
        |_: &str| calls.borrow_mut().push("set"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("request"),
    );
    assert_eq!(calls.borrow().as_slice(), ["set", "save", "request"]);
}

#[test]
fn unit_route_type_verbatim() {
    // S2: the routeType rides VERBATIM into the manager leg.
    let seen = RefCell::new(Vec::<String>::new());
    set_default_external(
        "most-recent-space",
        |t: &str| seen.borrow_mut().push(t.to_string()),
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), ["most-recent-space"]);
}

#[test]
fn unit_all_legs_once() {
    // S3: NO guards — all three legs fire EXACTLY ONCE per call.
    let s = RefCell::new(0usize);
    let v = RefCell::new(0usize);
    let r = RefCell::new(0usize);
    set_default_external(
        "x",
        |_: &str| *s.borrow_mut() += 1,
        || *v.borrow_mut() += 1,
        || *r.borrow_mut() += 1,
    );
    assert_eq!(*s.borrow(), 1);
    assert_eq!(*v.borrow(), 1);
    assert_eq!(*r.borrow(), 1);
}

#[test]
fn unit_save_once() {
    // S4: the saveRoutes leg fires EXACTLY ONCE (the SHARED flow
    // with the Q1704 removeRoute pair).
    let saves = RefCell::new(0usize);
    set_default_external("x", |_: &str| {}, || *saves.borrow_mut() += 1, || {});
    assert_eq!(*saves.borrow(), 1);
}

#[test]
fn unit_no_guards_any_input() {
    // S3 blend: ANY routeType (empty, whitespace, special) runs all
    // three legs — there is no guard branch in the body.
    for input in ["", " ", "route with spaces & symbols!? "] {
        let calls = RefCell::new(0usize);
        set_default_external(input, |_: &str| {}, || *calls.borrow_mut() += 1, || {});
        assert_eq!(*calls.borrow(), 1, "input={input:?}");
    }
}

#[test]
fn unit_special_chars_verbatim() {
    // S6: special characters pass through VERBATIM.
    let seen = RefCell::new(Vec::<String>::new());
    set_default_external(
        "route with spaces & symbols!? ",
        |t: &str| seen.borrow_mut().push(t.to_string()),
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), ["route with spaces & symbols!? "]);
}

#[test]
fn unit_request_update_always_last() {
    // S1 blend: requestUpdate is ALWAYS the last leg — even when
    // the other legs record nothing else.
    let order = RefCell::new(Vec::<&'static str>::new());
    set_default_external(
        "x",
        |_: &str| order.borrow_mut().push("set"),
        || order.borrow_mut().push("save"),
        || order.borrow_mut().push("request"),
    );
    let order = order.borrow();
    assert_eq!(order[order.len() - 1], "request");
}

#[test]
fn unit_purity_x1000() {
    // S5: the action is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        set_default_external(
            "x",
            |_: &str| calls.borrow_mut().push("set"),
            || calls.borrow_mut().push("save"),
            || calls.borrow_mut().push("request"),
        );
        assert_eq!(calls.borrow().as_slice(), ["set", "save", "request"]);
    }
}
