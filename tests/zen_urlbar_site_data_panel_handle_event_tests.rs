// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleEvent(event)` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:895` (Q3078 — the
// event-dispatch half of the B213 dispatch pair). The name is a
// COLLISION CARRIER: `handle_event` is ALREADY carried by SIX zen-glob
// ports (the mod.rs NOTE; the B148 folders precedent) — NOT flat
// re-exported; the import below rides the FULL canonical path
// zen::urlbar::site_data_panel::handle_event (the R4 path-selection
// witness — the B208 observe lesson). The sibling
// `#getPermissionStateLabelId` (Q3071, :621) is covered by
// zen_urlbar_site_data_panel_get_permission_state_label_id_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:895 — the queue row Q3078
// (own line, exact, no range). Pins from probe b213_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::site_data_panel::handle_event;
use std::cell::RefCell;

// H1: «click» -> ONLY the click leg (:898-900).
#[test]
fn h1_click_fires_click_leg_only() {
    let seen = RefCell::new(Vec::<&str>::new());
    handle_event(
        "click",
        || seen.borrow_mut().push("click"),
        || seen.borrow_mut().push("command"),
        || seen.borrow_mut().push("popup"),
    );
    assert_eq!(*seen.borrow(), ["click"]);
}

// H2: «command» -> ONLY the command leg (:901-903).
#[test]
fn h2_command_fires_command_leg_only() {
    let seen = RefCell::new(Vec::<&str>::new());
    handle_event(
        "command",
        || seen.borrow_mut().push("click"),
        || seen.borrow_mut().push("command"),
        || seen.borrow_mut().push("popup"),
    );
    assert_eq!(*seen.borrow(), ["command"]);
}

// H3: «popupshowing» -> ONLY the popup leg (:904-906).
#[test]
fn h3_popupshowing_fires_popup_leg_only() {
    let seen = RefCell::new(Vec::<&str>::new());
    handle_event(
        "popupshowing",
        || seen.borrow_mut().push("click"),
        || seen.borrow_mut().push("command"),
        || seen.borrow_mut().push("popup"),
    );
    assert_eq!(*seen.borrow(), ["popup"]);
}

// H4: unknown type -> NOTHING (NO default arm — the silent
// fall-through; the B210 observe precedent).
#[test]
fn h4_unknown_type_silent_noop() {
    let seen = RefCell::new(Vec::<&str>::new());
    handle_event(
        "focus",
        || seen.borrow_mut().push("click"),
        || seen.borrow_mut().push("command"),
        || seen.borrow_mut().push("popup"),
    );
    assert!(seen.borrow().is_empty());
}

// H5: strict — «Click» (капитализация) и «click » (хвостовой пробел)
// -> NOTHING (strict === on event.type).
#[test]
fn h5_strict_case_and_trim() {
    let mut fired = 0;
    handle_event("Click", || fired += 1, || {}, || {});
    handle_event("click ", || fired += 1, || {}, || {});
    assert_eq!(fired, 0);
}

// H6: each leg fires AT MOST once per event (no doubling).
#[test]
fn h6_legs_fire_at_most_once() {
    let mut c = 0;
    let mut m = 0;
    let mut p = 0;
    handle_event("command", || c += 1, || m += 1, || p += 1);
    assert_eq!((c, m, p), (0, 1, 0));
}

// The port is PURE (no hidden state): two different events stay
// independent (the leg routing depends ONLY on event_type).
#[test]
fn h7_events_are_independent() {
    let seen = RefCell::new(Vec::<&str>::new());
    handle_event("click", || seen.borrow_mut().push("click"), || {}, || {});
    handle_event(
        "popupshowing",
        || {},
        || {},
        || seen.borrow_mut().push("popup"),
    );
    assert_eq!(*seen.borrow(), ["click", "popup"]);
}
