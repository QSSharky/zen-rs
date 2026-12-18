// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `on_boost_size_pressed` —
// `src/zen/boosts/ZenBoostsEditor.mjs:821` (Q0488 — size 22, SYNC):
// the boost-size cycle head (ALL THREE callees DONE ports —
// update_size_button_visuals Q0502 / update_current_boost Q0509 /
// the manager's update_boost_size_override Q0529 — host-wired seam,
// NO new NS seams). Pins from probe b282_probe.js E1-E10 (Node v24
// host-language reimplementation; NOT original-code runs). No
// CHAIN-WITNESS this batch: the callees are established DONE ports —
// the follow-leg ORDER pinned via the harness seams (recorded in
// FINDINGS «B282»). Citation: ZenBoostsEditor.mjs:821 — the queue
// row Q0488 (exact line, no ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::on_boost_size_pressed;

/// The run — the logging harness (linkedBrowser=777). Returns the
/// written-state value (the final sizeOverride).
fn run_size(log: &RefCell<Vec<String>>, size: f64) -> f64 {
    on_boost_size_pressed(
        size,
        777,
        |linked, value, disable| {
            log.borrow_mut()
                .push(format!("override:{linked}:{value}:{disable}"));
        },
        || log.borrow_mut().push("size-visuals".to_string()),
        || log.borrow_mut().push("current-boost".to_string()),
    )
}

// E1 step 1: 1 → 1.1 — NO override call; 2 legs (visuals + current);
// return 1.1.
#[test]
fn size_step_one() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_size(&log, 1.0);
    assert_eq!(*log.borrow(), vec!["size-visuals", "current-boost"]);
    assert_eq!(ret, 1.1);
}

// E2 step 2: 1.1 → 1.25.
#[test]
fn size_step_two() {
    let log = RefCell::new(Vec::<String>::new());
    assert_eq!(run_size(&log, 1.1), 1.25);
}

// E3 step 3: 1.25 → 1.5.
#[test]
fn size_step_three() {
    let log = RefCell::new(Vec::<String>::new());
    assert_eq!(run_size(&log, 1.25), 1.5);
}

// E4 step 4: 1.5 → 0.9.
#[test]
fn size_step_four() {
    let log = RefCell::new(Vec::<String>::new());
    assert_eq!(run_size(&log, 1.5), 0.9);
}

// E5 WRAP step 5: 0.9 → 1 — the override call RIDES (the ONLY step
// with it); the VALUE argument = 1 (read AFTER the assignment — the
// NEW value, NOT the old 0.9 — QUIRK); disable=true; 3 legs IN
// ORDER (override → visuals → current).
#[test]
fn size_wrap_step() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_size(&log, 0.9);
    assert_eq!(
        *log.borrow(),
        vec!["override:777:1:true", "size-visuals", "current-boost"]
    );
    assert_eq!(ret, 1.0);
}

// E6 no-match: 2 → UNCHANGED (2) — no branch; the override does NOT
// ride; the follow legs STILL run (unconditional); return 2.
#[test]
fn size_no_match() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_size(&log, 2.0);
    assert_eq!(*log.borrow(), vec!["size-visuals", "current-boost"]);
    assert_eq!(ret, 2.0);
}

// E7 NaN: NaN == anything is FALSE — falls through ALL branches —
// UNCHANGED (NaN); the follow legs run; return NaN.
#[test]
fn size_nan_falls_through() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_size(&log, f64::NAN);
    assert_eq!(*log.borrow(), vec!["size-visuals", "current-boost"]);
    assert!(ret.is_nan(), "NaN rides unchanged");
}

// E8 FULL CYCLE: five presses from 1 — 1 → 1.1 → 1.25 → 1.5 → 0.9
// → 1 (the FIFTH press wraps + rides the override); the override
// count over the cycle = 1; the legs = 5×2 + 1 = 11.
#[test]
fn size_full_cycle() {
    let log = RefCell::new(Vec::<String>::new());
    let mut size = 1.0;
    let mut seq = Vec::<f64>::new();
    for _ in 0..5 {
        size = run_size(&log, size);
        seq.push(size);
    }
    assert_eq!(seq, vec![1.1, 1.25, 1.5, 0.9, 1.0], "the ring order");
    let legs = log.borrow();
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("override:")).count(),
        1,
        "the override rides ONCE per cycle"
    );
    assert_eq!(legs.len(), 11, "5×2 + 1 override");
}

// E9 override VALUE quirk (explicit): the argument is the NEW value
// 1 — the leg contains ":1:" (NOT ":0.9:").
#[test]
fn size_override_new_value_not_old() {
    let log = RefCell::new(Vec::<String>::new());
    run_size(&log, 0.9);
    let leg = log.borrow()[0].clone();
    assert!(leg.contains(":1:"), "the NEW value rides");
    assert!(!leg.contains("0.9"), "the OLD value does NOT ride");
}

// E10 purity: identical input twice — identical legs + return; ×1000
// runs (the convention).
#[test]
fn size_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    let ret_first = run_size(&first, 1.0);
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        let ret = run_size(&log, 1.0);
        assert_eq!(*log.borrow(), expected, "purity violated");
        assert_eq!(ret, ret_first, "the return is pure");
    }
}
