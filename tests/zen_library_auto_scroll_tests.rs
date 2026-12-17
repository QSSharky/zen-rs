// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#autoScroll()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:903`
// (Q1759 — size 21): the STRICT -1 sentinel, the list getter
// («.zen-library-spaces» VERBATIM), the edge-step arithmetic
// (48/12 — the RIGHT compare is rect.right - 48, NOT a 4x-step
// bound), the scroll write + the RE-READ clamp capture, the
// updateDrag delegation (ONLY when the scroll moved), and the
// UNCONDITIONAL rAF schedule tail. Citation:
// ZenLibrarySpacesSection.mjs:903 — the queue row Q1759 (own
// line, exact, no range). Pins from probe b216_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code
// runs). The host clamps the write to max_scroll (the DOM
// semantics the re-read captures).
use rewritten_rust::zen::library::auto_scroll;
use std::cell::RefCell;

/// The IN-TEST reference — the step + the clamped write.
fn ref_step(last_pointer_x: f64, left: f64, right: f64) -> f64 {
    const EDGE: f64 = 48.0;
    const STEP: f64 = 12.0;
    if last_pointer_x < left + EDGE {
        -STEP
    } else if last_pointer_x > right - EDGE {
        STEP
    } else {
        0.0
    }
}

fn run_auto(
    order: &RefCell<Vec<String>>,
    drag_index: i64,
    last_pointer_x: f64,
    list_bounds: (f64, f64),
    scroll: &RefCell<f64>,
    max_scroll: Option<f64>,
) {
    // The read counter tags the FIRST read «readScroll» and the
    // RE-READ «rereadScroll» (the probe's leg names).
    let reads = RefCell::new(0u32);
    auto_scroll(
        drag_index,
        last_pointer_x,
        |selector| {
            order.borrow_mut().push(format!("getList:{selector}"));
            77
        },
        |handle| {
            order.borrow_mut().push(format!("bounds:{handle}"));
            list_bounds
        },
        || {
            let v = *scroll.borrow();
            let n = {
                *reads.borrow_mut() += 1;
                *reads.borrow()
            };
            let tag = if n == 1 { "readScroll" } else { "rereadScroll" };
            order.borrow_mut().push(format!("{tag}:{v}"));
            v
        },
        |v| {
            let next = match max_scroll {
                Some(m) => v.min(m),
                None => v,
            };
            *scroll.borrow_mut() = next;
            order.borrow_mut().push(format!("writeScroll:{v}"));
        },
        || order.borrow_mut().push("updateDrag".to_string()),
        || order.borrow_mut().push("scheduleFrame".to_string()),
    );
}

#[test]
fn unit_reference_step_and_write() {
    // P2: the left edge (100 < 60 + 48) → step -12 → 20 → 8;
    // the reference agrees.
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(20.0);
    run_auto(&order, 1, 100.0, (60.0, 500.0), &scroll, None);
    assert_eq!(ref_step(100.0, 60.0, 500.0), -12.0);
    assert_eq!(*scroll.borrow(), 8.0);
    // The right edge (470 > 500 - 48) → +12.
    assert_eq!(ref_step(470.0, 60.0, 500.0), 12.0);
    // The mid-zone → 0.
    assert_eq!(ref_step(300.0, 60.0, 500.0), 0.0);
}

#[test]
fn order_stepped_path_seven_legs() {
    // P2: the EXACT 7-leg sequence of the stepped path.
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(20.0);
    run_auto(&order, 0, 470.0, (60.0, 500.0), &scroll, None);
    assert_eq!(
        *order.borrow(),
        vec![
            "getList:.zen-library-spaces",
            "bounds:77",
            "readScroll:20",
            "writeScroll:32",
            "rereadScroll:32",
            "updateDrag",
            "scheduleFrame",
        ]
    );
}

#[test]
fn verbatim_list_selector() {
    // P2: the getter leg carries the VERBATIM class selector.
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(0.0);
    run_auto(&order, 0, 300.0, (0.0, 1000.0), &scroll, None);
    let legs = order.borrow();
    assert!(legs.contains(&"getList:.zen-library-spaces".to_string()));
    assert!(!legs.iter().any(|l| l.contains("querySelectorAll")));
}

#[test]
fn edge_corners_equality_and_bounds() {
    // P2: EXACTLY left + 48 → NO step (the STRICT <); exactly
    // right - 48 → NO step (the STRICT >); the mid-zone → 3 legs.
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(20.0);
    run_auto(&order, 0, 108.0, (60.0, 500.0), &scroll, None);
    assert_eq!(order.borrow().len(), 3);
    assert_eq!(*scroll.borrow(), 20.0);
    let order2 = RefCell::new(Vec::new());
    let scroll2 = RefCell::new(20.0);
    run_auto(&order2, 0, 452.0, (60.0, 500.0), &scroll2, None);
    assert_eq!(order2.borrow().len(), 3);
    assert_eq!(*scroll2.borrow(), 20.0);
    // The mid-zone: 3 legs, no write.
    let order3 = RefCell::new(Vec::new());
    let scroll3 = RefCell::new(20.0);
    run_auto(&order3, 0, 300.0, (60.0, 500.0), &scroll3, None);
    assert_eq!(order3.borrow().len(), 3);
    assert!(!order3.borrow().iter().any(|l| l.starts_with("writeScroll")));
}

