// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B229 (2026-12-27): backs queue Q2987 eventListener —
// original src/zen/tabs/ZenPinnedTabManager.mjs:55. Ground truth:
// probe b229_probe.js 8/8 (pins P1.1-P1.8). The commit sibling
// (Q2988 addPinnedTabListener — the SAME house, DONE) is covered by
// zen_tabs_add_pinned_tab_listener_tests.rs. Complexity 5 <= 20 —
// the floor-7 test set (the GOAL §3 rule); the 8 P1 pins fold into
// 7 tests. Plain &mut Vec log (no aliasing — Rc/RefCell NOT needed;
// the b224-b228 lessons applied where they matter).
use rewritten_rust::zen::tabs::pinned_tab_listener::{event_listener, PinnedTabListener};

// The VERBATIM witness literals (:10 — static ALL_EVENTS).
const TAB_PINNED: &str = "TabPinned";
const TAB_UNPINNED: &str = "TabUnpinned";

fn reg(handlers: &[&str]) -> Vec<PinnedTabListener> {
    handlers
        .iter()
        .map(|h| PinnedTabListener {
            handler: h.to_string(),
        })
        .collect()
}

type Log = Vec<(String, String)>;

fn run(listeners: &[PinnedTabListener], event_type: &str, calls: &mut Log) {
    event_listener(listeners, event_type, |t, l| {
        calls.push((t.to_string(), l.handler.clone()))
    });
}

// P1.1: EMPTY registry — zero dispatch calls, NO error (the for-of
// over an empty slice is vacuous).
#[test]
fn t1_empty_vacuous() {
    let mut calls: Log = Vec::new();
    run(&[], TAB_PINNED, &mut calls);
    assert!(calls.is_empty(), "the empty registry walks vacuously");
}

// P1.2: ONE listener — ONE dispatch carrying (event_type, handler).
#[test]
fn t2_single_listener() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["a"]);
    run(&rs, TAB_PINNED, &mut calls);
    assert_eq!(calls, vec![("TabPinned".to_string(), "a".to_string())]);
}

// P1.3: ORDER — dispatch order EQUALS slice order (three listeners).
#[test]
fn t3_order_matches_slice() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["a", "b", "c"]);
    run(&rs, TAB_UNPINNED, &mut calls);
    let order: Vec<&str> = calls.iter().map(|c| c.1.as_str()).collect();
    assert_eq!(order, vec!["a", "b", "c"]);
}

// P1.4: EXACTLY-ONCE — each listener dispatched exactly once (no
// double-fire, no skips).
#[test]
fn t4_exactly_once() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["a", "b", "c", "d"]);
    run(&rs, TAB_PINNED, &mut calls);
    assert_eq!(calls.len(), 4, "one dispatch per listener");
    let seen: std::collections::HashSet<&str> = calls.iter().map(|c| c.1.as_str()).collect();
    assert_eq!(seen.len(), 4, "distinct handlers, no repeats");
}

// P1.5: event.type PASSES THROUGH VERBATIM on EVERY dispatch (no
// mutation, no re-encoding); the witness literals are an
// independent copy (:10).
#[test]
fn t5_event_type_verbatim() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["a", "b"]);
    run(&rs, TAB_UNPINNED, &mut calls);
    assert_eq!(
        calls.iter().map(|c| c.0.as_str()).collect::<Vec<&str>>(),
        vec![TAB_UNPINNED, TAB_UNPINNED],
        "the same event type rides all calls"
    );
    assert_eq!(TAB_PINNED, "TabPinned");
    assert_eq!(TAB_UNPINNED, "TabUnpinned");
}

// P1.6: handler label rides through INTACT (the dispatch carries the
// registry entry's own label, not a derived value).
#[test]
fn t6_handler_intact() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["one", "two"]);
    run(&rs, TAB_PINNED, &mut calls);
    assert_eq!(
        calls.iter().map(|c| c.1.as_str()).collect::<Vec<&str>>(),
        vec!["one", "two"]
    );
}

// P1.7 + P1.8: EMPTY event type — NO special-casing (JS has no
// guard); PURE — two identical runs equal.
#[test]
fn t7_empty_type_and_pure() {
    let mut calls: Log = Vec::new();
    let rs = reg(&["a"]);
    run(&rs, "", &mut calls);
    assert_eq!(calls, vec![("".to_string(), "a".to_string())]);
    let mut calls_b: Log = Vec::new();
    run(&rs, TAB_PINNED, &mut calls_b);
    let mut calls_c: Log = Vec::new();
    run(&rs, TAB_PINNED, &mut calls_c);
    assert_eq!(calls_b, calls_c, "PURE — two identical runs equal");
    assert_eq!(calls_b.len(), 1);
}
