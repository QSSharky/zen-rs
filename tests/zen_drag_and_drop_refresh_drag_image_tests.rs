// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#_refreshDragImage` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:789` (Q1045 — the inner
// frame of the space-change refresh pair; the name is UNIQUE on the
// original side — the name-match confirms the row). The sibling
// `#onSpaceChanged` (Q1043, :744) is covered by
// zen_drag_and_drop_on_space_changed_tests.rs.
// Citations: ZenDragAndDrop.js:789 — the queue row Q1045 (own line,
// exact, no range). Pins from probe b209_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 10 ≤ 20 — the floor-7 test set (the GOAL §3 rule) +
// the deferred-guard witness R5.
use rewritten_rust::zen::drag_and_drop::{refresh_drag_image, RefreshDragImageInput};

fn input(len: usize) -> RefreshDragImageInput {
    RefreshDragImageInput {
        original_drag_image_args_len_at_fire: len,
    }
}

// P2.1: len 0 -> the guard FAILS (JS falsy length — the drag may have
// ended over the two frames, :792) — no update, len recorded 0.
#[test]
fn r1_zero_len_guard_fails() {
    let out = refresh_drag_image(&input(0));
    assert!(!out.drag_image_updated);
    assert_eq!(out.original_args_len, 0);
}

// P2.2: len 1 -> the boundary — the guard passes, spread passthrough 1.
#[test]
fn r2_len_one_boundary_updates() {
    let out = refresh_drag_image(&input(1));
    assert!(out.drag_image_updated);
    assert_eq!(out.original_args_len, 1);
}

// P2.3: len 3 -> update + passthrough 3.
#[test]
fn r3_len_three_updates() {
    let out = refresh_drag_image(&input(3));
    assert!(out.drag_image_updated);
    assert_eq!(out.original_args_len, 3);
}

// P2.4: spread semantics — the recorded length IS the argument count
// the host spreads (the Q1086 `original_args_len` precedent).
#[test]
fn r4_passthrough_is_the_arg_count() {
    let out = refresh_drag_image(&input(7));
    assert!(out.drag_image_updated);
    assert_eq!(out.original_args_len, 7);
}

// P2.5: the DEFERRED guard — the FIRE-time value governs; the same
// model call with a cleared length (drag ended) flips the outcome.
#[test]
fn r5_deferred_guard_fire_time_governs() {
    let still_present = refresh_drag_image(&input(4));
    let cleared = refresh_drag_image(&input(0));
    assert!(still_present.drag_image_updated);
    assert!(!cleared.drag_image_updated);
}

// The port is PURE (input by ref; no hidden state): the same input
// twice -> identical outcomes.
#[test]
fn r6_same_input_twice_identical_outcome() {
    let a = refresh_drag_image(&input(2));
    let b = refresh_drag_image(&input(2));
    assert_eq!(a, b);
}

// Large lengths stay inside the truthiness domain (usize::MAX — the
// host-side array length; the port compares > 0 only).
#[test]
fn r7_large_len_updates() {
    let out = refresh_drag_image(&input(usize::MAX));
    assert!(out.drag_image_updated);
    assert_eq!(out.original_args_len, usize::MAX);
}
