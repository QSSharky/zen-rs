// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onEscape()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:269-275`
// (Q1677): the escape handler — the `!this.filtersOpen` guard ->
// `return false` (0 legs); else the PLAIN `filtersOpen = false` write
// via seam -> `return true` (the Q1700 shape mirror — the search
// family writes the field PLAINLY, no in-family close leg). Pins from
// probe b267_probe.js (27/27 — Node host-language reimplementation).
use rewritten_rust::zen::library::sections::search_lifecycle::on_escape;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_closed_returns_false() {
    // E1: the panel is closed — the guard fires, return false.
    let calls = RefCell::new(Vec::<&'static str>::new());
    let r = on_escape(false, |_: bool| calls.borrow_mut().push("write"));
    assert!(!r);
}

#[test]
fn unit_closed_no_write() {
    // E1b: the closed path performs ZERO write legs.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_escape(false, |_: bool| calls.borrow_mut().push("write"));
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_open_writes_and_returns_true() {
    // E2: the panel is open — the write leg fires + return true.
    let calls = RefCell::new(Vec::<&'static str>::new());
    let r = on_escape(true, |_: bool| calls.borrow_mut().push("write"));
    assert!(r);
    assert_eq!(*calls.borrow(), vec!["write"]);
}

#[test]
fn unit_write_value_is_false() {
    // The write seam receives EXACTLY false (this.filtersOpen = false
    // — the value witness, the B236/B238 family).
    let got = RefCell::new(Vec::<bool>::new());
    on_escape(true, |v: bool| got.borrow_mut().push(v));
    assert_eq!(*got.borrow(), vec![false]);
}

#[test]
fn unit_single_leg_when_open() {
    // E4: the open path performs EXACTLY ONE leg (the write).
    let calls = RefCell::new(0u32);
    on_escape(true, |_: bool| {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 1u32);
}

#[test]
fn unit_strict_bool_return() {
    // E3: the return is the STRICT JS bool (false / true — Rust bool
    // is strict; the witness pins the JS `return false` / `return true`
    // values, not 0/1 numbers).
    assert_eq!(on_escape(false, |_: bool| {}), false);
    assert_eq!(on_escape(true, |_: bool| {}), true);
}

#[test]
fn unit_stateless_same_output() {
    // The port is a PURE function of (filters_open, write seam) — the
    // SAME input yields the SAME output (no hidden state — the JS
    // filtersOpen field is host-side; the B236 truthiness family).
    let calls = RefCell::new(Vec::<&'static str>::new());
    let r1 = on_escape(true, |_: bool| calls.borrow_mut().push("write"));
    let r2 = on_escape(true, |_: bool| calls.borrow_mut().push("write"));
    assert_eq!((r1, r2), (true, true));
    assert_eq!(*calls.borrow(), vec!["write", "write"]);
}
