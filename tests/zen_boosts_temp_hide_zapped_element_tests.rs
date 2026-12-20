// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::temp_hide_zapped_element;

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
fn unit_dispatch_receives_full_list_verbatim() {
    // Observed contract (:376-380): the nested-sweep dispatch
    // (the Q0684/Q0685-attributed DONE sibling
    // sweep_remove_unhide_attributes, B303) receives the FULL list
    // VERBATIM in order — the sweep legs are HOST-side (QUIRK — the
    // B406 DONE-sibling dispatch precedent; probe H1/H5/H7 pins).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = vec!["a".to_string(), "b".to_string(), "div > span".to_string()];
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&l1, &format!("sweep:{}", sel.join(",")));
    });
    assert_eq!(log.borrow().join("|"), "sweep:a,b,div > span");
}

#[test]
fn unit_list_cleared_after() {
    // Observed contract (:382): the reset `#zappedElementsTempShown =
    // []` is UNCONDITIONAL — the list is EMPTY after the call
    // (QUIRK 1 — probe H3 pin).
    let mut list: Vec<String> = vec!["a".to_string(), "b".to_string()];
    temp_hide_zapped_element(&mut list, |_| {});
    assert!(list.is_empty());
}

#[test]
fn unit_empty_list_dispatch_receives_empty() {
    // Observed contract (:376 forEach over the EMPTY list): the
    // dispatch STILL fires (the B303 U3 sweep-side quirk: the empty
    // list yields ZERO query legs HOST-side) + the reset is a no-op
    // (QUIRK 3 — probe H4 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = Vec::new();
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&l1, &format!("sweep:{}", sel.len()));
    });
    assert_eq!(log.borrow().join("|"), "sweep:0");
    assert!(list.is_empty());
}

#[test]
fn unit_dispatch_sees_full_snapshot_before_clear() {
    // Order pin: the dispatch receives the FULL snapshot — the reset
    // (:382) runs AFTER the sweep leg (:376-380), so the dispatch
    // argument is the complete pre-reset list (QUIRK 2 — probe H5
    // pin; the sequential body makes the order structural).
    let mut list: Vec<String> = vec!["x".to_string(), "y".to_string(), "z".to_string()];
    let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let s1 = Rc::clone(&seen);
    temp_hide_zapped_element(&mut list, move |sel| {
        *s1.borrow_mut() = sel.iter().map(|s| s.to_string()).collect();
    });
    assert_eq!(
        *seen.borrow(),
        vec!["x".to_string(), "y".to_string(), "z".to_string()]
    );
    assert!(list.is_empty());
}

#[test]
fn unit_repeat_second_call_receives_empty() {
    // Observed contract (:382 reset + the repeat call): the SECOND
    // call sees the EMPTY list (the reset emptied it — the sweep
    // yields ZERO query legs HOST-side; probe H6 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let c1 = Rc::clone(&l1);
    let c2 = Rc::clone(&l1);
    let mut list: Vec<String> = vec!["a".to_string()];
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&c1, &format!("sweep:{}", sel.join(",")));
    });
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&c2, &format!("sweep:{}", sel.join(",")));
    });
    assert_eq!(log.borrow().join("|"), "sweep:a|sweep:");
}

#[test]
fn unit_dispatch_fires_exactly_once() {
    // Quantity pin: the sweep dispatch fires EXACTLY ONCE per call —
    // no re-sweeps (the :376-380 single forEach shape).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = vec!["a".to_string(), "b".to_string()];
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&l1, &format!("sweep:{}", sel.len()));
    });
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_many_entries_all_ridden_in_order() {
    // Order/quantity pin: a five-entry list rides VERBATIM in order
    // (the :376 forEach order — probe H7 pin generalized).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = (0..5).map(|i| format!("s{}", i)).collect();
    temp_hide_zapped_element(&mut list, move |sel| {
        push(&l1, &sel.join(">"));
    });
    assert_eq!(log.borrow().join("|"), "s0>s1>s2>s3>s4");
}

#[test]
fn unit_robustness_arbitrary_contents_no_panic() {
    // Security/robustness pin: the list contents are UNTRUSTED
    // (host-extracted state — arbitrary values, duplicates, long
    // strings, non-ASCII) — no panic; the reset always lands
    // (QUIRK 1 family).
    let mut list: Vec<String> = Vec::new();
    list.push(String::new());
    list.push("«zap»".to_string());
    list.push("a".repeat(4096));
    list.push(String::new());
    temp_hide_zapped_element(&mut list, |sel| {
        assert_eq!(sel.len(), 4);
    });
    assert!(list.is_empty());
}
