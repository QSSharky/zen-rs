// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#dispatchItemEvent(eventName, item)` —
// the leading-`#` private convention DROPPED (B171) —
// `src/zen/split-view/ZenViewSplitter.mjs:1144` (Q2837 — size 8):
// `new CustomEvent(eventName, { detail: { item }, bubbles: true,
// cancelable: false })` + `item.dispatchEvent(event)` — the
// construction is host-side; the VERBATIM flag pair lives in the
// port. Citation: ZenViewSplitter.mjs:1144 — the queue row Q2837
// (own line, exact, no range). Pins from probe b203_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::split_view::dispatch_item_event;
use std::cell::{Cell, RefCell};

/// The IN-TEST reference — an independent flag-pair model.
fn ref_flags() -> (bool, bool) {
    // JS: bubbles: true, cancelable: false — the VERBATIM pair.
    (true, false)
}

#[test]
fn unit_bubbles_true_verbatim() {
    // P2: the first flag reaches the seam as TRUE (bubbles).
    let bubbles = Cell::new(false);
    dispatch_item_event(1, "evt", |_, _, b, _| bubbles.set(b));
    assert!(bubbles.get());
}

#[test]
fn unit_cancelable_false_verbatim() {
    // P2: the second flag reaches the seam as FALSE (cancelable).
    let cancelable = Cell::new(true);
    dispatch_item_event(1, "evt", |_, _, _, c| cancelable.set(c));
    assert!(!cancelable.get());
}

#[test]
fn unit_event_name_passthrough() {
    // The event name flows through verbatim (the port performs no
    // rewriting — the caller owns the name).
    let name = std::cell::RefCell::new(String::new());
    dispatch_item_event(1, "zen-split-view-event", |_, n, _, _| {
        *name.borrow_mut() = n.to_string();
    });
    assert_eq!(*name.borrow(), "zen-split-view-event");
}

#[test]
fn unit_item_handle_flows() {
    // The item handle reaches the seam unchanged (edge values).
    for item in [0u64, 42, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        dispatch_item_event(item, "evt", |h, _, _, _| seen.set(h));
        assert_eq!(seen.get(), item);
    }
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one dispatch out (no duplication).
    let calls = Cell::new(0);
    dispatch_item_event(1, "evt", |_, _, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: extreme handles + long event names never panic
    // (the port is pure seam orchestration).
    let long = "e".repeat(10000);
    dispatch_item_event(u64::MAX, &long, |_, _, _, _| ());
    // no panic — the port carries no input-dependent logic.
}

#[test]
fn family_pair_constant_flag_shape() {
    // Family pin: the boolean-seam family — the B201 can_close_glance
    // port computes its result FROM boolean inputs; this port passes
    // CONSTANT flags (true/false) through regardless of the event
    // name (witness: the pair is identical across two different
    // names).
    let pair_a = RefCell::new((false, true));
    dispatch_item_event(1, "name-a", |_, _, b, c| {
        *pair_a.borrow_mut() = (b, c);
    });
    let pair_b = RefCell::new((false, true));
    dispatch_item_event(2, "name-b", |_, _, b, c| {
        *pair_b.borrow_mut() = (b, c);
    });
    assert_eq!(*pair_a.borrow(), *pair_b.borrow());
    assert_eq!(*pair_a.borrow(), ref_flags());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let seen = RefCell::new((false, true));
        dispatch_item_event(i as u64, "evt", |_, _, b, c| {
            *seen.borrow_mut() = (b, c);
        });
        assert_eq!(*seen.borrow(), ref_flags(), "case {i}");
    }
}
