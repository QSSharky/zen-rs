// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onTextureMouseUp(event)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:637` (Q2416 — size 7):
// the preventDefault leg + the TWO VERBATIM document-listener
// removals (the symmetric pair of the Q2414 registrations); NO
// port-side state. Citation: ZenGradientGenerator.mjs:637 — the
// queue row Q2416 (own line, exact, no range). Pins from probe
// b336_probe.js 30/30 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::gradient_generator::on_texture_mouse_up;
use std::cell::RefCell;

// MU1: the leg order — prevent FIRST, then mousemove, then mouseup.
#[test]
fn up_leg_order() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_mouse_up(
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    assert_eq!(
        seq.borrow().clone(),
        vec![
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string()
        ]
    );
}

// MU2: the event literals VERBATIM — exactly two removes.
#[test]
fn up_literals_verbatim() {
    let evs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_mouse_up(|| {}, |e| evs.borrow_mut().push(e.to_string()));
    assert_eq!(
        evs.borrow().clone(),
        vec!["mousemove".to_string(), "mouseup".to_string()]
    );
}

// MU3: preventDefault fires EXACTLY once.
#[test]
fn up_prevent_once() {
    let n = RefCell::new(0u32);
    on_texture_mouse_up(|| *n.borrow_mut() += 1, |_| {});
    assert_eq!(*n.borrow(), 1);
}

// MU4: the repeat call — the sequence repeats.
#[test]
fn up_repeat_stable() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_mouse_up(
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    on_texture_mouse_up(
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    assert_eq!(
        seq.borrow().clone(),
        vec![
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string(),
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string()
        ]
    );
}

// MU5: the void shape — the function is a pure leg runner (the
// bare call completes; no state in, no state out).
#[test]
fn up_void_shape() {
    on_texture_mouse_up(|| {}, |_| {});
}

// MU6: the total legs = 3 (no extras).
#[test]
fn up_total_three_legs() {
    let n = RefCell::new(0u32);
    on_texture_mouse_up(|| *n.borrow_mut() += 1, |_| *n.borrow_mut() += 1);
    assert_eq!(*n.borrow(), 3);
}

// MU7: the interleave witness — the remove closures OBSERVE the
// prevent already fired (the order is strict).
#[test]
fn up_interleave_witness() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_mouse_up(
        || order.borrow_mut().push("prevent".to_string()),
        |e| {
            assert!(order.borrow().contains(&"prevent".to_string()));
            order.borrow_mut().push(e.to_string());
        },
    );
    assert_eq!(
        order.borrow().clone(),
        vec![
            "prevent".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string()
        ]
    );
}
