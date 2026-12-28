// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async onLibraryOpened()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:278-281`
// (Q1678): the library-opened hook — the `await this.updateComplete`
// leg (HOST-SIDE async — the port records the ORDER) + the
// `this.focusSearch()` leg. NO super leg (the Q1687 contrast — that
// hook chains the base first). Pins from probe b267_probe.js (27/27 —
// Node host-language reimplementation).
use rewritten_rust::zen::library::sections::search_lifecycle::on_library_opened;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_await_then_focus() {
    // O1: the leg order — await-update-complete BEFORE focus-search.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_opened(
        || calls.borrow_mut().push("await"),
        || calls.borrow_mut().push("focus"),
    );
    assert_eq!(*calls.borrow(), vec!["await", "focus"]);
}

#[test]
fn unit_both_legs_always() {
    // O2: NO guards — both legs ALWAYS fire (exactly two calls).
    let calls = RefCell::new(0u32);
    on_library_opened(|| *calls.borrow_mut() += 1, || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 2u32);
}

#[test]
fn unit_no_super_leg() {
    // O3: the Q1687 CONTRAST — exactly TWO entries, the first is the
    // await leg (no super leg precedes it).
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_opened(
        || calls.borrow_mut().push("await"),
        || calls.borrow_mut().push("focus"),
    );
    let c = calls.borrow();
    assert_eq!(c.len(), 2);
    assert_eq!(c.first(), Some(&"await"));
}

#[test]
fn unit_each_leg_exactly_once() {
    // Each seam fires EXACTLY once per call (no loop, no doubling).
    let awaits = RefCell::new(0u32);
    let focuses = RefCell::new(0u32);
    on_library_opened(|| *awaits.borrow_mut() += 1, || *focuses.borrow_mut() += 1);
    assert_eq!(*awaits.borrow(), 1u32);
    assert_eq!(*focuses.borrow(), 1u32);
}

#[test]
fn unit_repeated_call_repeats_sequence() {
    // Two calls — the sequence repeats (the port holds no state).
    let calls = RefCell::new(Vec::<&'static str>::new());
    for _ in 0..2 {
        on_library_opened(
            || calls.borrow_mut().push("await"),
            || calls.borrow_mut().push("focus"),
        );
    }
    assert_eq!(*calls.borrow(), vec!["await", "focus", "await", "focus"]);
}

#[test]
fn unit_seams_carry_no_data() {
    // Both seams are zero-argument FnOnce (the legs carry no payload —
    // the focus target is host-side: this.focusSearch() reads the
    // shadow-DOM input itself).
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_opened(
        || calls.borrow_mut().push("await-no-args"),
        || calls.borrow_mut().push("focus-no-args"),
    );
    assert_eq!(*calls.borrow(), vec!["await-no-args", "focus-no-args"]);
}

#[test]
fn unit_await_leg_is_first_effect() {
    // The await leg is the FIRST effect — a host that aborts the await
    // (updateComplete never settles) never reaches focus (the order
    // witness: await is pushed before focus even in a failing-await
    // shape — the port cannot express the abort; the HOST owns it).
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_opened(
        || {
            calls.borrow_mut().push("await-start");
            calls.borrow_mut().push("await-end");
        },
        || calls.borrow_mut().push("focus"),
    );
    assert_eq!(*calls.borrow(), vec!["await-start", "await-end", "focus"]);
}
