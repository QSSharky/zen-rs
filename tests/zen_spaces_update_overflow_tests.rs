// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateOverflow()` —
// `src/zen/spaces/ZenSpace.mjs:357` (Q2535): the overflow-state
// notifier. Pins from probe b124_probe.js P1/P7/P8 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::spaces::{overflows, update_overflow};

#[test]
fn unit_no_scrollbox_silence() {
    // P1a: the missing-scrollbox guard — EARLY return, the dispatch
    // NEVER fires (whatever the overflows fact).
    let fired = std::cell::Cell::new(false);
    update_overflow(false, true, |_| fired.set(true));
    assert!(!fired.get());
    update_overflow(false, false, |_| fired.set(true));
    assert!(!fired.get());
}

#[test]
fn unit_overflows_dispatches_overflow() {
    // P1b: overflowing — the "overflow" literal dispatches.
    let log = std::cell::RefCell::new(Vec::new());
    update_overflow(true, true, |t| log.borrow_mut().push(t.to_string()));
    assert_eq!(*log.borrow(), vec!["overflow".to_string()]);
}

#[test]
fn unit_underflows_dispatches_underflow() {
    // P1c: not overflowing — the "underflow" literal dispatches.
    let log = std::cell::RefCell::new(Vec::new());
    update_overflow(true, false, |t| log.borrow_mut().push(t.to_string()));
    assert_eq!(*log.borrow(), vec!["underflow".to_string()]);
}

#[test]
fn unit_literals_verbatim() {
    // P1d: BOTH literals are VERBATIM — exact strings, no case or
    // spelling drift (the value witness).
    for (overflows_fact, expected) in [(true, "overflow"), (false, "underflow")] {
        let log = std::cell::RefCell::new(Vec::new());
        update_overflow(true, overflows_fact, |t| {
            log.borrow_mut().push(t.to_string())
        });
        assert_eq!(log.borrow()[0], expected);
    }
}

#[test]
fn unit_single_dispatch_per_call() {
    // The branch dispatches EXACTLY once (no double-fire).
    let calls = std::cell::Cell::new(0_usize);
    update_overflow(true, true, |_| calls.set(calls.get() + 1));
    update_overflow(true, false, |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:358-365): explicit nested
    // branches recording the dispatched literal.
    let reference = |has: bool, ov: bool| -> Option<&'static str> {
        if !has {
            return None;
        }
        if ov {
            return Some("overflow");
        }
        Some("underflow")
    };
    for has in [false, true] {
        for ov in [false, true] {
            let log = std::cell::RefCell::new(Vec::new());
            update_overflow(has, ov, |t| log.borrow_mut().push(t.to_string()));
            let expected = reference(has, ov);
            let got: Option<String> = log.borrow().first().cloned();
            assert_eq!(got.as_deref(), expected, "has={has} ov={ov}");
        }
    }
}

#[test]
fn family_fact_is_q2537() {
    // P7a: the branch fact IS the overflows getter (Q2537) —
    // end-to-end: the field state routes the literal.
    let overflowing = overflows(|| true);
    let log = std::cell::RefCell::new(Vec::new());
    update_overflow(true, overflowing, |t| log.borrow_mut().push(t.to_string()));
    assert_eq!(*log.borrow(), vec!["overflow".to_string()]);
    let under = overflows(|| false);
    let log2 = std::cell::RefCell::new(Vec::new());
    update_overflow(true, under, |t| log2.borrow_mut().push(t.to_string()));
    assert_eq!(*log2.borrow(), vec!["underflow".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // P8: 1000 repeated calls — the identical literal each time.
    for i in 0..1000 {
        let log = std::cell::RefCell::new(Vec::new());
        update_overflow(true, i % 2 == 0, |t| log.borrow_mut().push(t.to_string()));
        assert_eq!(
            log.borrow()[0],
            if i % 2 == 0 { "overflow" } else { "underflow" },
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is bools + &str-seam: no injection surface; the
    // literals are fixed by the port; every input pair is total.
    for has in [false, true] {
        for ov in [false, true] {
            let mut seen = String::new();
            update_overflow(has, ov, |t| seen = t.to_string());
            assert!(seen.is_empty() || seen == "overflow" || seen == "underflow");
        }
    }
}
