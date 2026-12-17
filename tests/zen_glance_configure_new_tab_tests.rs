// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#configureNewTab(newTab, currentTab,
// glanceId)` — `src/zen/glance/ZenGlanceManager.mjs:387` (Q1222 —
// size 10): the zenDefaultUserContextId hasAttribute GUARD + the
// «.tab-content» querySelector + the appendChild + the
// setAttribute trio (zen-glance-tab + glance-id ×2 owners) —
// 6/7 legs. Citation: ZenGlanceManager.mjs:387 — the queue row
// Q1222 (own line, exact, no range). Pins from probe
// b221_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::configure_new_tab;
use std::cell::RefCell;

/// The IN-TEST reference — the leg sequence (guard-true shape).
fn ref_cnt(new_tab: u64, current_tab: u64, glance_id: u64, has_ucid: bool) -> Vec<String> {
    let mut legs = Vec::new();
    legs.push(format!(
        "hasAttribute:{current_tab}:zenDefaultUserContextId"
    ));
    if has_ucid {
        legs.push(format!(
            "setAttribute:{new_tab}:zenDefaultUserContextId:true"
        ));
    }
    legs.push(format!("querySelector:{current_tab}:.tab-content"));
    legs.push(format!("appendChild:{new_tab}"));
    legs.push(format!("setAttribute:{new_tab}:zen-glance-tab:true"));
    legs.push(format!("setAttribute:{new_tab}:glance-id:{glance_id}"));
    legs.push(format!("setAttribute:{current_tab}:glance-id:{glance_id}"));
    legs
}

fn run_cnt(
    order: &RefCell<Vec<String>>,
    new_tab: u64,
    current_tab: u64,
    glance_id: u64,
    has_ucid_result: bool,
) {
    configure_new_tab(
        new_tab,
        current_tab,
        glance_id,
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("hasAttribute:{owner}:{name}"));
            has_ucid_result
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"));
        },
        |owner, sel| {
            order
                .borrow_mut()
                .push(format!("querySelector:{owner}:{sel}"));
            owner.wrapping_add(1000) // the CONTENT element handle (host-side).
        },
        |content_owner, child| {
            order.borrow_mut().push(format!("appendChild:{child}"));
            let _ = content_owner;
        },
    );
}

#[test]
fn unit_reference_guard_true() {
    // P2: the reference guard-true sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 22, 33, 44, true);
    assert_eq!(*order.borrow(), ref_cnt(22, 33, 44, true));
    assert_eq!(order.borrow().len(), 7);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order (guard-true) — hasAttribute →
    // setAttribute(ucid) → querySelector → appendChild →
    // setAttribute(zen-glance-tab) → setAttribute(glance-id) ×2.
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 22, 33, 44, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttribute:33:zenDefaultUserContextId",
            "setAttribute:22:zenDefaultUserContextId:true",
            "querySelector:33:.tab-content",
            "appendChild:22",
            "setAttribute:22:zen-glance-tab:true",
            "setAttribute:22:glance-id:44",
            "setAttribute:33:glance-id:44",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P2: «zenDefaultUserContextId»/«zen-glance-tab»/«glance-id»/
    // «.tab-content» are VERBATIM; the boolean values stringify
    // to «true» (the DOM setAttribute shape).
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 1, 2, 3, true);
    let legs = order.borrow();
    assert!(legs.contains(&"hasAttribute:2:zenDefaultUserContextId".to_string()));
    assert!(legs.contains(&"querySelector:2:.tab-content".to_string()));
    assert!(legs.contains(&"setAttribute:1:zen-glance-tab:true".to_string()));
}

#[test]
fn guard_false_six_legs() {
    // P2: the guard-FALSE corner — the ucid set leg SKIPPED
    // (6 legs — the probe P2 false witness).
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 22, 33, 44, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert!(!legs
        .iter()
        .any(|l| l.contains("zenDefaultUserContextId:true")));
    // The guard leg STILL runs (the hasAttribute query).
    assert_eq!(legs[0], "hasAttribute:33:zenDefaultUserContextId");
}

#[test]
fn glance_id_two_owners() {
    // P2: the glance-id setAttribute ×2 — the NEW tab AND the
    // CURRENT tab (the two-owner pair; the same id value).
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 22, 33, 44, true);
    let legs = order.borrow();
    assert_eq!(legs[5], "setAttribute:22:glance-id:44");
    assert_eq!(legs[6], "setAttribute:33:glance-id:44");
    assert_eq!(
        legs.iter().filter(|l| l.ends_with(":glance-id:44")).count(),
        2
    );
}

#[test]
fn ucid_guard_owner_split() {
    // P2: the ucid GUARD reads the CURRENT tab (hasAttribute on
    // currentTab) but SETS on the NEW tab (setAttribute on
    // newTab) — the owner split pin.
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 22, 33, 44, true);
    let legs = order.borrow();
    assert_eq!(legs[0], "hasAttribute:33:zenDefaultUserContextId");
    assert_eq!(legs[1], "setAttribute:22:zenDefaultUserContextId:true");
}

#[test]
fn append_child_carries_new_tab() {
    // P2: the appendChild leg carries the NEW tab as the child
    // (the querySelector result is the CONTENT parent — the
    // host-side chain resolution; the leg pins the child).
    let order = RefCell::new(Vec::new());
    run_cnt(&order, 77, 88, 99, false);
    let legs = order.borrow();
    // Guard-false shape: appendChild sits at index 2.
    assert_eq!(legs[2], "appendChild:77");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — guard-true ALWAYS 7 legs; guard-false
    // ALWAYS 6 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_cnt(&order, i, i + 1, i + 2, true);
        assert_eq!(order.borrow().len(), 7, "iteration {i}");
        let false_order = RefCell::new(Vec::new());
        run_cnt(&false_order, i, i + 1, i + 2, false);
        assert_eq!(false_order.borrow().len(), 6, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX glance id — the decimal string form flows into
    // BOTH glance-id legs (the stringify witness).
    let order = RefCell::new(Vec::new());
    run_cnt(&order, u64::MAX, u64::MAX, u64::MAX, true);
    let legs = order.borrow();
    assert_eq!(
        legs[5],
        format!("setAttribute:{}:glance-id:{}", u64::MAX, u64::MAX)
    );
    assert_eq!(
        legs[6],
        format!("setAttribute:{}:glance-id:{}", u64::MAX, u64::MAX)
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cnt(&zero, 0, 0, 0, false);
    assert_eq!(zero.borrow().len(), 6);
}
