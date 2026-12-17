// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabUnpinned(event)` —
// `src/zen/folders/ZenFolders.mjs:480` (Q1130): the tab-UNPIN
// handler (the SAME guard structure as the pair member; the
// ONLY difference: the pinned=false literal). Family import:
// on_tab_pinned (Q1129 — the pair; the B128 family-pair
// scheme). Pins from probe b140_probe.js P2/P5/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:480 — the queue row Q1130 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_pinned, on_tab_unpinned};

/// Run the port; the record lands in `log`.
fn run(target: u64, group: Option<u64>, has_attr: bool, log: &Rc<RefCell<Vec<String>>>) {
    let log_g = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_s = Rc::clone(log);
    on_tab_unpinned(
        target,
        move |t| {
            log_g.borrow_mut().push(format!("readGroup:{t}"));
            group
        },
        move |g, attr| {
            log_a.borrow_mut().push(format!("hasAttribute:{g}:{attr}"));
            has_attr
        },
        move |g, value| {
            log_s.borrow_mut().push(format!("setPinned:{g}:{value}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:482-485) — the
/// truth-table formulation: the set fires ONLY when BOTH the
/// group exists AND the attribute probe passes; the value is
/// pinned FALSE by the port.
fn reference(group: Option<u64>, has_attr: bool) -> Option<bool> {
    match group {
        Some(_) if has_attr => Some(false),
        _ => None,
    }
}

#[test]
fn unit_full_path() {
    // P2a: group + attribute -> setPinned(group, false).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "readGroup:9",
            "hasAttribute:20:split-view-group",
            "setPinned:20:false"
        ]
    );
}

#[test]
fn unit_short_circuit_absent_group() {
    // P2b (pair): the && SHORT-CIRCUITS on the absent group —
    // NO attribute probe, NO set (the SAME structure as the
    // pair member).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, None, true, &log);
    assert_eq!(log.borrow().clone(), vec!["readGroup:9"]);
}

#[test]
fn unit_attribute_absent_no_set() {
    // The attribute probe FAILS — NO set (the guard mirror).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), false, &log);
    let rec = log.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("setPinned")));
}

#[test]
fn unit_attribute_literal_verbatim() {
    // The VERBATIM attribute name — the SAME literal as the
    // pair member (the guard structure is IDENTICAL).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), true, &log);
    assert!(log
        .borrow()
        .contains(&"hasAttribute:20:split-view-group".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The group × attribute matrix against the independent
    // truth-table reference.
    for group in [None, Some(20_u64), Some(u64::MAX)] {
        for has_attr in [true, false] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(9, group, has_attr, &log);
            let rec = log.borrow().clone();
            let sets: Vec<bool> = rec
                .iter()
                .filter_map(|e| {
                    e.strip_prefix("setPinned:")
                        .and_then(|r| r.rsplit(':').next())
                        .and_then(|v| v.parse().ok())
                })
                .collect();
            assert_eq!(
                sets,
                reference(group, has_attr)
                    .map(|v| vec![v])
                    .unwrap_or_default(),
                "group={group:?} has_attr={has_attr}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(9, Some(20), true, &log);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "readGroup:9",
                "hasAttribute:20:split-view-group",
                "setPinned:20:false"
            ],
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P6a/P6b/P6c: the handles are OPAQUE (u64::MAX verbatim);
    // the attribute is a FIXED literal; the false value is
    // VERBATIM (the port decides NOTHING).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, Some(u64::MAX), true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("readGroup:{}", u64::MAX),
            format!("hasAttribute:{}:split-view-group", u64::MAX),
            format!("setPinned:{}:false", u64::MAX)
        ]
    );
}

#[test]
fn family_link_pinned_pair_diff() {
    // P2b/P7a: the pair diff — the SAME inputs produce the
    // SAME guard traces; ONLY the final literal differs
    // (true vs false). Both ports coexist.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), true, &log);
    let log_p = Rc::clone(&log);
    let log_pa = Rc::clone(&log_p);
    let log_ps = Rc::clone(&log_p);
    on_tab_pinned(
        9,
        move |_| Some(20),
        move |g, attr| {
            log_pa.borrow_mut().push(format!("hasAttribute:{g}:{attr}"));
            true
        },
        move |g, value| {
            log_ps.borrow_mut().push(format!("setPinned:{g}:{value}"));
        },
    );
    let rec = log.borrow().clone();
    // the traces are identical except the final literal:
    assert_eq!(rec[0], "readGroup:9");
    assert_eq!(rec[1], "hasAttribute:20:split-view-group");
    assert_eq!(rec[2], "setPinned:20:false");
    assert_eq!(rec[3], "hasAttribute:20:split-view-group");
    assert_eq!(rec[4], "setPinned:20:true");
}
