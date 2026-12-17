// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `ungroupTabsFromActiveGroups(tabs)`
// — `src/zen/folders/ZenFolders.mjs:1483` (Q1168 — size 5): the
// per-tab ungroup loop. Pins from probe b155_probe.js
// P21–P22, P23–P24 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolders.mjs:1483 — the
// queue row Q1168 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::ungroup_tabs_from_active_groups;

fn run(tabs: &[u64], log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    ungroup_tabs_from_active_groups(tabs, move |tab| {
        l1.borrow_mut().push(format!("ungroup:{tab}"));
    });
}

/// The effect-order reference — a different shape (the map +
/// join).
fn reference(tabs: &[u64]) -> Vec<String> {
    tabs.iter().map(|tab| format!("ungroup:{tab}")).collect()
}

#[test]
fn unit_loop_in_order() {
    // P21: the per-tab loop IN ORDER — [3, 1, 2] processes
    // 3, 1, 2 (the input order, NOT sorted).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[3, 1, 2], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "ungroup:3".to_string(),
            "ungroup:1".to_string(),
            "ungroup:2".to_string(),
        ]
    );
}

#[test]
fn unit_empty_zero_calls() {
    // P22: the empty input → ZERO calls.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[], &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_single_tab() {
    // The single tab → exactly one call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[42], &log);
    assert_eq!(*log.borrow(), vec!["ungroup:42".to_string()]);
}

#[test]
fn unit_duplicates_kept() {
    // The duplicate tabs are processed EACH time (the loop has
    // no dedup — the identity pin).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[7, 7, 7], &log);
    assert_eq!(log.borrow().len(), 3);
    assert!(log.borrow().iter().all(|e| e == "ungroup:7"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (list shapes) against the independent
    // reference.
    let cases: Vec<Vec<u64>> = vec![
        vec![],
        vec![1],
        vec![3, 1, 2],
        vec![7, 7, 7],
        vec![u64::MAX, 1],
    ];
    for tabs in cases {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&tabs, &log);
        assert_eq!(*log.borrow(), reference(&tabs), "tabs={tabs:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let want = reference(&[3, 1, 2]);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&[3, 1, 2], &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P24-style: the handles are OPAQUE — u64::MAX tabs travel
    // verbatim (identities, never arithmetic).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[u64::MAX, u64::MAX - 1], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            format!("ungroup:{}", u64::MAX),
            format!("ungroup:{}", u64::MAX - 1),
        ]
    );
}
