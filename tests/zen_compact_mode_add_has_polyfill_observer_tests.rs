// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::{
    add_has_polyfill_observer, HAS_POLYFILL_ATTRIBUTES, SIDEBAR_OBSERVER_SELECTOR,
    TOOLBAR_OBSERVER_SELECTOR, TOOLBAR_WRAPPER_ID, ZEN_COMPACT_MODE_ACTIVE,
};

#[test]
fn unit_attributes_selector_targets_and_attribute() {
    assert_eq!(
        HAS_POLYFILL_ATTRIBUTES,
        [
            "panelopen",
            "open",
            "breakout-extend",
            "zen-floating-urlbar"
        ]
    );
    assert_eq!(ZEN_COMPACT_MODE_ACTIVE, "zen-compact-mode-active");
    assert_eq!(TOOLBAR_WRAPPER_ID, "zen-appcontent-navbar-wrapper");
    let observers = add_has_polyfill_observer("sidebar", TOOLBAR_WRAPPER_ID);
    assert_eq!(
        observers.sidebar_observer.selector,
        SIDEBAR_OBSERVER_SELECTOR
    );
    assert_eq!(
        observers.toolbar_observer.selector,
        TOOLBAR_OBSERVER_SELECTOR
    );
    assert_eq!(
        observers.sidebar_observer.attributes,
        HAS_POLYFILL_ATTRIBUTES
    );
    assert_eq!(
        observers.toolbar_observer.attributes,
        HAS_POLYFILL_ATTRIBUTES
    );
}

#[test]
fn unit_sidebar_and_toolbar_registrations() {
    let observers = add_has_polyfill_observer("sidebar", "navbar");
    assert_eq!(observers.sidebar_observer.target, "sidebar");
    assert_eq!(observers.toolbar_observer.target, "navbar");
    assert_eq!(
        observers.sidebar_observer.attribute,
        "zen-compact-mode-active"
    );
    assert_eq!(
        observers.toolbar_observer.attribute,
        "zen-compact-mode-active"
    );
}

#[test]
fn edge_connect_toolbar_always_even_compact_disabled() {
    let observers = add_has_polyfill_observer("", "");
    assert!(observers.connect_toolbar_observer);
    assert_eq!(observers.sidebar_observer.target, "");
    assert_eq!(observers.toolbar_observer.target, "");
}

#[test]
fn behavioral_equivalence_sidebar_selector_exclusions() {
    let observers = add_has_polyfill_observer("sidebar", "navbar");
    assert!(observers
        .sidebar_observer
        .selector
        .contains(":not(#urlbar[zen-floating-urlbar='true'])"));
    assert!(observers.sidebar_observer.selector.contains(":not(tab)"));
    assert!(observers
        .sidebar_observer
        .selector
        .contains(":not(.zen-compact-mode-ignore)"));
    assert!(observers
        .toolbar_observer
        .selector
        .contains("#urlbar:focus-within"));
    assert!(observers
        .toolbar_observer
        .selector
        .contains(":not(.zen-compact-mode-ignore)"));
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like targets are data; no DOM/observer/events/FFI/command.
    let observers = add_has_polyfill_observer("<script>alert(1)</script>", "javascript:alert(1)");
    assert_eq!(
        observers.sidebar_observer.target,
        "<script>alert(1)</script>"
    );
    assert_eq!(observers.toolbar_observer.target, "javascript:alert(1)");
    assert!(observers.connect_toolbar_observer);
}
