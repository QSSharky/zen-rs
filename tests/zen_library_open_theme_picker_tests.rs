// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openThemePicker(workspace, event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:806`
// (Q1749 — size 7): `gZenThemePicker.openThemePickerForWorkspace
// (workspace, event.currentTarget, event);` — the THREE-argument
// forward. Citation: ZenLibrarySpacesSection.mjs:806 — the queue
// row Q1749 (own line, exact, no range). Pins from probe
// b212_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::open_theme_picker;
use std::cell::RefCell;

/// The IN-TEST reference — an independent three-arg model.
fn ref_picker(seen: &mut Vec<u64>, workspace: u64, target: u64, event: u64) {
    // JS: openThemePickerForWorkspace(workspace, currentTarget, event).
    seen.push(workspace);
    seen.push(target);
    seen.push(event);
}

#[test]
fn unit_three_args_forward() {
    // P3: all three arguments reach the seam in order.
    let seen = RefCell::new(Vec::new());
    open_theme_picker(11, 22, 33, |w, t, e| {
        seen.borrow_mut().push(w);
        seen.borrow_mut().push(t);
        seen.borrow_mut().push(e);
    });
    assert_eq!(*seen.borrow(), vec![11, 22, 33]);
}

#[test]
fn unit_single_leg_once() {
    // One call in — one openThemePickerForWorkspace (no caching).
    let calls = std::cell::Cell::new(0);
    open_theme_picker(1, 2, 3, |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_argument_positions() {
    // The positions: workspace FIRST, currentTarget SECOND, event
    // THIRD (the JS argument order).
    let pos = RefCell::new((0u64, 0u64, 0u64));
    open_theme_picker(7, 8, 9, |w, t, e| *pos.borrow_mut() = (w, t, e));
    assert_eq!(*pos.borrow(), (7, 8, 9));
}

#[test]
fn unit_zero_handles_forward() {
    // The handle 0 (edge) is a legitimate value — it forwards.
    let pos = RefCell::new((0u64, 0u64, 0u64));
    open_theme_picker(0, 0, 0, |w, t, e| *pos.borrow_mut() = (w, t, e));
    assert_eq!(*pos.borrow(), (0, 0, 0));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles forward cleanly.
    let pos = RefCell::new((0u64, 0u64, 0u64));
    open_theme_picker(u64::MAX, u64::MAX, u64::MAX, |w, t, e| {
        *pos.borrow_mut() = (w, t, e)
    });
    assert_eq!(*pos.borrow(), (u64::MAX, u64::MAX, u64::MAX));
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward each time.
    for i in 0..5u64 {
        let seen = RefCell::new(Vec::new());
        open_theme_picker(i, i + 1, i + 2, |w, t, e| {
            seen.borrow_mut().push(w);
            seen.borrow_mut().push(t);
            seen.borrow_mut().push(e);
        });
        assert_eq!(*seen.borrow(), vec![i, i + 1, i + 2]);
    }
}

#[test]
fn family_pair_pure_forwarder_shape() {
    // Family pin: the pure-forwarder family — the B209
    // zen_boosts_parent port forwards a resolved handle after a
    // literal lookup; this port forwards three inputs unchanged
    // (witness: both ports are thin — no port-side branching, the
    // seam receives exactly what the port was given).
    let actor = rewritten_rust::zen::boosts::zen_boosts_parent(|_| 5);
    assert_eq!(actor, 5);
    let seen = RefCell::new(Vec::new());
    open_theme_picker(1, 2, 3, |w, t, e| {
        seen.borrow_mut().extend([w, t, e]);
    });
    assert_eq!(*seen.borrow(), vec![1, 2, 3]);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_picker(&mut expect, i, i + 1, i + 2);
        let seen = RefCell::new(Vec::new());
        open_theme_picker(i, i + 1, i + 2, |w, t, e| {
            seen.borrow_mut().extend([w, t, e]);
        });
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
