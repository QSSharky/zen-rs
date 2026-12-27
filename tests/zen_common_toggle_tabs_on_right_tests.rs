// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B246 (2026-12-27): backs queue Q0854 toggleTabsOnRight --
// original src/zen/common/modules/ZenVerticalTabsManager.mjs:702
// (the object-literal method `toggleTabsOnRight()`). Ground
// truth: probe b246_probe.js 7/7 (this file backs pins
// P1.1-P1.7). Complexity 4 <= 20 -- the floor-7 test set (the
// GOAL section 3 rule); the pins fold 1:1 (read true -> write
// false, read false -> write true, the verbatim dotted key +
// exactly-once, the read-before-write order, the arity-0 read
// seam, purity, stability + strict boolean).
// NOTE (t3): the WRITE key is a port-owned VERBATIM literal --
// the log carries the key as seen by the setter target.
// State: plain Vec log (the toggle_expand test-bin precedent --
// ONE closure borrows the log; the t4 ops witness uses RefCell
// because BOTH closures touch the same variable there).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::toggle_tabs_on_right;
use std::cell::RefCell;

type Log = Vec<(String, bool)>;

/// Runs the port over a read value; the setter target records the
/// full call log (keys and values, in order).
fn run_port(old: bool, log: &mut Log) {
    toggle_tabs_on_right(|| old, |key, value| log.push((key.to_string(), value)));
}

#[test]
fn t1_read_true_writes_false() {
    // P1.1: read true -> write false (the on->off toggle).
    let mut log: Log = Vec::new();
    run_port(true, &mut log);
    assert_eq!(
        log,
        vec![("zen.tabs.vertical.right-side".to_string(), false)]
    );
}

#[test]
fn t2_read_false_writes_true() {
    // P1.2: read false -> write true (the off->on toggle).
    let mut log: Log = Vec::new();
    run_port(false, &mut log);
    assert_eq!(
        log,
        vec![("zen.tabs.vertical.right-side".to_string(), true)]
    );
}

#[test]
fn t3_verbatim_dotted_key_exactly_once() {
    // P1.3: the WRITE key is the :703/:704 literal VERBATIM (dots,
    // NOT underscores) and the setter fires EXACTLY ONCE per toggle.
    let mut log: Log = Vec::new();
    run_port(true, &mut log);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].0, "zen.tabs.vertical.right-side");
}

#[test]
fn t4_read_before_write_order() {
    // P1.4: ORDER -- the read fires BEFORE the write (sequence
    // witness; RefCell because BOTH closures touch the ops log).
    let ops = RefCell::new(Vec::<&str>::new());
    toggle_tabs_on_right(
        || {
            ops.borrow_mut().push("get");
            true
        },
        |_key, _value| ops.borrow_mut().push("set"),
    );
    assert_eq!(*ops.borrow(), vec!["get", "set"]);
}

#[test]
fn t5_read_seam_arity_zero_single_read() {
    // P1.5: the READ seam is 0-arg (the key lives host-side -- the
    // toggle_expand get_expanded precedent; the 1-arg
    // are_tabs_on_right_side seam shape is DISCRIMINATED -- static
    // witness: `|| old` admits only the zero-arg call) and fires
    // EXACTLY ONCE per toggle.
    let mut reads = 0usize;
    let mut log: Log = Vec::new();
    toggle_tabs_on_right(
        || {
            reads += 1;
            true
        },
        |key, value| log.push((key.to_string(), value)),
    );
    assert_eq!(reads, 1);
    assert_eq!(log.len(), 1);
}

#[test]
fn t6_purity_two_calls_double() {
    // P1.6: the port holds NO hidden state; two independent calls
    // double the counts (2 reads + 2 writes).
    let mut reads = 0usize;
    let mut writes = 0usize;
    let mut runner = |old: bool| {
        toggle_tabs_on_right(
            || {
                reads += 1;
                old
            },
            |_key, _value| writes += 1,
        );
    };
    runner(true);
    runner(false);
    assert_eq!(reads, 2);
    assert_eq!(writes, 2);
}

#[test]
fn t7_stability_strict_boolean() {
    // P1.7: repeated calls with the SAME input give the IDENTICAL
    // log; the written value is a STRICT boolean (the port coerces
    // nothing -- the Q0573 sister-port cross-reference; typed via
    // the bool log).
    let mut a: Log = Vec::new();
    let mut b: Log = Vec::new();
    run_port(true, &mut a);
    run_port(true, &mut b);
    assert_eq!(a, b);
    assert_eq!(a[0].1, false);
    let mut c: Log = Vec::new();
    run_port(false, &mut c);
    assert_eq!(c[0].1, true);
}
