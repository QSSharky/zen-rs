// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getDragImageOffset(event, tab, draggingTabs)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:1772-1784` (Q1077 — size 13):
// the drag-image placement offset (fixed pair for multi-tab, pointer-
// minus-origin for single/zero). Citation: ZenDragAndDrop.js:1772 —
// the queue row Q1077 (own line, exact, no range). Pins from probe
// b324_probe.js (74/74 — Node v24 host-language reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::get_drag_image_offset;

// The rect is the DOMRect 4-tuple (left, top, width, height).
const RECT: (f64, f64, f64, f64) = (20.0, 15.0, 100.0, 30.0);

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_zero_tabs_rect_path() {
    // O1: the zero-tab domain — the rect path (50-20, 40-15).
    assert_eq!(
        get_drag_image_offset(vec![], 50.0, 40.0, RECT),
        (30.0, 25.0)
    );
}

#[test]
fn unit_single_tab_rect_path() {
    // O2: the single-tab domain — the rect path (the threshold is > 1).
    assert_eq!(
        get_drag_image_offset(vec![1], 50.0, 40.0, RECT),
        (30.0, 25.0)
    );
}

#[test]
fn unit_two_tabs_fixed_pair() {
    // O3: the two-tab domain — the FIXED literal pair (18, 18).
    assert_eq!(
        get_drag_image_offset(vec![1, 2], 50.0, 40.0, RECT),
        (18.0, 18.0)
    );
}

#[test]
fn unit_five_tabs_fixed_pair() {
    // O4: the five-tab domain — the fixed pair (the rect ignored).
    assert_eq!(
        get_drag_image_offset(vec![1, 2, 3, 4, 5], 0.0, 0.0, (999.0, 999.0, 0.0, 0.0)),
        (18.0, 18.0)
    );
}

#[test]
fn unit_negative_offsets() {
    // O5: the pointer left/above the origin — the negative offsets.
    assert_eq!(
        get_drag_image_offset(vec![], 10.0, 10.0, (30.0, 30.0, 5.0, 5.0)),
        (-20.0, -20.0)
    );
}

#[test]
fn unit_width_height_unused() {
    // O6: the width/height members are UNUSED (only left/top read).
    assert_eq!(
        get_drag_image_offset(vec![1], 5.0, 5.0, (0.0, 0.0, 999.0, 999.0)),
        (5.0, 5.0)
    );
}

#[test]
fn unit_axes_independent() {
    // O7: x from left, y from top — the axes are independent.
    assert_eq!(
        get_drag_image_offset(vec![1], 50.0, 40.0, (20.0, 99.0, 1.0, 1.0)),
        (30.0, -59.0)
    );
}

#[test]
fn unit_multi_tab_rect_never_read() {
    // O8: the multi-tab domain — the rect is NEVER read (a junk rect
    // cannot influence the fixed pair).
    assert_eq!(
        get_drag_image_offset(vec![1, 2], 123.0, 456.0, (7.0, 8.0, 9.0, 10.0)),
        (18.0, 18.0)
    );
}
