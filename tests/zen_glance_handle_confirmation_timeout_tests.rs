// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleConfirmationTimeout(onTabClose,
// hasFocused, sidebarButtons)` — `src/zen/glance/ZenGlanceManager.mjs:1150`
// (Q1256 — size 19): the 4-condition guard (ANY false → 0 legs +
// false) + the querySelector «.zen-glance-sidebar-close» + the
// setAttribute «waitconfirmation» true + the setTimeout 3000 seam —
// 0/3 legs + the bool return. Citation: ZenGlanceManager.mjs:1150 —
// the queue row Q1256 (own line, exact, no range). Pins from probe
// b226_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::handle_confirmation_timeout;
use std::cell::RefCell;

fn run_hct(
    order: &RefCell<Vec<String>>,
    on_tab_close: bool,
    has_focused: bool,
    has_timeout: bool,
    buttons: Option<u64>,
    cancel_result: u64,
) -> bool {
    handle_confirmation_timeout(
        on_tab_close,
        has_focused,
        has_timeout,
        buttons,
        |owner, cls| {
            order
                .borrow_mut()
                .push(format!("querySelector:{owner}:{cls}"));
            cancel_result
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"))
        },
        |delay| order.borrow_mut().push(format!("setTimeout:{delay}")),
    )
}

#[test]
fn unit_reference_pass_path() {
    // P3: the reference pass-path sequence (3 legs) + true.
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, true, true, false, Some(88), 99);
    assert!(result);
    assert_eq!(
        *order.borrow(),
        vec![
            "querySelector:88:.zen-glance-sidebar-close",
            "setAttribute:99:waitconfirmation:true",
            "setTimeout:3000",
        ]
    );
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — querySelector → setAttribute →
    // setTimeout (the JS source order).
    let order = RefCell::new(Vec::new());
    run_hct(&order, true, true, false, Some(88), 99);
    let legs = order.borrow();
    assert!(legs[0].starts_with("querySelector:"));
    assert!(legs[1].starts_with("setAttribute:"));
    assert!(legs[2].starts_with("setTimeout:"));
}

#[test]
fn guard_no_tab_close() {
    // P3: the onTabClose-false corner — 0 legs + false (the
    // probe P3 corner0 witness).
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, false, true, false, Some(88), 99);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn guard_no_focus() {
    // P3: the hasFocused-false corner — 0 legs + false (the
    // probe P3 corner1 witness).
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, true, false, false, Some(88), 99);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn guard_existing_timeout() {
    // P3: the EXISTING-timeout corner (!confirmationTimeout →
    // false) — 0 legs + false (the probe P3 corner2 witness — an
    // active timeout BLOCKS the new one).
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, true, true, true, Some(88), 99);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn guard_no_buttons() {
    // P3: the buttons-None corner — 0 legs + false (the probe P3
    // corner3 witness).
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, true, true, false, None, 99);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn verbatim_literals() {
    // P3: «.zen-glance-sidebar-close» + «waitconfirmation» + true
    // + the 3000ms delay are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_hct(&order, true, true, false, Some(88), 99);
    let legs = order.borrow();
    assert!(legs.contains(&"querySelector:88:.zen-glance-sidebar-close".to_string()));
    assert!(legs.contains(&"setAttribute:99:waitconfirmation:true".to_string()));
    assert!(legs.contains(&"setTimeout:3000".to_string()));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the pass path ALWAYS 3 legs + true; the
    // corners ALWAYS 0 legs + false (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_hct(&order, true, true, false, Some(i), i + 1);
        assert!(result, "iteration {i}");
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        let corner = RefCell::new(Vec::new());
        run_hct(&corner, false, true, false, Some(i), i + 1);
        assert_eq!(corner.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_hct(&order, true, true, false, Some(u64::MAX), u64::MAX);
    assert!(result);
    let legs = order.borrow();
    assert_eq!(
        legs[0],
        format!("querySelector:{}:.zen-glance-sidebar-close", u64::MAX)
    );
    assert_eq!(
        legs[1],
        format!("setAttribute:{}:waitconfirmation:true", u64::MAX)
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_hct(&zero, true, true, false, Some(0), 0);
    assert_eq!(zero.borrow().len(), 3);
}
