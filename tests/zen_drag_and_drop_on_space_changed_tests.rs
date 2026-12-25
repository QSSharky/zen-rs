// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onSpaceChanged` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:744` (Q1043 — the
// space-change hook of the drag-image refresh pair; the name is
// UNIQUE on the original side — the name-match confirms the row).
// The sibling `#_refreshDragImage` (Q1045, :789) is covered by
// zen_drag_and_drop_refresh_drag_image_tests.rs.
// Citations: ZenDragAndDrop.js:744 — the queue row Q1043 (own
// line, exact, no range). Pins from probe b209_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 9 ≤ 20 — the floor-7 test set (the GOAL §3 rule) +
// the order/handle witnesses O2/O3/O8.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::drag_and_drop::on_space_changed;

/// The leg rig: shared call log — (leg name, handle) pairs in fire
/// order (the P1 order/handle witness).
fn leg_rig() -> (Rc<RefCell<Vec<(String, u64)>>>, impl Fn(u64), impl Fn(u64)) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = Rc::clone(&log);
    let recolor = move |handle: u64| {
        l1.borrow_mut().push(("recolor".to_string(), handle));
    };
    let l2 = Rc::clone(&log);
    let refresh = move |handle: u64| {
        l2.borrow_mut().push(("refresh".to_string(), handle));
    };
    (log, recolor, refresh)
}

// P1.1: platform "macosx" -> BOTH legs fire.
#[test]
fn o1_macos_platform_fires_both_legs() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(111, 222, "macosx", recolor, refresh);
    assert_eq!(log.borrow().len(), 2);
}

// P1.1 order: recolor FIRST (:750), refresh SECOND (:751).
#[test]
fn o2_legs_fire_in_source_order() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(111, 222, "macosx", recolor, refresh);
    let names: Vec<String> = log.borrow().iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(names, ["recolor", "refresh"]);
}

// P1.2: handle passthrough — recolor gets space_changed, refresh
// gets dt (the :750/:751 argument shapes).
#[test]
fn o3_legs_receive_the_exact_handles() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(777, 888, "macosx", recolor, refresh);
    assert_eq!(log.borrow()[0], ("recolor".to_string(), 777));
    assert_eq!(log.borrow()[1], ("refresh".to_string(), 888));
}

// P1.3: non-mac platforms -> early return, NO legs (the strict
// compare — every variant differs from "macosx" VERBATIM).
#[test]
fn o4_non_mac_platforms_early_return() {
    for platform in ["win", "linux", "", "Mac", "macos", "macOSX", "MACOSX"] {
        let (log, recolor, refresh) = leg_rig();
        on_space_changed(1, 2, platform, recolor, refresh);
        assert!(
            log.borrow().is_empty(),
            "platform {platform:?} must early-return"
        );
    }
}

// P1.4: the trailing-space quirk (the kbs precedent probe P-T2):
// "macosx " reads NON-mac (the STRICT !== compare).
#[test]
fn o5_trailing_space_reads_non_mac() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(1, 2, "macosx ", recolor, refresh);
    assert!(log.borrow().is_empty());
}

// P1.5: the leading-space variant — same strict-compare domain.
#[test]
fn o6_leading_space_reads_non_mac() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(1, 2, " macosx", recolor, refresh);
    assert!(log.borrow().is_empty());
}

// P1.6: falsy handles (0) still fire the legs — the port carries
// u64 totality (no Option domain on the handles).
#[test]
fn o7_falsy_handles_still_fire_the_legs() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(0, 0, "macosx", recolor, refresh);
    assert_eq!(
        log.borrow().clone(),
        [("recolor".to_string(), 0), ("refresh".to_string(), 0)]
    );
}

// The FnOnce seam semantics: each leg fires EXACTLY once (no
// double-call — the :750/:751 single calls).
#[test]
fn o8_each_leg_fires_exactly_once() {
    let (log, recolor, refresh) = leg_rig();
    on_space_changed(1, 2, "macosx", recolor, refresh);
    let recolor_count = log.borrow().iter().filter(|(n, _)| n == "recolor").count();
    let refresh_count = log.borrow().iter().filter(|(n, _)| n == "refresh").count();
    assert_eq!(recolor_count, 1);
    assert_eq!(refresh_count, 1);
}
