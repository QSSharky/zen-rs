// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createNewOverlayButtons()` —
// `src/zen/glance/ZenGlanceManager.mjs:431` (Q1225 — size 9):
// the getElementById «zen-glance-sidebar-template» + the
// querySelector «.zen-glance-sidebar-container» (the host
// resolves the template.content chain) + the importNode
// deep=true + the style.opacity 0 — 4 legs; the return value is
// the CONTAINER handle. Citation: ZenGlanceManager.mjs:431 — the
// queue row Q1225 (own line, exact, no range). Pins from probe
// b222_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::glance::create_new_overlay_buttons;
use std::cell::RefCell;

/// The IN-TEST reference — the 4-leg sequence.
fn ref_cnob(template: u64, content: u64, container: u64) -> Vec<String> {
    vec![
        "getElementById:zen-glance-sidebar-template".to_string(),
        format!("querySelector:{template}:.zen-glance-sidebar-container"),
        format!("importNode:{content}:true"),
        format!("setOpacity:{container}:0"),
    ]
}

fn run_cnob(
    order: &RefCell<Vec<String>>,
    template_result: u64,
    content_result: u64,
    container_result: u64,
) -> u64 {
    create_new_overlay_buttons(
        |id| {
            order.borrow_mut().push(format!("getElementById:{id}"));
            template_result
        },
        |owner, sel| {
            order
                .borrow_mut()
                .push(format!("querySelector:{owner}:{sel}"));
            content_result
        },
        |node, deep| {
            order.borrow_mut().push(format!("importNode:{node}:{deep}"));
            container_result
        },
        |owner, opacity| {
            order
                .borrow_mut()
                .push(format!("setOpacity:{owner}:{opacity}"));
        },
    )
}

#[test]
fn unit_reference_four_legs() {
    // P4: the reference 4-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_cnob(&order, 121, 131, 141);
    assert_eq!(*order.borrow(), ref_cnob(121, 131, 141));
    assert_eq!(order.borrow().len(), 4);
    assert_eq!(result, 141);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — getElementById → querySelector →
    // importNode → setOpacity.
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 121, 131, 141);
    assert_eq!(
        *order.borrow(),
        vec![
            "getElementById:zen-glance-sidebar-template",
            "querySelector:121:.zen-glance-sidebar-container",
            "importNode:131:true",
            "setOpacity:141:0",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P4: «zen-glance-sidebar-template» + «.zen-glance-sidebar-
    // container» are VERBATIM; the deep option is VERBATIM true;
    // the opacity is the VERBATIM numeric 0.
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 1, 2, 3);
    let legs = order.borrow();
    assert!(legs.contains(&"getElementById:zen-glance-sidebar-template".to_string()));
    assert!(legs.contains(&"querySelector:1:.zen-glance-sidebar-container".to_string()));
    assert!(legs.contains(&"importNode:2:true".to_string()));
    assert!(legs.contains(&"setOpacity:3:0".to_string()));
}

#[test]
fn deep_import_verbatim() {
    // P4: the importNode deep flag is VERBATIM true (the deep
    // clone — NOT false).
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 1, 2, 3);
    assert!(order.borrow()[2].ends_with(":true"));
    assert!(!order.borrow()[2].ends_with(":false"));
}

#[test]
fn opacity_zero_verbatim() {
    // P4: the opacity is the VERBATIM numeric 0 (the hidden
    // initial state — NOT 1).
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 1, 2, 3);
    assert!(order.borrow()[3].ends_with(":0"));
    assert!(!order.borrow()[3].ends_with(":1"));
}

#[test]
fn template_flows_into_query() {
    // P4: the template handle flows into the querySelector
    // RECEIVER (the host resolves the template.content chain);
    // the importNode carries the CONTENT result.
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 999, 888, 777);
    let legs = order.borrow();
    assert_eq!(legs[1], "querySelector:999:.zen-glance-sidebar-container");
    assert_eq!(legs[2], "importNode:888:true");
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 getElementById + 1 querySelector +
    // 1 importNode + 1 setOpacity = 4 legs.
    let order = RefCell::new(Vec::new());
    run_cnob(&order, 1, 2, 3);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("getElementById"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("querySelector"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("importNode")).count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("setOpacity")).count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the return stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_cnob(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        assert_eq!(*legs, ref_cnob(i, i + 1, i + 2), "iteration {i}");
        assert_eq!(result, i + 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_cnob(&order, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(result, u64::MAX);
    assert!(order
        .borrow()
        .contains(&format!("importNode:{}:true", u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    let zero_result = run_cnob(&zero, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 4);
    assert_eq!(zero_result, 0);
}
