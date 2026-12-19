// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `firstUpdated()` —
// `src/zen/library/ZenLibrary.mjs:1026-1031` (Q1388 — size 6):
// the lifecycle hook (the optional-super gate + the footer
// builder). Citation: ZenLibrary.mjs:1026 — the queue row Q1388
// (own line, exact, no range). Pins from probe b323_probe.js
// (54/54 — Node v24 host-language reimplementation).
use rewritten_rust::zen::library::zen_library::first_updated;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_super_then_build_order() {
    // FU1: the order — super FIRST, then buildFooterButtons.
    let order = RefCell::new(Vec::<String>::new());
    first_updated(
        Some(|| order.borrow_mut().push("super".to_string())),
        || order.borrow_mut().push("build".to_string()),
    );
    assert_eq!(order.borrow().as_slice(), ["super", "build"]);
}

#[test]
fn unit_absent_super_still_builds() {
    // FU2: super ABSENT (None) — the build leg STILL fires.
    let order = RefCell::new(Vec::<String>::new());
    first_updated(None::<fn()>, || {
        order.borrow_mut().push("build".to_string())
    });
    assert_eq!(order.borrow().as_slice(), ["build"]);
}

#[test]
fn unit_build_once_per_call() {
    // FU3: the build leg fires EXACTLY once per call.
    let fired = RefCell::new(0usize);
    first_updated(Some(|| {}), || *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_super_once_per_call() {
    // FU1 chain: the super leg fires EXACTLY once per call.
    let fired = RefCell::new(0usize);
    first_updated(Some(|| *fired.borrow_mut() += 1), || {});
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_absent_super_no_super_leg() {
    // FU2 chain: None — the super leg NEVER runs (the build
    // counter stays at exactly 1).
    let fired = RefCell::new(0usize);
    first_updated(None::<fn()>, || *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_repeat_calls() {
    // FU3 chain: two calls — two builds.
    let fired = RefCell::new(0usize);
    first_updated(None::<fn()>, || *fired.borrow_mut() += 1);
    first_updated(None::<fn()>, || *fired.borrow_mut() += 1);
    assert_eq!(*fired.borrow(), 2);
}

#[test]
fn unit_purity_x1000() {
    // FU4: the hook is PURE — 1000 alternating runs.
    for i in 0..1000 {
        let order = RefCell::new(Vec::<String>::new());
        if i % 2 == 0 {
            first_updated(
                Some(|| order.borrow_mut().push("super".to_string())),
                || order.borrow_mut().push("build".to_string()),
            );
            assert_eq!(order.borrow().as_slice(), ["super", "build"]);
        } else {
            first_updated(None::<fn()>, || {
                order.borrow_mut().push("build2".to_string())
            });
            assert_eq!(order.borrow().as_slice(), ["build2"]);
        }
    }
}
