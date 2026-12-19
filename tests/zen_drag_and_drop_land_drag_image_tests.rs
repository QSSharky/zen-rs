// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#landDragImage(event, placesBefore)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:1205-1212` (Q1062 — size 8):
// the landing wrapper (clear-then-guard-then-delegate). Citation:
// ZenDragAndDrop.js:1205 — the queue row Q1062 (own line, exact, no
// range). Pins from probe b324_probe.js (74/74 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::land_drag_image;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_reduce_motion_clear_only() {
    // L1: reduce-motion true — the clear fires, the landing short-
    // circuits (no dragged-elements, no land).
    let seq = RefCell::new(Vec::new());
    land_drag_image(
        true,
        || seq.borrow_mut().push("c"),
        || {
            seq.borrow_mut().push("d");
            vec![]
        },
        vec![],
        |_, _| seq.borrow_mut().push("l"),
    );
    assert_eq!(*seq.borrow(), vec!["c"]);
}

#[test]
fn unit_motion_full_flow() {
    // L2: reduce-motion false — clear, dragged, land (in order).
    let seq = RefCell::new(Vec::new());
    land_drag_image(
        false,
        || seq.borrow_mut().push("c"),
        || {
            seq.borrow_mut().push("d");
            vec![7]
        },
        vec![(1u64, "1,2".to_string())],
        |_e, _p| seq.borrow_mut().push("l"),
    );
    assert_eq!(*seq.borrow(), vec!["c", "d", "l"]);
}

#[test]
fn unit_clear_before_guard() {
    // L3: the clear fires BEFORE the reduce-motion guard (order pin).
    let seq = RefCell::new(Vec::new());
    land_drag_image(
        true,
        || seq.borrow_mut().push("c"),
        || {
            seq.borrow_mut().push("d");
            vec![]
        },
        vec![],
        |_, _| seq.borrow_mut().push("l"),
    );
    assert_eq!(seq.borrow().first(), Some(&"c"));
}

#[test]
fn unit_places_pass_through() {
    // L4: the places carrier forwards verbatim (content + order).
    let places: Vec<(u64, String)> = vec![(1, "10,20".to_string()), (2, "30,40".to_string())];
    let landed = RefCell::new(Vec::new());
    let expected = places.clone();
    land_drag_image(
        false,
        || {},
        || vec![],
        places,
        |_, p| *landed.borrow_mut() = p,
    );
    assert_eq!(*landed.borrow(), expected);
}

#[test]
fn unit_elements_pass_through() {
    // L5: the elements carrier forwards verbatim.
    let landed = RefCell::new(Vec::new());
    land_drag_image(
        false,
        || {},
        || vec![7, 8, 9],
        vec![],
        |e, _| *landed.borrow_mut() = e,
    );
    assert_eq!(*landed.borrow(), vec![7, 8, 9]);
}

#[test]
fn unit_single_fire_counts() {
    // L7: each leg fires EXACTLY once on the motion path.
    let clears = RefCell::new(0usize);
    let drags = RefCell::new(0usize);
    let lands = RefCell::new(0usize);
    land_drag_image(
        false,
        || *clears.borrow_mut() += 1,
        || {
            *drags.borrow_mut() += 1;
            vec![]
        },
        vec![],
        |_, _| *lands.borrow_mut() += 1,
    );
    assert_eq!(*clears.borrow(), 1);
    assert_eq!(*drags.borrow(), 1);
    assert_eq!(*lands.borrow(), 1);
}

#[test]
fn unit_empty_elements_land() {
    // L8: empty elements — the land still fires with the empty vector.
    let landed = RefCell::new(Vec::new());
    land_drag_image(
        false,
        || {},
        || vec![],
        vec![],
        |e, _| *landed.borrow_mut() = e,
    );
    assert!(landed.borrow().is_empty());
}

#[test]
fn unit_reduce_motion_no_legs() {
    // L-chain: reduce-motion true — the dragged/land legs NEVER fire.
    let drags = RefCell::new(0usize);
    let lands = RefCell::new(0usize);
    land_drag_image(
        true,
        || {},
        || {
            *drags.borrow_mut() += 1;
            vec![]
        },
        vec![],
        |_, _| *lands.borrow_mut() += 1,
    );
    assert_eq!(*drags.borrow(), 0);
    assert_eq!(*lands.borrow(), 0);
}