#[test]
fn sentinel_strict_minus_one_only() {
    // P2: -1 → SILENT; -2 RUNS; 0 RUNS (the strict sentinel).
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(0.0);
    run_auto(&order, -1, 10.0, (0.0, 1000.0), &scroll, None);
    assert!(order.borrow().is_empty());
    let order2 = RefCell::new(Vec::new());
    let scroll2 = RefCell::new(0.0);
    run_auto(&order2, -2, 10.0, (0.0, 1000.0), &scroll2, None);
    assert_eq!(order2.borrow().len(), 7);
    let order3 = RefCell::new(Vec::new());
    let scroll3 = RefCell::new(0.0);
    run_auto(&order3, 0, 10.0, (0.0, 1000.0), &scroll3, None);
    assert_eq!(order3.borrow().len(), 7);
}

#[test]
fn clamp_capture_partial_vs_full() {
    // P2: the PARTIAL clamp (495 + 12 → 500): the re-read
    // DIFFERS → updateDrag RUNS. The FULL clamp (500 + 12 →
    // 500): the re-read EQUALS → NO updateDrag (6 legs).
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(495.0);
    run_auto(&order, 0, 470.0, (60.0, 500.0), &scroll, Some(500.0));
    assert_eq!(*scroll.borrow(), 500.0);
    assert!(order.borrow().contains(&"updateDrag".to_string()));
    let order2 = RefCell::new(Vec::new());
    let scroll2 = RefCell::new(500.0);
    run_auto(&order2, 0, 470.0, (60.0, 500.0), &scroll2, Some(500.0));
    assert_eq!(*scroll2.borrow(), 500.0);
    assert!(!order2.borrow().contains(&"updateDrag".to_string()));
    assert_eq!(order2.borrow().len(), 6);
}

#[test]
fn family_update_drag_only_when_moved() {
    // P2: updateDrag appears ONLY on the stepped path with the
    // scroll moved; the schedule tail is UNCONDITIONAL (the
    // recursion is host-wired).
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(20.0);
    run_auto(&order, 0, 100.0, (60.0, 500.0), &scroll, None);
    let legs = order.borrow();
    assert_eq!(legs[5], "updateDrag");
    assert_eq!(legs[6], "scheduleFrame");
    assert_eq!(legs.len(), 7);
    // No-step path: the schedule STILL runs (3 legs).
    let order2 = RefCell::new(Vec::new());
    let scroll2 = RefCell::new(20.0);
    run_auto(&order2, 0, 300.0, (60.0, 500.0), &scroll2, None);
    assert_eq!(order2.borrow()[2], "scheduleFrame");
    assert_eq!(order2.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard parity: -1 silent; the left
    // edge ALWAYS the full 7-leg path (the scroll moves).
    for i in 0..1000i64 {
        let order = RefCell::new(Vec::new());
        let scroll = RefCell::new(0.0);
        let drag = if i % 2 == 0 { -1 } else { 0 };
        run_auto(&order, drag, 10.0, (0.0, 1000.0), &scroll, None);
        assert_eq!(order.borrow().len(), if i % 2 == 0 { 0 } else { 7 });
        let order2 = RefCell::new(Vec::new());
        let scroll2 = RefCell::new(1000.0);
        run_auto(&order2, 0, 10.0, (0.0, 1000.0), &scroll2, None);
        // The left edge from 1000 → 988 (no clamp host).
        assert_eq!(order2.borrow().len(), 7);
        assert_eq!(*scroll2.borrow(), 988.0);
    }
}

#[test]
fn security_extremes() {
    // f64 extremes: INFINITY → the RIGHT branch (+12);
    // NEG_INFINITY → the LEFT branch (-12); NaN → BOTH compares
    // false → NO step (3 legs); huge scroll values survive.
    let order = RefCell::new(Vec::new());
    let scroll = RefCell::new(0.0);
    run_auto(&order, 0, f64::INFINITY, (0.0, 1000.0), &scroll, None);
    assert_eq!(order.borrow().len(), 7);
    assert!(order.borrow().contains(&"updateDrag".to_string()));
    let order2 = RefCell::new(Vec::new());
    let scroll2 = RefCell::new(100.0);
    run_auto(&order2, 0, f64::NEG_INFINITY, (0.0, 1000.0), &scroll2, None);
    assert_eq!(*scroll2.borrow(), 88.0);
    let order3 = RefCell::new(Vec::new());
    let scroll3 = RefCell::new(0.0);
    run_auto(&order3, 0, f64::NAN, (0.0, 1000.0), &scroll3, None);
    assert_eq!(order3.borrow().len(), 3);
    // Huge scroll: 1e308 - 12 rounds back to 1e308 (no
    // overflow; the re-read EQUALS → NO updateDrag).
    let order4 = RefCell::new(Vec::new());
    let scroll4 = RefCell::new(1e308);
    run_auto(&order4, 0, 10.0, (0.0, 1000.0), &scroll4, None);
    assert_eq!(*scroll4.borrow(), 1e308);
    assert!(!order4.borrow().contains(&"updateDrag".to_string()));
}
