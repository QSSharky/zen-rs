// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onTabLabelChanged(tab)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:1196` (Q3032 — size 5 —
// PUBLIC): the SINGLE dispatchEvent leg (the VERBATIM
// «ZenTabLabelChanged» event name) — ALWAYS 1 leg. Citation:
// ZenPinnedTabManager.mjs:1196 — the queue row Q3032 (own line,
// exact, no range). Pins from probe b234_probe.js P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::{on_tab_icon_changed, on_tab_label_changed};
use std::cell::RefCell;

fn run_otlc(order: &RefCell<Vec<String>>, tab: u64) {
    on_tab_label_changed(tab, |handle, name| {
        order.borrow_mut().push(format!("dispatch:{handle}:{name}"));
    });
}

fn reference_otlc(order: &RefCell<Vec<String>>, tab: u64) {
    // Independent test reference for the original body
    // (ZenPinnedTabManager.mjs:1196-1200): the single dispatchEvent
    // leg.
    order
        .borrow_mut()
        .push(format!("dispatch:{tab}:ZenTabLabelChanged"));
}

#[test]
fn unit_reference_delegation() {
    // The port leg equals the independent reference (the single
    // dispatchEvent leg).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_otlc(&port, 55);
    reference_otlc(&reference, 55);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn verbatim_event_name_pin() {
    // The VERBATIM «ZenTabLabelChanged» event name rides the
    // dispatch leg (the port-side literal through the seam; the
    // probe P6 verbatim witness).
    let order = RefCell::new(Vec::new());
    run_otlc(&order, 55);
    assert_eq!(
        *order.borrow(),
        vec!["dispatch:55:ZenTabLabelChanged".to_string()]
    );
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 1 leg (the single dispatch — no
    // branches in this port).
    for tab in [1u64, 2, u64::MAX] {
        let order = RefCell::new(Vec::new());
        run_otlc(&order, tab);
        assert_eq!(order.borrow().len(), 1, "tab {tab}");
    }
}

#[test]
fn tab_handle_flow() {
    // The tab handle flows verbatim into the dispatch leg.
    let order = RefCell::new(Vec::new());
    run_otlc(&order, 12345);
    assert_eq!(order.borrow()[0], "dispatch:12345:ZenTabLabelChanged");
}

#[test]
fn family_pin_icon_distinct() {
    // The family pins: the label event name DIFFERS from the icon
    // event name (the two dispatch handlers carry DISTINCT
    // literals — the family distinction).
    let label = RefCell::new(Vec::new());
    run_otlc(&label, 1);
    let icon = RefCell::new(Vec::new());
    on_tab_icon_changed(
        1,
        None,
        |handle, name| {
            icon.borrow_mut().push(format!("dispatch:{handle}:{name}"));
        },
        |_, _| false,
        |_, _| {},
    );
    assert_eq!(label.borrow()[0], "dispatch:1:ZenTabLabelChanged");
    assert_eq!(icon.borrow()[0], "dispatch:1:ZenTabIconChanged");
    assert_ne!(label.borrow()[0], icon.borrow()[0]);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the name stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_otlc(&order, i);
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert_eq!(
            order.borrow()[0],
            format!("dispatch:{i}:ZenTabLabelChanged"),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle flows verbatim.
    let order = RefCell::new(Vec::new());
    run_otlc(&order, u64::MAX);
    assert_eq!(
        order.borrow()[0],
        format!("dispatch:{}:ZenTabLabelChanged", u64::MAX)
    );
}
