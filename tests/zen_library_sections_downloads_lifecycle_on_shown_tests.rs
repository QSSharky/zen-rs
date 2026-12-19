// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `onShown()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:199-203`
// (Q1544): the shown hook (the downloads lifecycle family). Pins
// from probe b320_probe.js (32/32 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::on_shown;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_super_rebuild_request() {
    // OS1: the THREE-leg order — super, rebuild, request.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_shown(
        || calls.borrow_mut().push("super"),
        || calls.borrow_mut().push("rebuild"),
        || calls.borrow_mut().push("request"),
    );
    assert_eq!(calls.borrow().as_slice(), ["super", "rebuild", "request"]);
}

#[test]
fn unit_each_leg_once() {
    // OS2: each leg fires EXACTLY ONCE per show.
    let (a, b, c) = (
        RefCell::new(0usize),
        RefCell::new(0usize),
        RefCell::new(0usize),
    );
    on_shown(
        || *a.borrow_mut() += 1,
        || *b.borrow_mut() += 1,
        || *c.borrow_mut() += 1,
    );
    assert_eq!((*a.borrow(), *b.borrow(), *c.borrow()), (1, 1, 1));
}

#[test]
fn unit_repeat_show_refires_all() {
    // OS2 extension: a SECOND show re-fires ALL legs (the rebuild
    // is UNGUARDED — a fresh WeakSet on every show; stateless).
    let (a, b, c) = (
        RefCell::new(0usize),
        RefCell::new(0usize),
        RefCell::new(0usize),
    );
    for _ in 0..2 {
        on_shown(
            || *a.borrow_mut() += 1,
            || *b.borrow_mut() += 1,
            || *c.borrow_mut() += 1,
        );
    }
    assert_eq!((*a.borrow(), *b.borrow(), *c.borrow()), (2, 2, 2));
}

#[test]
fn unit_rebuild_before_request() {
    // The order within the tail pair: the rebuild leg PRECEDES the
    // request leg.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_shown(
        || {},
        || calls.borrow_mut().push("rebuild"),
        || calls.borrow_mut().push("request"),
    );
    assert_eq!(calls.borrow().as_slice(), ["rebuild", "request"]);
}

#[test]
fn unit_super_leg_first_independent() {
    // The super leg fires FIRST — independent of the tail legs.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_shown(|| calls.borrow_mut().push("super"), || {}, || {});
    assert_eq!(calls.borrow().as_slice(), ["super"]);
}

#[test]
fn unit_two_shows_full_sequence() {
    // The full sequence across two consecutive shows.
    let calls = RefCell::new(Vec::<&'static str>::new());
    for _ in 0..2 {
        on_shown(
            || calls.borrow_mut().push("s"),
            || calls.borrow_mut().push("r"),
            || calls.borrow_mut().push("q"),
        );
    }
    assert_eq!(calls.borrow().as_slice(), ["s", "r", "q", "s", "r", "q"]);
}

#[test]
fn unit_purity_x1000() {
    // OS3: the hook is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        on_shown(
            || calls.borrow_mut().push("s"),
            || calls.borrow_mut().push("r"),
            || calls.borrow_mut().push("q"),
        );
        assert_eq!(calls.borrow().as_slice(), ["s", "r", "q"]);
    }
}
