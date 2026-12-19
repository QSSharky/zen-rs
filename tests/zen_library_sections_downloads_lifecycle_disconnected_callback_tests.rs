// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `disconnectedCallback()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:95-102`
// (Q1530): the element-disconnector (the downloads lifecycle
// family). Pins from probe b320_probe.js (32/32 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::disconnected_callback;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_full_branch_order() {
    // DC1: everything present — the SIX-leg order.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        Some(11),
        |_: u64| calls.borrow_mut().push("remove_view"),
        || calls.borrow_mut().push("nullify_data"),
        Some(22),
        |_: u64| calls.borrow_mut().push("hide_popup"),
        |_: u64| calls.borrow_mut().push("remove_menu"),
        || calls.borrow_mut().push("nullify_menu"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        [
            "super",
            "remove_view",
            "nullify_data",
            "hide_popup",
            "remove_menu",
            "nullify_menu"
        ]
    );
}

#[test]
fn unit_both_absent_nullify_only() {
    // DC2: data AND menu absent — both chains SKIPPED, the two
    // nullify legs STILL run (3 legs).
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        None,
        |_: u64| calls.borrow_mut().push("remove_view"),
        || calls.borrow_mut().push("nullify_data"),
        None,
        |_: u64| calls.borrow_mut().push("hide_popup"),
        |_: u64| calls.borrow_mut().push("remove_menu"),
        || calls.borrow_mut().push("nullify_menu"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["super", "nullify_data", "nullify_menu"]
    );
}

#[test]
fn unit_data_only_branch() {
    // DC3: data present, menu absent — the remove_view leg fires,
    // both menu legs skip, both nullify legs run.
    let seen = RefCell::new(Vec::<u64>::new());
    disconnected_callback(
        || {},
        Some(7),
        |h: u64| seen.borrow_mut().push(h),
        || {},
        None,
        |_: u64| {},
        |_: u64| {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [7u64]);
}

#[test]
fn unit_menu_only_branch() {
    // DC3 mirror: data absent, menu present — the nullify_data leg
    // STILL runs; both menu legs fire with the SAME handle.
    let seen = RefCell::new(Vec::<u64>::new());
    disconnected_callback(
        || {},
        None,
        |_: u64| {},
        || {},
        Some(88),
        |h: u64| seen.borrow_mut().push(h),
        |h: u64| seen.borrow_mut().push(h),
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [88u64, 88u64]);
}

#[test]
fn unit_handles_verbatim() {
    // DC4: the handles ride VERBATIM into their legs (the same
    // menu handle into BOTH menu chains).
    let seen_data = RefCell::new(Vec::<u64>::new());
    let seen_menu = RefCell::new(Vec::<u64>::new());
    disconnected_callback(
        || {},
        Some(42),
        |h: u64| seen_data.borrow_mut().push(h),
        || {},
        Some(99),
        |h: u64| seen_menu.borrow_mut().push(h),
        |h: u64| seen_menu.borrow_mut().push(h),
        || {},
    );
    assert_eq!(seen_data.borrow().as_slice(), [42u64]);
    assert_eq!(seen_menu.borrow().as_slice(), [99u64, 99u64]);
}

#[test]
fn unit_nullify_unconditional_all_branches() {
    // DC5: the nullify legs fire in EVERY branch (present + absent).
    let (nd, nm) = (RefCell::new(0usize), RefCell::new(0usize));
    disconnected_callback(
        || {},
        Some(1),
        |_: u64| {},
        || *nd.borrow_mut() += 1,
        Some(2),
        |_: u64| {},
        |_: u64| {},
        || *nm.borrow_mut() += 1,
    );
    disconnected_callback(
        || {},
        None,
        |_: u64| {},
        || *nd.borrow_mut() += 1,
        None,
        |_: u64| {},
        |_: u64| {},
        || *nm.borrow_mut() += 1,
    );
    assert_eq!((*nd.borrow(), *nm.borrow()), (2, 2));
}

#[test]
fn unit_purity_x1000() {
    // DC7: the hook is PURE — 1000 runs of both branches.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        disconnected_callback(
            || calls.borrow_mut().push("s"),
            Some(1),
            |_: u64| calls.borrow_mut().push("rv"),
            || calls.borrow_mut().push("nd"),
            Some(2),
            |_: u64| calls.borrow_mut().push("hp"),
            |_: u64| calls.borrow_mut().push("rm"),
            || calls.borrow_mut().push("nm"),
        );
        assert_eq!(calls.borrow().len(), 6);
        let calls2 = RefCell::new(Vec::<&'static str>::new());
        disconnected_callback(
            || calls2.borrow_mut().push("s"),
            None,
            |_: u64| calls2.borrow_mut().push("rv"),
            || calls2.borrow_mut().push("nd"),
            None,
            |_: u64| calls2.borrow_mut().push("hp"),
            |_: u64| calls2.borrow_mut().push("rm"),
            || calls2.borrow_mut().push("nm"),
        );
        assert_eq!(
            calls2.borrow().as_slice(),
            ["s", "nd", "nm"],
            "the absent branch keeps 3 legs"
        );
    }
}
