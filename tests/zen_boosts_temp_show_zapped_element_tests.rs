// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::temp_show_zapped_element;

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
fn unit_dispatch_receives_selector_verbatim() {
    // Observed contract (:366-368): the sweep dispatch receives the
    // selector VERBATIM — the Q0682-attributed DONE sweep sibling
    // (sweep_set_unhide_attribute, B303) owns the query/set legs
    // HOST-side (QUIRK — the B406 DONE-sibling dispatch precedent).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = Vec::new();
    temp_show_zapped_element("div.zap-target", &mut list, move |s| {
        push(&l1, &format!("sweep:{}", s));
    });
    assert_eq!(log.borrow().join("|"), "sweep:div.zap-target");
}

#[test]
fn unit_not_in_list_pushed() {
    // Observed contract (:370-372): the selector ABSENT from the
    // temp-shown list — the push fires (the state transition modeled
    // port-side — the share_dialog.rs:111 precedent; probe S2 pin).
    let log = new_log();
    let mut list: Vec<String> = vec!["other".to_string()];
    temp_show_zapped_element(".a", &mut list, |_| {});
    assert_eq!(list, vec!["other".to_string(), ".a".to_string()]);
    let _ = log;
}

#[test]
fn unit_in_list_no_dup_but_sweep_runs() {
    // Observed contract (:366-372): the selector ALREADY in the list
    // — the includes-gate (:370) SKIPS the push BUT the sweep leg
    // (:366-368) STILL RUNS (QUIRK 1 — the gate guards the PUSH only;
    // probe S3 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = vec![".a".to_string()];
    temp_show_zapped_element(".a", &mut list, move |s| {
        push(&l1, &format!("sweep:{}", s));
    });
    assert_eq!(list.len(), 1);
    assert_eq!(log.borrow().join("|"), "sweep:.a");
}

#[test]
fn unit_sweep_before_push_gate() {
    // Order pin: the sweep dispatch fires (:366-368), the push gate
    // (:370-372) AFTER — from an EMPTY list BOTH legs land: the
    // dispatch recorded + the list populated (QUIRK 3 — probe S4
    // pin; the sequential body makes the order structural — the
    // witness is the BOTH-legs combination).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = Vec::new();
    temp_show_zapped_element(".a", &mut list, move |s| {
        push(&l1, &format!("sweep:{}", s));
    });
    assert_eq!(log.borrow().join("|"), "sweep:.a");
    assert_eq!(list, vec![".a".to_string()]);
}

#[test]
fn unit_empty_selector_verbatim() {
    // Passthrough pin: «» rides VERBATIM into the dispatch AND the
    // push (the B303 selector-verbatim family — probe S5 pin).
    let log = new_log();
    let l1 = Rc::clone(&log);
    let mut list: Vec<String> = Vec::new();
    temp_show_zapped_element("", &mut list, move |s| {
        push(&l1, &format!("sweep:[{}]", s));
    });
    assert_eq!(log.borrow().join("|"), "sweep:[]");
    assert_eq!(list, vec![String::new()]);
}

#[test]
fn unit_accumulate_distinct_in_order() {
    // Observed contract (:370-372 across calls): distinct selectors
    // ACCUMULATE in call order (probe S8 pin — the temp-shown list
    // is the sweep memory of tempHideZappedElement).
    let mut list: Vec<String> = Vec::new();
    temp_show_zapped_element(".a", &mut list, |_| {});
    temp_show_zapped_element(".b", &mut list, |_| {});
    temp_show_zapped_element(".c", &mut list, |_| {});
    assert_eq!(
        list,
        vec![".a".to_string(), ".b".to_string(), ".c".to_string()]
    );
}

#[test]
fn unit_repeat_dedup() {
    // Observed contract (:370 includes-gate): the REPEATED selector
    // adds NO duplicate — the list keeps ONE entry per selector
    // (QUIRK 2 — probe S3/S8 pins).
    let mut list: Vec<String> = Vec::new();
    temp_show_zapped_element(".a", &mut list, |_| {});
    temp_show_zapped_element(".b", &mut list, |_| {});
    temp_show_zapped_element(".a", &mut list, |_| {});
    assert_eq!(list, vec![".a".to_string(), ".b".to_string()]);
}

#[test]
fn unit_robustness_arbitrary_selectors_no_panic() {
    // Security/robustness pin: the selector is UNTRUSTED (the
    // caller chain — arbitrary values, duplicates, long strings,
    // non-ASCII) — no panic on any shape; the dedup holds
    // (the includes-gate family).
    let mut list: Vec<String> = Vec::new();
    let inputs: [&str; 6] = ["", "«zap»", "a".repeat(4096).leak(), ".a", "", "«zap»"];
    for s in inputs {
        temp_show_zapped_element(s, &mut list, |_| {});
    }
    // Distinct: «», ««zap»», the long string, «.a» — four entries.
    assert_eq!(list.len(), 4);
    assert_eq!(list[0], "");
    assert_eq!(list[1], "«zap»");
}
