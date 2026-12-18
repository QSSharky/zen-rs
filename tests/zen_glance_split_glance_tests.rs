// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async splitGlance()` —
// `src/zen/glance/ZenGlanceManager.mjs:2017` (Q1294 — size 27 —
// ASYNC): the STRING TRUTHINESS guard (!currentGlanceID — null OR
// «» → 0 legs) + the handleZenFolderPinningForSplit B225
// delegation + the AWAIT fullyOpenGlance {forSplit: true} ORDERED
// seam (B224 pattern) + the splitTabs leg + the TWO in-port
// ternaries (the tab order + the index 0/1 + «vsep» VERBATIM) +
// the optional-chaining closest «.browserSidebarContainer» + the
// !reduceMotion guard + animateBrowserDrop — 0/3/4/5 legs.
// Citation: ZenGlanceManager.mjs:2017 — the queue row Q1294 (own
// line, exact, no range). Pins from probe b230_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::split_glance;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_split(
    order: &RefCell<Vec<String>>,
    glance_id: Option<&str>,
    is_right_sidebar: bool,
    reduce_motion: bool,
    linked_browser: Option<u64>,
    closest_result: Option<u64>,
) {
    split_glance(
        glance_id,
        11, // currentTab handle.
        22, // parentTab handle.
        is_right_sidebar,
        reduce_motion,
        linked_browser,
        |tab| {
            order
                .borrow_mut()
                .push(format!("handleZenFolderPinningForSplit:{tab}"))
        },
        |for_split| {
            order
                .borrow_mut()
                .push(format!("fullyOpenGlance:forSplit:{for_split}"))
        },
        |a, b, sep, idx| {
            order
                .borrow_mut()
                .push(format!("splitTabs:{a}:{b}:{sep}:{idx}"));
        },
        |browser, cls| {
            order.borrow_mut().push(format!("closest:{browser}:{cls}"));
            closest_result
        },
        |container| {
            order
                .borrow_mut()
                .push(format!("animateBrowserDrop:{container}"))
        },
    );
}

#[test]
fn unit_reference_guard() {
    // P3: the GUARD corner — glanceId null OR «» → 0 legs (the
    // STRING TRUTHINESS; the probe P3 noId/emptyId witnesses).
    let null_order = RefCell::new(Vec::new());
    run_split(&null_order, None, false, false, Some(33), Some(44));
    assert_eq!(null_order.borrow().len(), 0);
    let empty_order = RefCell::new(Vec::new());
    run_split(&empty_order, Some(""), false, false, Some(33), Some(44));
    assert_eq!(empty_order.borrow().len(), 0);
}

#[test]
fn order_exact_sequence_full() {
    // P3: the FULL path (isRightSidebar=false) — 5 legs in the
    // EXACT JS order (the probe P3 full witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), false, false, Some(33), Some(44));
    assert_eq!(
        *order.borrow(),
        vec![
            "handleZenFolderPinningForSplit:22",
            "fullyOpenGlance:forSplit:true",
            "splitTabs:22:11:vsep:1",
            "closest:33:.browserSidebarContainer",
            "animateBrowserDrop:44",
        ]
    );
}

#[test]
fn right_sidebar_ternary() {
    // P3: isRightSidebar=true → the tab order SWAPS (11:22) + the
    // index 0 (the probe P3 right witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), true, false, Some(33), Some(44));
    assert_eq!(order.borrow()[2], "splitTabs:11:22:vsep:0");
}

#[test]
fn left_sidebar_ternary() {
    // P3: isRightSidebar=false → the order (22:11) + the index 1
    // (the probe P3 full witness — the default branch).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), false, false, Some(33), Some(44));
    assert_eq!(order.borrow()[2], "splitTabs:22:11:vsep:1");
}

#[test]
fn reduce_motion_skips_drop() {
    // P3: reduceMotion=true → animateBrowserDrop SKIPPED (4 legs —
    // the probe P3 reduce witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), false, true, Some(33), Some(44));
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(!legs.iter().any(|l| l.starts_with("animateBrowserDrop")));
}

#[test]
fn optional_chaining_no_browser() {
    // P3: linkedBrowser=null → the closest leg SKIPPED (the
    // OPTIONAL CHAINING — 3 legs; the probe P3 noBrowser witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), false, false, None, Some(44));
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(!legs.iter().any(|l| l.starts_with("closest")));
    assert!(!legs.iter().any(|l| l.starts_with("animateBrowserDrop")));
}

#[test]
fn closest_null_skips_drop() {
    // P3: closest=null → the closest leg RUNS but animateBrowserDrop
    // SKIPPED (4 legs — the guard's second conjunct).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some("x"), false, false, Some(33), None);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(legs[3].starts_with("closest:33:"));
    assert!(!legs.iter().any(|l| l.starts_with("animateBrowserDrop")));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 5; the guard ALWAYS 0
    // (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_split(&full, Some("id"), i % 2 == 0, false, Some(i), Some(i + 1));
        assert_eq!(full.borrow().len(), 5, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_split(&guard, None, i % 2 == 0, false, Some(i), Some(i + 1));
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_split(
        &order,
        Some("max"),
        false,
        false,
        Some(u64::MAX),
        Some(u64::MAX),
    );
    let legs = order.borrow();
    assert_eq!(
        legs[3],
        format!("closest:{}:.browserSidebarContainer", u64::MAX)
    );
    assert_eq!(legs[4], format!("animateBrowserDrop:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_split(&zero, Some("z"), true, false, Some(0), Some(0));
    assert_eq!(zero.borrow().len(), 5);
}
