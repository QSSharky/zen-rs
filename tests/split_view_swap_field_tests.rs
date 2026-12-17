// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_swapField(fieldName, obj1, obj2)` —
// the leading-`_` convention DROPPED (B171/B202 precedent) —
// `src/zen/split-view/ZenViewSplitter.mjs:1111` (Q2835 — size 5):
// read1 → read2 → write1 → write2 (the swap). Citation:
// ZenViewSplitter.mjs:1111 — the queue row Q2835 (own line, exact,
// no range). Pins from probe b203_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::split_view::swap_field;
use std::cell::RefCell;

/// The IN-TEST reference — an independent 4-step swap model.
fn ref_swap(store_a: &mut String, store_b: &mut String) {
    // JS: const swap = obj1[fieldName];
    let swap = store_a.clone();
    // JS: obj1[fieldName] = obj2[fieldName];
    let tmp = store_b.clone();
    *store_a = tmp;
    // JS: obj2[fieldName] = swap;
    *store_b = swap;
}

#[test]
fn unit_order_read_read_write_write() {
    // P1 order witness: the FOUR-step sequence — read(obj1),
    // read(obj2), write(obj1), write(obj2).
    let seen = RefCell::new(Vec::new());
    let obj1 = RefCell::new("1".to_string());
    let obj2 = RefCell::new("2".to_string());
    swap_field(
        "f",
        1,
        2,
        |handle, _| {
            seen.borrow_mut().push(("read", handle));
            if handle == 1 {
                obj1.borrow().clone()
            } else {
                obj2.borrow().clone()
            }
        },
        |handle, _, val| {
            seen.borrow_mut().push(("write", handle));
            if handle == 1 {
                *obj1.borrow_mut() = val;
            } else {
                *obj2.borrow_mut() = val;
            }
        },
    );
    assert_eq!(
        *seen.borrow(),
        vec![
            ("read", 1u64),
            ("read", 2u64),
            ("write", 1u64),
            ("write", 2u64),
        ]
    );
}

#[test]
fn unit_values_actually_swapped() {
    // P1: obj1 ends with obj2's original value and vice versa.
    let obj1 = RefCell::new("alpha".to_string());
    let obj2 = RefCell::new("beta".to_string());
    swap_field(
        "f",
        1,
        2,
        |handle, _| {
            if handle == 1 {
                obj1.borrow().clone()
            } else {
                obj2.borrow().clone()
            }
        },
        |handle, _, val| {
            if handle == 1 {
                *obj1.borrow_mut() = val;
            } else {
                *obj2.borrow_mut() = val;
            }
        },
    );
    assert_eq!(*obj1.borrow(), "beta");
    assert_eq!(*obj2.borrow(), "alpha");
}

#[test]
fn unit_field_name_passthrough() {
    // Every seam receives the SAME field name (the port performs no
    // name rewriting).
    let names = RefCell::new(Vec::new());
    let obj1 = RefCell::new(String::new());
    let obj2 = RefCell::new(String::new());
    swap_field(
        "transitionProperty",
        1,
        2,
        |_, name| {
            names.borrow_mut().push(name.to_string());
            String::new()
        },
        |_, name, _| names.borrow_mut().push(name.to_string()),
    );
    assert_eq!(names.borrow().len(), 4);
    assert!(names.borrow().iter().all(|n| n == "transitionProperty"));
}

#[test]
fn unit_handles_flow_unchanged() {
    // read1/write1 see obj1; read2/write2 see obj2 (the port never
    // swaps the handles themselves).
    let handle_log = RefCell::new(Vec::new());
    swap_field(
        "f",
        42,
        99,
        |handle, _| {
            handle_log.borrow_mut().push(("read", handle));
            String::new()
        },
        |handle, _, _| handle_log.borrow_mut().push(("write", handle)),
    );
    assert_eq!(
        *handle_log.borrow(),
        vec![
            ("read", 42u64),
            ("read", 99u64),
            ("write", 42u64),
            ("write", 99u64),
        ]
    );
}

#[test]
fn unit_equal_values_swap_is_identity() {
    // Swapping two EQUAL values leaves both unchanged (the domain
    // edge of the swap).
    let obj1 = RefCell::new("same".to_string());
    let obj2 = RefCell::new("same".to_string());
    swap_field(
        "f",
        1,
        2,
        |handle, _| {
            if handle == 1 {
                obj1.borrow().clone()
            } else {
                obj2.borrow().clone()
            }
        },
        |handle, _, val| {
            if handle == 1 {
                *obj1.borrow_mut() = val;
            } else {
                *obj2.borrow_mut() = val;
            }
        },
    );
    assert_eq!(*obj1.borrow(), "same");
    assert_eq!(*obj2.borrow(), "same");
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic (the
    // port forwards them verbatim).
    swap_field("f", 0, u64::MAX, |_, _| String::new(), |_, _, _| ());
    // no panic — the port is pure seam orchestration.
}

#[test]
fn family_pair_four_step_order_shape() {
    // Family pin: the multi-seam order family — the B201
    // clear_container_styles port runs a 3-step sequence (read →
    // remove → write); this port runs the 4-step shape (read → read
    // → write → write) — witnessed by the step counts above (4
    // seams, two reads before two writes).
    let steps = std::cell::Cell::new(0);
    swap_field(
        "f",
        1,
        2,
        |_, _| {
            steps.set(steps.get() + 1);
            String::new()
        },
        |_, _, _| steps.set(steps.get() + 1),
    );
    assert_eq!(steps.get(), 4); // 2 reads + 2 writes
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every value pair matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect_a = format!("a{}", i % 7);
        let mut expect_b = format!("b{}", i % 11);
        ref_swap(&mut expect_a, &mut expect_b);
        let obj1 = RefCell::new(format!("a{}", i % 7));
        let obj2 = RefCell::new(format!("b{}", i % 11));
        swap_field(
            "f",
            1,
            2,
            |handle, _| {
                if handle == 1 {
                    obj1.borrow().clone()
                } else {
                    obj2.borrow().clone()
                }
            },
            |handle, _, val| {
                if handle == 1 {
                    *obj1.borrow_mut() = val;
                } else {
                    *obj2.borrow_mut() = val;
                }
            },
        );
        assert_eq!(*obj1.borrow(), expect_a, "case {i}");
        assert_eq!(*obj2.borrow(), expect_b, "case {i}");
    }
}
