// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#removeRoute()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:319-326`
// (Q1704): the route remover with the guarded closeForm leg. Pins
// from probe b316_probe.js (17/17 — Node v24 host-language
// reimplementation; pairs with `set_default_external`). The
// leading-`#` drops in the Rust name (the module convention).
use rewritten_rust::zen::library::sections::space_routing::remove_route;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_matching_draft_closes_form() {
    // R1: the draft id MATCHES the route id — the closeForm leg
    // fires between save and load.
    let calls = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "r1",
        Some("r1"),
        |_: &str| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("close"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["remove", "save", "close", "load"]
    );
}

#[test]
fn unit_mismatched_draft_no_close() {
    // R2: the draft id DIFFERS — the closeForm leg NEVER runs; the
    // strict === comparison keeps it out.
    let calls = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "r1",
        Some("r2"),
        |_: &str| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("close"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(calls.borrow().as_slice(), ["remove", "save", "load"]);
}

#[test]
fn unit_absent_draft_no_close() {
    // R3: the draft is ABSENT (the host-resolved `?.` chain — None)
    // — JS `undefined === id` is false, so the closeForm leg NEVER
    // runs.
    let calls = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "r1",
        None,
        |_: &str| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("close"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(calls.borrow().as_slice(), ["remove", "save", "load"]);
}

#[test]
fn unit_route_id_verbatim() {
    // R4: the route id rides VERBATIM into the manager leg.
    let seen = RefCell::new(Vec::<String>::new());
    remove_route(
        "zen-route-42",
        None,
        |id: &str| seen.borrow_mut().push(id.to_string()),
        || {},
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), ["zen-route-42"]);
}

#[test]
fn unit_save_once() {
    // R5: the saveRoutes leg fires EXACTLY ONCE per call.
    let saves = RefCell::new(0usize);
    remove_route(
        "r1",
        Some("r1"),
        |_: &str| {},
        || *saves.borrow_mut() += 1,
        || {},
        || {},
    );
    assert_eq!(*saves.borrow(), 1);
}

#[test]
fn unit_load_last_in_both_branches() {
    // R6: the load leg fires EXACTLY ONCE per call and ALWAYS LAST
    // — in both the match and the no-match branch.
    let calls_a = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "r1",
        Some("r1"),
        |_: &str| {},
        || {},
        || calls_a.borrow_mut().push("close"),
        || calls_a.borrow_mut().push("load"),
    );
    let calls_b = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "r1",
        Some("x"),
        |_: &str| {},
        || {},
        || calls_b.borrow_mut().push("close"),
        || calls_b.borrow_mut().push("load"),
    );
    assert_eq!(calls_a.borrow().as_slice(), ["close", "load"]);
    assert_eq!(calls_b.borrow().as_slice(), ["load"]);
}

#[test]
fn unit_empty_id_strict_comparison() {
    // R7: the empty id COMPARES STRICTLY — equal empties match, a
    // space does not.
    let calls = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "",
        Some(""),
        |_: &str| calls.borrow_mut().push("remove"),
        || {},
        || calls.borrow_mut().push("close"),
        || {},
    );
    assert_eq!(calls.borrow().as_slice(), ["remove", "close"]);
    let calls2 = RefCell::new(Vec::<&'static str>::new());
    remove_route(
        "",
        Some(" "),
        |_: &str| {},
        || {},
        || calls2.borrow_mut().push("close"),
        || {},
    );
    assert!(calls2.borrow().is_empty());
}

#[test]
fn unit_purity_x1000() {
    // R8: the action is PURE — 1000 identical runs of both branches.
    for _ in 0..1000 {
        let close = RefCell::new(0usize);
        remove_route(
            "r1",
            Some("r1"),
            |_: &str| {},
            || {},
            || *close.borrow_mut() += 1,
            || {},
        );
        assert_eq!(*close.borrow(), 1);
        let close2 = RefCell::new(0usize);
        remove_route(
            "r1",
            None,
            |_: &str| {},
            || {},
            || *close2.borrow_mut() += 1,
            || {},
        );
        assert_eq!(*close2.borrow(), 0);
    }
}
