// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `queueCollapsedRelayout(group)` —
// `src/zen/folders/ZenFolders.mjs:508` (Q1133): the collapsed
// relayout queue-adder (the FIRST-ADD rAF pattern: the schedule
// ONLY when the queue is empty; the add ALWAYS; the boxed flush
// closure — the Q1136 seam). Family import: cancel_popup_timer
// (Q1131 — the sibling conditional-effect port; the B128
// family-pair scheme). Pins from probe b141_probe.js P3/P5/P6/P7
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenFolders.mjs:508 — the queue row Q1133
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{cancel_popup_timer, queue_collapsed_relayout};

/// Run the port; the rAF seam EXECUTES the boxed callback
/// (the same-frame simulation); the record lands in `log`.
fn run(group: u64, queue_is_empty: bool, log: &Rc<RefCell<Vec<String>>>) {
    let log_r = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_f = Rc::clone(log);
    queue_collapsed_relayout(
        group,
        queue_is_empty,
        move || {
            log_f.borrow_mut().push("flush".to_string());
        },
        move |cb| {
            log_r.borrow_mut().push("raf".to_string());
            cb(); // the host executes the callback (same-frame sim)
        },
        move |g| {
            log_a.borrow_mut().push(format!("add:{g}"));
        },
    );
}

/// Independent reference (ZenFolders.mjs:509-513): the
/// conditional-schedule + unconditional-add formulation.
fn reference(group: u64, queue_is_empty: bool) -> Vec<String> {
    let mut rec = Vec::new();
    if queue_is_empty {
        rec.push("raf".to_string());
        rec.push("flush".to_string());
    }
    rec.push(format!("add:{group}"));
    rec
}

#[test]
fn unit_empty_queue_schedules_and_adds() {
    // P3a: the empty queue — rAF scheduled (the callback
    // executed) + the add.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, true, &log);
    assert_eq!(log.borrow().clone(), vec!["raf", "flush", "add:30"]);
}

#[test]
fn unit_nonempty_queue_adds_only() {
    // P3b: the NON-empty queue — NO second rAF (the flush is
    // already scheduled); the add happens alone.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(31, false, &log);
    assert_eq!(log.borrow().clone(), vec!["add:31"]);
}

#[test]
fn unit_add_always_happens() {
    // The add fires in BOTH cases (the schedule is the ONLY
    // conditional part).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(30, true, &log);
    run(31, false, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.iter().filter(|e| e.starts_with("add:")).count(), 2);
}

#[test]
fn unit_boxed_callback_is_the_flush() {
    // P7c: the rAF seam receives the BOXED callback — executing
    // it produces EXACTLY the flush effect (the closure
    // identity: the port built it from the flush seam).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_r = Rc::clone(&log);
    let log_a = Rc::clone(&log);
    let log_f = Rc::clone(&log);
    let received = Rc::new(std::cell::Cell::new(false));
    let received_r = Rc::clone(&received);
    queue_collapsed_relayout(
        30,
        true,
        move || {
            log_f.borrow_mut().push("flush".to_string());
        },
        move |cb| {
            log_r.borrow_mut().push("raf".to_string());
            received_r.set(true);
            cb();
        },
        move |g| {
            log_a.borrow_mut().push(format!("add:{g}"));
        },
    );
    assert!(received.get());
    assert_eq!(log.borrow().clone(), vec!["raf", "flush", "add:30"]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The group × emptiness matrix against the independent
    // reference.
    for group in [30_u64, 31, u64::MAX] {
        for queue_is_empty in [true, false] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(group, queue_is_empty, &log);
            assert_eq!(
                log.borrow().clone(),
                reference(group, queue_is_empty),
                "group={group} empty={queue_is_empty}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(30, true, &log);
        assert_eq!(log.borrow().clone(), reference(30, true), "i={i}");
    }
}

#[test]
fn security_handles_opaque_group() {
    // P6b: the group handle is OPAQUE (u64::MAX travels
    // verbatim into the add).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, false, &log);
    assert_eq!(log.borrow().clone(), vec![format!("add:{}", u64::MAX)]);
}

#[test]
fn family_link_sibling_independent_guards() {
    // P7 (family): the sibling cancel_popup_timer has TWO
    // INDEPENDENT guards (BOTH fire); THIS port's schedule is
    // conditional on the emptiness (XOR-shape: schedule-then-add
    // vs guard-guard). Both ports coexist.
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_c = Rc::clone(&log);
    let log_n = Rc::clone(&log);
    let log_h = Rc::clone(&log);
    cancel_popup_timer(
        Some(5),
        Some(60),
        move |t| {
            log_c.borrow_mut().push(format!("clearTimeout:{t}"));
        },
        move |_| {
            log_n.borrow_mut().push("setMouseTimer:None".to_string());
        },
        move |p, arg| {
            log_h.borrow_mut().push(format!("hidePopup:{p}:{arg}"));
        },
    );
    run(30, true, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.len(), 6); // 3 (sibling) + 3 (this port)
    assert_eq!(rec[2], "hidePopup:60:true");
    assert_eq!(rec[3], "raf");
}
