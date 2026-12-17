// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabPinned(event)` —
// `src/zen/folders/ZenFolders.mjs:472` (Q1129): the tab-PIN
// handler (the group read + the && short-circuit guard + the
// VERBATIM attribute "split-view-group" + the pinned=true
// literal). Family import: on_tab_unpinned (Q1130 — the pair;
// the B128 family-pair scheme). Pins from probe b140_probe.js
// P1/P5/P6/P7 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:472 — the
// queue row Q1129 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_pinned, on_tab_unpinned};

/// Run the port; the record lands in `log`.
fn run(target: u64, group: Option<u64>, has_attr: bool, log: &Rc<RefCell<Vec<String>>>) {
    let log_g = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_s = Rc::clone(log);
    on_tab_pinned(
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

/// Independent reference (ZenFolders.mjs:474-477) — the
/// truth-table formulation: the set fires ONLY when BOTH the
/// group exists AND the attribute probe passes; the value is
/// pinned TRUE by the port.
fn reference(group: Option<u64>, has_attr: bool) -> Option<bool> {
    match group {
        Some(_) if has_attr => Some(true),
        _ => None,
    }
}

#[test]
fn unit_full_path() {
    // P1a/P1e: group + attribute -> setPinned(group, true).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "readGroup:9",
            "hasAttribute:20:split-view-group",
            "setPinned:20:true"
        ]
    );
}

#[test]
fn unit_short_circuit_absent_group() {
    // P2b: the group undefined — the && SHORT-CIRCUITS: NO
    // attribute probe, NO set (the probe is never reached).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, None, true, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec, vec!["readGroup:9"]);
}

#[test]
fn unit_attribute_absent_no_set() {
    // P1c: the attribute probe FAILS — NO set.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), false, &log);
    let rec = log.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("setPinned")));
}

#[test]
fn unit_attribute_literal_verbatim() {
    // P1d: the VERBATIM attribute name — the probe receives
    // EXACTLY "split-view-group".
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
                "setPinned:20:true"
            ],
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P6a/P6b: the target/group handles are OPAQUE (u64::MAX
    // travels verbatim); the attribute name is a FIXED literal
    // (the port owns it — never user data).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, Some(u64::MAX), true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("readGroup:{}", u64::MAX),
            format!("hasAttribute:{}:split-view-group", u64::MAX),
            format!("setPinned:{}:true", u64::MAX)
        ]
    );
}

#[test]
fn family_link_unpinned_pair() {
    // P7a: the pair — SAME guard structure; the ONLY difference
    // is the literal (true vs false). Both ports coexist; the
    // probe fires identically.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(9, Some(20), true, &log);
    let log_u = Rc::clone(&log);
    let log_ua = Rc::clone(&log_u);
    let log_us = Rc::clone(&log_u);
    on_tab_unpinned(
        9,
        move |_| Some(20),
        move |g, attr| {
            log_ua.borrow_mut().push(format!("hasAttribute:{g}:{attr}"));
            true
        },
        move |g, value| {
            log_us.borrow_mut().push(format!("setPinned:{g}:{value}"));
        },
    );
    let rec = log.borrow().clone();
    assert!(rec.contains(&"setPinned:20:true".to_string()));
    assert!(rec.contains(&"setPinned:20:false".to_string()));
}
