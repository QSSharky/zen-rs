// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#countEssentialColumns(container)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:1801-1814` (Q1078 — size 14):
// the grid-column count off the first child's offsetTop. Citation:
// ZenDragAndDrop.js:1801 — the queue row Q1078 (own line, exact, no
// range). QUIRK: offsetTop 0 is VALID (the element truthiness — the
// `!first` guard models the ELEMENT, probe C7). Pins from probe
// b324_probe.js (74/74 — Node v24 host-language reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::count_essential_columns;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_absent_first_null() {
    // C1: the absent first child — null.
    assert_eq!(count_essential_columns(None, vec![10.0, 10.0]), None);
}

#[test]
fn unit_all_equal_full_count() {
    // C2: all children share the first offset — the full count.
    assert_eq!(
        count_essential_columns(Some(10.0), vec![10.0, 10.0, 10.0]),
        Some(3)
    );
}

#[test]
fn unit_break_at_mismatch() {
    // C3: the first MISMATCH breaks — the prefix count.
    assert_eq!(
        count_essential_columns(Some(10.0), vec![10.0, 10.0, 20.0, 10.0]),
        Some(2)
    );
}

#[test]
fn unit_first_mismatch_null() {
    // C4: the first child mismatches — the count 0 folds to null.
    assert_eq!(count_essential_columns(Some(10.0), vec![20.0, 10.0]), None);
}

#[test]
fn unit_empty_children_null() {
    // C5: the empty children — the count 0 folds to null.
    assert_eq!(count_essential_columns(Some(10.0), vec![]), None);
}

#[test]
fn unit_single_child() {
    // C6: the single equal child — 1.
    assert_eq!(count_essential_columns(Some(10.0), vec![10.0]), Some(1));
}

#[test]
fn unit_zero_offset_valid() {
    // C7: QUIRK — offsetTop 0 is VALID (the element is truthy; the
    // `!first` guard models the ELEMENT, not the offset).
    assert_eq!(
        count_essential_columns(Some(0.0), vec![0.0, 0.0, 5.0]),
        Some(2)
    );
}

#[test]
fn unit_two_equal() {
    // C8: two equal children — 2.
    assert_eq!(
        count_essential_columns(Some(10.0), vec![10.0, 10.0]),
        Some(2)
    );
}

#[test]
fn unit_nan_breaks() {
    // C-chain: the NaN offset — `!==` breaks (NaN !== x is true), the
    // count 0 folds to null (the f64 `!=` rides the strict semantics).
    assert_eq!(
        count_essential_columns(Some(10.0), vec![f64::NAN, 10.0]),
        None
    );
}
