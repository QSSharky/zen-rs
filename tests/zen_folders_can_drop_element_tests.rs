// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `canDropElement(element, targetElement)`
// — `src/zen/folders/ZenFolders.mjs:737` (Q1144): the drop
// guard `!(isZenFolder && level >= max)` with the NaN QUIRK
// (the absent target level makes the comparison FALSE — the
// guard returns TRUE REGARDLESS). Family import:
// cancel_popup_timer (Q1131 — the sibling conditional-guard
// port; the B128 family-pair scheme). Pins from probe
// b141_probe.js P4/P5/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:737 — the queue row Q1144 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{can_drop_element, cancel_popup_timer};

/// The harness element/target model: (is_zen_folder, level).
fn run(
    element: Option<(u64, bool)>,
    target: Option<(u64, Option<i32>)>,
    max_subfolders: i32,
) -> bool {
    can_drop_element(
        element.map(|(h, _)| h),
        target.map(|(h, _)| h),
        move |e| element.filter(|(eh, _)| *eh == e).map(|(_, z)| z),
        move |t| target.filter(|(th, _)| *th == t).and_then(|(_, l)| l),
        max_subfolders,
    )
}

/// Independent reference (ZenFolders.mjs:738-740) — the
/// explicit NaN formulation: the absent level is NaN and
/// NaN >= max is ALWAYS false; the truthiness of isZenFolder
/// is the Some(true) compare.
fn reference(is_zen_folder: Option<bool>, target_level: Option<i32>, max_subfolders: i32) -> bool {
    let is_zen = is_zen_folder == Some(true);
    let level_ge_max = match target_level {
        Some(l) => l + 1 >= max_subfolders,
        None => false, // the NaN comparison — always false
    };
    !(is_zen && level_ge_max)
}

#[test]
fn unit_folder_deep_blocked() {
    // P4a: folder + level 9+1=10 >= 5 -> FALSE (blocked).
    assert!(!run(Some((1, true)), Some((2, Some(9))), 5));
}

#[test]
fn unit_folder_shallow_allowed() {
    // P4b: folder + 0+1=1 < 5 -> TRUE.
    assert!(run(Some((1, true)), Some((2, Some(0))), 5));
}

#[test]
fn unit_plain_element_allowed() {
    // P4c: the non-folder element -> TRUE regardless of level.
    assert!(run(Some((1, false)), Some((2, Some(9))), 5));
}

#[test]
fn unit_absent_element_allowed() {
    // P4d: the element undefined -> isZenFolder undefined ->
    // TRUE.
    assert!(run(None, Some((2, Some(9))), 5));
}

#[test]
fn unit_absent_target_nan_quirk() {
    // P4e QUIRK: the targetElement absent -> the level is NaN
    // -> the comparison FALSE -> TRUE REGARDLESS of the element
    // (folder OR plain).
    assert!(run(Some((1, true)), None, 5));
    assert!(run(Some((1, false)), None, 5));
    assert!(run(None, None, 5));
}

#[test]
fn unit_boundary_inclusive() {
    // P4f: the boundary level+1 == max BLOCKS (>= is
    // inclusive); one below passes.
    assert!(!run(Some((1, true)), Some((2, Some(4))), 5)); // 4+1=5 >= 5
    assert!(run(Some((1, true)), Some((2, Some(3))), 5)); // 3+1=4 < 5
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The full matrix against the independent NaN reference.
    for is_zen in [Some(true), Some(false), None] {
        for level in [Some(0_i32), Some(4), Some(9), None] {
            for max_sub in [1_i32, 5, 100] {
                let element = is_zen.map(|z| (1_u64, z));
                let target = Some((2_u64, level));
                assert_eq!(
                    run(element, target, max_sub),
                    reference(is_zen, level, max_sub),
                    "zen={is_zen:?} level={level:?} max={max_sub}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical result each time.
    for i in 0..1000 {
        assert!(!run(Some((1, true)), Some((2, Some(9))), 5), "i={i}");
        assert!(run(Some((1, true)), None, 5), "i={i}");
    }
}

#[test]
fn security_handles_opaque_max_is_param() {
    // P6b/P6c: the handles are OPAQUE (u64::MAX travels
    // verbatim into the seams); the max is a PARAM (the host
    // pref — the port owns no constant).
    assert!(!run(Some((u64::MAX, true)), Some((u64::MAX, Some(0))), 1));
    // max = 0: level+1 >= 0 is ALWAYS true (for present levels)
    // — the folder blocks at ANY depth.
    assert!(!run(Some((1, true)), Some((2, Some(0))), 0));
}

#[test]
fn family_link_sibling_guard_shape() {
    // P7 (family): the sibling cancel_popup_timer is the
    // SAME guard-structure shape (conditional effects); the
    // DIFFERENCE: this port RETURNS a computed boolean (the
    // NaN quirk), the sibling performs seam effects. Both ports
    // coexist.
    assert!(run(Some((1, true)), Some((2, Some(0))), 5));
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_c = Rc::clone(&log);
    cancel_popup_timer(
        None,
        Some(60),
        move |_| {},
        move |_| {},
        move |p, arg| {
            log_c.borrow_mut().push(format!("hidePopup:{p}:{arg}"));
        },
    );
    assert_eq!(log.borrow().clone(), vec!["hidePopup:60:true"]);
}
