// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `signatureMouseMove(event)` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:421` (Q0438 — size 14, SYNC):
// the disjunctive guard; the points-tail read; the distance > 2 inner
// guard (STRICT >); the push + the «d» attribute via the DONE
// build_smooth_path. Pins from probe b259_probe.js V1–V7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{build_smooth_path, distance, signature_mouse_move};
use std::cell::RefCell;

fn run(
    has_path: bool,
    removing: bool,
    points: &mut Vec<(f64, f64)>,
    coords: (f64, f64),
    order: &RefCell<Vec<String>>,
) {
    signature_mouse_move(
        if has_path { Some(77) } else { None },
        removing,
        points,
        || {
            order
                .borrow_mut()
                .push(format!("coords:{}:{}", coords.0, coords.1));
            coords
        },
        |_path, attr, value| {
            order.borrow_mut().push(format!("attr:{attr}:{value}"));
        },
    );
}

#[test]
fn unit_null_path_guard_silent() {
    // V1: the null currentSignaturePath guard — SILENT, points intact.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(false, false, &mut points, (9.0, 9.0), &order);
    assert!(order.borrow().is_empty());
    assert_eq!(points.len(), 1);
}

#[test]
fn unit_removing_guard_silent() {
    // V2: the isRemovingSignature guard — SILENT, points intact.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(true, true, &mut points, (9.0, 9.0), &order);
    assert!(order.borrow().is_empty());
    assert_eq!(points.len(), 1);
}

#[test]
fn unit_empty_points_pushes() {
    // V3: no last (empty points) → the push + the «d» leg (the smooth
    // path of the SINGLE pushed point — the DONE build_smooth_path).
    let mut points = Vec::<(f64, f64)>::new();
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &mut points, (5.0, 5.0), &order);
    assert_eq!(points.len(), 1);
    let expected = build_smooth_path(&points).expect("non-empty after push");
    assert_eq!(order.borrow()[1], format!("attr:d:{expected}"));
}

#[test]
fn unit_close_distance_no_push() {
    // V4: the distance 1 <= 2 → NO push, NO «d» leg.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &mut points, (1.0, 0.0), &order);
    assert_eq!(points.len(), 1);
    assert_eq!(*order.borrow(), vec!["coords:1:0".to_string()]);
}

#[test]
fn unit_far_distance_pushes_and_sets_d() {
    // V5: the distance 5 > 2 → the push + «d» = the smooth path of the
    // POST-push list.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &mut points, (3.0, 4.0), &order);
    assert_eq!(points.len(), 2);
    let expected = build_smooth_path(&points).expect("non-empty after push");
    assert_eq!(order.borrow()[1], format!("attr:d:{expected}"));
}

#[test]
fn unit_boundary_eq2_no_push() {
    // V6: the STRICT > boundary — the distance == 2 → NO push.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &mut points, (2.0, 0.0), &order);
    assert_eq!(points.len(), 1);
    assert_eq!(order.borrow().len(), 1);
    // the witness on the other side: the distance 2.5 > 2 → push.
    let mut points = vec![(0.0, 0.0)];
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &mut points, (2.5, 0.0), &order);
    assert_eq!(points.len(), 2);
}

#[test]
fn purity_1000_guard_matrix() {
    // Purity x1000: the guard matrix + the fold match the independent
    // reference (the DONE distance/build_smooth_path ports) over the
    // spread — stable answers, no drift.
    for i in 0..1000 {
        let has_path = i % 3 != 0;
        let removing = i % 5 == 0;
        let mut points = if i % 7 == 0 {
            Vec::<(f64, f64)>::new()
        } else {
            vec![(0.0, 0.0)]
        };
        let coords = ((i % 9) as f64, (i % 4) as f64);
        let order = RefCell::new(Vec::<String>::new());
        run(has_path, removing, &mut points, coords, &order);
        let legs = order.borrow();
        if !has_path || removing {
            assert!(legs.is_empty(), "case {i}");
            continue;
        }
        let expected_push = points.is_empty() || {
            let last = *points.last().expect("pre-push last");
            distance(coords, last) > 2.0
        };
        // recompute the reference decision on the PRE-push state:
        let pre = if i % 7 == 0 {
            Vec::<(f64, f64)>::new()
        } else {
            vec![(0.0, 0.0)]
        };
        let last = pre.last().copied();
        let should_push = last.map_or(true, |l| distance(coords, l) > 2.0);
        assert_eq!(legs.len(), usize::from(should_push) + 1, "case {i}");
        if should_push {
            assert_eq!(points.len(), pre.len() + 1, "case {i}");
            let expected = build_smooth_path(&points).expect("non-empty");
            assert_eq!(legs[1], format!("attr:d:{expected}"), "case {i}");
        } else {
            assert_eq!(points.len(), pre.len(), "case {i}");
        }
        let _ = expected_push;
    }
}
