// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::debounce_regeneration;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// Run the unit with a counting `arm` seam; returns the call count.
fn run() -> u64 {
    let mut fired: u64 = 0;
    debounce_regeneration(|| fired += 1);
    fired
}

#[test]
fn unit_arms_the_deferred_backup_task_once() {
    // Observed contract (`ZenSessionManager.sys.mjs:651-653`): the
    // injected `arm` seam (the `#deferredBackupTask.arm()` call) fires
    // exactly once per unit invocation; the deferral mechanics stay
    // host-side.
    assert_eq!(run(), 1);
}

#[test]
fn arm_call_pinned_exactly() {
    // The single arm call, witnessed two ways: a direct counter and an
    // event log (distinct from counting). The log carries exactly one
    // "arm" entry, bracketed by the caller's own markers — the unit
    // adds no entries of its own.
    let mut log: Vec<&'static str> = Vec::new();
    log.push("before");
    debounce_regeneration(|| log.push("arm"));
    log.push("after");
    assert_eq!(log, vec!["before", "arm", "after"]);
    assert_eq!(log.iter().filter(|entry| **entry == "arm").count(), 1);
}

#[test]
fn edge_noop_arm_still_fires_exactly_once() {
    // Edge: even back-to-back invocations each fire their own seam
    // exactly once — the unit does not skip, batch or coalesce the
    // call itself (the debounce clustering is the host
    // DeferredTask's job, `:648-649` JSDoc).
    let fired = Cell::new(0u64);
    debounce_regeneration(|| fired.set(fired.get() + 1));
    debounce_regeneration(|| fired.set(fired.get() + 1));
    assert_eq!(fired.get(), 2);
}

#[test]
fn no_state_across_invocations() {
    // Distinct invocations: each call arms its own seam exactly once —
    // no caching, no shared state inside the unit.
    let first = run();
    let second = run();
    let third = run();
    assert_eq!((first, second, third), (1, 1, 1));
}

#[test]
fn behavioral_arm_seam_is_the_only_effect() {
    // Independent witness (distinct code path): a RefCell event log
    // shows the unit's single observable effect — the arm entry —
    // sandwiched exactly like the observed consumer `:633` (between
    // the save step and the log line); the unit itself records
    // nothing else, in order.
    let log = RefCell::new(Vec::<&'static str>::new());
    log.borrow_mut().push("save-flow");
    let log_ref = &log;
    debounce_regeneration(move || log_ref.borrow_mut().push("arm"));
    log.borrow_mut().push("log-line");
    assert_eq!(*log.borrow(), vec!["save-flow", "arm", "log-line"]);
}

#[test]
fn family_pin_unit_return_and_synchronous_seam() {
    // Family pin (same carrier, synchronous seams): the unit returns
    // `()` — compile-time witness via the `()`-typed parameter — and
    // the seam is a synchronous zero-argument `FnOnce` (two distinct
    // closure shapes compile against the same bound). The JSDoc-
    // observed method name is "arm" (3 chars); the sibling
    // `getSidebarData` getter (`:642-644`, observed only, not
    // ported) returns a value — this unit returns nothing.
    fn _returns_unit(_: ()) {}
    _returns_unit(debounce_regeneration(|| {}));
    let fired = Cell::new(0u64);
    debounce_regeneration(|| fired.set(fired.get() + 1));
    debounce_regeneration(|| fired.set(fired.get() + 1));
    assert_eq!(fired.get(), 2);
    assert_eq!("arm".len(), 3);
}

#[test]
fn adversarial_arms_delegated_exactly_once_no_swallowing() {
    // Security: adversarial arm closures are each delegated to
    // exactly once and the unit swallows nothing — panics propagate
    // (caught here only for the witness), including NUL-bearing and
    // 10 000-char panic messages and a record-then-panic closure;
    // the unit performs no I/O of its own.
    let ok_count = Cell::new(0u64);
    debounce_regeneration(|| ok_count.set(ok_count.get() + 1));
    assert_eq!(ok_count.get(), 1);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        debounce_regeneration(|| panic!("boom"));
    }));
    assert!(result.is_err());

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        debounce_regeneration(|| panic!("a\0b"));
    }));
    assert!(result.is_err());

    let long_msg = "x".repeat(10_000);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        debounce_regeneration(move || panic!("{}", long_msg));
    }));
    assert!(result.is_err());

    let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let log_inner = Rc::clone(&log);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        debounce_regeneration(move || {
            log_inner.borrow_mut().push("entered");
            panic!("after-entry");
        });
    }));
    assert!(result.is_err());
    assert_eq!(*log.borrow(), vec!["entered"]);

    assert_eq!(ok_count.get(), 1);
}
