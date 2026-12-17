// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openGlanceForTab(tab)` —
// `src/zen/glance/ZenGlanceManager.mjs:1800` (Q1284 — size 10):
// the openGlance({url: undefined}, tab, tab.owner) delegation —
// 1 leg (the {url: undefined} VERBATIM None shape; the comment
// quirk «No need for triggeringPrincipal here» documents the
// ABSENT option). Citation: ZenGlanceManager.mjs:1800 — the
// queue row Q1284 (own line, exact, no range). Pins from probe
// b221_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::glance::open_glance_for_tab;
use std::cell::RefCell;

/// The IN-TEST reference — the 1-leg delegation.
fn ref_ogft(tab: u64, tab_owner: u64) -> Vec<String> {
    vec![format!("openGlance:url=undefined:{tab}:{tab_owner}")]
}

fn run_ogft(order: &RefCell<Vec<String>>, tab: u64, tab_owner: u64) {
    open_glance_for_tab(tab, tab_owner, |url, tab_arg, owner_arg| {
        order.borrow_mut().push(format!(
            "openGlance:url={}:{}:{}",
            if url.is_none() {
                "undefined"
            } else {
                "present"
            },
            tab_arg,
            owner_arg
        ));
    });
}

#[test]
fn unit_reference_one_leg() {
    // P4: the reference 1-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 88, 99);
    assert_eq!(*order.borrow(), ref_ogft(88, 99));
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT leg — the single openGlance delegation.
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 88, 99);
    assert_eq!(*order.borrow(), vec!["openGlance:url=undefined:88:99"]);
}

#[test]
fn verbatim_none_url_shape() {
    // P4: the {url: undefined} VERBATIM — the seam receives the
    // None option shape (the leg witness «url=undefined»).
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 1, 2);
    assert!(order.borrow()[0].starts_with("openGlance:url=undefined:"));
}

#[test]
fn tab_and_owner_flow() {
    // P4: the tab flows as the 2nd openGlance argument; the
    // tab.owner as the 3rd (the handle-flow pin).
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 777, 888);
    assert_eq!(order.borrow()[0], "openGlance:url=undefined:777:888");
}

#[test]
fn no_triggering_principal_seam() {
    // P4: the comment quirk «No need for triggeringPrincipal
    // here» — the port has NO principal seam at all (the ABSENT
    // option is structural — the witness: the leg shape carries
    // exactly FOUR fields — no fifth principal field).
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 5, 6);
    let legs = order.borrow();
    // The leg shape: «openGlance» + «url=undefined» + tab + owner
    // = FOUR fields (the ABSENT principal adds NO field).
    assert_eq!(legs[0].split(':').count(), 4);
}

#[test]
fn family_b219_open_sibling() {
    // The family pin: openGlanceForTab is the B219 open-family
    // sibling (the B219 prepare_glance_for_closing / on_tab_close
    // run at close-time; this port delegates at open-time — the
    // same manager, the same delegation shape).
    let ogft_order = RefCell::new(Vec::new());
    run_ogft(&ogft_order, 1, 2);
    let close_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::prepare_glance_for_closing(
        10,
        20,
        |o, n, v| {
            close_order
                .borrow_mut()
                .push(format!("setStyle:{o}:{n}:{v}"))
        },
        |o, n, v| {
            close_order
                .borrow_mut()
                .push(format!("setAttribute:{o}:{n}:{v}"))
        },
        |a, b| close_order.borrow_mut().push(format!("quickClose:{a}:{b}")),
    );
    assert_eq!(ogft_order.borrow().len(), 1);
    // The B219 prepare_glance_for_closing port — 5 seam legs.
    assert_eq!(close_order.borrow().len(), 5);
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one openGlance leg per call (the pure
    // delegation — no extra legs).
    let order = RefCell::new(Vec::new());
    run_ogft(&order, 5, 6);
    run_ogft(&order, 7, 8);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(legs.iter().all(|l| l.starts_with("openGlance:")));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the shape stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_ogft(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 1, "iteration {i}");
        assert_eq!(
            legs[0],
            format!("openGlance:url=undefined:{}:{}", i, i + 1),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the delegation carries them verbatim.
    let order = RefCell::new(Vec::new());
    run_ogft(&order, u64::MAX, u64::MAX);
    assert_eq!(
        order.borrow()[0],
        format!("openGlance:url=undefined:{}:{}", u64::MAX, u64::MAX)
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_ogft(&zero, 0, 0);
    assert_eq!(zero.borrow()[0], "openGlance:url=undefined:0:0");
}
