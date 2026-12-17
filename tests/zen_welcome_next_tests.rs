// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `next()` —
// `src/zen/welcome/ZenWelcome.mjs:278` (Q3154): the page
// ADVANCE (the double-optional commit — resolved page AND
// callable commit — THEN the show seam with direction +1; NO
// guard — the back() asymmetry). Family import: back (Q3155 —
// the pair; the B128 family-pair scheme). Pins from probe
// b138_probe.js P3/P5/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenWelcome.mjs:278 — the queue row Q3154 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{back, next};

/// Run the port; the record lands in `log`.
fn run(
    pages: &[u64],
    index: i32,
    content_field: u64,
    commit_present: bool,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_c = Rc::clone(log);
    let log_s = Rc::clone(log);
    let commit: Option<&dyn Fn(u64, u64)> = if commit_present {
        Some(&move |page, content_field| {
            log_c
                .borrow_mut()
                .push(format!("commit:{page}:{content_field}"));
        })
    } else {
        None
    };
    next(
        pages,
        index,
        content_field,
        commit,
        move |index, direction| {
            log_s.borrow_mut().push(format!("show:{index}:{direction}"));
        },
    );
}

/// Independent reference (ZenWelcome.mjs:279-280) — the
/// range-check formulation of the JS optional chain: the commit
/// fires ONLY for an in-range non-negative page AND a callable
/// commit; the show ALWAYS fires with (index+1, +1).
fn reference(pages: &[u64], index: i32, content_field: u64, commit_present: bool) -> Vec<String> {
    let mut rec = Vec::new();
    let page = if index >= 0 && (index as usize) < pages.len() {
        Some(pages[index as usize])
    } else {
        None
    };
    if let (Some(page), true) = (page, commit_present) {
        rec.push(format!("commit:{page}:{content_field}"));
    }
    rec.push(format!("show:{}:{}", index + 1, 1));
    rec
}

#[test]
fn unit_full_sequence() {
    // P3a: commit(page, content) THEN show(index+1, 1).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11], 0, 77, true, &log);
    assert_eq!(log.borrow().clone(), vec!["commit:10:77", "show:1:1"]);
}

#[test]
fn unit_absent_page_skips_commit_only() {
    // P3b: the resolved page undefined — the commit SKIPPED,
    // the show STILL fires (the optional chain does NOT abort
    // the flow).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11], 5, 77, true, &log);
    assert_eq!(log.borrow().clone(), vec!["show:6:1"]);
}

#[test]
fn unit_incallable_commit_skips() {
    // P3c: the commit property NOT callable — skipped, show
    // fires (the SECOND optional check of the chain).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11], 0, 77, false, &log);
    assert_eq!(log.borrow().clone(), vec!["show:1:1"]);
}

#[test]
fn unit_order_commit_before_show() {
    // P3d: the FIXED order — commit BEFORE show.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10], 0, 77, true, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "commit:10:77");
    assert_eq!(rec[1], "show:1:1");
}

#[test]
fn unit_direction_plus_one_verbatim() {
    // P3e/P3f: the direction literal +1 and the index arithmetic
    // (show receives index+1 — the pinned behavior).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[10, 11, 12], 1, 77, true, &log);
    assert!(log.borrow().iter().any(|e| e == "show:2:1"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The pages × index × commit-presence matrix against the
    // independent reference.
    let page_sets: Vec<Vec<u64>> = vec![vec![], vec![10], vec![10, 11, 12]];
    for pages in page_sets {
        for index in [-2_i32, 0, 1, 2, 7] {
            for commit_present in [true, false] {
                let log = Rc::new(RefCell::new(Vec::new()));
                run(&pages, index, 77, commit_present, &log);
                assert_eq!(
                    log.borrow().clone(),
                    reference(&pages, index, 77, commit_present),
                    "pages={pages:?} index={index} commit={commit_present}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&[10, 11], 0, 77, true, &log);
        assert_eq!(
            log.borrow().clone(),
            vec!["commit:10:77", "show:1:1"],
            "i={i}"
        );
    }
}

#[test]
fn security_handles_are_data_index_is_the_only_arithmetic() {
    // P6a/P6b: the page/content handles travel VERBATIM into the
    // commit seam (u64::MAX); the ONLY arithmetic is the pinned
    // direction math (index+1 — never on handles).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&[u64::MAX], 0, u64::MAX, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("commit:{}:{}", u64::MAX, u64::MAX),
            "show:1:1".to_string()
        ]
    );
}

#[test]
fn family_link_back_pair_asymmetry() {
    // P7a: the next<->back pair — SAME show seam, OPPOSITE
    // directions (+1/-1); the ASYMMETRY: back guards index <= 0
    // (index 0 → NO show), next has NO guard (index 0 →
    // show(1, 1)).
    let log_n = Rc::new(RefCell::new(Vec::new()));
    run(&[10], 0, 77, false, &log_n);
    let log_b = Rc::new(RefCell::new(Vec::new()));
    let log_b_rec = Rc::clone(&log_b);
    back(0, move |index, direction| {
        log_b_rec
            .borrow_mut()
            .push(format!("show:{index}:{direction}"));
    });
    assert_eq!(log_n.borrow().clone(), vec!["show:1:1".to_string()]);
    assert!(log_b.borrow().is_empty());
    // Positive indices: both fire, opposite directions.
    let log_b2 = Rc::new(RefCell::new(Vec::new()));
    let log_b2_rec = Rc::clone(&log_b2);
    back(3, move |index, direction| {
        log_b2_rec
            .borrow_mut()
            .push(format!("show:{index}:{direction}"));
    });
    assert_eq!(log_b2.borrow().clone(), vec!["show:2:-1".to_string()]);
}
