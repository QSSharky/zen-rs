// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::ZenWindowDragUtils;

#[test]
fn test_new_zen_window_drag_utils() {
    let utils = ZenWindowDragUtils::new();
    assert!(!utils.is_dragging());
}

#[test]
fn test_make_drag_image_non_essential() {
    let mut zd = ZenWindowDragUtils::new();
    zd.make_drag_image_non_essential("event");
    assert!(!zd.is_drag_image_essential);
}

#[test]
fn test_essential_tile_rect() {
    let zd = ZenWindowDragUtils::new();
    let (w, h) = zd.essential_tile_rect("event", "tab");
    assert_eq!(w, 100);
    assert_eq!(h, 100);
}
