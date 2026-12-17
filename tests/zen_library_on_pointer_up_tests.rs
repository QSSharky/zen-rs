// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #onPointerUp(event,
// workspace)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:941`
// (Q1762 — size 27): the STRICT -1 sentinel, the capture
// release, the UNCONDITIONAL cancelAnimationFrame (null/0 → the
// DOM no-op but the CALL happens), the frame-null write, the
// moved short-circuit (drop !== drag && type === «pointerup»
// VERBATIM), the -1 resets (the drop captured BEFORE them), the
// list «no-transition»/«true» legs, the reorder-then-await
// branch (the TWO awaits linearized as seams), the per-card
// cleanup loop («dragging»/«shift»/«» translate) and the final
// attr removal. Citation: ZenLibrarySpacesSection.mjs:941 — the
// queue row Q1762 (own line, exact, no range). Pins from probe
// b216_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::on_pointer_up;
use std::cell::RefCell;

/// The IN-TEST reference — the moved decision + the leg count
/// (n cards).
fn ref_up(drag_index: i64, drop_index: i64, event_type: &str, n: usize) -> (bool, usize) {
    if drag_index == -1 {
        return (false, 0);
    }
    let moved = drop_index != drag_index && event_type == "pointerup";
    // Head: release + cancel + clear + 2 resets + getList +
    // attr = 7; moved branch +2; loop 3n; tail 2.
    let legs = 7 + if moved { 2 } else { 0 } + 3 * n + 2;
    (moved, legs)
}

#[allow(clippy::too_many_arguments)]
fn run_up(
    order: &RefCell<Vec<String>>,
    drag_index: i64,
    drop_index: i64,
    pointer_id: u64,
    event_type: &str,
    uuid: u64,
    frame: Option<u64>,
    cards: &[u64],
) {
    on_pointer_up(
        drag_index,
        drop_index,
        pointer_id,
        event_type,
        uuid,
        frame,
        cards,
        |id| order.borrow_mut().push(format!("releaseCapture:{id}")),
        |f| match f {
            Some(v) => order.borrow_mut().push(format!("cancelFrame:{v}")),
            None => order.borrow_mut().push("cancelFrame:null".to_string()),
        },
        || order.borrow_mut().push("clearFrame".to_string()),
        |i| order.borrow_mut().push(format!("setDrag:{i}")),
        |i| order.borrow_mut().push(format!("setDrop:{i}")),
        |selector| {
            order.borrow_mut().push(format!("getList:{selector}"));
            88
        },
        |handle, name, value| {
            order
                .borrow_mut()
                .push(format!("attr:{handle}:{name}:{value}"));
        },
        |u, d| order.borrow_mut().push(format!("reorder:{u}:{d}")),
        || order.borrow_mut().push("awaitUpdate".to_string()),
        |card, name| order.borrow_mut().push(format!("remAttr:{card}:{name}")),
        |card, value| order.borrow_mut().push(format!("translate:{card}:{value}")),
        || order.borrow_mut().push("awaitFrame".to_string()),
        |handle, name| order.borrow_mut().push(format!("remAttr:{handle}:{name}")),
    );
}

#[test]
fn unit_reference_moved_and_length() {
    // P4: drag 1 → drop 3 + pointerup → moved; the reference
    // leg count matches the harness (2 cards → 17).
    let (moved, legs) = ref_up(1, 3, "pointerup", 2);
    assert!(moved);
    assert_eq!(legs, 17);
    let (still, still_legs) = ref_up(1, 1, "pointerup", 2);
    assert!(!still);
    assert_eq!(still_legs, 15);
    let order = RefCell::new(Vec::new());
    run_up(&order, 1, 3, 9, "pointerup", 42, Some(7), &[5, 6]);
    assert_eq!(order.borrow().len(), 17);
}

