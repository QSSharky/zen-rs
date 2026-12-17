// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onPointerDown(event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:853`
// (Q1754 — size 24): the STRICT left-button guard, the
// closest(".zen-library-space") + indexOf (the -1 corners), the
// FIVE state writes + the scroll read, the card bounds + the
// slot-centers filter (the -1 sentinel passes ALL cards), the
// «dragging»/«true» literals, the capture + preventDefault + the
// autoScroll delegation, and the null-card STOP at the JS throw
// point (no panic — B193). Citation:
// ZenLibrarySpacesSection.mjs:853 — the queue row Q1754 (own
// line, exact, no range). Pins from probe b216_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs). Bounds host shape: handle → (handle * 100.0, 40.0) →
// center = handle * 100.0 + 20.0.
use rewritten_rust::zen::library::on_pointer_down;
use std::cell::RefCell;

/// The IN-TEST reference — the drag index + the slot centers
/// (the filter skips the drag index; -1 passes ALL).
fn ref_down(cards: &[u64], closest: Option<u64>) -> (i64, Vec<f64>) {
    let drag_index = match closest {
        Some(c) => cards.iter().position(|&x| x == c).map_or(-1, |p| p as i64),
        None => -1,
    };
    let mut centers: Vec<f64> = Vec::new();
    for (i, &other) in cards.iter().enumerate() {
        if i as i64 == drag_index {
            continue;
        }
        centers.push(other as f64 * 100.0 + 20.0);
    }
    (drag_index, centers)
}

fn run_down(
    order: &RefCell<Vec<String>>,
    button: i64,
    client_x: f64,
    pointer_id: u64,
    cards: &[u64],
    closest: Option<u64>,
    scroll_left: f64,
) -> Vec<f64> {
    let slots = RefCell::new(Vec::new());
    on_pointer_down(
        button,
        client_x,
        pointer_id,
        cards,
        |selector| {
            order.borrow_mut().push(format!("closest:{selector}"));
            closest
        },
        || {
            order.borrow_mut().push(format!("readScroll:{scroll_left}"));
            scroll_left
        },
        |handle| {
            order.borrow_mut().push(format!("bounds:{handle}"));
            (handle as f64 * 100.0, 40.0)
        },
        |i| order.borrow_mut().push(format!("setDrag:{i}")),
        |i| order.borrow_mut().push(format!("setDrop:{i}")),
        |x| order.borrow_mut().push(format!("writeStartX:{x}")),
        |x| order.borrow_mut().push(format!("writeLastX:{x}")),
        |v| order.borrow_mut().push(format!("writeStartScroll:{v}")),
        |v| order.borrow_mut().push(format!("setCenter:{v}")),
        |v| {
            order.borrow_mut().push(format!(
                "setSlots:{}",
                v.iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            *slots.borrow_mut() = v.clone();
        },
        |card, name, value| {
            order
                .borrow_mut()
                .push(format!("attr:{card}:{name}:{value}"));
        },
        |id| order.borrow_mut().push(format!("capture:{id}")),
        || order.borrow_mut().push("preventDefault".to_string()),
        || order.borrow_mut().push("autoScroll".to_string()),
    );
    slots.into_inner()
}

#[test]
fn unit_reference_index_and_slots() {
    // P1: cards [5,6,7], closest 6 → drag 1; slots skip index 1
    // → centers 520, 720.
    let order = RefCell::new(Vec::new());
    let cards = [5u64, 6, 7];
    let (ref_index, ref_centers) = ref_down(&cards, Some(6));
    let slots = run_down(&order, 0, 180.0, 9, &cards, Some(6), 30.0);
    assert_eq!(ref_index, 1);
    assert_eq!(slots, ref_centers);
    assert_eq!(order.borrow().len(), 16);
    // The not-in-cards corner: the reference gives -1 + ALL
    // centers (the filter passes everything).
    let (miss_index, miss_centers) = ref_down(&cards, Some(99));
    assert_eq!(miss_index, -1);
    assert_eq!(miss_centers.len(), 3);
}

#[test]
fn order_full_path_sixteen_legs() {
    // P1: the EXACT 16-leg sequence of the full path.
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, 180.0, 9, &[5, 6, 7], Some(6), 30.0);
    let legs = order.borrow();
    assert_eq!(
        *legs,
        vec![
            "closest:.zen-library-space",
            "setDrag:1",
            "setDrop:1",
            "writeStartX:180",
            "writeLastX:180",
            "readScroll:30",
            "writeStartScroll:30",
            "bounds:6",
            "setCenter:620",
            "bounds:5",
            "bounds:7",
            "setSlots:520,720",
            "attr:6:dragging:true",
            "capture:9",
            "preventDefault",
            "autoScroll",
        ]
    );
}

#[test]
fn verbatim_literals_in_legs() {
    // P1: the selector + the attr name + the attr value are
    // VERBATIM in the log legs.
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, 1.0, 1, &[5], Some(5), 0.0);
    let legs = order.borrow();
    assert!(legs.contains(&"closest:.zen-library-space".to_string()));
    assert!(legs.contains(&"attr:5:dragging:true".to_string()));
    assert!(!legs.iter().any(|l| l.contains("zen-library-space-body")));
}

