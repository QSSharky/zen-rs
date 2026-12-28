// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disconnectedCallback()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:98-106`
// (Q1666): the element-disconnector (the super leg + the CONDITIONAL
// debounce clear/nullify pair + the optional observer disconnect +
// the UNCONDITIONAL observer nullify). Pins from probe b267_probe.js
// (27/27 — Node host-language reimplementation).
use rewritten_rust::zen::library::sections::search_lifecycle::disconnected_callback;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_full_chain_order() {
    // D1: BOTH handles present — the FULL order: super -> clear ->
    // nullify-deb -> disconnect -> nullify-obs.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        Some(7),
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        Some(9),
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert_eq!(
        *calls.borrow(),
        vec!["super", "clear", "nullify-deb", "disconnect", "nullify-obs"]
    );
}

#[test]
fn edge_no_debounce_skips_clear_and_nullify() {
    // D2: debounce None — the clear + nullify-deb legs are SKIPPED
    // (the nullify-deb leg lives INSIDE the guard — the Q1683 contrast).
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        None,
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        Some(9),
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert_eq!(*calls.borrow(), vec!["super", "disconnect", "nullify-obs"]);
}

#[test]
fn edge_no_observer_skips_disconnect_only() {
    // D3: observer None — the optional chain skips ONLY the disconnect
    // leg; the debounce legs + the unconditional nullify-obs STILL run.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        Some(7),
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        None,
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert_eq!(
        *calls.borrow(),
        vec!["super", "clear", "nullify-deb", "nullify-obs"]
    );
}

#[test]
fn unit_both_null_unconditional_nullify_obs() {
    // D4: the QUIRK witness — with BOTH handles absent the
    // nullify-obs leg STILL fires (the `?.` chain guards ONLY the
    // disconnect; the final `= null` write is unconditional).
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        None,
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        None,
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert_eq!(*calls.borrow(), vec!["super", "nullify-obs"]);
}

#[test]
fn unit_handles_ride_verbatim() {
    // D5: the handles 42/43 ride VERBATIM into the clear/disconnect
    // legs (no transformation — the B317 probe D4 precedent).
    let got = RefCell::new(Vec::<u64>::new());
    disconnected_callback(
        || {},
        Some(42),
        |h: u64| got.borrow_mut().push(h),
        || {},
        Some(43),
        |h: u64| got.borrow_mut().push(h),
        || {},
    );
    assert_eq!(*got.borrow(), vec![42u64, 43u64]);
}

#[test]
fn unit_super_always_first() {
    // D6: the super leg fires FIRST in every shape (the base-class
    // leg — no guard precedes it).
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        Some(1),
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        Some(2),
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert_eq!(calls.borrow().first(), Some(&"super"));
}

#[test]
fn unit_debounce_nullify_inside_guard() {
    // The Q1683 CONTRAST pin: nullify-deb fires ONLY when the debounce
    // handle is present (Q1683's picker nullify was UNCONDITIONAL —
    // this family's debounce nullify is INSIDE the guard).
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || {},
        None,
        |_: u64| calls.borrow_mut().push("clear"),
        || calls.borrow_mut().push("nullify-deb"),
        None,
        |_: u64| calls.borrow_mut().push("disconnect"),
        || calls.borrow_mut().push("nullify-obs"),
    );
    assert!(!calls.borrow().contains(&"nullify-deb"));
}
