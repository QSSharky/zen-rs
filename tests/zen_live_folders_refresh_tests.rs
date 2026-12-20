// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::live_folders::{refresh, LiveFolderItems};

// Pins from probe b411_probe.js R1–R5 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:29 — the queue row Q1827 (exact line, no
// ranges). The async barrier is HOST-RESOLVED (B406 — the mirror is
// synchronous; the call ORDER is the pin).

fn harness(
    log: &Rc<RefCell<Vec<String>>>,
) -> (
    impl FnOnce(),
    impl FnOnce() -> Option<LiveFolderItems>,
    impl FnOnce(),
) {
    let log_disarm = Rc::clone(log);
    let log_fetch = Rc::clone(log);
    let log_arm = Rc::clone(log);
    (
        move || log_disarm.borrow_mut().push("disarm".to_owned()),
        move || {
            log_fetch.borrow_mut().push("fetch".to_owned());
            Some(LiveFolderItems)
        },
        move || log_arm.borrow_mut().push("arm".to_owned()),
    )
}

#[test]
fn unit_disarm_fetch_arm_order() {
    // JS :30-32 — the order disarm THEN fetch THEN arm (R1 adjacency).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (disarm, fetch, arm) = harness(&log);
    refresh(disarm, fetch, arm);
    assert_eq!(
        *log.borrow(),
        vec!["disarm".to_owned(), "fetch".to_owned(), "arm".to_owned()]
    );
}

#[test]
fn unit_passthrough_some() {
    // JS :33 — return result — the fetch result rides through (R2).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (disarm, fetch, arm) = harness(&log);
    let result = refresh(disarm, fetch, arm);
    assert_eq!(result, Some(LiveFolderItems));
}

#[test]
fn unit_null_result_still_arms() {
    // JS :31-32 — a NULL fetch result does NOT skip the arm (R3 — no
    // early exit before :32).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_arm = Rc::clone(&log);
    let result = refresh(
        || log.borrow_mut().push("disarm".to_owned()),
        || {
            log_arm.borrow_mut().push("fetch".to_owned());
            None
        },
        || log_arm.borrow_mut().push("arm".to_owned()),
    );
    assert_eq!(result, None);
    assert!(log.borrow().contains(&"arm".to_owned()));
}

#[test]
fn unit_seam_call_counts_exactly_one_each() {
    // One port call → disarm ×1 + fetch ×1 + arm ×1 (R1 count leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (disarm, fetch, arm) = harness(&log);
    refresh(disarm, fetch, arm);
    let entries = log.borrow();
    assert_eq!(entries.iter().filter(|e| *e == "disarm").count(), 1);
    assert_eq!(entries.iter().filter(|e| *e == "fetch").count(), 1);
    assert_eq!(entries.iter().filter(|e| *e == "arm").count(), 1);
}

#[test]
fn unit_fetch_between_disarm_and_arm() {
    // The fetch seam fires strictly BETWEEN disarm and arm (the index
    // pin — R1 order robustness).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (disarm, fetch, arm) = harness(&log);
    refresh(disarm, fetch, arm);
    let entries = log.borrow();
    let fetch_at = entries.iter().position(|e| e == "fetch").expect("fetch");
    assert_eq!(fetch_at, 1);
    assert_eq!(entries[0], "disarm");
    assert_eq!(entries[2], "arm");
}

#[test]
fn unit_arm_is_last_entry() {
    // The arm closes the sequence (R1 — nothing logs after it).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (disarm, fetch, arm) = harness(&log);
    refresh(disarm, fetch, arm);
    assert_eq!(log.borrow().last().map(String::as_str), Some("arm"));
}

#[test]
fn behavioral_repeated_calls_double() {
    // Two calls → the log DOUBLES (no carried state between calls —
    // the R-legs purity).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (d1, f1, a1) = harness(&log);
    refresh(d1, f1, a1);
    let first = log.borrow().clone();
    let (d2, f2, a2) = harness(&log);
    refresh(d2, f2, a2);
    let mut expected = first.clone();
    expected.extend(first);
    assert_eq!(*log.borrow(), expected);
}

#[test]
fn security_total_domain_leg_arms() {
    // QUIRK R4/R5 (documented in the port): the JS throw-escape leg
    // (fetch throws → arm SKIPPED) is host-resolved — the Rust seam is
    // TOTAL; the total-domain analog (fetch → None) STILL arms (the
    // representable leg — R3). The ungated null-task TypeError (R5) is
    // a host-contract violation, not representable.
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = refresh(|| {}, || None, || log.borrow_mut().push("arm".to_owned()));
    assert_eq!(result, None);
    assert_eq!(*log.borrow(), vec!["arm".to_owned()]);
}
