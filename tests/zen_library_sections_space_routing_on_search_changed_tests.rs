// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSearchChanged()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:76`
// (Q1685 — size 3): the space-routing-section search-changed
// handler — ONE render-schedule dispatch per search change
// (`requestUpdate` — MozLitElement base, host-side seam), NO
// return value. IDENTICAL SHAPE to the boosts twin (Q1513).
// Citation: ZenLibrarySpaceRoutingSection.mjs:76 — the queue row
// Q1685 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): the boosts twin (Q1513), the downloads
// limit-reset variant (Q1534), the history delegation (Q1602),
// the base empty hook (Q1661 —
// zen_library_on_search_changed_tests.rs) — their own binaries.
// Pins from probe b189_probe.js P1/P1-twin/Purity (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::space_routing::on_search_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch-counter model.
fn ref_handler(dispatches: &Cell<usize>) {
    dispatches.set(dispatches.get() + 1);
}

#[test]
fn unit_one_dispatch_per_call() {
    // P1: EXACTLY ONE render-schedule dispatch per search change.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_search_changed(&bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // P1: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin: binding the call as ()
    // compiles, or the port grew a value).
    let r: () = on_search_changed(&|| {});
    let _ = r;
}

#[test]
fn unit_dispatch_tracks_calls() {
    // P1: per-call, NOT per-section — the count tracks every call.
    let dispatches = Cell::new(0usize);
    for _ in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_search_changed(&bump);
    }
    assert_eq!(dispatches.get(), 100);
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch count equals the IN-TEST reference's.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for _ in 0..50 {
        let bump = || port.set(port.get() + 1);
        on_search_changed(&bump);
        ref_handler(&reference);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 50);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the count tracks calls exactly (the
    // port holds no state, no ordering dependence).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_search_changed(&bump);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn unit_family_twin_boosts_identical() {
    // Cluster pin (probe P1 twin): the IDENTICAL-SHAPE twin
    // (Q1513 — boosts, full-path sibling — the B174/B175
    // precedent) behaves identically: same dispatch count.
    let space = Cell::new(0usize);
    let boosts = Cell::new(0usize);
    for _ in 0..10 {
        let bump_a = || space.set(space.get() + 1);
        let bump_b = || boosts.set(boosts.get() + 1);
        on_search_changed(&bump_a);
        rewritten_rust::zen::library::sections::boosts::on_search_changed(&bump_b);
    }
    assert_eq!(space.get(), boosts.get());
    assert_eq!(space.get(), 10);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes ONLY the seam closure — no data
    // path exists; the closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin: if the port grew a data argument, the
    // zero-argument closure below would not compile). No DOM, no
    // FFI beyond the single injected dispatch, no panic.
    let ran = Cell::new(false);
    on_search_changed(&|| ran.set(true));
    assert!(ran.get());
}
