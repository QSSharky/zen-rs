// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `openGlanceForBookmark(event)` —
// `src/zen/glance/ZenGlanceManager.mjs:1939` (Q1290 — size 16 —
// PUBLIC method): the getStringPref VERBATIM pair + the B225
// isActivationKeyPressed DELEGATION guard (false → 2 legs + early
// return) + the preventDefault/stopPropagation pair + the
// createGlanceDataFromBookmark delegate + the openGlance delegate —
// 2/6 legs. Citation: ZenGlanceManager.mjs:1939 — the queue row
// Q1290 (own line, exact, no range). Pins from probe b226_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::open_glance_for_bookmark;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_ogfb(
    order: &RefCell<Vec<String>>,
    event: u64,
    method_result: &str,
    pressed: bool,
    data_result: u64,
) {
    open_glance_for_bookmark(
        event,
        |pref, default| {
            order
                .borrow_mut()
                .push(format!("getStringPref:{pref}:{default}"));
            method_result.to_string()
        },
        |method| {
            order
                .borrow_mut()
                .push(format!("isActivationKeyPressed:{method}:{pressed}"));
            pressed
        },
        |ev| order.borrow_mut().push(format!("preventDefault:{ev}")),
        |ev| order.borrow_mut().push(format!("stopPropagation:{ev}")),
        |ev| {
            order
                .borrow_mut()
                .push(format!("createGlanceDataFromBookmark:{ev}:{data_result}"));
            data_result
        },
        |data| order.borrow_mut().push(format!("openGlance:{data}")),
    );
}

#[test]
fn unit_reference_guard_path() {
    // P4: the GUARD path (not pressed) — 2 legs (getStringPref +
    // isActivationKeyPressed), early return; NO preventDefault etc.
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 1, "shift", false, 2);
    assert_eq!(
        *order.borrow(),
        vec![
            "getStringPref:zen.glance.activation-method:shift",
            "isActivationKeyPressed:shift:false",
        ]
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn order_exact_sequence() {
    // P4: the PASS path — 6 legs in the EXACT JS order:
    // getStringPref → isActivationKeyPressed → preventDefault →
    // stopPropagation → createGlanceDataFromBookmark → openGlance.
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 5, "ctrl", true, 6);
    assert_eq!(
        *order.borrow(),
        vec![
            "getStringPref:zen.glance.activation-method:shift",
            "isActivationKeyPressed:ctrl:true",
            "preventDefault:5",
            "stopPropagation:5",
            "createGlanceDataFromBookmark:5:6",
            "openGlance:6",
        ]
    );
}

#[test]
fn verbatim_pref_literals() {
    // P4: the VERBATIM pref name «zen.glance.activation-method» +
    // the VERBATIM default «shift» — the port owns them; the pref
    // leg records the RECEIVED literals, the RESULT flows into the
    // guard seam.
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 1, "shift", true, 2);
    assert!(order
        .borrow()
        .contains(&"getStringPref:zen.glance.activation-method:shift".to_string()));
}

#[test]
fn method_result_flows_into_guard() {
    // P4: the getStringPref RESULT flows into the
    // isActivationKeyPressed seam («ctrl» witness — the pref leg
    // output, not the default literal).
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 5, "ctrl", true, 6);
    assert!(order
        .borrow()
        .contains(&"isActivationKeyPressed:ctrl:true".to_string()));
    // The guard leg sees the METHOD, not the event.
    assert_eq!(order.borrow()[1], "isActivationKeyPressed:ctrl:true");
}

#[test]
fn data_flows_into_open_glance() {
    // P4: the createGlanceDataFromBookmark RESULT flows into the
    // openGlance delegate (handle 6 witness — B224 data-flow
    // precedent).
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 5, "ctrl", true, 6);
    assert_eq!(order.borrow()[5], "openGlance:6");
}

#[test]
fn prevent_default_before_stop() {
    // P4: preventDefault FOLLOWS stopPropagation is FALSE — the JS
    // order is preventDefault THEN stopPropagation (exact indices
    // on the pass path).
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 9, "ctrl", true, 10);
    let legs = order.borrow();
    assert_eq!(legs[2], "preventDefault:9");
    assert_eq!(legs[3], "stopPropagation:9");
}

#[test]
fn guard_short_circuits_event_legs() {
    // P4: the GUARD path NEVER reaches preventDefault /
    // stopPropagation / createGlanceData / openGlance (the early
    // return pins the 2-leg ceiling).
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, 9, "shift", false, 10);
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("preventDefault")));
    assert!(!legs.iter().any(|l| l.starts_with("stopPropagation")));
    assert!(!legs.iter().any(|l| l.starts_with("createGlanceData")));
    assert!(!legs.iter().any(|l| l.starts_with("openGlance")));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard path ALWAYS 2 legs; the pass path
    // ALWAYS 6 (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        run_ogfb(&guard, i, "shift", false, i + 1);
        assert_eq!(guard.borrow().len(), 2, "iteration {i}");
        let pass = RefCell::new(Vec::new());
        run_ogfb(&pass, i, "shift", true, i + 1);
        assert_eq!(pass.borrow().len(), 6, "iteration {i}");
        assert_eq!(
            pass.borrow()[0],
            "getStringPref:zen.glance.activation-method:shift"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX event handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_ogfb(&order, u64::MAX, "shift", true, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[2], format!("preventDefault:{}", u64::MAX));
    assert_eq!(
        legs[4],
        format!("createGlanceDataFromBookmark:{}:{}", u64::MAX, u64::MAX)
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_ogfb(&zero, 0, "shift", true, 0);
    assert_eq!(zero.borrow().len(), 6);
}
