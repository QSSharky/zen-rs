// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onLocationChangeOpenGlance
// (prevTab)` — `src/zen/glance/ZenGlanceManager.mjs:1603`
// (Q1275 — size 11): the `!animatingOpen` GUARD (0 legs) + the
// quickOpenGlance delegation + the prevTab OPTIONAL chain (None
// → inner SKIPPED) + docShellIsActive false + closest
// «.browserSidebarContainer» + «deck-selected» removeClass —
// 1/4 legs. Citation: ZenGlanceManager.mjs:1603 — the queue row
// Q1275 (own line, exact, no range). Pins from probe b224_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::on_location_change_open_glance;
use std::cell::RefCell;

fn run_olc(order: &RefCell<Vec<String>>, animating_open: bool, prev_tab: Option<u64>) {
    on_location_change_open_glance(
        animating_open,
        prev_tab,
        || order.borrow_mut().push("quickOpenGlance".to_string()),
        |tab, value| {
            order
                .borrow_mut()
                .push(format!("setDocShellIsActive:{tab}:{value}"))
        },
        |tab, sel| {
            order.borrow_mut().push(format!("closest:{tab}:{sel}"));
            tab
        },
        |owner, cls| {
            order
                .borrow_mut()
                .push(format!("removeClass:{owner}:{cls}"))
        },
    );
}

#[test]
fn unit_reference_full_path() {
    // P4: the reference full-path sequence matches.
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(88));
    assert_eq!(
        *order.borrow(),
        vec![
            "quickOpenGlance",
            "setDocShellIsActive:88:false",
            "closest:88:.browserSidebarContainer",
            "removeClass:88:deck-selected",
        ]
    );
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — quickOpen → docShell → closest →
    // removeClass (the JS source order).
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(88));
    let legs = order.borrow();
    assert_eq!(legs[0], "quickOpenGlance");
    assert!(legs[1].starts_with("setDocShellIsActive:"));
    assert!(legs[2].starts_with("closest:"));
    assert!(legs[3].starts_with("removeClass:"));
}

#[test]
fn guard_animating_zero_legs() {
    // P4: the animating guard corner — ZERO legs (the probe P4
    // animating witness).
    let order = RefCell::new(Vec::new());
    run_olc(&order, true, Some(88));
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn prev_none_one_leg() {
    // P4: the prevTab-None corner — 1 leg (the quickOpen ONLY;
    // the inner chain SKIPPED — the probe P4 no-prev witness).
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, None);
    assert_eq!(*order.borrow(), vec!["quickOpenGlance"]);
}

#[test]
fn quick_open_delegation_first() {
    // P4: the quickOpenGlance delegation PRECEDES the prevTab
    // inner legs (the JS source order).
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(88));
    assert_eq!(order.borrow()[0], "quickOpenGlance");
}

#[test]
fn doc_shell_false_verbatim() {
    // P4: the docShellIsActive value is the VERBATIM false +
    // the «deck-selected» class is VERBATIM.
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(88));
    let legs = order.borrow();
    assert!(legs[1].ends_with(":false"));
    assert!(legs[3].ends_with(":deck-selected"));
}

#[test]
fn closest_selector_verbatim() {
    // P4: «.browserSidebarContainer» is VERBATIM (the closest
    // receiver = the prevTab handle — the host resolves the
    // linkedBrowser chain).
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(999));
    assert!(order
        .borrow()
        .contains(&"closest:999:.browserSidebarContainer".to_string()));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 4 legs; the guard/
    // None corners stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_olc(&order, false, Some(i));
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_olc(&guard, true, Some(i));
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
        let none = RefCell::new(Vec::new());
        run_olc(&none, false, None);
        assert_eq!(none.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX prevTab handle — the legs carry it verbatim.
    let order = RefCell::new(Vec::new());
    run_olc(&order, false, Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs[1], format!("setDocShellIsActive:{}:false", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_olc(&zero, false, Some(0));
    assert_eq!(zero.borrow().len(), 4);
}
