// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#removeParentBackground(parentHasBrowser,
// browserContainer)` — `src/zen/glance/ZenGlanceManager.mjs:1549`
// (Q1273 — size 5): the guard + classList.remove with the VERBATIM
// class name (leading-`#` convention dropped, B171). Citation:
// ZenGlanceManager.mjs:1549 — the queue row Q1273 (own line, exact,
// no range). Pins from probe b201_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::remove_parent_background;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard model.
fn ref_remove(parent_has_browser: bool, seen: &mut Vec<&'static str>) {
    // JS: if (parentHasBrowser) { ... } — the guard gates the seam.
    if parent_has_browser {
        seen.push("remove");
    }
}

#[test]
fn unit_guard_off_seam_silent() {
    // P4: parentHasBrowser false — the classList seam NEVER runs
    // (the guard short-circuits).
    let calls = Cell::new(0);
    remove_parent_background(false, 7, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_guard_on_class_literal_verbatim() {
    // P4: parentHasBrowser true — the VERBATIM class name
    // "zen-glance-background" reaches the seam; the container handle
    // flows through.
    let container_seen = Cell::new(0u64);
    let name_seen = std::cell::RefCell::new(String::new());
    remove_parent_background(true, 42, |container, name| {
        container_seen.set(container);
        *name_seen.borrow_mut() = name.to_string();
    });
    assert_eq!(container_seen.get(), 42);
    assert_eq!(*name_seen.borrow(), "zen-glance-background");
}

#[test]
fn unit_seam_called_exactly_once_when_on() {
    // One guarded call — one remove (no duplication).
    let calls = Cell::new(0);
    remove_parent_background(true, 1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    remove_parent_background(false, 1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1); // unchanged — the guard held
}

#[test]
fn unit_container_handle_flows_unchanged() {
    // The container handle reaches the seam verbatim (edge values).
    for container in [0u64, 999, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        remove_parent_background(true, container, |c, _| seen.set(c));
        assert_eq!(seen.get(), container);
    }
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic.
    let seen = std::cell::RefCell::new(Vec::new());
    remove_parent_background(true, u64::MAX, |c, name| {
        seen.borrow_mut().push((c, name.to_string()));
    });
    assert_eq!(
        seen.borrow()[0],
        (u64::MAX, "zen-glance-background".to_string())
    );
}

#[test]
fn unit_guard_both_values_no_leak() {
    // The guard admits EXACTLY the true case — false never leaks a
    // call (the witness across both guard values).
    let mut expect = Vec::new();
    ref_remove(false, &mut expect);
    assert_eq!(expect.len(), 0);
    ref_remove(true, &mut expect);
    assert_eq!(expect.len(), 1);
    let calls_false = Cell::new(0);
    remove_parent_background(false, 1, |_, _| calls_false.set(calls_false.get() + 1));
    assert_eq!(calls_false.get(), 0);
}

#[test]
fn family_pair_class_list_seam_shape() {
    // Family pin: the classList/attribute-write family — the B200
    // handle_tab_before_remove port writes via getElementById +
    // doCommand; this port writes via classList.remove with the
    // VERBATIM class (distinct seams, shared guard-then-write shape).
    let name_seen = std::cell::RefCell::new(String::new());
    remove_parent_background(true, 1, |_, name| {
        *name_seen.borrow_mut() = name.to_string()
    });
    assert_eq!(*name_seen.borrow(), "zen-glance-background");
    assert_ne!(*name_seen.borrow(), "style");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every guard value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let parent_has_browser = i % 2 == 0;
        let mut expect = Vec::new();
        ref_remove(parent_has_browser, &mut expect);
        let calls = Cell::new(0);
        remove_parent_background(parent_has_browser, 1, |_, _| {
            calls.set(calls.get() + 1);
        });
        assert_eq!(calls.get(), expect.len(), "case {i}");
    }
}
