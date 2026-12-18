// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async _onRecordsWritten(succeeded)`
// — `src/zen/sync/ZenSpacesSync.sys.mjs:178` (Q2915 — size 3 —
// ASYNC): ONE delegation leg — the succeeded array flows VERBATIM
// into the model markUploaded; NO return value (the JS call has no
// .then — the seam carries none). The async Promise wrapper is
// host-side (B224 sync-port convention). Leading-`_` dropped by
// the canonicalizer (B171 pattern). Citation:
// ZenSpacesSync.sys.mjs:178 — the queue row Q2915 (own line, exact,
// no range). Pins from probe b231_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::on_records_written;
use std::cell::RefCell;

fn run_orw(order: &RefCell<Vec<String>>, succeeded: Vec<String>) {
    on_records_written(succeeded, |ids| {
        order.borrow_mut().push(format!("markUploaded:{:?}", ids));
    });
}

fn reference_orw(order: &RefCell<Vec<String>>, succeeded: Vec<String>) {
    // Independent test reference for the original delegation
    // `async _onRecordsWritten(succeeded) { ZenSpacesSyncModel
    // .markUploaded(succeeded); }` (ZenSpacesSync.sys.mjs:178):
    // ONE leg; the array flows verbatim; NO return.
    order
        .borrow_mut()
        .push(format!("markUploaded:{:?}", succeeded));
}

#[test]
fn unit_reference_delegation() {
    // The port leg equals the independent reference (the same
    // single markUploaded leg with the same array).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    run_orw(&port_order, vec!["a".to_string(), "b".to_string()]);
    reference_orw(&ref_order, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
}

#[test]
fn order_exact_sequence() {
    // ONE leg in the EXACT position: the seam runs exactly once
    // with the succeeded array (the probe P3 leg-count witness).
    let order = RefCell::new(Vec::new());
    run_orw(&order, vec!["x".to_string()]);
    assert_eq!(*order.borrow(), vec!["markUploaded:[\"x\"]".to_string()]);
}

#[test]
fn argument_flows_verbatim() {
    // The succeeded array flows VERBATIM (order preserved — the
    // delegation carries the array as-is, no sort/dedup).
    let order = RefCell::new(Vec::new());
    run_orw(
        &order,
        vec!["z".to_string(), "a".to_string(), "m".to_string()],
    );
    assert_eq!(
        *order.borrow(),
        vec!["markUploaded:[\"z\", \"a\", \"m\"]".to_string()]
    );
}

#[test]
fn no_return_value() {
    // NO return value: the port is a statement (the JS call has no
    // .then — the probe P3 no-return witness). The signature carries
    // () — the seam receives the array; nothing flows back.
    let order = RefCell::new(Vec::new());
    on_records_written(vec!["r".to_string()], |ids| {
        order.borrow_mut().push(format!("mu:{:?}", ids));
    });
    assert_eq!(*order.borrow(), vec!["mu:[\"r\"]".to_string()]);
}

#[test]
fn empty_array_flows() {
    // An EMPTY array flows too (NO guard in the JS body — the
    // probe P3 empty witness): 1 leg, empty array in.
    let order = RefCell::new(Vec::new());
    run_orw(&order, Vec::new());
    assert_eq!(*order.borrow(), vec!["markUploaded:[]".to_string()]);
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 1 leg (the delegation shape — no
    // branches in this port).
    let order = RefCell::new(Vec::new());
    run_orw(&order, vec!["q".to_string()]);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the array stable (no drift;
    // the probe purity loop).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_orw(&order, vec![format!("id{i}")]);
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert_eq!(
            *order.borrow(),
            vec![format!("markUploaded:[\"id{i}\"]")],
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // Long strings + MANY elements flow verbatim (the delegation
    // carries everything — no truncation; u64::MAX-scale ids as
    // strings).
    let order = RefCell::new(Vec::new());
    let long = "z".repeat(4096);
    let mut ids = vec![long.clone()];
    for i in 0..1000u64 {
        ids.push(format!("e{i}"));
    }
    let count = ids.len();
    run_orw(&order, ids);
    assert_eq!(order.borrow().len(), 1);
    assert!(order.borrow()[0].contains(&long));
    assert_eq!(order.borrow()[0].matches('"').count(), 2 * count);
}