#[test]
fn guard_button_silence() {
    // P1: buttons 1 / 2 / -1 → ZERO legs (the STRICT !== 0).
    for button in [1i64, 2, -1] {
        let order = RefCell::new(Vec::new());
        run_down(&order, button, 5.0, 3, &[5, 6], Some(5), 0.0);
        assert!(order.borrow().is_empty(), "button {button} must be silent");
    }
    // Button 0 runs.
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, 5.0, 3, &[5, 6], Some(5), 0.0);
    assert!(!order.borrow().is_empty());
}

#[test]
fn null_card_stop_at_throw_point() {
    // P1: closest null → the 7-leg prefix, then the STOP (JS
    // throws at getBoundsWithoutFlushing(null) — the port
    // returns; NO bounds leg).
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, 5.0, 3, &[5, 6], None, 30.0);
    let legs = order.borrow();
    assert_eq!(
        *legs,
        vec![
            "closest:.zen-library-space",
            "setDrag:-1",
            "setDrop:-1",
            "writeStartX:5",
            "writeLastX:5",
            "readScroll:30",
            "writeStartScroll:30",
        ]
    );
    assert!(!legs.iter().any(|l| l.starts_with("bounds")));
}

#[test]
fn not_in_cards_runs_full_path() {
    // P1: the element EXISTS but is not in #cards → drag -1,
    // the FULL path (17 legs — 3 bounds legs), slots = ALL.
    let order = RefCell::new(Vec::new());
    let cards = [5u64, 6, 7];
    run_down(&order, 0, 5.0, 3, &cards, Some(99), 30.0);
    let legs = order.borrow();
    assert_eq!(legs.len(), 17);
    assert_eq!(legs[1], "setDrag:-1");
    assert_eq!(legs[2], "setDrop:-1");
    assert_eq!(legs[12], "setSlots:520,620,720");
    assert_eq!(legs[13], "attr:99:dragging:true");
    assert_eq!(legs[16], "autoScroll");
}

#[test]
fn family_auto_scroll_delegation_and_first_card() {
    // P1: the autoScroll leg is the FINAL delegation (the Q1759
    // sibling); the first-card corner skips index 0.
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, 5.0, 3, &[5, 6, 7], Some(5), 0.0);
    let legs = order.borrow();
    assert_eq!(legs[15], "autoScroll");
    assert_eq!(legs[11], "setSlots:620,720");
    assert_eq!(legs[12], "attr:5:dragging:true");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path stays 16 legs; the drag
    // index stays 1 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let cards = [i, i + 1, i + 2];
        run_down(&order, 0, i as f64, i, &cards, Some(i + 1), i as f64);
        assert_eq!(order.borrow().len(), 16, "iteration {i}");
        assert_eq!(order.borrow()[1], "setDrag:1", "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + empty cards + the f64-Display corner
    // (INFINITY renders «inf» — the B215 quirk; the leg is
    // PRESENT, the string is not compared).
    let order = RefCell::new(Vec::new());
    run_down(&order, 0, f64::INFINITY, u64::MAX, &[], Some(u64::MAX), 0.0);
    let legs = order.borrow();
    // Empty cards: 14 legs (no slot bounds legs), empty slots.
    assert_eq!(legs.len(), 14);
    assert_eq!(legs[1], "setDrag:-1");
    assert!(legs.iter().any(|l| l.starts_with("writeStartX:")));
    assert!(legs.iter().any(|l| l.starts_with("writeLastX:")));
    // The zero-width bounds: center = left + 0/2 = left.
    on_pointer_down(
        0,
        0.0,
        0,
        &[7],
        |_| Some(7),
        || 0.0,
        |h| {
            if h == 7 {
                (50.0, 0.0)
            } else {
                (0.0, 0.0)
            }
        },
        |_| {},
        |_| {},
        |_| {},
        |_| {},
        |_| {},
        |v| {
            // center = 50.0 + 0.0/2.0 = 50.
            assert_eq!(v, 50.0);
        },
        |_| {},
        |_, _, _| {},
        |_| {},
        || {},
        || {},
    );
}
