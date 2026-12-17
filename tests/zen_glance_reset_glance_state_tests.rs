// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resetGlanceState(setNewID)` —
// `src/zen/glance/ZenGlanceManager.mjs:1454` (Q1268 — size 6):
// the «glance-id» attr removal + the deleteGlance of the OLD id
// + the NEW-id store + the duringOpening clear — 4 legs. NOTE:
// the SINGULAR form — the PLURAL `#resetGlanceStates` (:1563,
// Q1274) is a SEPARATE queue row. Citation: ZenGlanceManager.
// mjs:1454 — the queue row Q1268 (own line, exact, no range).
// Pins from probe b219_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::reset_glance_state;
use std::cell::RefCell;

/// The IN-TEST reference — the 4-leg sequence.
fn ref_rgs(parent_tab: u64, old_id: u64, new_id: u64) -> Vec<String> {
    vec![
        format!("removeAttribute:{parent_tab}:glance-id"),
        format!("deleteGlance:{old_id}"),
        format!("setGlanceId:{new_id}"),
        "setDuringOpening:false".to_string(),
    ]
}

fn run_rgs(order: &RefCell<Vec<String>>, parent_tab: u64, old_id: u64, new_id: u64) {
    reset_glance_state(
        parent_tab,
        old_id,
        new_id,
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("removeAttribute:{owner}:{name}"))
        },
        |id| order.borrow_mut().push(format!("deleteGlance:{id}")),
        |id| order.borrow_mut().push(format!("setGlanceId:{id}")),
        |value| order.borrow_mut().push(format!("setDuringOpening:{value}")),
    );
}

#[test]
fn unit_reference_four_legs() {
    // P2: the reference 4-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_rgs(&order, 33, 44, 55);
    assert_eq!(*order.borrow(), ref_rgs(33, 44, 55));
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — removeAttribute → deleteGlance(OLD) →
    // setGlanceId(NEW) → duringOpening false.
    let order = RefCell::new(Vec::new());
    run_rgs(&order, 33, 44, 55);
    assert_eq!(
        *order.borrow(),
        vec![
            "removeAttribute:33:glance-id",
            "deleteGlance:44",
            "setGlanceId:55",
            "setDuringOpening:false",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P2: «glance-id» attr + the VERBATIM false value.
    let order = RefCell::new(Vec::new());
    run_rgs(&order, 7, 1, 2);
    let legs = order.borrow();
    assert!(legs.contains(&"removeAttribute:7:glance-id".to_string()));
    assert_eq!(legs[3], "setDuringOpening:false");
    assert!(!legs.iter().any(|l| l.ends_with(":true")));
}

#[test]
fn old_id_deleted_new_id_stored() {
    // P2: the deleteGlance carries the OLD id (the pre-store
    // value); the setGlanceId carries the NEW id — the swap
    // direction (the B218 fill-family id-flow shape).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, 1, 100, 200);
    let legs = order.borrow();
    assert_eq!(legs[1], "deleteGlance:100");
    assert_eq!(legs[2], "setGlanceId:200");
    assert_ne!(legs[1], legs[2]);
}

#[test]
fn no_branches_always_four_legs() {
    // The body has NO branches — ALWAYS exactly 4 legs for ANY
    // handle combination (the witness of the flat shape).
    for (parent, old, new) in [(0u64, 0, 0), (44, u64::MAX, 1), (u64::MAX, 7, 8)] {
        let order = RefCell::new(Vec::new());
        run_rgs(&order, parent, old, new);
        assert_eq!(order.borrow().len(), 4, "handles {parent}/{old}/{new}");
    }
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one removeAttribute + one deleteGlance +
    // one setGlanceId + one setDuringOpening leg per call.
    let order = RefCell::new(Vec::new());
    run_rgs(&order, 5, 6, 7);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("removeAttribute"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("deleteGlance"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("setGlanceId")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setDuringOpening"))
            .count(),
        1
    );
}

#[test]
fn family_set_glance_states_mirror() {
    // The family pin: reset MIRRORS the set-side state lifecycle —
    // the B219 family (setGlanceStates activates; resetGlanceState
    // deactivates + swaps the id).
    let set_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::set_glance_states(
        1,
        2,
        |o, n, v| set_order.borrow_mut().push(format!("setFlag:{o}:{n}:{v}")),
        |o, n, v| set_order.borrow_mut().push(format!("setFlag:{o}:{n}:{v}")),
        |o, n, v| {
            set_order
                .borrow_mut()
                .push(format!("setAttribute:{o}:{n}:{v}"))
        },
        |o| set_order.borrow_mut().push(format!("fillOverlay:{o}")),
        |o, v| {
            set_order
                .borrow_mut()
                .push(format!("setVisuallySelected:{o}:{v}"))
        },
    );
    let reset_order = RefCell::new(Vec::new());
    run_rgs(&reset_order, 1, 44, 55);
    // The set-side: 7 legs; the reset-side: 4 legs — the pair.
    assert_eq!(set_order.borrow().len(), 7);
    assert_eq!(reset_order.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_rgs(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        assert_eq!(*legs, ref_rgs(i, i + 1, i + 2), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the id swap carries them verbatim.
    let order = RefCell::new(Vec::new());
    run_rgs(&order, u64::MAX, u64::MAX, u64::MAX - 1);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("removeAttribute:{}:glance-id", u64::MAX));
    assert_eq!(legs[1], format!("deleteGlance:{}", u64::MAX));
    assert_eq!(legs[2], format!("setGlanceId:{}", u64::MAX - 1));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_rgs(&zero, 0, 0, 0);
    assert_eq!(zero.borrow()[1], "deleteGlance:0");
}
