// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B364 (2026-12-20): backs queue Q1429 step — original
// src/zen/library/ZenLibraryMediaPreview.mjs:357. Ground
// truth: probe b364_probe.js 21/21 (pins S1-S10). The hidden
// sibling (Q2221) is name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::media_preview::step;

#[test]
fn behavioral_forward_step() {
    // S1 — the in-range forward step: Some(1), both legs fire.
    let legs = std::cell::RefCell::new(Vec::new());
    let out = step(
        1,
        0,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!(out, Some(1));
    assert_eq!(*legs.borrow(), vec!["t", "s"]);
}

#[test]
fn behavioral_backward_step() {
    // S2 — the in-range backward step: Some(4), both legs fire.
    let legs = std::cell::RefCell::new(Vec::new());
    let out = step(
        -1,
        5,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!(out, Some(4));
    assert_eq!(*legs.borrow(), vec!["t", "s"]);
}

#[test]
fn behavioral_upper_reject() {
    // S3 — the upper-bound REJECT: next == len (5 >= 5) — None,
    // NO legs (the early return skips :362-364).
    let legs = std::cell::RefCell::new(Vec::new());
    let out = step(
        1,
        4,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!(out, None);
    assert!(legs.borrow().is_empty());
}

#[test]
fn behavioral_lower_reject() {
    // S4 — the lower-bound REJECT: next == -1 — None, NO legs.
    let legs = std::cell::RefCell::new(Vec::new());
    let out = step(
        -1,
        0,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!(out, None);
    assert!(legs.borrow().is_empty());
}

#[test]
fn behavioral_boundary_accept() {
    // S5 — the boundary: next == len-1 (4) ACCEPTS (the >=
    // bound is the exclusive end — :360).
    assert_eq!(step(1, 3, 5, || {}, || {}), Some(4));
}

#[test]
fn edge_empty_list() {
    // S6 — the empty list: len 0 — every next >= 0 REJECTS.
    assert_eq!(step(0, 0, 0, || {}, || {}), None);
}

#[test]
fn behavioral_delta_zero_reaccepts() {
    // S7 — delta 0 RE-ACCEPTS the current index (QUIRK: no
    // strict inequality — :359-360 pass for next == index).
    let legs = std::cell::Cell::new(0u32);
    let out = step(
        0,
        2,
        5,
        || legs.set(legs.get() + 1),
        || legs.set(legs.get() + 1),
    );
    assert_eq!(out, Some(2));
    assert_eq!(legs.get(), 2);
}

#[test]
fn behavioral_leg_order() {
    // S8 — the leg ORDER: thumb_for BEFORE show (:363-364).
    let legs = std::cell::RefCell::new(Vec::new());
    step(
        1,
        0,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!(*legs.borrow(), vec!["t", "s"]);
}

#[test]
fn purity_deterministic() {
    // S9 — purity: identical inputs, identical outputs (x2).
    assert_eq!(step(1, 2, 5, || {}, || {}), Some(3));
    assert_eq!(step(1, 2, 5, || {}, || {}), step(1, 2, 5, || {}, || {}));
}

#[test]
fn behavioral_large_deltas() {
    // S10 — the large deltas: both bounds reject far outside,
    // no legs fire.
    let legs = std::cell::RefCell::new(Vec::new());
    let a = step(
        100,
        0,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    let b = step(
        -100,
        4,
        5,
        || legs.borrow_mut().push("t"),
        || legs.borrow_mut().push("s"),
    );
    assert_eq!((a, b), (None, None));
    assert!(legs.borrow().is_empty());
}
