// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{item, MediaPreviewItem};

fn cell(tag: u64) -> MediaPreviewItem {
    MediaPreviewItem { identity: tag }
}

/// Independent reference: an explicit index walk with a position compare —
/// a distinct mechanism from the `usize::try_from` + `slice::get` chain.
fn reference_item(items: &[MediaPreviewItem], index: i64) -> Option<&MediaPreviewItem> {
    let mut pos: i64 = 0;
    let mut found: Option<&MediaPreviewItem> = None;
    for candidate in items {
        if pos == index {
            found = Some(candidate);
        }
        pos += 1;
    }
    found
}

#[test]
fn unit_valid_index_returns_cell() {
    // `this.#items[this.#index]` at a valid position (`:63`).
    let items = [cell(1), cell(2), cell(3)];
    assert_eq!(item(&items, 1), Some(&cell(2)));
}

#[test]
fn edge_initial_index_returns_none() {
    // `#index` init `-1` (`:49`) — `arr[-1]` is undefined, folded to
    // `None` with the `?? null` coalesce (`:63`).
    let items = [cell(1)];
    assert_eq!(item(&items, -1), None);
}

#[test]
fn edge_beyond_end_returns_none() {
    // Beyond-the-end positions yield undefined -> None (`:63`).
    let items = [cell(1), cell(2)];
    assert_eq!(item(&items, 2), None);
    assert_eq!(item(&items, i64::MAX), None);
}

#[test]
fn edge_empty_list_returns_none() {
    // `#items` init `[]` (`:48`) — every index misses.
    let items: [MediaPreviewItem; 0] = [];
    assert_eq!(item(&items, -1), None);
    assert_eq!(item(&items, 0), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let items = [cell(10), cell(20), cell(30)];
    for index in [-2, -1, 0, 1, 2, 3, i64::MAX] {
        assert_eq!(item(&items, index), reference_item(&items, index));
    }
    assert_eq!(reference_item(&[], -1), None);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the cells are opaque identity handles (u64 tags;
    // inert strings are not representable, pinned by the type); the unit
    // indexes without reading members. No DOM, no FFI, no command
    // execution, no panic. The default-argument consumers (`:482`/`:493`/
    // `:499`) and the step path (`:358-362`) are separate positions.
    let items = [cell(u64::MAX), cell(0)];
    assert_eq!(item(&items, 0), Some(&cell(u64::MAX)));
    assert_eq!(item(&items, 1), Some(&cell(0)));
    assert_eq!(item(&items, -1), None);
}
