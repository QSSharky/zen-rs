// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onGetPressed()` —
// `src/zen/boosts/ZenBoostReceiveDialog.mjs:123` (Q0420 — size 17, SYNC):
// the falsy-boost guard with the EARLY return (the create leg alone); the
// conversion-then-assignment order (the B248 seam consumer / B253
// lifecycle-closing leg); the VERBATIM toast l10n id; the FINAL args.added
// write. Pins from probe b254_probe.js G1–G8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_get_pressed;
use std::cell::RefCell;

/// The test harness — the leg recorder + the seam bundle.
fn run(order: &RefCell<Vec<String>>, boost_result: Option<u64>) {
    on_get_pressed(
        "d.com",
        "B",
        5,
        |domain| {
            order.borrow_mut().push(format!("create:{domain}"));
            boost_result
        },
        |boost_data, boost_name| {
            order
                .borrow_mut()
                .push(format!("convert:{boost_data}:{boost_name}"));
            77
        },
        |boost, converted| {
            order
                .borrow_mut()
                .push(format!("assign:{boost}:{converted}"));
        },
        |boost| order.borrow_mut().push(format!("save:{boost}")),
        |domain, boost| order.borrow_mut().push(format!("active:{domain}:{boost}")),
        |id| order.borrow_mut().push(format!("toast:{id}")),
        || order.borrow_mut().push("argsAdded:true".to_string()),
    );
}

#[test]
fn unit_happy_path_order() {
    // G1: the seven-leg sequence — create → convert → assign → save →
    // active → toast → argsAdded.
    let order = RefCell::new(Vec::<String>::new());
    run(&order, Some(9));
    assert_eq!(
        *order.borrow(),
        vec![
            "create:d.com",
            "convert:5:B",
            "assign:9:77",
            "save:9",
            "active:d.com:9",
            "toast:zen-boost-received-toast",
            "argsAdded:true",
        ]
    );
}

#[test]
fn unit_falsy_boost_guard() {
    // G2/G2b: the falsy boost (None = the JS null/undefined) → the guard:
    // the create leg ALONE, every other leg skipped.
    let order = RefCell::new(Vec::<String>::new());
    run(&order, None);
    assert_eq!(*order.borrow(), vec!["create:d.com"]);
}

#[test]
fn unit_toast_id_verbatim() {
    // G3: the toast l10n id VERBATIM port-side — the exact bytes.
    let order = RefCell::new(Vec::<String>::new());
    run(&order, Some(1));
    assert!(order
        .borrow()
        .contains(&"toast:zen-boost-received-toast".to_string()));
}

#[test]
fn unit_args_added_last() {
    // G4: the args.added write is the FINAL leg (the B253 receiveBoost
    // sibling reads it after the await — the lifecycle closes).
    let order = RefCell::new(Vec::<String>::new());
    run(&order, Some(1));
    assert_eq!(order.borrow().last().unwrap(), "argsAdded:true");
}

#[test]
fn unit_convert_receives_members() {
    // G5: the conversion receives the destructured shared members — the
    // boostData handle + the boostName string.
    let order = RefCell::new(Vec::<String>::new());
    run(&order, Some(1));
    assert_eq!(order.borrow()[1], "convert:5:B");
}

#[test]
fn unit_assign_receives_boost_and_converted() {
    // G7: the assignment leg receives the boost handle + the converted
    // handle (the conversion runs FIRST — the order witness).
    let order = RefCell::new(Vec::<String>::new());
    run(&order, Some(3));
    assert_eq!(order.borrow()[2], "assign:3:77");
}

#[test]
fn unit_guard_matrix_reference() {
    // G8: the guard matrix matches the independent reference — the guard
    // (None) → create only; the proceed (Some) → the full sequence.
    for boost in [None, Some(4)] {
        let order = RefCell::new(Vec::<String>::new());
        run(&order, boost);
        let expect: Vec<String> = match boost {
            None => vec!["create:d.com".to_string()],
            Some(b) => vec![
                "create:d.com".to_string(),
                "convert:5:B".to_string(),
                format!("assign:{b}:77"),
                format!("save:{b}"),
                format!("active:d.com:{b}"),
                "toast:zen-boost-received-toast".to_string(),
                "argsAdded:true".to_string(),
            ],
        };
        assert_eq!(*order.borrow(), expect, "boost {boost:?}");
    }
}

#[test]
fn purity_1000_lifecycle_matrix() {
    // Purity x1000: the lifecycle answers match the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let boost = if i % 2 == 0 { None } else { Some(i as u64) };
        let order = RefCell::new(Vec::<String>::new());
        run(&order, boost);
        let legs = order.borrow();
        assert_eq!(legs[0], "create:d.com", "case {i}");
        if boost.is_none() {
            assert_eq!(legs.len(), 1, "case {i}: the guard exits");
        } else {
            assert_eq!(legs.len(), 7, "case {i}");
            assert_eq!(legs[6], "argsAdded:true", "case {i}");
        }
    }
}
