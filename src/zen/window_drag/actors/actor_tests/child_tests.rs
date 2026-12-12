// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::super::child::ZenWindowDragChild;

#[test]
fn test_child_new() {
    let child = ZenWindowDragChild::new(10.0);
    assert_eq!(child.drag_region_height(1000), 100);
}

#[test]
fn test_child_reset() {
    let mut child = ZenWindowDragChild::new(10.0);
    child.tracking = true;
    child.dragging = true;
    child.reset();
    assert!(!child.tracking);
    assert!(!child.dragging);
}

#[test]
fn test_child_on_mouse_down_valid() {
    let mut child = ZenWindowDragChild::new(10.0);
    let event = serde_json::json!({
        "button": 0,
        "buttons": 1,
        "detail": 1,
        "ctrlKey": false,
        "altKey": false,
        "shiftKey": false,
        "metaKey": false,
        "defaultPrevented": false,
        "clientY": 50,
        "screenX": 100,
        "screenY": 100
    });
    child.on_mouse_down(&event);
    assert!(child.tracking);
}

#[test]
fn test_child_on_mouse_down_invalid_button() {
    let mut child = ZenWindowDragChild::new(10.0);
    let event = serde_json::json!({
        "button": 1,
        "buttons": 1,
        "detail": 1,
        "ctrlKey": false,
        "altKey": false,
        "shiftKey": false,
        "metaKey": false,
        "defaultPrevented": false,
        "clientY": 50,
        "screenX": 100,
        "screenY": 100
    });
    child.on_mouse_down(&event);
    assert!(!child.tracking);
}

#[test]
fn test_child_on_mouse_move_trigger_drag() {
    let mut child = ZenWindowDragChild::new(10.0);
    child.tracking = true;
    child.drag_threshold_px = 10;
    child.start_screen_x = 100;
    child.start_screen_y = 100;

    let event = serde_json::json!({
        "buttons": 1,
        "screenX": 120,
        "screenY": 120
    });
    child.on_mouse_move(&event);
    assert!(child.dragging);
}

#[test]
fn test_child_on_mouse_move_below_threshold() {
    let mut child = ZenWindowDragChild::new(10.0);
    child.tracking = true;
    child.drag_threshold_px = 100;
    child.start_screen_x = 100;
    child.start_screen_y = 100;

    let event = serde_json::json!({
        "buttons": 1,
        "screenX": 110,
        "screenY": 110
    });
    child.on_mouse_move(&event);
    assert!(!child.dragging);
}

#[test]
fn test_child_on_mouse_up_reset() {
    let mut child = ZenWindowDragChild::new(10.0);
    child.tracking = true;
    child.dragging = true;
    let event = serde_json::json!({
        "button": 0,
        "buttons": 1
    });
    child.on_mouse_up(&event);
    assert!(!child.tracking);
    assert!(!child.dragging);
}
