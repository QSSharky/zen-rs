// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B230 (2026-12-27): backs queue Q0955 preInit —
// original src/zen/compact-mode/ZenCompactMode.mjs:80. Ground truth:
// probe b230_probe.js 13/13 (pins P1.1-P1.8). The commit sibling
// (Q0957 log) is covered by zen_compact_mode_log_tests.rs.
// Complexity 12 <= 20 — the floor-7 test set (the GOAL §3 rule);
// the 7 P1 pins fold into 7 tests. Rc/RefCell shared ordered log
// (the order witness: reads BEFORE the call — b224-b229 lessons).
use rewritten_rust::zen::compact_mode::startup_debug::{pre_init, CompactModeStartupState};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

// The pref leg with a scripted value sequence + ordered call log.
fn pref_leg(log: &Log, values: Vec<bool>) -> impl FnMut(&str, bool) -> bool {
    let l = log.clone();
    let vals = Rc::new(RefCell::new(values));
    let idx = Rc::new(RefCell::new(0usize));
    move |key: &str, default: bool| {
        l.borrow_mut().push(format!("read:{}:{}", key, default));
        let i = *idx.borrow();
        *idx.borrow_mut() = i + 1;
        vals.borrow()[i]
    }
}

fn run(log: &Log, values: Vec<bool>) -> CompactModeStartupState {
    let leg = pref_leg(log, values);
    let l2 = log.clone();
    pre_init(leg, move || {
        l2.borrow_mut().push("add-context-menu".to_string())
    })
}

// P1.1: EXACTLY-TWO pref reads (the count witness).
#[test]
fn t1_exactly_two_reads() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, vec![true, true]);
    let reads = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("read:"))
        .count();
    assert_eq!(reads, 2, "exactly two pref reads");
}

// P1.2 + P1.3: keys and defaults VERBATIM (:82-83 / :86-87), IN
// ORDER (enable-at-startup FIRST, debug SECOND).
#[test]
fn t2_keys_defaults_verbatim() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, vec![true, true]);
    let entries = log.borrow().clone();
    assert_eq!(entries[0], "read:zen.view.compact.enable-at-startup:false");
    assert_eq!(entries[1], "read:zen.view.compact.debug:false");
}

// P1.4: state witness — exactly the two named fields carry the
// pref values.
#[test]
fn t4_state_witness() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let s = run(&log, vec![true, true]);
    assert_eq!(
        s,
        CompactModeStartupState {
            was_in_compact_mode: true,
            can_debug_log: true,
        }
    );
    let log2: Log = Rc::new(RefCell::new(Vec::new()));
    let s2 = run(&log2, vec![false, false]);
    assert_eq!(
        s2,
        CompactModeStartupState {
            was_in_compact_mode: false,
            can_debug_log: false,
        }
    );
}

// P1.5 + P1.6: ORDER — BOTH reads BEFORE the addContextMenu call
// (write-then-call preserved); the call rides EXACTLY ONCE.
#[test]
fn t5_order_call_once() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    run(&log, vec![true, true]);
    let entries = log.borrow().clone();
    assert_eq!(entries.len(), 3, "two reads + one call");
    assert_eq!(entries[2], "add-context-menu", "the call rides LAST");
    assert!(entries[0].starts_with("read:"), "first is a read");
    assert!(entries[1].starts_with("read:"), "second is a read");
}

// P1.7: pref values PASS THROUGH unchanged (mixed polarity).
#[test]
fn t7_values_passthrough() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let s = run(&log, vec![true, false]);
    assert!(s.was_in_compact_mode, "first value rides as-is");
    assert!(!s.can_debug_log, "second value rides as-is");
    let log2: Log = Rc::new(RefCell::new(Vec::new()));
    let s2 = run(&log2, vec![false, true]);
    assert!(!s2.was_in_compact_mode);
    assert!(s2.can_debug_log);
}

// P1.8: PURE — two identical runs equal (state + full log).
#[test]
fn t8_pure() {
    let a: Log = Rc::new(RefCell::new(Vec::new()));
    let sa = run(&a, vec![true, false]);
    let b: Log = Rc::new(RefCell::new(Vec::new()));
    let sb = run(&b, vec![true, false]);
    assert_eq!(sa, sb, "PURE — state equal");
    assert_eq!(*a.borrow(), *b.borrow(), "PURE — logs equal");
}

// The domain witness: the pre-init field contract — the log guard
// of the sibling reads `_canDebugLog` (the pair domain); the state
// witness carries BOTH fields so the host can seed its singleton.
#[test]
fn t9_pair_domain_fields() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let s = run(&log, vec![false, true]);
    // The guard field exists and is the second pref:
    assert!(s.can_debug_log);
    // The startup field exists and is the first pref:
    assert!(!s.was_in_compact_mode);
    // Both are plain bools — the port adds no coercion:
    let state = CompactModeStartupState {
        was_in_compact_mode: s.was_in_compact_mode,
        can_debug_log: s.can_debug_log,
    };
    assert_eq!(state, s);
}
