// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B243 (2026-12-27): backs queue Q1778 getSpaces --
// original src/zen/little-window/ZenLittleWindow.sys.mjs:236 (the
// service method `getSpaces()`). Ground truth: probe b243_probe.js
// 7/7 (this file backs pins P1.1-P1.7). Complexity 8 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (find-match middle index, the spaces[0] fallback, the empty-list
// null, the verbatim pref literals + exactly-once seam, the ==
// collapse witnesses, exactly-once + purity, the carrier invariant).
// State: Rc<RefCell> seam log (bind-first per capture -- ONE closure,
// the E0597 lesson b235-b242).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::get_spaces;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn uuids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// Runs the port with a logging pref seam; returns (result, log).
fn run_port(list: &[&str], pref_value: &str, log: &Log) -> Option<usize> {
    // Bind-first for the closure capture (the E0597 lesson,
    // b235-b242): the seam gets its OWN clone.
    let log_pref = Rc::clone(log);
    get_spaces(&uuids(list), move |name, default| {
        log_pref
            .borrow_mut()
            .push(format!("pref:{}:{}", name, default));
        pref_value.to_string()
    })
}

#[test]
fn t1_find_match_middle_index() {
    // P1.1: find match at a middle index -- the FIRST-match decision.
    let log = state();
    let ret = run_port(&["a", "b", "c"], "b", &log);
    assert_eq!(ret, Some(1));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn t2_no_match_fallback_first() {
    // P1.2: find NO match, non-empty list -- the spaces[0] fallback
    // (the ?? leg 2).
    let log = state();
    let ret = run_port(&["a", "b"], "z", &log);
    assert_eq!(ret, Some(0));
}

#[test]
fn t3_empty_list_null() {
    // P1.3: EMPTY list -> None (the null leg); the pref value is
    // IRRELEVANT (both find and spaces[0] are undefined).
    let log1 = state();
    let log2 = state();
    assert_eq!(run_port(&[], "a", &log1), None);
    assert_eq!(run_port(&[], "", &log2), None);
}

#[test]
fn t4_verbatim_literals_exactly_once() {
    // P1.4: the pref seam receives EXACTLY ("zen.workspaces.active",
    // "") -- the JS :238 literals VERBATIM -- exactly once.
    let log = state();
    run_port(&["a"], "a", &log);
    assert_eq!(
        *log.borrow(),
        vec!["pref:zen.workspaces.active:".to_string()]
    );
}

#[test]
fn t5_eq_collapse_witnesses() {
    // P1.5: the LOOSE == on string-typed operands collapses to
    // string equality: (a) CASE-SENSITIVE ("A" vs "a" -> no match ->
    // fallback 0); (b) the EMPTY uuid matches the EMPTY pref default
    // ("" == "" -> the find leg, NOT the fallback -- discriminated by
    // placing the match at index 1).
    let log_a = state();
    assert_eq!(run_port(&["A", "b"], "a", &log_a), Some(0));
    let log_b = state();
    assert_eq!(run_port(&["x", ""], "", &log_b), Some(1));
}

#[test]
fn t6_exactly_once_and_purity() {
    // P1.6: per call the seam fires ONCE; two independent calls on
    // the SAME log double the count (no hidden state inside the port).
    let log = state();
    run_port(&["a"], "a", &log);
    run_port(&["b"], "b", &log);
    assert_eq!(log.borrow().len(), 2);
    for entry in log.borrow().iter() {
        assert_eq!(entry, "pref:zen.workspaces.active:");
    }
}

#[test]
fn t7_carrier_invariant() {
    // P1.7: Some(idx) -> 0 <= idx < len; None ONLY for the empty
    // list; duplicate uuids -> the FIRST index (find semantics).
    let log_dup = state();
    let dup = run_port(&["a", "b", "a"], "a", &log_dup);
    assert_eq!(dup, Some(0));
    let log_range = state();
    let fallback = run_port(&["x", "y"], "q", &log_range);
    assert_eq!(fallback, Some(0));
    let log_empty = state();
    assert_eq!(run_port(&[], "q", &log_empty), None);
    // The invariant itself: every Some is in range.
    for (list, pref) in [
        (vec!["a".to_string(), "b".to_string()], "a".to_string()),
        (vec!["a".to_string(), "b".to_string()], "z".to_string()),
        (vec![], "a".to_string()),
    ] {
        if let Some(idx) = get_spaces(&list, move |_, _| pref.clone()) {
            assert!(
                idx < list.len(),
                "index {} out of range for len {}",
                idx,
                list.len()
            );
        }
    }
}