#[test]
fn order_moved_path_seventeen_legs() {
    // P4: the EXACT 17-leg sequence of the moved path.
    let order = RefCell::new(Vec::new());
    run_up(&order, 1, 3, 9, "pointerup", 42, Some(7), &[5, 6]);
    assert_eq!(
        *order.borrow(),
        vec![
            "releaseCapture:9",
            "cancelFrame:7",
            "clearFrame",
            "setDrag:-1",
            "setDrop:-1",
            "getList:.zen-library-spaces",
            "attr:88:no-transition:true",
            "reorder:42:3",
            "awaitUpdate",
            "remAttr:5:dragging",
            "remAttr:5:shift",
            "translate:5:",
            "remAttr:6:dragging",
            "remAttr:6:shift",
            "translate:6:",
            "awaitFrame",
            "remAttr:88:no-transition",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P4: the event-type literal drives the branch; the attr
    // name + the value + the card attrs + the EMPTY translate
    // are VERBATIM in the legs.
    let order = RefCell::new(Vec::new());
    run_up(&order, 0, 2, 1, "pointerup", 5, None, &[3]);
    let legs = order.borrow();
    assert!(legs.contains(&"attr:88:no-transition:true".to_string()));
    assert!(legs.contains(&"remAttr:3:dragging".to_string()));
    assert!(legs.contains(&"remAttr:3:shift".to_string()));
    assert!(legs.contains(&"translate:3:".to_string()));
    assert!(legs.contains(&"remAttr:88:no-transition".to_string()));
    assert!(legs.contains(&"reorder:5:2".to_string()));
}

#[test]
fn moved_short_circuit() {
    // P4: drop === drag → NOT moved (15 legs, no reorder);
    // the pointercancel type → NOT moved (15 legs) EVEN at
    // drop !== drag; the exact type «pointerup» → moved.
    let still = RefCell::new(Vec::new());
    run_up(&still, 1, 1, 1, "pointerup", 42, Some(7), &[5, 6]);
    assert_eq!(still.borrow().len(), 15);
    assert!(!still.borrow().iter().any(|l| l.starts_with("reorder")));
    let cancel = RefCell::new(Vec::new());
    run_up(&cancel, 1, 3, 1, "pointercancel", 42, Some(7), &[5, 6]);
    assert_eq!(cancel.borrow().len(), 15);
    assert!(!cancel.borrow().iter().any(|l| l.starts_with("reorder")));
    // The near-miss type: «pointerUp» (case) → NOT moved.
    let near = RefCell::new(Vec::new());
    run_up(&near, 1, 3, 1, "pointerUp", 42, Some(7), &[5, 6]);
    assert!(!near.borrow().iter().any(|l| l.starts_with("reorder")));
}

#[test]
fn sentinel_silence() {
    // P4: drag -1 → ZERO legs (the STRICT sentinel; the
    // pointercancel pair at :1052 hits this after a non-drag
    // pointerup reset).
    let order = RefCell::new(Vec::new());
    run_up(&order, -1, 3, 9, "pointerup", 42, Some(7), &[5, 6]);
    assert!(order.borrow().is_empty());
    // -2 RUNS (the strict sentinel).
    let order2 = RefCell::new(Vec::new());
    run_up(&order2, -2, -2, 1, "pointerup", 1, None, &[5]);
    assert_eq!(order2.borrow().len(), 12);
}

#[test]
fn unconditional_cancel_frame() {
    // P4: cancelFrame RUNS for null AND 0 (the DOM no-op does
    // NOT remove the CALL); the clearFrame leg follows.
    let null_frame = RefCell::new(Vec::new());
    run_up(&null_frame, 1, 1, 1, "pointerup", 1, None, &[5]);
    let legs = null_frame.borrow();
    assert_eq!(legs[1], "cancelFrame:null");
    assert_eq!(legs[2], "clearFrame");
    let zero_frame = RefCell::new(Vec::new());
    run_up(&zero_frame, 1, 1, 1, "pointerup", 1, Some(0), &[5]);
    assert_eq!(zero_frame.borrow()[1], "cancelFrame:0");
    // u64::MAX frame — the leg carries the handle.
    let max_frame = RefCell::new(Vec::new());
    run_up(&max_frame, 1, 1, 1, "pointerup", 1, Some(u64::MAX), &[5]);
    assert_eq!(max_frame.borrow()[1], format!("cancelFrame:{}", u64::MAX));
}

#[test]
fn family_reorder_await_before_resets_use() {
    // P4: the reorder leg carries the ORIGINAL drop (captured
    // BEFORE the -1 writes); the awaitUpdate leg follows the
    // reorder INSIDE the moved branch only.
    let order = RefCell::new(Vec::new());
    run_up(&order, 2, 7, 1, "pointerup", 99, None, &[5]);
    let legs = order.borrow();
    // The drop capture: reorder:99:7 — NOT reorder:99:-1.
    assert_eq!(legs[7], "reorder:99:7");
    assert_eq!(legs[8], "awaitUpdate");
    // The -1 resets precede the reorder.
    assert_eq!(legs[3], "setDrag:-1");
    assert_eq!(legs[4], "setDrop:-1");
    // The not-moved path: NEITHER reorder NOR awaitUpdate.
    let still = RefCell::new(Vec::new());
    run_up(&still, 2, 2, 1, "pointerup", 99, None, &[5]);
    let still_legs = still.borrow();
    assert!(!still_legs.iter().any(|l| l.starts_with("reorder")));
    assert!(!still_legs.iter().any(|l| l == "awaitUpdate"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the moved-path length formula holds
    // (1 card: 14 moved / 12 not).
    for i in 0..1000u64 {
        let moved = i % 3 != 0;
        let drag = 0i64;
        let drop = if moved { 1 } else { 0 };
        let order = RefCell::new(Vec::new());
        run_up(&order, drag, drop, i, "pointerup", i, Some(i), &[i]);
        let expect = if moved { 14 } else { 12 };
        assert_eq!(order.borrow().len(), expect, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX uuid/pointer/frame + empty cards + i64::MIN
    // indices (the sentinel check is the STRICT -1 — MIN runs).
    let order = RefCell::new(Vec::new());
    run_up(
        &order,
        i64::MIN,
        i64::MAX,
        u64::MAX,
        "pointerup",
        u64::MAX,
        Some(u64::MAX),
        &[],
    );
    let legs = order.borrow();
    // Empty cards: 7 + 2 + 0 + 2 = 11 legs.
    assert_eq!(legs.len(), 11);
    assert_eq!(legs[0], format!("releaseCapture:{}", u64::MAX));
    assert_eq!(legs[7], format!("reorder:{}:{}", u64::MAX, i64::MAX));
    // i64::MIN drag — the -2-style strict sentinel: NOT silent.
    assert_eq!(legs[3], "setDrag:-1");
    let empty_still = RefCell::new(Vec::new());
    run_up(&empty_still, 0, 0, 0, "pointerup", 0, None, &[]);
    assert_eq!(empty_still.borrow().len(), 9);
}
