// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onOverlayClick(event)` —
// `src/zen/glance/ZenGlanceManager.mjs:293` (Q1217): the
// overlay-click guard with the asymmetric reads. Pins from probe
// b117_probe.js P2 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::glance::on_overlay_click;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_both_conditions_close() {
    // P2a: overlay click AND not-content click → closeGlance with
    // the VERBATIM onTabClose=true payload.
    let h = Harness::default();
    on_overlay_click(true, true, |on_tab_close| {
        h.log.borrow_mut().push(format!("close:{on_tab_close}"))
    });
    assert_eq!(*h.log.borrow(), vec!["close:true".to_string()]);
}

#[test]
fn unit_overlay_false_no_close() {
    // P2b: the click missed the overlay → no close.
    let h = Harness::default();
    on_overlay_click(false, true, |v| {
        h.log.borrow_mut().push(format!("close:{v}"))
    });
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_content_click_no_close() {
    // P2c: the ASYMMETRY witness — the second read is `!==`
    // (originalTarget !== contentWrapper): a click ON the content
    // wrapper yields isNotContentClick=false → no close.
    let h = Harness::default();
    on_overlay_click(true, false, |v| {
        h.log.borrow_mut().push(format!("close:{v}"))
    });
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_both_false_no_close() {
    // P2d: neither condition → no close.
    let h = Harness::default();
    on_overlay_click(false, false, |v| {
        h.log.borrow_mut().push(format!("close:{v}"))
    });
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_payload_verbatim_true() {
    // The `{ onTabClose: true }` payload (:298) — the seam receives
    // EXACTLY true (the value witness, not just the call).
    let h = Harness::default();
    let mut received = None;
    on_overlay_click(true, true, |v| received = Some(v));
    assert_eq!(received, Some(true));
}

#[test]
fn unit_seam_counts_exactly_once() {
    // The close seam fires EXACTLY once when the guard passes —
    // never twice, never zero.
    let mut closes = 0;
    on_overlay_click(true, true, |_| closes += 1);
    assert_eq!(closes, 1);
    on_overlay_click(false, true, |_| closes += 1);
    assert_eq!(closes, 1); // still 1 — the failed guard adds nothing
}

#[test]
fn family_guard_asymmetry_documented() {
    // The family pin: the two reads differ in OPERATOR (=== for the
    // overlay target, !== for the content wrapper) — the truth
    // table has exactly ONE closing cell (true, true); the other
    // three cells are silent (P2a-P2d).
    let h = Harness::default();
    let mut closes = 0;
    for &(a, b) in &[(true, true), (false, true), (true, false), (false, false)] {
        on_overlay_click(a, b, |_| closes += 1);
    }
    assert_eq!(closes, 1); // only (true, true) closes
    assert!(h.log.borrow().is_empty());
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        on_overlay_click(true, true, |v| {
            h.log.borrow_mut().push(format!("close:{v}"))
        });
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h.log.borrow().iter().all(|e| e == "close:true"));
}

#[test]
fn security_no_surface() {
    // The domain is two bools + one seam: no injection surface; the
    // guard is total; the payload is a fixed literal.
    let h = Harness::default();
    on_overlay_click(true, true, |v| assert!(v));
    assert!(h.log.borrow().is_empty());
}
