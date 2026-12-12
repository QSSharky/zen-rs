// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::super::parent::ZenWindowDragParent;

#[test]
fn test_parent_receive_message_start_drag() {
    let parent = ZenWindowDragParent::new(10.0);
    let result = parent.receive_message("ZenWindowDrag:StartDrag", 0);
    assert_eq!(result, Some("beginNativeWindowMove".to_string()));
}

#[test]
fn test_parent_receive_message_full_screen() {
    let parent = ZenWindowDragParent::new(10.0);
    let result = parent.receive_message("ZenWindowDrag:StartDrag", 1);
    assert_eq!(result, None);
}

#[test]
fn test_parent_is_snapped_maximized() {
    let parent = ZenWindowDragParent::new(10.0);
    assert!(parent.is_snapped(1, false));
}

#[test]
fn test_parent_is_snapped_tiled() {
    let parent = ZenWindowDragParent::new(10.0);
    assert!(parent.is_snapped(0, true));
}
