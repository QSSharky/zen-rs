// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clearDragOverVisuals({ clearSplitDropIndicator = true } = {})` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:1568-1574` (Q1073 — size 7):
// the three-leg drag-over cleanup. Citation: ZenDragAndDrop.js:1568 —
// the queue row Q1073 (own line, exact, no range). Pins from probe
// b324_probe.js (74/74 — Node v24 host-language reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::clear_drag_over_visuals;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_true_all_three() {
    // V1: the indicator true — all three legs fire, in order.
    let seq = RefCell::new(Vec::new());
    clear_drag_over_visuals(
        true,
        || seq.borrow_mut().push("bg"),
        || seq.borrow_mut().push("split"),
        || seq.borrow_mut().push("pinned"),
    );
    assert_eq!(*seq.borrow(), vec!["bg", "split", "pinned"]);
}

#[test]
fn unit_false_skips_split() {
    // V2: the indicator false — the split leg is SKIPPED.
    let seq = RefCell::new(Vec::new());
    clear_drag_over_visuals(
        false,
        || seq.borrow_mut().push("bg"),
        || seq.borrow_mut().push("split"),
        || seq.borrow_mut().push("pinned"),
    );
    assert_eq!(*seq.borrow(), vec!["bg", "pinned"]);
}

#[test]
fn unit_order_background_split_pinned() {
    // V3: the order — background BEFORE split BEFORE pinned.
    let seq = RefCell::new(Vec::new());
    clear_drag_over_visuals(
        true,
        || seq.borrow_mut().push(0usize),
        || seq.borrow_mut().push(1usize),
        || seq.borrow_mut().push(2usize),
    );
    let order = seq.borrow();
    assert!(order[0] < order[1] && order[1] < order[2]);
}

#[test]
fn unit_counts_exact() {
    // V4: the true domain — each leg fires EXACTLY once.
    let counts = RefCell::new([0usize; 3]);
    clear_drag_over_visuals(
        true,
        || counts.borrow_mut()[0] += 1,
        || counts.borrow_mut()[1] += 1,
        || counts.borrow_mut()[2] += 1,
    );
    assert_eq!(*counts.borrow(), [1, 1, 1]);
}

#[test]
fn unit_false_split_zero() {
    // V5: the false domain — the split count is 0.
    let split = RefCell::new(0usize);
    clear_drag_over_visuals(false, || {}, || *split.borrow_mut() += 1, || {});
    assert_eq!(*split.borrow(), 0);
}

#[test]
fn unit_false_unconditional_legs() {
    // V-chain: the false domain — background + pinned STILL fire.
    let seq = RefCell::new(Vec::new());
    clear_drag_over_visuals(
        false,
        || seq.borrow_mut().push("bg"),
        || seq.borrow_mut().push("split"),
        || seq.borrow_mut().push("pinned"),
    );
    assert!(seq.borrow().contains(&"bg"));
    assert!(seq.borrow().contains(&"pinned"));
}

#[test]
fn unit_repeat_stability() {
    // V6: repeated calls — the same sequence each time.
    let seq = RefCell::new(Vec::new());
    for _ in 0..2 {
        clear_drag_over_visuals(
            false,
            || seq.borrow_mut().push("bg"),
            || seq.borrow_mut().push("split"),
            || seq.borrow_mut().push("pinned"),
        );
    }
    assert_eq!(*seq.borrow(), vec!["bg", "pinned", "bg", "pinned"]);
}

#[test]
fn unit_true_domain_repeat() {
    // V7: the true domain — repeated calls, full sequence each time.
    let seq = RefCell::new(Vec::new());
    for _ in 0..2 {
        clear_drag_over_visuals(
            true,
            || seq.borrow_mut().push("bg"),
            || seq.borrow_mut().push("split"),
            || seq.borrow_mut().push("pinned"),
        );
    }
    assert_eq!(
        *seq.borrow(),
        vec!["bg", "split", "pinned", "bg", "split", "pinned"]
    );
}
