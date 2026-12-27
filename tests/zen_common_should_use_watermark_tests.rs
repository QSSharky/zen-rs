// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B249 (2026-12-27): backs queue Q0766 shouldUseWatermark --
// original src/zen/common/modules/ZenStartup.mjs:35 (the private
// getter `get #shouldUseWatermark()`, body :35-41). Ground
// truth: probe b249_probe.js 7/7 (this file backs pins
// P1.1-P1.7). Size 7 <= 20 -- the GOAL section 3 floor-7 set
// stands alone (the body has NO switch/match; the per-branch
// rule for size > 20 does not apply). The pins fold 1:1 (the
// all-favorable case, the pref dominance, the two host-state
// falsings, the negation flip, the VERBATIM literal pair, the
// all-unfavorable case, the single seam fire).
// State: RefCell (the seam-call log is the ONLY witness -- the
// B246 t4 RefCell precedent). The seam closure is BUILT INSIDE
// run_port and consumed by the call (the B248 run_port pattern --
// a helper RETURNING impl FnOnce over a &RefCell capture fires
// E0700 hidden-lifetime-capture under edition 2021).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::should_use_watermark;
use std::cell::RefCell;

struct Witness {
    pref_calls: Vec<(&'static str, bool)>,
}

impl Witness {
    fn new() -> RefCell<Witness> {
        RefCell::new(Witness {
            pref_calls: Vec::new(),
        })
    }
}

/// Runs the port once against a shared witness; the seam closure
/// (built HERE, consumed by the call) records the EXACT
/// (name, default) pair it receives and returns the scripted
/// pref result.
fn run_port(w: &RefCell<Witness>, pref_result: bool, workspaces: bool, hides: bool) -> bool {
    let seam = move |name: &str, default: bool| {
        w.borrow_mut().pref_calls.push((leak_static(name), default));
        pref_result
    };
    should_use_watermark(seam, workspaces, hides)
}

fn leak_static(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

#[test]
fn t1_all_favorable() {
    // P1.1: pref on + workspaces on + toolbar visible -> true.
    let w = Witness::new();
    let result = run_port(&w, true, true, false);
    assert!(result);
}

#[test]
fn t2_pref_false_dominates() {
    // P1.2: pref false -> false even with both host states favorable.
    let w = Witness::new();
    let result = run_port(&w, false, true, false);
    assert!(!result);
}

#[test]
fn t3_workspaces_false() {
    // P1.3: shouldHaveWorkspaces false -> false (pref on).
    let w = Witness::new();
    let result = run_port(&w, true, false, false);
    assert!(!result);
}

#[test]
fn t4_negation_flips() {
    // P1.4: hidesTabsToolbar true -> false (the ! operand).
    let w = Witness::new();
    let result = run_port(&w, true, true, true);
    assert!(!result);
}

#[test]
fn t5_seam_literals_verbatim() {
    // P1.5: the seam receives EXACTLY ("zen.watermark.enabled",
    // false) -- the VERBATIM port-owned literal pair.
    let w = Witness::new();
    run_port(&w, true, true, false);
    let calls = w.borrow();
    assert_eq!(calls.pref_calls.len(), 1);
    assert_eq!(calls.pref_calls[0], ("zen.watermark.enabled", false));
}

#[test]
fn t6_all_unfavorable() {
    // P1.6: pref false + workspaces false + toolbar hidden -> false.
    let w = Witness::new();
    let result = run_port(&w, false, false, true);
    assert!(!result);
}

#[test]
fn t7_seam_fires_once_per_call() {
    // P1.7: two independent calls -> the seam fires EXACTLY twice
    // (FnOnce: no double pref read; no hidden state).
    let w = Witness::new();
    run_port(&w, true, true, false);
    run_port(&w, true, true, false);
    let calls = w.borrow();
    assert_eq!(calls.pref_calls.len(), 2);
}
