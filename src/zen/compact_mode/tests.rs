// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::lib::ZenCompactMode;

#[test]
fn test_new_compact_mode() {
    let cm = ZenCompactMode::new();
    assert_eq!(cm.sidebar, None);
    assert_eq!(cm.hoverable_elements.len(), 0);
    assert_eq!(cm.ignore_next_hover, false);
    assert_eq!(cm.next_time_will_be_active, false);
    assert_eq!(cm.can_show_background_tab_toast, true);
    assert_eq!(cm.preference, true);
}

#[test]
fn test_position_in_bounds() {
    let cm = ZenCompactMode::new();
    assert!(cm.position_in_bounds("x", "elem", 10, 10, 0));
}

#[test]
fn test_is_sidebar_potentially_open() {
    let cm = ZenCompactMode::new();
    assert!(!cm.is_sidebar_potentially_open());
}

#[test]
fn test_on_tab_open() {
    let mut cm = ZenCompactMode::new();
    cm.on_tab_open("tab1", true, "route_found");
}

#[test]
fn test_track_mouse_outside_window() {
    let mut cm = ZenCompactMode::new();
    assert!(cm.track_mouse_outside_window("left", "target"));
}

#[test]
fn test_stop_tracking_mouse_outside_window() {
    let mut cm = ZenCompactMode::new();
    cm.stop_tracking_mouse_outside_window();
}

#[test]
fn test_collapse_tracked_element() {
    let mut cm = ZenCompactMode::new();
    cm.collapse_tracked_element();
}

#[test]
fn test_on_outside_mouse_tracker_exit() {
    let mut cm = ZenCompactMode::new();
    cm.on_outside_mouse_tracker_exit("window");
}

#[test]
fn test_clear_all_hover_states() {
    let mut cm = ZenCompactMode::new();
    cm.clear_all_hover_states();
}

#[test]
fn test_set_element_expand_attribute() {
    let cm = ZenCompactMode::new();
    cm.set_element_expand_attribute("target", true);
}

#[test]
fn test_clear_flash_timeout() {
    let cm = ZenCompactMode::new();
    cm.clear_flash_timeout("id");
}
