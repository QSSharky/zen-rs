// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::{
    add_has_polyfill_observer, HasPolyfillObservers, SelectorExistenceObserver,
    HAS_POLYFILL_ATTRIBUTES, SIDEBAR_OBSERVER_SELECTOR, TOOLBAR_OBSERVER_SELECTOR,
    TOOLBAR_WRAPPER_ID, ZEN_COMPACT_MODE_ACTIVE,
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

// P4 compact-mode decision 2026-12-16 (user): the host is a faithful
// data port — it is NOT touched; the tests below bring the suite to
// the baseline (7+) with contract/branch coverage so the audit can
// confirm the row. Original `ZenCompactMode.mjs:206-240`: the verbatim
// selector literals are rebuilt from the JS string-literal parts (the
// original concatenates two literals per selector).

#[test]
fn contract_selector_literals_verbatim_full() {
    let sidebar_expected = ":where([panelopen], [open], [breakout-extend])".to_string()
        + ":not(#urlbar[zen-floating-urlbar='true']):not(tab):not(.zen-compact-mode-ignore)";
    let toolbar_expected = ":where([panelopen], [open], #urlbar:focus-within, [breakout-extend])"
        .to_string()
        + ":not(.zen-compact-mode-ignore)";
    // The exported constants ARE the verbatim literals.
    assert_eq!(SIDEBAR_OBSERVER_SELECTOR, sidebar_expected);
    assert_eq!(TOOLBAR_OBSERVER_SELECTOR, toolbar_expected);
    // The port copies them into both registrations.
    let observers = add_has_polyfill_observer("sidebar", "wrapper");
    assert_eq!(observers.sidebar_observer.selector, sidebar_expected);
    assert_eq!(observers.toolbar_observer.selector, toolbar_expected);
}

#[test]
fn contract_selector_asymmetries_sidebar_vs_toolbar() {
    // Sidebar excludes the floating urlbar, tabs and ignored elements;
    // the toolbar instead watches the urlbar focus-within inside the
    // :where list and excludes only ignored elements. The
    // floating-urlbar attribute appears ONLY in the sidebar :not.
    assert!(SIDEBAR_OBSERVER_SELECTOR.contains(":not(tab)"));
    assert!(!TOOLBAR_OBSERVER_SELECTOR.contains(":not(tab)"));
    assert!(SIDEBAR_OBSERVER_SELECTOR.contains(":not(#urlbar[zen-floating-urlbar='true'])"));
    assert!(!TOOLBAR_OBSERVER_SELECTOR.contains("zen-floating-urlbar"));
    assert!(TOOLBAR_OBSERVER_SELECTOR.contains("#urlbar:focus-within"));
    assert!(!SIDEBAR_OBSERVER_SELECTOR.contains(":focus-within"));
    // Both keep the same trailing exclusion.
    assert!(SIDEBAR_OBSERVER_SELECTOR.ends_with(":not(.zen-compact-mode-ignore)"));
    assert!(TOOLBAR_OBSERVER_SELECTOR.ends_with(":not(.zen-compact-mode-ignore)"));
}

#[test]
fn contract_connect_is_toolbar_only_and_unconditional() {
    // "Always connect this observer, we need it even if compact mode
    // is disabled" — the connect flag exists for the toolbar observer
    // only, and is true on every input.
    for (sidebar, toolbar) in [("", ""), ("a", "b"), ("<x>", "<y>")] {
        let observers = add_has_polyfill_observer(sidebar, toolbar);
        assert!(observers.connect_toolbar_observer, "({sidebar}, {toolbar})");
    }
}

#[test]
fn edge_attributes_shared_content_independent_copies() {
    // The same 4 attributes in the same order go to BOTH observers;
    // the port gives each observer its own copy (value semantics).
    let mut observers = add_has_polyfill_observer("sidebar", "wrapper");
    assert_eq!(
        observers.sidebar_observer.attributes,
        observers.toolbar_observer.attributes
    );
    assert_eq!(observers.sidebar_observer.attributes.len(), 4);
    // The order is the JS literal order.
    assert_eq!(observers.sidebar_observer.attributes[0], "panelopen");
    assert_eq!(observers.sidebar_observer.attributes[1], "open");
    assert_eq!(observers.sidebar_observer.attributes[2], "breakout-extend");
    assert_eq!(
        observers.sidebar_observer.attributes[3],
        "zen-floating-urlbar"
    );
    observers.sidebar_observer.attributes.clear();
    assert_eq!(
        observers.toolbar_observer.attributes.len(),
        4,
        "the copies are independent"
    );
}

#[test]
fn behavioral_independent_reference_struct_equality() {
    // Reference built in a different style: the expected struct via
    // format! over the literal parts, compared wholesale.
    fn reference(sidebar: &str, wrapper: &str) -> HasPolyfillObservers {
        let attributes = vec![
            "panelopen".to_string(),
            "open".to_string(),
            "breakout-extend".to_string(),
            "zen-floating-urlbar".to_string(),
        ];
        HasPolyfillObservers {
            sidebar_observer: SelectorExistenceObserver {
                selector: format!(
                    "{}:not(#urlbar[zen-floating-urlbar='true']):not(tab):not(.zen-compact-mode-ignore)",
                    ":where([panelopen], [open], [breakout-extend])"
                ),
                target: sidebar.to_string(),
                attribute: "zen-compact-mode-active".to_string(),
                attributes: attributes.clone(),
            },
            toolbar_observer: SelectorExistenceObserver {
                selector: format!(
                    "{}:not(.zen-compact-mode-ignore)",
                    ":where([panelopen], [open], #urlbar:focus-within, [breakout-extend])"
                ),
                target: wrapper.to_string(),
                attribute: "zen-compact-mode-active".to_string(),
                attributes,
            },
            connect_toolbar_observer: true,
        }
    }
    for (sidebar, wrapper) in [("sidebar", "navbar"), ("", ""), ("zen", "other")] {
        assert_eq!(
            add_has_polyfill_observer(sidebar, wrapper),
            reference(sidebar, wrapper),
            "({sidebar}, {wrapper})"
        );
    }
}

// Branch: the sidebar registration — all four fields; the target is
// the manager's own sidebar element (passed in as-is).
#[test]
fn branch_sidebar_registration_all_fields() {
    let observers = add_has_polyfill_observer("my-sidebar", "my-wrapper");
    let sidebar = &observers.sidebar_observer;
    assert_eq!(sidebar.target, "my-sidebar");
    assert_eq!(sidebar.attribute, "zen-compact-mode-active");
    assert_eq!(sidebar.attributes, HAS_POLYFILL_ATTRIBUTES);
    assert_eq!(sidebar.selector, SIDEBAR_OBSERVER_SELECTOR);
}

// Branch: the toolbar registration — the target comes from
// document.getElementById("zen-appcontent-navbar-wrapper") (passed in
// as the wrapper argument here).
#[test]
fn branch_toolbar_registration_all_fields() {
    let observers = add_has_polyfill_observer("my-sidebar", TOOLBAR_WRAPPER_ID);
    let toolbar = &observers.toolbar_observer;
    assert_eq!(toolbar.target, "zen-appcontent-navbar-wrapper");
    assert_eq!(toolbar.attribute, ZEN_COMPACT_MODE_ACTIVE);
    assert_eq!(toolbar.attributes, HAS_POLYFILL_ATTRIBUTES);
    assert_eq!(toolbar.selector, TOOLBAR_OBSERVER_SELECTOR);
}
