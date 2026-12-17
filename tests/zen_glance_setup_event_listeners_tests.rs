// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupEventListeners()` —
// `src/zen/glance/ZenGlanceManager.mjs:54` (Q1205 — size 12):
// the THREE window listeners («TabClose»/«TabSelect»/
// «MozDOMFullscreen:Entered») + the «tabbrowser-tabpanels»
// getElementById + the «click» document listener — 5 legs.
// Citation: ZenGlanceManager.mjs:54 — the queue row Q1205 (own
// line, exact, no range). Pins from probe b223_probe.js P1 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::setup_event_listeners;
use std::cell::RefCell;

/// The IN-TEST reference — the 5-leg sequence.
fn ref_sel(panels: u64) -> Vec<String> {
    vec![
        "addWindowListener:TabClose".to_string(),
        "addWindowListener:TabSelect".to_string(),
        "addWindowListener:MozDOMFullscreen:Entered".to_string(),
        "getElementById:tabbrowser-tabpanels".to_string(),
        format!("addDocumentListener:{panels}:click"),
    ]
}

fn run_sel(order: &RefCell<Vec<String>>, panels_result: u64) {
    setup_event_listeners(
        |event| {
            order
                .borrow_mut()
                .push(format!("addWindowListener:{event}"))
        },
        |id| {
            order.borrow_mut().push(format!("getElementById:{id}"));
            panels_result
        },
        |owner, event| {
            order
                .borrow_mut()
                .push(format!("addDocumentListener:{owner}:{event}"));
        },
    );
}

#[test]
fn unit_reference_five_legs() {
    // P1: the reference 5-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_sel(&order, 11);
    assert_eq!(*order.borrow(), ref_sel(11));
    assert_eq!(order.borrow().len(), 5);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — TabClose → TabSelect →
    // MozDOMFullscreen:Entered → getElementById → click.
    let order = RefCell::new(Vec::new());
    run_sel(&order, 11);
    assert_eq!(
        *order.borrow(),
        vec![
            "addWindowListener:TabClose",
            "addWindowListener:TabSelect",
            "addWindowListener:MozDOMFullscreen:Entered",
            "getElementById:tabbrowser-tabpanels",
            "addDocumentListener:11:click",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: «TabClose»/«TabSelect»/«MozDOMFullscreen:Entered»/
    // «tabbrowser-tabpanels»/«click» are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_sel(&order, 1);
    let legs = order.borrow();
    assert!(legs.contains(&"addWindowListener:TabClose".to_string()));
    assert!(legs.contains(&"addWindowListener:MozDOMFullscreen:Entered".to_string()));
    assert!(legs.contains(&"getElementById:tabbrowser-tabpanels".to_string()));
    assert!(legs.contains(&"addDocumentListener:1:click".to_string()));
}

#[test]
fn window_before_document() {
    // P1: the THREE window legs PRECEDE the getElementById leg
    // (the JS source order — window wiring first).
    let order = RefCell::new(Vec::new());
    run_sel(&order, 1);
    let legs = order.borrow();
    assert!(legs[0].starts_with("addWindowListener:"));
    assert!(legs[1].starts_with("addWindowListener:"));
    assert!(legs[2].starts_with("addWindowListener:"));
    assert!(legs[3].starts_with("getElementById:"));
}

#[test]
fn colon_event_verbatim() {
    // P1: «MozDOMFullscreen:Entered» carries the COLON inside the
    // event name (the VERBATIM shape — not split).
    let order = RefCell::new(Vec::new());
    run_sel(&order, 1);
    assert!(order
        .borrow()
        .contains(&"addWindowListener:MozDOMFullscreen:Entered".to_string()));
}

#[test]
fn panels_flows_into_click() {
    // P1: the getElementById result flows into the
    // addDocumentListener RECEIVER (the panels handle).
    let order = RefCell::new(Vec::new());
    run_sel(&order, 999);
    assert!(order
        .borrow()
        .contains(&"addDocumentListener:999:click".to_string()));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 3 addWindowListener + 1 getElementById
    // + 1 addDocumentListener = 5 legs.
    let order = RefCell::new(Vec::new());
    run_sel(&order, 1);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("addWindowListener"))
            .count(),
        3
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("getElementById"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("addDocumentListener"))
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 5 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_sel(&order, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(*legs, ref_sel(i), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX panels handle — the click leg carries it.
    let order = RefCell::new(Vec::new());
    run_sel(&order, u64::MAX);
    assert!(order
        .borrow()
        .contains(&format!("addDocumentListener:{}:click", u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_sel(&zero, 0);
    assert_eq!(zero.borrow().len(), 5);
}
