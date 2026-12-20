// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `unpinned_tabs_in_workspace` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (V1-V9; Node v24 host-language reimplementation; NOT
// original-code runs). The source selection: the element present →
// tabsInContainers([pinned, tabs]) (the array ORDER: pinned FIRST);
// element null → allStoredTabs; the filter: strict === on the
// zen-workspace-id attribute + visible + !pinned.
use rewritten_rust::zen::spaces::unpinned_tabs_in_workspace;
use rewritten_rust::zen::spaces::{SpaceContainers, WorkspaceTabFacts};
use std::cell::RefCell;

fn tab(id: u64, ws_id: Option<&str>, visible: bool, pinned: bool) -> WorkspaceTabFacts {
    WorkspaceTabFacts {
        id,
        zen_workspace_id: ws_id.map(|s| s.to_string()),
        visible,
        pinned,
    }
}

#[test]
fn unit_element_branch_array_order_pinned_first() {
    // V1: the element present → the Q2780 seam receives
    // [pinnedTabsContainer, tabsContainer] — PINNED FIRST (V1a/b).
    let received = RefCell::new(Vec::<Option<u64>>::new());
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| {
            Some(SpaceContainers {
                pinned_tabs_container: Some(11),
                tabs_container: Some(22),
            })
        },
        |containers| {
            *received.borrow_mut() = containers.to_vec();
            Vec::new()
        },
        Vec::new,
    );
    assert_eq!(r, Vec::<u64>::new());
    assert_eq!(*received.borrow(), vec![Some(11), Some(22)]);
}

#[test]
fn unit_element_null_uses_all_stored_tabs() {
    // V2: the element null → the allStoredTabs leg; the Q2780 seam is
    // NOT called (V2b).
    let mut tic_calls = 0;
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| {
            tic_calls += 1;
            Vec::new()
        },
        || vec![tab(1, Some("ws1"), true, false)],
    );
    assert_eq!(r, vec![1]);
    assert_eq!(tic_calls, 0);
}

#[test]
fn unit_strict_filter_other_workspace_excluded() {
    // V3: the strict === on the attribute — only the matching
    // workspace's tabs survive (order preserved).
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || {
            vec![
                tab(1, Some("ws1"), true, false),
                tab(2, Some("ws2"), true, false),
                tab(3, Some("ws1"), true, false),
            ]
        },
    );
    assert_eq!(r, vec![1, 3]);
}

#[test]
fn unit_invisible_tab_excluded() {
    // V4: visible must be TRUE — an invisible tab never survives.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || {
            vec![
                tab(1, Some("ws1"), false, false),
                tab(2, Some("ws1"), true, false),
            ]
        },
    );
    assert_eq!(r, vec![2]);
}

#[test]
fn unit_pinned_tab_excluded() {
    // V5: !pinned — a pinned tab never survives.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || {
            vec![
                tab(1, Some("ws1"), true, true),
                tab(2, Some("ws1"), true, false),
            ]
        },
    );
    assert_eq!(r, vec![2]);
}

#[test]
fn edge_null_attribute_never_matches() {
    // V6: the MISSING attribute (None) — null === "ws1" is FALSE in the
    // JS; the Option model never matches.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || vec![tab(1, None, true, false), tab(2, Some("ws1"), true, false)],
    );
    assert_eq!(r, vec![2]);
}

#[test]
fn edge_no_matches_empty_vec() {
    // V7: no qualifying tab → the empty Vec.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || vec![tab(1, Some("wsX"), true, false)],
    );
    assert!(r.is_empty());
}

#[test]
fn unit_filter_applies_to_element_branch_too() {
    // V8: the filter is the SAME predicate on the Q2780 branch result.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| {
            Some(SpaceContainers {
                pinned_tabs_container: Some(1),
                tabs_container: Some(2),
            })
        },
        |_containers| {
            vec![
                tab(1, Some("ws1"), true, false),
                tab(2, Some("ws1"), true, true),
                tab(3, Some("ws1"), true, false),
            ]
        },
        Vec::new,
    );
    assert_eq!(r, vec![1, 3]);
}

#[test]
fn edge_empty_workspace_id_matches_empty_attribute() {
    // V9 (QUIRK): the strict-equality "" edge — workspaceID "" matches
    // a tab whose attribute value is "" (no special-casing).
    let r = unpinned_tabs_in_workspace(
        "",
        |_id| None,
        |_containers| Vec::new(),
        || {
            vec![
                tab(1, Some(""), true, false),
                tab(2, Some("ws1"), true, false),
            ]
        },
    );
    assert_eq!(r, vec![1]);
}

#[test]
fn behavioral_result_is_tab_identities() {
    // The result is the tab IDENTITIES (Vec<u64>) — the B387 data-first
    // convention; the facts do not leak into the result.
    let r = unpinned_tabs_in_workspace(
        "ws1",
        |_id| None,
        |_containers| Vec::new(),
        || {
            vec![
                tab(100, Some("ws1"), true, false),
                tab(200, Some("ws1"), true, false),
            ]
        },
    );
    assert_eq!(r, vec![100, 200]);
}
