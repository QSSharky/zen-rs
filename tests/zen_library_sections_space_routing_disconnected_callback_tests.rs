// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `disconnectedCallback()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:65-70`
// (Q1683): the element-disconnector (the optional picker chain +
// the UNCONDITIONAL nullify + the timer cancel). Pins from probe
// b317_probe.js (18/18 — Node v24 host-language reimplementation).
use rewritten_rust::zen::library::sections::space_routing_lifecycle::disconnected_callback;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_full_chain() {
    // D1: the picker present — the FULL order: super -> remove ->
    // nullify -> cancel.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        Some(42),
        |_: u64| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("nullify"),
        || calls.borrow_mut().push("cancel"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["super", "remove", "nullify", "cancel"]
    );
}

#[test]
fn unit_null_picker_skips_remove_only() {
    // D2: a None picker (the `?.` chain broken) skips ONLY the
    // remove leg — the nullify + cancel legs STILL run.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        None,
        |_: u64| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("nullify"),
        || calls.borrow_mut().push("cancel"),
    );
    assert_eq!(calls.borrow().as_slice(), ["super", "nullify", "cancel"]);
}

#[test]
fn unit_picker_handle_verbatim() {
    // D4: the picker handle rides VERBATIM into the remove leg.
    let seen = RefCell::new(Vec::<u64>::new());
    disconnected_callback(
        || {},
        Some(42),
        |h: u64| seen.borrow_mut().push(h),
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [42u64]);
}

#[test]
fn unit_nullify_unconditional() {
    // D5: the nullify write leg fires EVEN for a None picker (the
    // Q1698 nullify-seam precedent — `this.#picker = null` is
    // unconditional in the original).
    let n = RefCell::new(0usize);
    disconnected_callback(|| {}, None, |_: u64| {}, || *n.borrow_mut() += 1, || {});
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_cancel_always_both_branches() {
    // D6: the cancel leg fires EXACTLY ONCE in BOTH picker branches.
    let a = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    disconnected_callback(|| {}, Some(7), |_: u64| {}, || {}, || *a.borrow_mut() += 1);
    disconnected_callback(|| {}, None, |_: u64| {}, || {}, || *b.borrow_mut() += 1);
    assert_eq!(*a.borrow(), 1);
    assert_eq!(*b.borrow(), 1);
}

#[test]
fn unit_super_fires_first() {
    // D1 blend: the super leg is ALWAYS first — even with a None
    // picker.
    let calls = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || calls.borrow_mut().push("super"),
        None,
        |_: u64| calls.borrow_mut().push("remove"),
        || calls.borrow_mut().push("nullify"),
        || calls.borrow_mut().push("cancel"),
    );
    let calls = calls.borrow();
    assert_eq!(calls[0], "super");
}

#[test]
fn unit_remove_once_when_picker_present() {
    // D1 blend: with the picker present, the remove leg fires
    // EXACTLY ONCE (no loop).
    let n = RefCell::new(0usize);
    disconnected_callback(|| {}, Some(9), |_: u64| *n.borrow_mut() += 1, || {}, || {});
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_both_branches_sequences() {
    // D2/D1 pair-witness: the two branches in ONE run — full chain
    // with the picker, short chain without it.
    let full = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || full.borrow_mut().push("super"),
        Some(1),
        |_: u64| full.borrow_mut().push("remove"),
        || full.borrow_mut().push("nullify"),
        || full.borrow_mut().push("cancel"),
    );
    let short = RefCell::new(Vec::<&'static str>::new());
    disconnected_callback(
        || short.borrow_mut().push("super"),
        None,
        |_: u64| short.borrow_mut().push("remove"),
        || short.borrow_mut().push("nullify"),
        || short.borrow_mut().push("cancel"),
    );
    assert_eq!(
        full.borrow().as_slice(),
        ["super", "remove", "nullify", "cancel"]
    );
    assert_eq!(short.borrow().as_slice(), ["super", "nullify", "cancel"]);
}

#[test]
fn unit_purity_x1000() {
    // D7: the hook is PURE — 1000 identical runs of BOTH branches.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        disconnected_callback(
            || calls.borrow_mut().push("s"),
            Some(7),
            |_: u64| calls.borrow_mut().push("r"),
            || calls.borrow_mut().push("n"),
            || calls.borrow_mut().push("c"),
        );
        assert_eq!(calls.borrow().as_slice(), ["s", "r", "n", "c"]);
        let calls2 = RefCell::new(Vec::<&'static str>::new());
        disconnected_callback(
            || calls2.borrow_mut().push("s"),
            None,
            |_: u64| calls2.borrow_mut().push("r"),
            || calls2.borrow_mut().push("n"),
            || calls2.borrow_mut().push("c"),
        );
        assert_eq!(calls2.borrow().as_slice(), ["s", "n", "c"]);
    }
}
