// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createDetachedHost()` —
// `src/zen/glance/ZenGlanceManager.mjs:73` (Q1207 — size 15): the
// parseXULToFragment(XUL) leg (the VERBATIM template — the
// port-owned constant) + the querySelector «.zen-glance-detached-
// backdrop» + the «click» addEventListener + the getElementById
// «zen-main-app-wrapper» + the appendChild(host) — 5 legs + the
// host return. Citation: ZenGlanceManager.mjs:73 — the queue row
// Q1207 (own line, exact, no range). Pins from probe b225_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::{create_detached_host, ZEN_GLANCE_DETACHED_XUL};
use std::cell::RefCell;

/// The IN-TEST reference — the 5-leg sequence.
fn ref_cdc(host: u64, backdrop: u64, wrapper: u64) -> Vec<String> {
    vec![
        format!("parseXUL:{ZEN_GLANCE_DETACHED_XUL}"),
        format!("querySelector:{host}:.zen-glance-detached-backdrop"),
        format!("addEventListener:{backdrop}:click"),
        "getElementById:zen-main-app-wrapper".to_string(),
        format!("appendChild:{wrapper}:{host}"),
    ]
}

fn run_cdc(
    order: &RefCell<Vec<String>>,
    host: u64,
    backdrop_result: u64,
    wrapper_result: u64,
) -> u64 {
    create_detached_host(
        host,
        |template| {
            order.borrow_mut().push(format!("parseXUL:{template}"));
            backdrop_result
        },
        |owner, sel| {
            order
                .borrow_mut()
                .push(format!("querySelector:{owner}:{sel}"));
            backdrop_result
        },
        |owner, event| {
            order
                .borrow_mut()
                .push(format!("addEventListener:{owner}:{event}"))
        },
        |id| {
            order.borrow_mut().push(format!("getElementById:{id}"));
            wrapper_result
        },
        |owner, child| {
            order
                .borrow_mut()
                .push(format!("appendChild:{owner}:{child}"))
        },
    )
}

#[test]
fn unit_reference_five_legs() {
    // P1: the reference 5-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_cdc(&order, 11, 22, 33);
    assert_eq!(*order.borrow(), ref_cdc(11, 22, 33));
    assert_eq!(order.borrow().len(), 5);
    assert_eq!(result, 11);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — parseXUL → querySelector →
    // addEventListener → getElementById → appendChild.
    let order = RefCell::new(Vec::new());
    run_cdc(&order, 11, 22, 33);
    assert_eq!(
        *order.borrow(),
        vec![
            format!("parseXUL:{ZEN_GLANCE_DETACHED_XUL}"),
            "querySelector:11:.zen-glance-detached-backdrop".to_string(),
            "addEventListener:22:click".to_string(),
            "getElementById:zen-main-app-wrapper".to_string(),
            "appendChild:33:11".to_string(),
        ]
    );
}

#[test]
fn verbatim_xul_template() {
    // P1: the XUL template leg carries the VERBATIM fragment (the
    // port-owned constant — the exact bytes: the leading newline +
    // the 6/8/10-space indents + the trailing 4 spaces).
    let order = RefCell::new(Vec::new());
    run_cdc(&order, 1, 2, 3);
    assert_eq!(
        ZEN_GLANCE_DETACHED_XUL,
        "\n      <html:div id=\"zen-glance-detached\">\n        \
         <html:div class=\"zen-glance-detached-backdrop\"/>\n        \
         <html:div class=\"browserContainer\">\n          \
         <html:div class=\"browserStack\"/>\n        </html:div>\n      \
         </html:div>\n    "
    );
    assert!(order.borrow()[0].starts_with("parseXUL:\n"));
}

#[test]
fn backdrop_click_wiring() {
    // P1: the querySelector result flows into the addEventListener
    // RECEIVER (the backdrop handle carries «click»).
    let order = RefCell::new(Vec::new());
    run_cdc(&order, 11, 999, 33);
    assert!(order
        .borrow()
        .contains(&"addEventListener:999:click".to_string()));
}

#[test]
fn wrapper_append_order() {
    // P1: the getElementById result flows into the appendChild
    // RECEIVER (the wrapper carries the host).
    let order = RefCell::new(Vec::new());
    run_cdc(&order, 11, 22, 888);
    assert!(order.borrow().contains(&"appendChild:888:11".to_string()));
    assert_eq!(order.borrow()[4], "appendChild:888:11");
}

#[test]
fn return_is_host_handle() {
    // P1: the return value IS the detached host handle (the JS
    // `return host`).
    let order = RefCell::new(Vec::new());
    let result = run_cdc(&order, 777, 2, 3);
    assert_eq!(result, 777);
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 parseXUL + 1 querySelector + 1
    // addEventListener + 1 getElementById + 1 appendChild = 5 legs.
    let order = RefCell::new(Vec::new());
    run_cdc(&order, 1, 2, 3);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| l.starts_with("parseXUL")).count(), 1);
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("querySelector"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("addEventListener"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("getElementById"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("appendChild")).count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 5 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_cdc(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(*legs, ref_cdc(i, i + 1, i + 2), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_cdc(&order, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(result, u64::MAX);
    assert!(order
        .borrow()
        .contains(&format!("appendChild:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cdc(&zero, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 5);
}
