// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `manageTabClose(tab)` —
// `src/zen/glance/ZenGlanceManager.mjs:1685` (Q1279 — size 23 —
// PUBLIC): the «glance-id» ATTRIBUTE guard (absent → 1 leg +
// false) + the getAttribute leg + the currentGlanceID write + the
// STRICT !== comparison + the ignoreClose guard (reset write +
// false) + the closeGlance VERBATIM delegation ({onTabClose: true,
// setNewID: ternary}) + the !isDifferent return — 1/4/4 legs.
// Citation: ZenGlanceManager.mjs:1685 — the queue row Q1279 (own
// line, exact, no range). Pins from probe b228_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::manage_tab_close;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_mtc(
    order: &RefCell<Vec<String>>,
    tab: u64,
    has_attr: bool,
    new_id: &str,
    current_glance_id: &str,
    ignore_close: bool,
) -> bool {
    manage_tab_close(
        tab,
        current_glance_id,
        ignore_close,
        |t, attr| {
            order
                .borrow_mut()
                .push(format!("hasAttribute:{t}:{attr}:{has_attr}"));
            has_attr
        },
        |t, attr| {
            order
                .borrow_mut()
                .push(format!("getAttribute:{t}:{attr}:{new_id}"));
            new_id.to_string()
        },
        |id| order.borrow_mut().push(format!("setGlanceId:{id}")),
        || order.borrow_mut().push("setIgnoreCloseFalse".to_string()),
        |on_tab_close, set_new_id| {
            order
                .borrow_mut()
                .push(format!("closeGlance:{on_tab_close}:{set_new_id:?}"));
        },
    )
}

#[test]
fn unit_reference_guard() {
    // P2: the GUARD corner — no «glance-id» attribute → 1 leg +
    // false (the probe P2 guard witness).
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, false, "x", "y", false);
    assert!(!result);
    assert_eq!(*order.borrow(), vec!["hasAttribute:11:glance-id:false"]);
}

#[test]
fn order_exact_sequence_full() {
    // P2: the FULL path (same-id) — 4 legs: hasAttribute →
    // getAttribute → setGlanceId → closeGlance; the return true
    // (!isDifferent).
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, true, "x", "x", false);
    assert!(result);
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttribute:11:glance-id:true",
            "getAttribute:11:glance-id:x",
            "setGlanceId:x",
            "closeGlance:true:None",
        ]
    );
}

#[test]
fn ignore_close_corner() {
    // P2: the ignoreClose corner → 4 legs + false + the RESET
    // write (the probe P2 ignore witness — the closeGlance leg is
    // NEVER reached).
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, true, "x", "y", true);
    assert!(!result);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[3], "setIgnoreCloseFalse");
    assert!(!legs.iter().any(|l| l.starts_with("closeGlance")));
}

#[test]
fn set_new_id_ternary_same() {
    // P2: the SAME-id path — setNewID = null (None) + the return
    // true (the probe P2 same witness).
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, true, "x", "x", false);
    assert!(result);
    assert_eq!(order.borrow()[3], "closeGlance:true:None");
}

#[test]
fn set_new_id_ternary_different() {
    // P2: the DIFFERENT-id path — setNewID = oldGlanceID (Some("y"))
    // + the return false (the probe P2 diff witness).
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, true, "x", "y", false);
    assert!(!result);
    assert_eq!(order.borrow()[3], "closeGlance:true:Some(\"y\")");
}

#[test]
fn verbatim_attribute_name() {
    // P2: «glance-id» is VERBATIM — BOTH the hasAttribute guard
    // AND the getAttribute leg (the same attribute name; the
    // onTabClose true literal).
    let order = RefCell::new(Vec::new());
    run_mtc(&order, 11, true, "x", "x", false);
    let legs = order.borrow();
    assert!(legs[0].contains(":glance-id:"));
    assert!(legs[1].contains(":glance-id:"));
    assert!(legs[3].starts_with("closeGlance:true:"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 1; the ignoreClose 4; the full path 4
    // (the three answer shapes).
    let guard = RefCell::new(Vec::new());
    run_mtc(&guard, 1, false, "a", "b", false);
    assert_eq!(guard.borrow().len(), 1);
    let ignore = RefCell::new(Vec::new());
    run_mtc(&ignore, 1, true, "a", "b", true);
    assert_eq!(ignore.borrow().len(), 4);
    let full = RefCell::new(Vec::new());
    run_mtc(&full, 1, true, "a", "a", false);
    assert_eq!(full.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard ALWAYS 1 + false; the same-id
    // path ALWAYS true + 4 legs; the different-id path ALWAYS
    // false + 4 legs (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        let gr = run_mtc(&guard, i, false, "a", "b", true);
        assert!(!gr, "iteration {i}");
        assert_eq!(guard.borrow().len(), 1, "iteration {i}");
        let same = RefCell::new(Vec::new());
        let sr = run_mtc(&same, i, true, "id", "id", false);
        assert!(sr, "iteration {i}");
        assert_eq!(same.borrow().len(), 4, "iteration {i}");
        let diff = RefCell::new(Vec::new());
        let dr = run_mtc(&diff, i, true, "a", "b", false);
        assert!(!dr, "iteration {i}");
        assert_eq!(diff.borrow().len(), 4, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // Long attribute values (1000+ chars) — the legs carry them
    // verbatim; the STRICT comparison stays exact.
    let long_id = "x".repeat(1000);
    let order = RefCell::new(Vec::new());
    let result = run_mtc(&order, 11, true, &long_id, &long_id, false);
    assert!(result);
    assert_eq!(order.borrow()[3], "closeGlance:true:None");
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_mtc(&zero, 0, false, "", "", false);
    assert_eq!(zero.borrow().len(), 1);
}
