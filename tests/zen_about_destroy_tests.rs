// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `destroy` (Q0396). Original
// `src/zen/about/zen-about.js:45-48`: `this.stopUpdateChecks();` (:46) then
// `window.clearTimeout(this.#copiedTimer);` (:47). Consumer: window unload
// listener with { once: true } (:42). Composition: the updater guard lives
// inside stop_update_checks (B067); the timer clear always runs.
use rewritten_rust::zen::about::destroy;

fn reference_sequence(present: bool) -> Vec<String> {
    // Independent reference: updater operations only when an updater exists
    // (guard inside stopUpdateChecks), timer clear unconditional.
    let mut seq = Vec::new();
    if present {
        seq.push("remove_listener".to_string());
        seq.push("stop".to_string());
        seq.push("clear_updater".to_string());
    }
    seq.push("clear_timeout".to_string());
    seq
}

fn seams(log: &Rc<RefCell<Vec<String>>>) -> (impl Fn(), impl Fn(), impl Fn(), impl Fn()) {
    // Witness seams appending to a shared log; built once per scenario.
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    (
        move || l1.borrow_mut().push("remove_listener".to_string()),
        move || l2.borrow_mut().push("stop".to_string()),
        move || l3.borrow_mut().push("clear_updater".to_string()),
        move || l4.borrow_mut().push("clear_timeout".to_string()),
    )
}

#[test]
fn unit_present_delegates_then_clears_timer() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
    destroy(
        Some((&remove_listener, &stop, &clear_updater)),
        &clear_timeout,
    );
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
fn unit_absent_guard_inside_stop_still_clears_timer() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
    // #updater null (:27/:202): stop_update_checks returns early (:197-199),
    // but the timer clear (:47) is the second statement of destroy — it runs.
    destroy(None, &clear_timeout);
    let _ = (remove_listener, stop, clear_updater);
    assert_eq!(*log.borrow(), vec!["clear_timeout".to_string()]);
}

#[test]
fn contract_pinned_order_and_exactly_once() {
    // Pinned: statement order :46 -> :47; each witness exactly once; nothing
    // before or after.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
    destroy(
        Some((&remove_listener, &stop, &clear_updater)),
        &clear_timeout,
    );
    let seq = log.borrow().clone();
    assert_eq!(seq, reference_sequence(true));
    assert_eq!(seq.len(), 4);
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: updater present/absent x pre-filled witness log.
    for present in [false, true] {
        for prefill in [0usize, 1, 3] {
            let log = Rc::new(RefCell::new(Vec::<String>::new()));
            for _ in 0..prefill {
                log.borrow_mut().push("prefill".to_string());
            }
            let base = log.borrow().len();
            let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
            let updater: Option<(&dyn Fn(), &dyn Fn(), &dyn Fn())> = if present {
                Some((&remove_listener, &stop, &clear_updater))
            } else {
                None
            };
            destroy(updater, &clear_timeout);
            assert_eq!(log.borrow()[base..].to_vec(), reference_sequence(present));
            assert_eq!(log.borrow().len(), base + reference_sequence(present).len());
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The function keeps no state: repeated independent calls produce the
    // same sequence; a shared log accumulates the expected block per call.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    for round in 0..5 {
        let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
        destroy(
            Some((&remove_listener, &stop, &clear_updater)),
            &clear_timeout,
        );
        assert_eq!(log.borrow().len(), (round + 1) * 4);
    }
}

#[test]
fn behavioral_unload_consumer_witness() {
    // Consumer (:39-42): the window "unload" listener with { once: true }
    // invokes destroy. The once-semantics live in the unported DOM listener;
    // the port is stateless, so each invocation produces the full sequence.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (remove_listener, stop, clear_updater, clear_timeout) = seams(&log);
    let on_unload = || {
        destroy(
            Some((&remove_listener, &stop, &clear_updater)),
            &clear_timeout,
        );
    };
    on_unload();
    assert_eq!(*log.borrow(), reference_sequence(true));
    // A second (host-level) invocation is not suppressed by the port — the
    // { once: true } dedup is the listener registry's job (unported DOM).
    on_unload();
    assert_eq!(log.borrow().len(), 8);
}

#[test]
fn adversarial_seam_panic_propagates_and_skips_rest() {
    // JS semantics: no try/catch at :45-48 — an exception from stopUpdateChecks
    // propagates and window.clearTimeout (:47) is skipped. Rust mirrors.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let remove_listener = move || {
        l1.borrow_mut().push("remove_listener".to_string());
        panic!("removeListener threw");
    };
    let stop = move || l2.borrow_mut().push("stop".to_string());
    let clear_updater = move || l3.borrow_mut().push("clear_updater".to_string());
    let clear_timeout = move || l4.borrow_mut().push("clear_timeout".to_string());

    let result = catch_unwind(AssertUnwindSafe(|| {
        destroy(
            Some((&remove_listener, &stop, &clear_updater)),
            &clear_timeout,
        );
    }));
    assert!(result.is_err());
    // stop (:201), the null assign (:202) and clearTimeout (:47) never run
    // after the throw from removeListener (:200 via :46).
    assert_eq!(*log.borrow(), vec!["remove_listener".to_string()]);
}
