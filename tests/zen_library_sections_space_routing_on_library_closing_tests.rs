// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `onLibraryClosing()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:258-263`
// (Q1699): the library-closing hook (the OPTIONAL super call +
// the THREE unconditional legs — the lifecycle-family closer).
// Pins from probe b319_probe.js (7/7 — Node v24 host-language
// reimplementation; FIRST run).
use rewritten_rust::zen::library::sections::space_routing_lifecycle::on_library_closing;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_present_super_full_order() {
    // C1: the super present — the order super -> cancel -> write
    // -> nullify.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_closing(
        Some(|| calls.borrow_mut().push("super")),
        || calls.borrow_mut().push("cancel"),
        |_: bool| calls.borrow_mut().push("write"),
        || calls.borrow_mut().push("nullify"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["super", "cancel", "write", "nullify"]
    );
}

#[test]
fn unit_absent_super_skips_only_super() {
    // C2: the super ABSENT (None — the base class lacks the
    // method) — the super leg is SKIPPED, the other three legs
    // STILL run.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_library_closing(
        None::<fn()>,
        || calls.borrow_mut().push("cancel"),
        |_: bool| calls.borrow_mut().push("write"),
        || calls.borrow_mut().push("nullify"),
    );
    assert_eq!(calls.borrow().as_slice(), ["cancel", "write", "nullify"]);
}

#[test]
fn unit_write_receives_false_verbatim() {
    // C4: the w-seam receives the VERBATIM false literal
    // (port-side — the Q1701 close_form precedent).
    let seen = RefCell::new(Vec::<bool>::new());
    on_library_closing(
        None::<fn()>,
        || {},
        |v: bool| seen.borrow_mut().push(v),
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [false]);
}

#[test]
fn unit_unconditional_legs_both_branches() {
    // C5: the THREE unconditional legs fire EXACTLY ONCE in BOTH
    // super branches (present + absent).
    let (a, b, c) = (
        RefCell::new(0usize),
        RefCell::new(0usize),
        RefCell::new(0usize),
    );
    on_library_closing(
        Some(|| {}),
        || *a.borrow_mut() += 1,
        |_: bool| *b.borrow_mut() += 1,
        || *c.borrow_mut() += 1,
    );
    let (d, e, f) = (
        RefCell::new(0usize),
        RefCell::new(0usize),
        RefCell::new(0usize),
    );
    on_library_closing(
        None::<fn()>,
        || *d.borrow_mut() += 1,
        |_: bool| *e.borrow_mut() += 1,
        || *f.borrow_mut() += 1,
    );
    assert_eq!((*a.borrow(), *b.borrow(), *c.borrow()), (1, 1, 1));
    assert_eq!((*d.borrow(), *e.borrow(), *f.borrow()), (1, 1, 1));
}

#[test]
fn unit_super_once_when_present() {
    // C6: the super leg fires EXACTLY ONCE when present (no loop,
    // no double call).
    let n = RefCell::new(0usize);
    on_library_closing(Some(|| *n.borrow_mut() += 1), || {}, |_: bool| {}, || {});
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_nullify_always_fires() {
    // C5 blend: the nullify leg (draft = null — the Q1698
    // precedent) fires in BOTH branches — it is unconditional.
    let n1 = RefCell::new(0usize);
    on_library_closing(Some(|| {}), || {}, |_: bool| {}, || *n1.borrow_mut() += 1);
    let n2 = RefCell::new(0usize);
    on_library_closing(None::<fn()>, || {}, |_: bool| {}, || *n2.borrow_mut() += 1);
    assert_eq!(*n1.borrow(), 1);
    assert_eq!(*n2.borrow(), 1);
}

#[test]
fn unit_purity_x1000() {
    // C7: the hook is PURE — 1000 identical runs of both branches.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        on_library_closing(
            Some(|| calls.borrow_mut().push("s")),
            || calls.borrow_mut().push("c"),
            |_: bool| calls.borrow_mut().push("w"),
            || calls.borrow_mut().push("n"),
        );
        assert_eq!(calls.borrow().as_slice(), ["s", "c", "w", "n"]);
        let calls2 = RefCell::new(Vec::<&'static str>::new());
        on_library_closing(
            None::<fn()>,
            || calls2.borrow_mut().push("c"),
            |_: bool| calls2.borrow_mut().push("w"),
            || calls2.borrow_mut().push("n"),
        );
        assert_eq!(calls2.borrow().as_slice(), ["c", "w", "n"]);
    }
}
