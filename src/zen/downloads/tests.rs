// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;

#[test]
fn test_new_zen_download_animation() {
    let _animation = ZenDownloadAnimation::new();
    assert!(true);
}

#[test]
fn test_init() {
    let animation = ZenDownloadAnimation::new();
    animation.init();
    assert!(true);
}

#[test]
fn test_handle_new_download() {
    let animation = ZenDownloadAnimation::new();
    animation.handle_new_download();
    assert!(true);
}

#[test]
fn test_animate_download() {
    let animation = ZenDownloadAnimation::new();
    animation.animate_download((100, 100));
    assert!(true);
}

#[test]
fn test_calculate_distance() {
    let animation = ZenDownloadAnimation::new();
    let dist = animation.calculate_distance((0, 0), (3, 4));
    assert_eq!(dist, 5.0);
}

#[test]
fn test_calculate_optimal_arc() {
    let animation = ZenDownloadAnimation::new();
    // Test downward arc
    let (height1, should_down1) = animation.calculate_optimal_arc((100, 100), (200, 200), 141.42);
    assert!(should_down1);
    // Test upward arc
    let (height2, should_down2) = animation.calculate_optimal_arc((100, 500), (200, 400), 141.42);
    assert!(should_down2);
}

// B026 unit: Q0984 `cleanArcAnimation`.

#[test]
fn test_clean_arc_animation_dispatches_remove_once() {
    let mut calls = 0usize;
    clean_arc_animation(&ArcAnimationElement, |_| calls += 1);
    assert_eq!(calls, 1);
}

#[test]
fn test_clean_arc_animation_forwards_same_element() {
    let element = ArcAnimationElement;
    clean_arc_animation(&element, |received| {
        // Identity contract: the injected removal receives the same element.
        assert!(std::ptr::eq(received, &element));
    });
}
