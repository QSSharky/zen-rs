// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getNextDissolveEffect()` (the leading-`#`
// private convention DROPPED, B171) —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:78` (Q0648 — size 15, ASYNC:
// the B205/B257 host-resolved-seam convention). Pins from probe
// b270_probe.js D1–D7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::get_next_dissolve_effect;
use std::cell::RefCell;

const EFFECT_HANDLE: u64 = 777;

fn run_dissolve(
    document: u64,
    current: usize,
    pool_len: usize,
    pool_size: usize,
    log: &RefCell<Vec<String>>,
) -> u64 {
    get_next_dissolve_effect(
        document,
        current,
        pool_len,
        pool_size,
        |doc| {
            log.borrow_mut().push(format!("create({doc})"));
            100
        },
        |e| log.borrow_mut().push(format!("initialize({e})")),
        |e| log.borrow_mut().push(format!("push({e})")),
        |i| log.borrow_mut().push(format!("set_current({i})")),
        |i| {
            log.borrow_mut().push(format!("get({i})"));
            EFFECT_HANDLE
        },
    )
}

#[test]
fn unit_index_below_len_no_ctor() {
    // D1: index < poolLen → NO ctor legs; rotation + get only.
    let log = RefCell::new(Vec::<String>::new());
    let r = run_dissolve(42, 2, 5, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_current(3)", "get(2)"],
        "the no-ctor path legs"
    );
    assert_eq!(r, EFFECT_HANDLE, "the pool_get return flows out");
}

#[test]
fn unit_index_at_len_ctor_chain() {
    // D2: index >= poolLen → create(document) → initialize → push, then
    // the rotation (the FIXED ctor-chain order).
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(42, 5, 5, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "create(42)",
            "initialize(100)",
            "push(100)",
            "set_current(1)",
            "get(5)",
        ],
        "the ctor chain then the rotation"
    );
}

#[test]
fn unit_capture_before_write() {
    // D3 (QUIRK): returnIndex captured BEFORE the index write — get() sees
    // the ORIGINAL index, set_current() sees the rotated one.
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(42, 3, 10, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_current(4)", "get(3)"],
        "the capture precedes the write"
    );
}

#[test]
fn unit_modulo_wrap() {
    // D4: the modulo rotation wraps — index 4 of pool 5 → next 0.
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(42, 4, 5, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_current(0)", "get(4)"],
        "the modulo wrap"
    );
}

#[test]
fn edge_boundaries() {
    // D5: the two boundaries — index == poolLen → the ctor branch;
    // index == poolLen-1 → the wrap (no ctor).
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(42, 5, 5, 5, &log);
    assert_eq!(log.borrow()[0], "create(42)", "index == poolLen → ctor");
    let log2 = RefCell::new(Vec::<String>::new());
    run_dissolve(42, 4, 5, 5, &log2);
    assert_eq!(
        log2.borrow()[0],
        "set_current(0)",
        "index == poolLen-1 → wrap, no ctor"
    );
}

#[test]
fn unit_effect_identity_flow() {
    // D6: the created effect (handle 100) flows VERBATIM through
    // initialize + push (the identity).
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(9, 0, 0, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "create(9)",
            "initialize(100)",
            "push(100)",
            "set_current(1)",
            "get(0)",
        ],
        "the effect identity flows through the chain"
    );
}

#[test]
fn unit_return_value_passthrough() {
    // D1-return: the pool_get result is the function return (the async
    // return rides the plain u64 — the B205 precedent).
    let log = RefCell::new(Vec::<String>::new());
    let r = run_dissolve(42, 1, 3, 5, &log);
    assert_eq!(r, EFFECT_HANDLE, "the pool_get value returns out");
    assert_eq!(log.borrow().last().expect("legs exist"), "get(1)");
}

#[test]
fn purity_1000_calls() {
    // D7: 1000 non-ctor calls (current cycling 0..4 of pool 5) — TWO legs
    // each (set_current + get) — the total effect count.
    let log = RefCell::new(Vec::<String>::new());
    for i in 0..1000_usize {
        run_dissolve(42, i % 5, 5, 5, &log);
    }
    assert_eq!(log.borrow().len(), 2000, "2 legs × 1000 calls");
}
