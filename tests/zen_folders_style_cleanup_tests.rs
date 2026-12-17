// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `styleCleanup(items)` —
// `src/zen/folders/ZenFolders.mjs:2425` (Q1202 — size 7): the
// style cleanup (the THREE removeProperty literals per item,
// in order). Pins from probe b153_probe.js P25–P27 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:2425 — the queue row Q1202 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::style_cleanup;

fn run(items: &[u64], log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    style_cleanup(items, move |item, prop| {
        l1.borrow_mut().push(format!("rm:{item}:{prop}"));
    });
}

/// Independent reference — a different shape (flat expansion).
fn reference(items: &[u64]) -> Vec<String> {
    let mut log = Vec::new();
    for &item in items {
        for prop in ["opacity", "height", "min-height"] {
            log.push(format!("rm:{item}:{prop}"));
        }
    }
    log
}

#[test]
fn unit_three_literals_per_item_in_order() {
    // P25: per item the THREE removeProperty calls in the
    // VERBATIM order: «opacity», «height», «min-height».
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[1, 2], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "rm:1:opacity".to_string(),
            "rm:1:height".to_string(),
            "rm:1:min-height".to_string(),
            "rm:2:opacity".to_string(),
            "rm:2:height".to_string(),
            "rm:2:min-height".to_string(),
        ]
    );
}

#[test]
fn unit_empty_items_zero_effects() {
    // P26: the EMPTY list → ZERO effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[], &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_literals_verbatim_hyphenated() {
    // The «min-height» HYPHENATED CSS property name travels
    // VERBATIM through the seam (the JS property name, not the
    // camelCase minHeight form).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[5], &log);
    assert!(log.borrow().contains(&"rm:5:min-height".to_string()));
    assert!(!log.borrow().iter().any(|e| e.contains("minHeight")));
}

#[test]
fn unit_foreach_item_order() {
    // The forEach order: item 1's THREE writes COMPLETE before
    // item 2 starts (the outer loop wraps the inner triple).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 20, 30], &log);
    let rec = log.borrow().clone();
    let pos_1_height = rec.iter().position(|e| e == "rm:10:height").expect("10h");
    let pos_1_min = rec
        .iter()
        .position(|e| e == "rm:10:min-height")
        .expect("10m");
    let pos_2_opacity = rec.iter().position(|e| e == "rm:20:opacity").expect("20o");
    assert!(pos_1_height < pos_1_min, "rec={rec:?}");
    assert!(pos_1_min < pos_2_opacity, "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (item-list shapes) against the independent
    // reference.
    let lists: Vec<&[u64]> = vec![&[], &[1], &[1, 2], &[7, 8, 9], &[4; 5]];
    for items in lists {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(items, &log);
        assert_eq!(*log.borrow(), reference(items), "items={items:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let want = reference(&[3, 1]);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&[3, 1], &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX items travel verbatim
    // (identities, never arithmetic).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[u64::MAX, u64::MAX - 1], &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.len(), 6);
    assert!(
        rec.contains(&format!("rm:{}:opacity", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("rm:{}:min-height", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
