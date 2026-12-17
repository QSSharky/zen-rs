// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `cancelPopupTimer()` —
// `src/zen/folders/ZenFolders.mjs:488` (Q1131): the popup/timer
// cancel (TWO INDEPENDENT guards — no short-circuit; the
// clearTimeout + null-reset; the hidePopup with the literal
// true). Family import: queue_collapsed_relayout (Q1133 — the
// sibling conditional-effect port; the B128 family-pair scheme).
// Pins from probe b141_probe.js P2/P5/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:488 — the queue row Q1131 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::cancel_popup_timer;

/// Run the port; the record lands in `log`.
fn run(mouse_timer: Option<u64>, popup: Option<u64>, log: &Rc<RefCell<Vec<String>>>) {
    let log_c = Rc::clone(log);
    let log_n = Rc::clone(log);
    let log_h = Rc::clone(log);
    cancel_popup_timer(
        mouse_timer,
        popup,
        move |t| {
            log_c.borrow_mut().push(format!("clearTimeout:{t}"));
        },
        move |value| {
            log_n.borrow_mut().push(format!("setMouseTimer:{value:?}"));
        },
        move |p, arg| {
            log_h.borrow_mut().push(format!("hidePopup:{p}:{arg}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:489-495): the two
/// INDEPENDENT guards (both may fire; order: timer first).
fn reference(mouse_timer: Option<u64>, popup: Option<u64>) -> Vec<String> {
    let mut rec = Vec::new();
    if mouse_timer.is_some() {
        rec.push(format!("clearTimeout:{}", mouse_timer.expect("t")));
        rec.push("setMouseTimer:None".to_string());
    }
    if let Some(p) = popup {
        rec.push(format!("hidePopup:{p}:true"));
    }
    rec
}

#[test]
fn unit_both_guards_fire() {
    // P2a: BOTH guards fire — INDEPENDENT (no short-circuit).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some(5), Some(60), &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["clearTimeout:5", "setMouseTimer:None", "hidePopup:60:true"]
    );
}

#[test]
fn unit_timer_guard_reset_to_null() {
    // The timer guard: clearTimeout THEN the field reset
    // (the set-mouse-timer seam with None — the = null write).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some(5), None, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["clearTimeout:5", "setMouseTimer:None"]
    );
}

#[test]
fn unit_popup_hide_literal_true() {
    // P2e: the hidePopup argument literal TRUE.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(None, Some(60), &log);
    assert_eq!(log.borrow().clone(), vec!["hidePopup:60:true"]);
}

#[test]
fn unit_neither_zero_effects() {
    // P2d: both absent — ZERO effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(None, None, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The timer × popup matrix against the independent
    // reference.
    for mouse_timer in [None, Some(5_u64), Some(u64::MAX)] {
        for popup in [None, Some(60_u64), Some(u64::MAX)] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(mouse_timer, popup, &log);
            assert_eq!(
                log.borrow().clone(),
                reference(mouse_timer, popup),
                "timer={mouse_timer:?} popup={popup:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time (all
    // four combinations).
    for i in 0..250 {
        for (t, p) in [
            (Some(5), Some(60)),
            (None, Some(60)),
            (Some(5), None),
            (None, None),
        ] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(t, p, &log);
            assert_eq!(
                log.borrow().clone(),
                reference(t, p),
                "i={i} t={t:?} p={p:?}"
            );
        }
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P6a/P6b: the handles are OPAQUE (u64::MAX travels
    // verbatim); the hidePopup argument is a FIXED literal.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some(u64::MAX), Some(u64::MAX), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("clearTimeout:{}", u64::MAX),
            "setMouseTimer:None".to_string(),
            format!("hidePopup:{}:true", u64::MAX)
        ]
    );
}

#[test]
fn family_link_sibling_conditional() {
    // P7 (family): the sibling queue_collapsed_relayout is the
    // SAME conditional-effect shape (a guard-then-effect); the
    // DIFFERENCE: this port has TWO INDEPENDENT guards (both
    // fire), the sibling's schedule is conditional on the queue
    // emptiness. Both ports coexist.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some(5), Some(60), &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.len(), 3); // both guards fired
                              // the sibling: the conditional schedule + the unconditional add
    let log_q = Rc::new(RefCell::new(Vec::new()));
    {
        let log_r = Rc::clone(&log_q);
        let log_a = Rc::clone(&log_q);
        let log_f = Rc::clone(&log_q);
        rewritten_rust::zen::folders::queue_collapsed_relayout(
            30,
            true,
            move || {
                log_f.borrow_mut().push("flush".to_string());
            },
            move |cb| {
                log_r.borrow_mut().push("raf".to_string());
                cb();
            },
            move |g| {
                log_a.borrow_mut().push(format!("add:{g}"));
            },
        );
    }
    assert_eq!(log_q.borrow().clone(), vec!["raf", "flush", "add:30"]);
}
