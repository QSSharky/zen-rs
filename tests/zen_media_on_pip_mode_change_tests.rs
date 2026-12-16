// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onPipModeChange()` —
// `src/zen/media/ZenMediaController.sys.mjs:156` (Q1907): the
// PIP-mode attribute toggle + visibility refresh. Pins from probe
// b111_probe.js P4/P5 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::{on_pip_mode_change, should_be_visible};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_pip_on_adds_attribute() {
    // P4a: pip=true → toggleAttribute("pip", true) — the seam
    // receives force=true (ADD), then refresh fires.
    let h = Harness::default();
    on_pip_mode_change(
        true,
        |force| {
            h.log
                .borrow_mut()
                .push(format!("attr:{}", if force { "add" } else { "remove" }))
        },
        || h.log.borrow_mut().push("refresh".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["attr:add".to_string(), "refresh".to_string()]
    );
}

#[test]
fn unit_pip_off_removes_attribute() {
    // P4b: pip=false → toggleAttribute with force=false REMOVES the
    // attribute (the force value passes through raw).
    let h = Harness::default();
    on_pip_mode_change(
        false,
        |force| {
            h.log
                .borrow_mut()
                .push(format!("attr:{}", if force { "add" } else { "remove" }))
        },
        || h.log.borrow_mut().push("refresh".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["attr:remove".to_string(), "refresh".to_string()]
    );
}

#[test]
fn unit_refresh_always_fires() {
    // The refresh leg fires UNCONDITIONALLY on BOTH force values —
    // no early return (the :161 call always executes).
    for pip in [true, false] {
        let h = Harness::default();
        let mut refreshes = 0;
        on_pip_mode_change(pip, |_| {}, || refreshes += 1);
        assert_eq!(refreshes, 1, "refresh skipped for {pip}");
    }
}

#[test]
fn unit_leg_order_exact() {
    // The order witness: attribute toggle FIRST, refresh SECOND
    // (the source order at :157-161).
    let h = Harness::default();
    on_pip_mode_change(
        true,
        |_| h.log.borrow_mut().push("attr".to_string()),
        || h.log.borrow_mut().push("refresh".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["attr".to_string(), "refresh".to_string()]
    );
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each seam fires EXACTLY once per call.
    let h = Harness::default();
    let mut toggles = 0;
    let mut refreshes = 0;
    on_pip_mode_change(false, |_| toggles += 1, || refreshes += 1);
    assert_eq!(toggles, 1);
    assert_eq!(refreshes, 1);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn family_pip_predicate_chain() {
    // P5c family pin: the SAME pip/fullscreen value feeds
    // should_be_visible (Q1900) — a PIP card is never visible, so
    // the refresh leg ends in setHidden(true) for a non-sharing,
    // pip card. The chain: onPipModeChange → refreshVisibility →
    // setHidden(!sbv).
    let pip = true;
    assert!(!should_be_visible(false, pip, 10, 20));
    let hidden = !should_be_visible(false, pip, 10, 20);
    assert!(hidden); // the card hides when PIP engages
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_pip_mode_change(
            true,
            |force| {
                h.log
                    .borrow_mut()
                    .push(format!("attr:{}", if force { "add" } else { "remove" }))
            },
            || h.log.borrow_mut().push("refresh".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is one bool + two FnOnce seams: no injection
    // surface; the body is total; determinism holds.
    let h = Harness::default();
    on_pip_mode_change(
        false,
        |f| assert!(!f),
        || h.log.borrow_mut().push("done".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["done".to_string()]);
}
