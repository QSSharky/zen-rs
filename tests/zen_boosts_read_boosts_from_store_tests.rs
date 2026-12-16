// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `readBoostsFromStore(done)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:519` (Q0552): the
// promise-erasure precedent (Q0005) — the `.then` callback body
// mirrors SYNCHRONOUSLY: read → assign → done. Probe pins
// (/tmp/opencode/b103_probe.js P4; Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::read_boosts_from_store;
use std::cell::Cell;
use std::cell::RefCell;

/// The recording harness: the seam call order plus the captured
/// assigned data (the P4 witness).
#[derive(Default)]
struct Recorder {
    order: RefCell<Vec<String>>,
    assigned: RefCell<Option<Vec<String>>>,
}

#[test]
fn unit_sequence_read_assign_done() {
    // Probe P4: the order read → assign → done (the promise-erasure
    // mirror of `#readFromDisk().then(data => { ...; done(); })`).
    let rec = Recorder::default();
    read_boosts_from_store(
        || {
            rec.order.borrow_mut().push("read".to_string());
            vec!["dom-a".to_string()]
        },
        |data| {
            rec.order.borrow_mut().push("assign".to_string());
            *rec.assigned.borrow_mut() = Some(data);
        },
        || rec.order.borrow_mut().push("done".to_string()),
    );
    assert_eq!(
        *rec.order.borrow(),
        vec!["read".to_string(), "assign".to_string(), "done".to_string()]
    );
}

#[test]
fn unit_data_passthrough_identity() {
    // Probe P4: the data identity — the EXACT value read_from_disk
    // produced is what set_registered_domains receives (no copy, no
    // transformation; the generic <D> carrier flows through).
    let rec = Recorder::default();
    read_boosts_from_store(
        || vec!["x".to_string(), "y".to_string()],
        |data| *rec.assigned.borrow_mut() = Some(data),
        || {},
    );
    assert_eq!(
        *rec.assigned.borrow(),
        Some(vec!["x".to_string(), "y".to_string()])
    );
}

#[test]
fn unit_done_fires_last_exactly_once() {
    // The done callback fires AFTER the assignment and EXACTLY once
    // (the two-statement `.then` body).
    let rec = Recorder::default();
    let done_calls = Cell::new(0usize);
    read_boosts_from_store(
        || vec![String::new()],
        |data| {
            *rec.assigned.borrow_mut() = Some(data);
            rec.order.borrow_mut().push("assign".to_string());
        },
        || {
            done_calls.set(done_calls.get() + 1);
            rec.order.borrow_mut().push("done".to_string());
        },
    );
    assert_eq!(done_calls.get(), 1);
    assert_eq!(rec.order.borrow().last().map(String::as_str), Some("done"));
}

#[test]
fn edge_empty_data_flows_empty() {
    // The empty carrier (an empty domain list) flows as empty — no
    // substitution, no skip (the data shape is unobserved at this
    // position; only assigned through).
    let rec = Recorder::default();
    read_boosts_from_store(
        Vec::<String>::new,
        |data| *rec.assigned.borrow_mut() = Some(data),
        || {},
    );
    let assigned = rec.assigned.borrow().clone().expect("assigned");
    assert!(assigned.is_empty());
}

#[test]
fn family_pin_seam_arity_one_each() {
    // Every seam fires EXACTLY once per call — the three-statement
    // body (read, assign, done) with no duplicates or omissions.
    let counts = (Cell::new(0usize), Cell::new(0usize), Cell::new(0usize));
    read_boosts_from_store(
        || {
            counts.0.set(counts.0.get() + 1);
            42i64
        },
        |_d| counts.1.set(counts.1.get() + 1),
        || counts.2.set(counts.2.get() + 1),
    );
    assert_eq!((counts.0.get(), counts.1.get(), counts.2.get()), (1, 1, 1));
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated calls are stateless: the same sequence and passthrough
    // every time (the map is caller state, not unit state).
    for _ in 0..3 {
        let rec = Recorder::default();
        read_boosts_from_store(
            || vec!["z".to_string()],
            |data| *rec.assigned.borrow_mut() = Some(data),
            || {},
        );
        assert_eq!(
            *rec.order.borrow(),
            Vec::<String>::new() // order not recorded here; assert data
        );
        assert_eq!(*rec.assigned.borrow(), Some(vec!["z".to_string()]));
    }
}

#[test]
fn security_thousand_calls_total() {
    // 1000 calls — total, no crash (the counter witness: 3 seams per
    // call).
    let calls = Cell::new(0usize);
    for _ in 0..1000 {
        read_boosts_from_store(
            || 1u8,
            |_d| calls.set(calls.get() + 1),
            || calls.set(calls.get() + 1),
        );
    }
    // read seam is not counted: 2 counted seams × 1000 calls.
    assert_eq!(calls.get(), 2000);
}
