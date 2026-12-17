// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#unwatchNewTabPasteModifier()` —
// `src/zen/spaces/ZenSpace.mjs:659` (Q2558): the watch teardown
// (?.-abort + the unconditional offer(false)). Pins from probe
// b126_probe.js P3/P6/P7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::unwatch_new_tab_paste_modifier;

#[test]
fn unit_with_abort_fires_abort() {
    // P3a: an existing AbortController — the abort fires.
    let aborted = std::cell::Cell::new(false);
    unwatch_new_tab_paste_modifier(Some(|| aborted.set(true)), |_| {});
    assert!(aborted.get());
}

#[test]
fn unit_null_abort_skips() {
    // P3b: the optional chaining — None skips the abort (no
    // panic, no fabricate).
    unwatch_new_tab_paste_modifier(None::<fn()>, |_| {});
}

#[test]
fn unit_offer_false_unconditional() {
    // P3b QUIRK: the offer(false) fires EVEN WITHOUT an abort.
    let offered = std::cell::Cell::new(true);
    unwatch_new_tab_paste_modifier(None::<fn()>, |v| offered.set(v));
    assert!(!offered.get());
    let offered2 = std::cell::Cell::new(true);
    unwatch_new_tab_paste_modifier(Some(|| {}), |v| offered2.set(v));
    assert!(!offered2.get());
}

#[test]
fn unit_order_abort_then_offer() {
    // The abort fires BEFORE the offer.
    let order = std::cell::RefCell::new(Vec::new());
    unwatch_new_tab_paste_modifier(Some(|| order.borrow_mut().push("abort")), |_| {
        order.borrow_mut().push("offer")
    });
    assert_eq!(*order.borrow(), vec!["abort", "offer"]);
}

#[test]
fn unit_offer_receives_false_literal() {
    // The offer argument is the false literal — never the state.
    let mut seen = true;
    unwatch_new_tab_paste_modifier(None::<fn()>, |v| seen = v);
    assert!(!seen);
}

#[test]
fn unit_single_fire_each_seam() {
    // Each seam fires EXACTLY once per call.
    let aborts = std::cell::Cell::new(0_usize);
    let offers = std::cell::Cell::new(0_usize);
    unwatch_new_tab_paste_modifier(Some(|| aborts.set(aborts.get() + 1)), |_| {
        offers.set(offers.get() + 1)
    });
    assert_eq!(aborts.get(), 1);
    assert_eq!(offers.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:660-662): the abort is
    // optional; the offer is not.
    let reference = |has_abort: bool| -> Vec<&'static str> {
        let mut rec = Vec::new();
        if has_abort {
            rec.push("abort");
        }
        rec.push("offer(false)");
        rec
    };
    for has_abort in [false, true] {
        let got = std::cell::RefCell::new(Vec::new());
        unwatch_new_tab_paste_modifier(
            has_abort.then(|| || got.borrow_mut().push("abort")),
            |_| got.borrow_mut().push("offer(false)"),
        );
        assert_eq!(*got.borrow(), reference(has_abort));
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical effect per abort state.
    for i in 0..1000 {
        let has_abort = i % 2 == 0;
        let got = std::cell::RefCell::new(Vec::new());
        unwatch_new_tab_paste_modifier(
            has_abort.then(|| || got.borrow_mut().push("abort")),
            |_| got.borrow_mut().push("offer(false)"),
        );
        let expected: Vec<&str> = if has_abort {
            vec!["abort", "offer(false)"]
        } else {
            vec!["offer(false)"]
        };
        assert_eq!(*got.borrow(), expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The port passes only the false literal — no data travels;
    // no interpretation surface.
    let mut seen = true;
    unwatch_new_tab_paste_modifier(None::<fn()>, |v| seen = v);
    assert!(!seen);
}

#[test]
fn family_link_q2555() {
    // P1c/P6a: the LeaveUnwatch identity of the Q2555 setup IS
    // this port — the mouseleave lambda calls unwatch; the
    // AbortController field is the Q2556 watch state (:636 —
    // deferred row).
    let mut offer_state = None;
    unwatch_new_tab_paste_modifier(None::<fn()>, |v| offer_state = Some(v));
    assert_eq!(offer_state, Some(false));
}
