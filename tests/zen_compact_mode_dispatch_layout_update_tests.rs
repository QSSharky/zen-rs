// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_dispatchLayoutUpdate()` — the
// leading-`_` convention DROPPED (the module precedent:
// `_updateSidebarIsOnRight` → `update_sidebar_is_on_right`) —
// `src/zen/compact-mode/ZenCompactMode.mjs:370` (Q0971 — size 3):
// `window.dispatchEvent(new CustomEvent("ZenCompactMode:LayoutUpdate"))`.
// Citation: ZenCompactMode.mjs:370 — the queue row Q0971 (own line,
// exact, no range). Pins from probe b202_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::dispatch_layout_update;
use std::cell::Cell;

/// The IN-TEST reference — an independent event-name model.
fn ref_dispatch(event_name: &str) -> String {
    // JS: window.dispatchEvent(new CustomEvent(<name>)); — the host
    // resolves the dispatch; the port carries the literal.
    event_name.to_string()
}

#[test]
fn unit_event_name_verbatim() {
    // P4: the VERBATIM event name reaches the seam — PascalCase
    // segments joined by a COLON ("ZenCompactMode:LayoutUpdate").
    let seen = std::cell::RefCell::new(String::new());
    dispatch_layout_update(|name| *seen.borrow_mut() = name.to_string());
    assert_eq!(*seen.borrow(), "ZenCompactMode:LayoutUpdate");
}

#[test]
fn unit_colon_separator_exact() {
    // P4 witness: the colon IS part of the literal (the seam sees
    // exactly one colon; the two halves are PascalCase).
    let seen = std::cell::RefCell::new(String::new());
    dispatch_layout_update(|name| *seen.borrow_mut() = name.to_string());
    let name = seen.borrow().clone();
    assert_eq!(name.matches(':').count(), 1);
    assert!(name.starts_with("ZenCompactMode"));
    assert!(name.ends_with("LayoutUpdate"));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one dispatch out (no duplication, no caching).
    let calls = Cell::new(0);
    dispatch_layout_update(|_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    dispatch_layout_update(|_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_repeated_calls_same_name() {
    // The port carries no state — every call dispatches the SAME
    // literal (the three hide ports all route through it).
    let names = std::cell::RefCell::new(Vec::new());
    for _ in 0..3 {
        dispatch_layout_update(|name| names.borrow_mut().push(name.to_string()));
    }
    assert_eq!(names.borrow().len(), 3);
    assert!(names
        .borrow()
        .iter()
        .all(|n| n == "ZenCompactMode:LayoutUpdate"));
}

#[test]
fn unit_security_long_seam_no_panic() {
    // Security pin: the port passes the literal through; the seam
    // sees a fixed-length string (no input surface, no panic).
    let len = std::cell::Cell::new(0);
    dispatch_layout_update(|name| len.set(name.len()));
    assert_eq!(len.get(), "ZenCompactMode:LayoutUpdate".len());
}

#[test]
fn family_pair_hide_family_dispatch_last() {
    // Family pin (Q0967/Q0968/Q0969): the three hide ports END with
    // `this._dispatchLayoutUpdate()` — this port IS that dispatcher.
    // Witness: wiring the hide port's dispatch seam to this port's
    // seam yields the same literal event.
    let seen = std::cell::RefCell::new(String::new());
    rewritten_rust::zen::compact_mode::hide_sidebar(
        |_, _| (),
        || dispatch_layout_update(|name| *seen.borrow_mut() = name.to_string()),
    );
    assert_eq!(*seen.borrow(), "ZenCompactMode:LayoutUpdate");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let expect = ref_dispatch("ZenCompactMode:LayoutUpdate");
        let actual = std::cell::RefCell::new(String::new());
        dispatch_layout_update(|name| *actual.borrow_mut() = name.to_string());
        assert_eq!(actual.borrow().clone(), expect, "case {i}");
    }
}
