// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async on_TabGroupExpand(event)`
// — `src/zen/folders/ZenFolders.mjs:573` (Q1137): the
// group-EXPAND handler (the SAME guard + linearization +
// finishedAnimating seam as the pair member; the ONLY
// difference: the animateExpand seam). Family import:
// on_tab_group_collapse (Q1132 — the pair; the B128
// family-pair scheme). Pins from probe b140_probe.js P4/P5/P6/P7
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenFolders.mjs:573 — the queue row Q1137
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_group_collapse, on_tab_group_expand};

/// Run the port; the record lands in `log`.
fn run(target: u64, is_zen_folder: bool, log: &Rc<RefCell<Vec<String>>>) {
    let log_g = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_f = Rc::clone(log);
    on_tab_group_expand(
        target,
        move |g| {
            log_g.borrow_mut().push(format!("isZenFolder:{g}"));
            is_zen_folder
        },
        move |g| {
            log_a.borrow_mut().push(format!("animateExpand:{g}"));
        },
        move |g| {
            log_f.borrow_mut().push(format!("finishedAnimating:{g}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:574-580) — the
/// guard-then-sequence formulation: the non-folder group
/// returns with ZERO effects; the folder group runs the
/// animateExpand seam THEN the finished seam (the linearized
/// order — B133).
fn reference(target: u64, is_zen_folder: bool) -> Vec<String> {
    let mut rec = vec![format!("isZenFolder:{target}")];
    if !is_zen_folder {
        return rec;
    }
    rec.push(format!("animateExpand:{target}"));
    rec.push(format!("finishedAnimating:{target}"));
    rec
}

#[test]
fn unit_full_sequence() {
    // P4a: isZenFolder -> animateExpand -> finished (the FIXED
    // order — the pair member's shape).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["isZenFolder:30", "animateExpand:30", "finishedAnimating:30"]
    );
}

#[test]
fn unit_guard_zero_effects() {
    // The non-folder guard — ZERO effects beyond the probe
    // (the SAME guard as the pair member).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, false, &log);
    assert_eq!(log.borrow().clone(), vec!["isZenFolder:30"]);
}

#[test]
fn unit_seams_receive_the_target() {
    // Both seams receive the group handle (identity
    // pass-through).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(77, true, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"animateExpand:77".to_string()));
    assert!(rec.contains(&"finishedAnimating:77".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The target × guard matrix against the independent
    // reference.
    for target in [1_u64, 30, 77, u64::MAX] {
        for is_zen_folder in [true, false] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(target, is_zen_folder, &log);
            assert_eq!(
                log.borrow().clone(),
                reference(target, is_zen_folder),
                "target={target} is_zen={is_zen_folder}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time (both
    // guard sides).
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(30, true, &log);
        assert_eq!(
            log.borrow().clone(),
            vec!["isZenFolder:30", "animateExpand:30", "finishedAnimating:30"],
            "i={i}"
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        run(30, false, &log);
        assert_eq!(log.borrow().clone(), vec!["isZenFolder:30"], "i={i}");
    }
}

#[test]
fn security_target_opaque_guard_from_seam() {
    // P6a/P6c: the target handle is OPAQUE (u64::MAX verbatim);
    // the guard value comes from the SEAM (the port decides
    // NOTHING).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("isZenFolder:{}", u64::MAX),
            format!("animateExpand:{}", u64::MAX),
            format!("finishedAnimating:{}", u64::MAX)
        ]
    );
}

#[test]
fn family_link_collapse_pair_diff() {
    // P4b/P7a: the pair diff — SAME guard + SAME finished seam;
    // the animate seam DIFFERS (Expand vs Collapse). Both ports
    // coexist; the traces differ ONLY in the animate name.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, true, &log);
    let log_c = Rc::clone(&log);
    let log_cg = Rc::clone(&log_c);
    let log_ca = Rc::clone(&log_c);
    let log_cf = Rc::clone(&log_c);
    on_tab_group_collapse(
        30,
        move |g| {
            log_cg.borrow_mut().push(format!("isZenFolder:{g}"));
            true
        },
        move |g| {
            log_ca.borrow_mut().push(format!("animateCollapse:{g}"));
        },
        move |g| {
            log_cf.borrow_mut().push(format!("finishedAnimating:{g}"));
        },
    );
    let rec = log.borrow().clone();
    // the expand half (this port):
    assert_eq!(rec[1], "animateExpand:30");
    // the collapse half: the guard probe + the DIFFERENT
    // animate + the SAME finished:
    assert_eq!(rec[3], "isZenFolder:30");
    assert_eq!(rec[4], "animateCollapse:30");
    assert_eq!(rec[5], "finishedAnimating:30");
}
