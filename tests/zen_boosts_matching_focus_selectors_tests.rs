// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::matching_focus_selectors;

// The observed log: every seam effect rides as a tagged string, in
// call order (the order-witness carrier — the family convention).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn push(log: &Log, entry: &str) {
    log.borrow_mut().push(entry.to_string());
}

#[test]
fn unit_order_preserved_filter_keeps_matching() {
    // Observed contract (:273-279): the filter KEEPS the list ORDER —
    // the matching selectors ride out in their input order (probe
    // M1 pin — the JSDoc :269 «with a match on this page»).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(Some(&["a", "b", "c"]), move |s| {
        push(&l1, &format!("query:{}", s));
        s == "a" || s == "c"
    });
    assert_eq!(r, vec!["a".to_string(), "c".to_string()]);
    assert_eq!(log.borrow().join("|"), "query:a|query:b|query:c");
}

#[test]
fn unit_no_match_returns_empty() {
    // Observed contract (:275 `!!querySelector` — null legs): the
    // non-matching selectors are DROPPED; ALL-null yields the EMPTY
    // list (probe M2 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(Some(&["a", "b"]), move |s| {
        push(&l1, &format!("query:{}", s));
        false
    });
    assert!(r.is_empty());
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_throw_convergence_seam_false_excluded() {
    // Observed contract (:274-278 try/catch): the thrown invalid
    // selector CONVERGES to false — observationally IDENTICAL to the
    // null-query leg (`!!null` = false). The port-level mirror: the
    // seam (TOTAL Fn) returns false for the bad selector; the throw
    // itself is HOST-side (QUIRK 2 — probe M3 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(Some(&["bad", "ok"]), move |s| {
        push(&l1, &format!("query:{}", s));
        s != "bad"
    });
    assert_eq!(r, vec!["ok".to_string()]);
}

#[test]
fn unit_none_focus_collapses_empty_zero_seam() {
    // Observed contract (:273 `data?.focusSelectors ?? []`): the NULL
    // data (the refetch returned null — host-extracted None) COLLAPSES
    // to the empty list — the seam fires ZERO times (QUIRK 1 — probe
    // M4 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(None, move |s| {
        push(&l1, &format!("query:{}", s));
        true
    });
    assert!(r.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_empty_slice_collapses_zero_seam() {
    // Observed contract (:273 `?? []`): the EMPTY focusSelectors list
    // (or a missing field — host-extracted Some(&[])) — the seam fires
    // ZERO times (QUIRK 1 — probe M5/M8 pins).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(Some(&[]), move |s| {
        push(&l1, &format!("query:{}", s));
        true
    });
    assert!(r.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_seam_called_once_per_element() {
    // Quantity pin: the match seam fires EXACTLY ONCE per input
    // selector — no re-checks, no short-circuits (the :273-279
    // filter shape).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let r = matching_focus_selectors(Some(&["x", "y", "z", "w"]), move |s| {
        push(&l1, &format!("query:{}", s));
        s == "y"
    });
    assert_eq!(r, vec!["y".to_string()]);
    assert_eq!(log.borrow().join("|"), "query:x|query:y|query:z|query:w");
}

#[test]
fn unit_selectors_ride_verbatim_to_seam() {
    // Passthrough pin: the selector strings ride VERBATIM into the
    // seam — «», CSS-combinator, and non-ASCII values are NOT
    // normalized (the B303 selector-verbatim family precedent).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let inputs: &[&str] = &["", "div > span", "«zap»"];
    let r = matching_focus_selectors(Some(inputs), move |s| {
        push(&l1, s);
        true
    });
    assert_eq!(r.len(), 3);
    assert_eq!(log.borrow().join("|"), "|div > span|«zap»");
}

#[test]
fn unit_robustness_arbitrary_lists_no_panic() {
    // Security/robustness pin: the focus list is host-extracted from
    // the awaited result (UNTRUSTED shape — arbitrary values,
    // duplicates, long strings) — no panic on any combination; the
    // duplicates ride SEPARATELY (the filter does NOT dedup — the
    // :273 Array.filter shape).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let inputs: &[&str] = &["dup", "dup", "", "a".repeat(4096).leak()];
    let r = matching_focus_selectors(Some(inputs), move |s| {
        push(&l1, "q");
        !s.is_empty()
    });
    // «dup» twice + the long string match; «» drops.
    assert_eq!(r.len(), 3);
    assert!(log.borrow().iter().all(|e| e == "q"));
}
