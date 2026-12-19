// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onTextureWrapperWheel(event)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:561` (Q2412 — size 17):
// the trackpad-swipe accumulator with the idle-reset window and
// the TWO-part guard. Citation: ZenGradientGenerator.mjs:561 —
// the queue row Q2412 (own line, exact, no range). Pins from
// probe b335_probe.js 34/34 (Node host-language reimplementation;
// NOT original-code runs). IN-CLUSTER: the cycle leg is the
// same-batch Q2413 hub port.
use rewritten_rust::zen::spaces::gradient_generator::{
    on_texture_wrapper_wheel, TextureWheelState,
};
use std::cell::RefCell;

// The clock input (the B110 Date.now precedent — f64 ms).
const BIG: f64 = 1_000_000.0;

fn st(last_wheel: Option<f64>, delta: Option<f64>, last_cycle: Option<f64>) -> TextureWheelState {
    TextureWheelState {
        last_texture_wheel_event: last_wheel,
        texture_wheel_delta: delta,
        last_texture_cycle: last_cycle,
    }
}

// WH1: the FIRST call (lastWheel None → ?? 0): now-0 > 200 trips
// the reset; the delta accumulates from zero; the guard passes
// (|50| ≥ 40; the lastCycle None → now-0 not < 350).
#[test]
fn wheel_first_call_resets_and_cycles() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(st(None, None, None), BIG, 50.0, |s| {
        steps.borrow_mut().push(s)
    });
    assert_eq!(steps.borrow().clone(), vec![1]);
    assert_eq!(next.last_texture_wheel_event, Some(BIG));
    assert_eq!(next.texture_wheel_delta, Some(0.0)); // reset after cycle
    assert_eq!(next.last_texture_cycle, Some(BIG));
}

// WH2: within 200ms → NO reset; the delta accumulates (10+20=30);
// |30| < 40 → the early return (the cycle silent).
#[test]
fn wheel_accumulates_within_window() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(st(Some(BIG), Some(10.0), None), BIG + 100.0, 20.0, |s| {
        steps.borrow_mut().push(s)
    });
    assert_eq!(next.texture_wheel_delta, Some(30.0));
    assert!(steps.borrow().is_empty());
}

// WH3: |delta| < 40 → the early return (the delta WRITTEN, the
// cycle silent).
#[test]
fn wheel_small_delta_silent() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(
        st(Some(BIG), Some(0.0), Some(BIG - 1000.0)),
        BIG + 1000.0,
        39.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(next.texture_wheel_delta, Some(39.0));
    assert!(steps.borrow().is_empty());
}

// WH4: now - lastCycle < 350 → the early return.
#[test]
fn wheel_recent_cycle_silent() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(
        st(Some(BIG), Some(0.0), Some(BIG)),
        BIG + 349.0,
        50.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(next.texture_wheel_delta, Some(50.0));
    assert!(steps.borrow().is_empty());
}

// WH5: the positive cycle — step +1, the delta reset, the
// lastCycle written.
#[test]
fn wheel_positive_cycle() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(
        st(Some(BIG - 500.0), Some(0.0), Some(BIG - 1000.0)),
        BIG + 1000.0,
        50.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1]);
    assert_eq!(next.texture_wheel_delta, Some(0.0));
    assert_eq!(next.last_texture_cycle, Some(BIG + 1000.0));
}

// WH6: the negative cycle — step -1.
#[test]
fn wheel_negative_cycle() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(
        st(Some(BIG - 500.0), Some(0.0), Some(BIG - 1000.0)),
        BIG + 1000.0,
        -50.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![-1]);
    assert_eq!(next.texture_wheel_delta, Some(0.0));
}

// WH7: the boundary |delta| == 40 — NOT < 40 → the cycle fires
// (the strict <).
#[test]
fn wheel_boundary_40_cycles() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    on_texture_wrapper_wheel(
        st(Some(BIG - 500.0), Some(0.0), Some(BIG - 1000.0)),
        BIG + 1000.0,
        40.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1]);
}

// WH8: the boundary now-lastWheel == 200 — NOT > 200 → NO reset;
// the delta accumulates 10+30=40 → the guard passes → the cycle
// fires → the delta resets to 0.
#[test]
fn wheel_boundary_200_no_reset() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_wheel(
        st(Some(BIG), Some(10.0), Some(BIG - 1000.0)),
        BIG + 200.0,
        30.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1]);
    assert_eq!(next.texture_wheel_delta, Some(0.0));
}

// WH9: the boundary now-lastCycle == 350 — NOT < 350 → the cycle
// fires (the strict <).
#[test]
fn wheel_boundary_350_cycles() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    on_texture_wrapper_wheel(
        st(Some(BIG - 500.0), Some(0.0), Some(BIG)),
        BIG + 350.0,
        40.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1]);
}

// WH10: the lastWheel member is written on EVERY call (even the
// early-return path).
#[test]
fn wheel_last_event_always_written() {
    let next = on_texture_wrapper_wheel(
        st(Some(BIG), Some(0.0), Some(BIG)),
        BIG + 100.0,
        5.0,
        |_| {},
    );
    assert_eq!(next.last_texture_wheel_event, Some(BIG + 100.0));
}

// WH11: the accumulated delta across calls — the second call in
// the window continues the FIRST delta (30+30=60 ≥ 40 → cycle).
#[test]
fn wheel_delta_lifecycle() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let mid = on_texture_wrapper_wheel(
        st(Some(BIG), Some(0.0), Some(BIG - 1000.0)),
        BIG + 100.0,
        30.0,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(mid.texture_wheel_delta, Some(30.0));
    assert!(steps.borrow().is_empty());
    let last = on_texture_wrapper_wheel(mid, BIG + 200.0, 30.0, |s| steps.borrow_mut().push(s));
    assert_eq!(steps.borrow().clone(), vec![1]);
    assert_eq!(last.texture_wheel_delta, Some(0.0));
}
