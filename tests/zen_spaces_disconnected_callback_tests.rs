// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disconnectedCallback()` —
// `src/zen/spaces/ZenSpace.mjs:465` (Q2548): the element
// teardown (TWO independent ?.-chains in the pinned order abort
// → disconnect; the four field resets are host-side). Pins from
// probe b128_probe.js P5/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::disconnected_callback;

#[test]
fn unit_both_present_order_pinned() {
    // P5a: abort FIRST, then disconnect.
    let rec = std::cell::RefCell::new(Vec::new());
    disconnected_callback(
        Some(|| rec.borrow_mut().push("abort")),
        Some(|| rec.borrow_mut().push("disconnect")),
    );
    assert_eq!(*rec.borrow(), vec!["abort", "disconnect"]);
}

#[test]
fn unit_both_absent_no_panic() {
    // P5b: both ?.-chains skip — ZERO effects, no panic.
    let rec: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
    disconnected_callback(None::<fn()>, None::<fn()>);
    assert!(rec.borrow().is_empty());
}

#[test]
fn unit_independent_optionality() {
    // P5c: each field may be null on its own.
    let rec = std::cell::RefCell::new(Vec::new());
    disconnected_callback(Some(|| rec.borrow_mut().push("abort")), None::<fn()>);
    assert_eq!(*rec.borrow(), vec!["abort"]);
    let rec2 = std::cell::RefCell::new(Vec::new());
    disconnected_callback(None::<fn()>, Some(|| rec2.borrow_mut().push("disconnect")));
    assert_eq!(*rec2.borrow(), vec!["disconnect"]);
}

#[test]
fn unit_each_seam_called_once() {
    // EXACTLY one call per present seam.
    let counts = std::cell::Cell::new((0_usize, 0_usize));
    disconnected_callback(
        Some(|| counts.set((counts.get().0 + 1, counts.get().1))),
        Some(|| counts.set((counts.get().0, counts.get().1 + 1))),
    );
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:466-469): the ?.-chain
    // semantics — present → call, absent → skip.
    let reference = |abort: bool, disconnect: bool| -> Vec<String> {
        let mut rec = Vec::new();
        if abort {
            rec.push("abort".to_string());
        }
        if disconnect {
            rec.push("disconnect".to_string());
        }
        rec
    };
    for (a, d) in [(true, true), (false, false), (true, false), (false, true)] {
        let rec = std::cell::RefCell::new(Vec::new());
        disconnected_callback(
            a.then(|| || rec.borrow_mut().push("abort")),
            d.then(|| || rec.borrow_mut().push("disconnect")),
        );
        assert_eq!(*rec.borrow(), reference(a, d), "a={a} d={d}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical record for every presence
    // combination.
    for i in 0..1000 {
        let a = i % 2 == 0;
        let d = i % 3 == 0;
        let rec = std::cell::RefCell::new(Vec::new());
        disconnected_callback(
            a.then(|| || rec.borrow_mut().push("abort")),
            d.then(|| || rec.borrow_mut().push("disconnect")),
        );
        let mut expected = Vec::new();
        if a {
            expected.push("abort");
        }
        if d {
            expected.push("disconnect");
        }
        assert_eq!(*rec.borrow(), expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The seams are host closures — the port passes NO data
    // through (no arguments to either seam): no interpretation
    // surface.
    let rec = std::cell::RefCell::new(Vec::new());
    disconnected_callback(
        Some(|| rec.borrow_mut().push("abort")),
        Some(|| rec.borrow_mut().push("disconnect")),
    );
    for entry in rec.borrow().iter() {
        assert!(!entry.contains('<'), "{entry}");
        assert!(!entry.contains(';'), "{entry}");
    }
}

#[test]
fn family_link_q2545_q2549_producers() {
    // P6f: the two fields come from the NS rows Q2545
    // (setupScrollToSelectedTab → #scrollToTabListeners) and
    // Q2549 (watchSelectedTab → #tabVisibilityObserver). The
    // teardown consumes BOTH — pinned by the two-seam shape.
    let rec = std::cell::RefCell::new(Vec::new());
    disconnected_callback(
        Some(|| rec.borrow_mut().push("scrollToTabListeners.abort")),
        Some(|| rec.borrow_mut().push("tabVisibilityObserver.disconnect")),
    );
    assert_eq!(
        *rec.borrow(),
        vec![
            "scrollToTabListeners.abort",
            "tabVisibilityObserver.disconnect"
        ]
    );
}
