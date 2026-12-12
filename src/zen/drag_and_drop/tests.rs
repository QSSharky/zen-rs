// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::toolkit::components::ui_component::ZenUIComponent;
use crate::ZenDragAndDrop;
use std::sync::Arc;

struct MockUIComponent;
impl ZenUIComponent for MockUIComponent {
    fn get_markup(&self) -> String {
        String::new()
    }
}

#[test]
fn test_new_drag_and_drop() {
    let dnd = ZenDragAndDrop::new();
    assert_eq!(dnd.get_drag_image_opacity(), 1.0);
    assert!(!dnd.drop_landing_armed());
    assert!(dnd.drag_images().is_empty());
}

#[test]
fn test_on_drag_start() {
    let mut dnd = ZenDragAndDrop::new();
    dnd.on_drag_start(0.5);
    assert_eq!(dnd.get_drag_image_opacity(), 0.5);
}

#[test]
fn test_on_drag_end() {
    let mut dnd = ZenDragAndDrop::new();
    dnd.on_drag_start(0.5);
    dnd.on_drag_end();
    assert_eq!(dnd.get_drag_image_opacity(), 1.0);
    assert!(!dnd.drop_landing_armed());
    assert!(dnd.drag_images().is_empty());
}

#[test]
fn test_arm_drop_landing() {
    let mut dnd = ZenDragAndDrop::new();
    dnd.arm_drop_landing(true);
    assert!(dnd.drop_landing_armed());
    dnd.arm_drop_landing(false);
    assert!(!dnd.drop_landing_armed());
}

#[test]
fn test_add_drag_image() {
    let mut dnd = ZenDragAndDrop::new();
    let img = Arc::new(MockUIComponent);
    dnd.add_drag_image(img);
    assert_eq!(dnd.drag_images().len(), 1);
}

#[test]
fn test_add_drop_landing_rect() {
    let mut dnd = ZenDragAndDrop::new();
    dnd.add_drop_landing_rect(10, 20, 100, 200);
    assert_eq!(dnd.drop_landing_rects.len(), 1);
    assert_eq!(dnd.drop_landing_rects[0].x, 10);
    assert_eq!(dnd.drop_landing_rects[0].y, 20);
    assert_eq!(dnd.drop_landing_rects[0].width, 100);
    assert_eq!(dnd.drop_landing_rects[0].height, 200);
}

#[test]
fn test_take_drop_landing_rects() {
    let mut dnd = ZenDragAndDrop::new();
    dnd.add_drop_landing_rect(10, 20, 100, 200);
    let rects = dnd.take_drop_landing_rects();
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].x, 10);
    assert_eq!(dnd.drop_landing_rects.len(), 0);
}
