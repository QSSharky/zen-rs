// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `stopUpdateChecks` (Q0409). Original
// `src/zen/about/zen-about.js:196-203`: guard `if (!this.#updater) return;`
// (:197-199), then removeListener(#updateListener) (:200), stop() (:201),
// `#updater = null` (:202). Consumer: destroy() :46. Seams model the three
// updater operations in source order; None models a null `#updater` (:27/:202).
use rewritten_rust::zen::about::stop_update_checks;

fn reference_sequence(present: bool) -> Vec<String> {
    // Independent reference: guard on updater presence, then the three
    // operations in source order (:200 -> :201 -> :202).
    if !present {
        return Vec::new();
    }
    vec![
        "remove_listener".to_string(),
        "stop".to_string(),
        "clear_updater".to_string(),
    ]
}

fn three_seams(log: &Rc<RefCell<Vec<String>>>) -> (impl Fn(), impl Fn(), impl Fn()) {
    // Witness seams appending to a shared log; built once per scenario.
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    (
        move || l1.borrow_mut().push("remove_listener".to_string()),
        move || l2.borrow_mut().push("stop".to_string()),
        move || l3.borrow_mut().push("clear_updater".to_string()),
    )
}

#[test]
fn unit_guard_none_short_circuits() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater) = three_seams(&log);
    // Updater absent (#updater null, :27/:202): the guard (:197-199) returns
    // before any operation — the seams never fire even though they exist.
    stop_update_checks(None);
    let _ = (remove_listener, stop, clear_updater);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_some_calls_all_three_in_source_order() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater) = three_seams(&log);
    stop_update_checks(Some((&remove_listener, &stop, &clear_updater)));
    assert_eq!(
        *log.borrow(),
        vec![
            "remove_listener".to_string(),
            "stop".to_string(),
            "clear_updater".to_string(),
        ]
    );
}

#[test]
fn contract_pinned_order_and_exactly_once() {
    // Pinned literals: operation order removeListener (:200) -> stop (:201)
    // -> null assignment (:202); each exactly once per call; nothing after.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater) = three_seams(&log);
    stop_update_checks(Some((&remove_listener, &stop, &clear_updater)));
    let seq = log.borrow().clone();
    assert_eq!(
        seq,
        vec![
            "remove_listener".to_string(),
            "stop".to_string(),
            "clear_updater".to_string(),
        ]
    );
    assert_eq!(seq.len(), 3);
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: updater present/absent x pre-filled witness log; compare the
    // observed sequence against the independent reference.
    for present in [false, true] {
        for prefill in [0usize, 1, 3] {
            let log = Rc::new(RefCell::new(Vec::<String>::new()));
            for _ in 0..prefill {
                log.borrow_mut().push("prefill".to_string());
            }
            let base = log.borrow().len();
            let (remove_listener, stop, clear_updater) = three_seams(&log);
            let updater: Option<(&dyn Fn(), &dyn Fn(), &dyn Fn())> = if present {
                Some((&remove_listener, &stop, &clear_updater))
            } else {
                None
            };
            stop_update_checks(updater);
            let reference = reference_sequence(present);
            assert_eq!(log.borrow()[base..].to_vec(), reference);
            assert_eq!(log.borrow().len(), base + reference.len());
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The function keeps no state: repeated independent calls produce the
    // same sequence; a shared log accumulates exactly three entries per call.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    for round in 0..5 {
        let (remove_listener, stop, clear_updater) = three_seams(&log);
        stop_update_checks(Some((&remove_listener, &stop, &clear_updater)));
        assert_eq!(log.borrow().len(), (round + 1) * 3);
    }
}

#[test]
fn behavioral_destroy_consumer_witness() {
    // Consumer destroy() (:45-48): stopUpdateChecks() runs first (:46), then
    // window.clearTimeout(this.#copiedTimer) (:47 — Q0396's own body, modeled
    // here only as the following witness step, not ported in this batch).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater) = three_seams(&log);
    let l4 = log.clone();
    let clear_timeout = move || l4.borrow_mut().push("clear_timeout".to_string());

    stop_update_checks(Some((&remove_listener, &stop, &clear_updater)));
    clear_timeout();
    assert_eq!(
        *log.borrow(),
        vec![
            "remove_listener".to_string(),
            "stop".to_string(),
            "clear_updater".to_string(),
            "clear_timeout".to_string(),
        ]
    );
}

#[test]
fn adversarial_seam_panic_propagates_and_skips_rest() {
    // JS semantics: no try/catch at :196-203 — an exception from
    // removeListener/stop propagates and skips the remaining statements.
    // Rust mirrors: panic unwinds, later seams never run.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let remove_listener = move || {
        l1.borrow_mut().push("remove_listener".to_string());
        panic!("removeListener threw");
    };
    let stop = move || l2.borrow_mut().push("stop".to_string());
    let clear_updater = move || l3.borrow_mut().push("clear_updater".to_string());

    let result = catch_unwind(AssertUnwindSafe(|| {
        stop_update_checks(Some((&remove_listener, &stop, &clear_updater)));
    }));
    assert!(result.is_err());
    // stop (:201) and the null assignment (:202) never run after the throw.
    assert_eq!(*log.borrow(), vec!["remove_listener".to_string()]);
}
