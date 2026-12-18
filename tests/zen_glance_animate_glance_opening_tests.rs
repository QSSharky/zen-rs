// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateGlanceOpening(data,
// browserElement)` — `src/zen/glance/ZenGlanceManager.mjs:614`
// (Q1233 — size 20 — ASYNC): the prepareGlanceAnimation leg (ДО
// промиса) + the async executor body (host-wired; B224 pattern):
// onLocationChange + the NUMERIC TRUTHINESS guard (data.width &&
// data.height — 0 falsy, NaN TRUTHY) с opacity = 0 + preview await
// + Map-get + elementData write + executeGlanceAnimation(resolve)
// — 5/7 legs. Citation: ZenGlanceManager.mjs:614 — the queue row
// Q1233 (own line, exact, no range). Pins from probe b229_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::animate_glance_opening;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_ago(order: &RefCell<Vec<String>>, width: f64, height: f64, preview_result: u64) {
    animate_glance_opening(
        11, // data handle.
        22, // browserElement handle.
        33, // currentGlanceID handle.
        44, // contentWrapper handle.
        width,
        height,
        55, // the ORIGINAL data.elementData.
        66, // the resolve handle.
        |data| {
            order
                .borrow_mut()
                .push(format!("prepareGlanceAnimation:{data}"))
        },
        |browser| {
            order
                .borrow_mut()
                .push(format!("onLocationChange:{browser}"))
        },
        |el, value| order.borrow_mut().push(format!("setOpacity:{el}:{value}")),
        |data| {
            order
                .borrow_mut()
                .push(format!("previewData:{data}:{preview_result}"));
            preview_result
        },
        |id| {
            order.borrow_mut().push(format!("glancesGet:{id}:88"));
            88 // the Map entry handle.
        },
        |entry, value| {
            order
                .borrow_mut()
                .push(format!("setEntryElementData:{entry}:{value}"))
        },
        |data, browser, resolve| {
            order
                .borrow_mut()
                .push(format!("executeGlanceAnimation:{data}:{browser}:{resolve}"));
        },
    );
}

#[test]
fn unit_reference_guard_true() {
    // P1: the GUARD-TRUE path (width + height non-zero) — 7 legs.
    let order = RefCell::new(Vec::new());
    run_ago(&order, 100.0, 200.0, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "prepareGlanceAnimation:11",
            "onLocationChange:22",
            "setOpacity:44:0",
            "previewData:11:77",
            "glancesGet:33:88",
            "setEntryElementData:88:77",
            "executeGlanceAnimation:11:22:66",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — prepare FIRST (до промиса), onLocation-
    // Change SECOND, opacity + preview INSIDE the guard, Map-get +
    // write, execute LAST (with the resolve handle 66).
    let order = RefCell::new(Vec::new());
    run_ago(&order, 100.0, 200.0, 77);
    let legs = order.borrow();
    assert_eq!(legs[0], "prepareGlanceAnimation:11");
    assert_eq!(legs[1], "onLocationChange:22");
    assert!(legs[6].starts_with("executeGlanceAnimation:"));
    assert!(legs[6].ends_with(":66"));
}

#[test]
fn guard_false_width_zero() {
    // P1: width = 0 → guard-FALSE — 5 legs (the opacity + preview
    // SKIPPED; the elementData = the ORIGINAL 55).
    let order = RefCell::new(Vec::new());
    run_ago(&order, 0.0, 200.0, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "prepareGlanceAnimation:11",
            "onLocationChange:22",
            "glancesGet:33:88",
            "setEntryElementData:88:55",
            "executeGlanceAnimation:11:22:66",
        ]
    );
}

#[test]
fn guard_height_zero() {
    // P1: height = 0 → guard-FALSE (the && conjunct — 5 legs).
    let order = RefCell::new(Vec::new());
    run_ago(&order, 100.0, 0.0, 77);
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert!(!legs.iter().any(|l| l.starts_with("setOpacity")));
    assert!(!legs.iter().any(|l| l.starts_with("previewData")));
}

#[test]
fn guard_nan_truthy() {
    // P1: NaN width → guard-TRUE (NaN TRUTHY in JS — the f64
    // != 0.0 mirror; 7 legs + the opacity write).
    let order = RefCell::new(Vec::new());
    run_ago(&order, f64::NAN, 200.0, 77);
    let legs = order.borrow();
    assert_eq!(legs.len(), 7);
    assert_eq!(legs[2], "setOpacity:44:0");
}

#[test]
fn opacity_write_pinned() {
    // P1: the opacity write carries the NUMBER 0 (the f64 Display
    // form «0» — no decimal point; the lesson-7 form).
    let order = RefCell::new(Vec::new());
    run_ago(&order, 100.0, 100.0, 77);
    assert!(order.borrow().contains(&"setOpacity:44:0".to_string()));
}

#[test]
fn element_data_flow() {
    // P1: the preview result FLOWS into setEntryElementData (the
    // JS data.elementData reassignment); the guard-false path keeps
    // the ORIGINAL value (55).
    let true_order = RefCell::new(Vec::new());
    run_ago(&true_order, 5.0, 5.0, 77);
    assert!(true_order
        .borrow()
        .contains(&"setEntryElementData:88:77".to_string()));
    let false_order = RefCell::new(Vec::new());
    run_ago(&false_order, 0.0, 5.0, 77);
    assert!(false_order
        .borrow()
        .contains(&"setEntryElementData:88:55".to_string()));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard-true path ALWAYS 7; the
    // guard-false path ALWAYS 5 (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_ago(&full, (i + 1) as f64, (i + 2) as f64, i + 3);
        assert_eq!(full.borrow().len(), 7, "iteration {i}");
        let zero = RefCell::new(Vec::new());
        run_ago(&zero, 0.0, (i + 2) as f64, i + 3);
        assert_eq!(zero.borrow().len(), 5, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 extreme
    // dimensions 1e15 (exact integer form — the lesson-7 lesson).
    let order = RefCell::new(Vec::new());
    animate_glance_opening(
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        1e15,
        1e15,
        u64::MAX,
        u64::MAX,
        |data| order.borrow_mut().push(format!("prepare:{data}")),
        |b| order.borrow_mut().push(format!("onLoc:{b}")),
        |el, v| order.borrow_mut().push(format!("op:{el}:{v}")),
        |_| {
            order.borrow_mut().push("prev".to_string());
            u64::MAX
        },
        |_| {
            order.borrow_mut().push("get".to_string());
            u64::MAX
        },
        |e, v| order.borrow_mut().push(format!("entry:{e}:{v}")),
        |d, b, r| order.borrow_mut().push(format!("exec:{d}:{b}:{r}")),
    );
    let legs = order.borrow();
    assert_eq!(legs[0], format!("prepare:{}", u64::MAX));
    assert_eq!(
        legs[6],
        format!("exec:{}:{}:{}", u64::MAX, u64::MAX, u64::MAX)
    );
    // Zero handles + zero dimensions.
    let zero = RefCell::new(Vec::new());
    run_ago(&zero, 0.0, 0.0, 0);
    assert_eq!(zero.borrow().len(), 5);
}
