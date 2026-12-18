// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `serializeSignature()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:384` (Q0435 — size 13, SYNC):
// the TWO guards (hasSignature FIRST — silent; empty-paths SECOND);
// the filter(Boolean) drops null AND ""; the viewBox read AFTER the
// second guard. Pins from probe b257_probe.js Z1–Z7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{serialize_signature, SerializedSignature};
use std::cell::RefCell;

fn run(
    has: bool,
    raw: &[Option<&str>],
    view_box: Option<&str>,
    order: &RefCell<Vec<String>>,
) -> Option<SerializedSignature> {
    let raw: Vec<Option<String>> = raw.iter().map(|d| d.map(|s| s.to_string())).collect();
    let vb = view_box.map(|s| s.to_string());
    serialize_signature(
        has,
        7,
        |_| {
            order.borrow_mut().push("query:path".to_string());
            raw.clone()
        },
        |_| {
            order.borrow_mut().push("viewBox:read".to_string());
            vb.clone()
        },
    )
}

#[test]
fn unit_guard1_silent() {
    // Z1: the hasSignature guard → null + NO query legs.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(false, &[Some("d1")], Some("vb"), &order);
    assert_eq!(got, None);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_guard2_empty_paths() {
    // Z2: the empty-paths guard → null (the query ran; the viewBox was
    // NOT read — the guard comes first).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &[], Some("vb"), &order);
    assert_eq!(got, None);
    assert_eq!(*order.borrow(), vec!["query:path".to_string()]);
}

#[test]
fn unit_filter_boolean_null_and_empty() {
    // Z3: filter(Boolean) — null AND "" dropped; the truthy paths keep
    // their order.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(
        true,
        &[Some("d1"), None, Some("d2"), Some(""), Some("d3")],
        Some("vb"),
        &order,
    );
    let sig = got.expect("signature");
    assert_eq!(
        sig.paths,
        vec!["d1".to_string(), "d2".to_string(), "d3".to_string()]
    );
}

#[test]
fn unit_object_literal() {
    // Z4: the object literal { viewBox, paths } shape.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &[Some("d1")], Some("MYVB"), &order);
    assert_eq!(
        got,
        Some(SerializedSignature {
            view_box: Some("MYVB".to_string()),
            paths: vec!["d1".to_string()],
        })
    );
}

#[test]
fn unit_viewbox_read_after_guard2() {
    // Z5: the viewBox read runs AFTER the second guard — the happy path
    // ends with the viewBox leg; the guard2 path never reads it.
    let order = RefCell::new(Vec::<String>::new());
    run(true, &[Some("d1")], Some("vb"), &order);
    let legs = order.borrow();
    assert_eq!(legs[legs.len() - 1], "viewBox:read");
    let order = RefCell::new(Vec::<String>::new());
    run(true, &[Some("")], Some("vb"), &order);
    assert!(!order.borrow().iter().any(|l| l == "viewBox:read"));
}

#[test]
fn unit_all_falsy_guard2() {
    // Z6: all-falsy raw paths → the second guard (null).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &[None, Some(""), None], Some("vb"), &order);
    assert_eq!(got, None);
}

#[test]
fn purity_1000_matrix() {
    // Purity x1000: the fold + the guards match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let has = i % 3 != 0;
        let raw: Vec<Option<&str>> = match i % 5 {
            0 => vec![None],
            1 => vec![Some(""), None],
            2 => vec![],
            3 => vec![Some("a"), None, Some(""), Some("b")],
            _ => vec![Some("c")],
        };
        let order = RefCell::new(Vec::<String>::new());
        let got = run(has, &raw, Some("vb"), &order);
        if !has {
            assert_eq!(got, None, "case {i}");
            assert!(order.borrow().is_empty(), "case {i}");
            continue;
        }
        let paths: Vec<String> = raw
            .iter()
            .filter_map(|d| d.map(|s| s.to_string()))
            .filter(|s| !s.is_empty())
            .collect();
        if paths.is_empty() {
            assert_eq!(got, None, "case {i}");
        } else {
            assert_eq!(
                got,
                Some(SerializedSignature {
                    view_box: Some("vb".to_string()),
                    paths,
                }),
                "case {i}"
            );
        }
    }
}
