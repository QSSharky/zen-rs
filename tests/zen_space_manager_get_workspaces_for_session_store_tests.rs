// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getWorkspacesForSessionStore()` —
// `src/zen/spaces/ZenSpaceManager.mjs:834` (Q2682): the
// session-store serialization with the element augmentation. Pins
// from probe b123_probe.js P5 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{get_workspaces_for_session_store, SessionStoreSpace, Workspace};

fn spaces() -> Vec<Workspace> {
    vec![
        Workspace {
            uuid: "ws-1".into(),
            container_tab_id: 1,
        },
        Workspace {
            uuid: "ws-2".into(),
            container_tab_id: 2,
        },
    ]
}

// The element seam: only ws-1 has an element (collapsed pins true).
fn element_flag(uuid: &str) -> Option<bool> {
    if uuid == "ws-1" {
        Some(true)
    } else {
        None
    }
}

#[test]
fn unit_augmentation_present() {
    // P5a: the element exists — the flag augments the row.
    let rows = get_workspaces_for_session_store(spaces, element_flag);
    assert_eq!(rows[0].has_collapsed_pinned_tabs, Some(true));
}

#[test]
fn unit_no_element_absent() {
    // P5b: no element — the property stays ABSENT (None; the JS
    // `if (element)` leg never assigns).
    let rows = get_workspaces_for_session_store(spaces, element_flag);
    assert_eq!(rows[1].has_collapsed_pinned_tabs, None);
}

#[test]
fn unit_spread_copy_fields() {
    // P5c: the spread copy carries the workspace fields verbatim.
    let rows = get_workspaces_for_session_store(spaces, element_flag);
    assert_eq!(rows[0].uuid, "ws-1");
    assert_eq!(rows[0].container_tab_id, 1);
    assert_eq!(rows[1].uuid, "ws-2");
    assert_eq!(rows[1].container_tab_id, 2);
}

#[test]
fn unit_order_preserved() {
    // P5d: the iteration ORDER survives (push-per-space).
    let rows = get_workspaces_for_session_store(spaces, element_flag);
    let uuids: Vec<&str> = rows.iter().map(|r| r.uuid.as_str()).collect();
    assert_eq!(uuids, vec!["ws-1", "ws-2"]);
}

#[test]
fn unit_empty_spaces() {
    // P5e: an empty cache — [].
    let rows = get_workspaces_for_session_store(Vec::<Workspace>::new, element_flag);
    assert!(rows.is_empty());
}

#[test]
fn unit_false_flag_distinct_from_absent() {
    // The augmentation leg distinguishes false from absent: an
    // element with hasCollapsedPinnedTabs=false yields Some(false)
    // (the property IS assigned), not None.
    let rows = get_workspaces_for_session_store(spaces, |_| Some(false));
    assert_eq!(rows[0].has_collapsed_pinned_tabs, Some(false));
    assert_eq!(rows[1].has_collapsed_pinned_tabs, Some(false));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:835-845): explicit
    // loop with a position-indexed flag lookup.
    let list = spaces();
    let rows = get_workspaces_for_session_store(
        || list.clone(),
        |uuid| {
            // The element exists only for the FIRST space (pos 0 →
            // Some(true); any other position → no element → None).
            list.iter()
                .position(|w| w.uuid == uuid)
                .filter(|pos| *pos == 0)
                .map(|_| true)
        },
    );
    let reference: Vec<SessionStoreSpace> = list
        .iter()
        .enumerate()
        .map(|(pos, w)| SessionStoreSpace {
            uuid: w.uuid.clone(),
            container_tab_id: w.container_tab_id,
            has_collapsed_pinned_tabs: if pos == 0 { Some(true) } else { None },
        })
        .collect();
    assert_eq!(rows, reference);
}

#[test]
fn family_uuid_feeds_element_seam() {
    // P6b: the element lookup consumes the space uuid (the
    // workspaceElement Q2647 shape) — the value witness: the seam
    // receives EXACTLY each space's uuid, in order.
    let seen = std::cell::RefCell::new(Vec::new());
    let _ = get_workspaces_for_session_store(spaces, |uuid| {
        seen.borrow_mut().push(uuid.to_string());
        None
    });
    assert_eq!(*seen.borrow(), vec!["ws-1".to_string(), "ws-2".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical serialization (the loader
    // is called fresh each time; no state accumulates).
    for _ in 0..1000 {
        let rows = get_workspaces_for_session_store(spaces, element_flag);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].has_collapsed_pinned_tabs, Some(true));
        assert_eq!(rows[1].has_collapsed_pinned_tabs, None);
    }
}

#[test]
fn security_no_surface() {
    // The domain is the workspace list + seam: hostile uuids are
    // inert data (copied into the rows, never interpreted); the
    // serialization is total.
    let hostile = vec![Workspace {
        uuid: "<script>alert(1)</script>; rm -rf /".into(),
        container_tab_id: usize::MAX,
    }];
    let rows = get_workspaces_for_session_store(|| hostile, |_| None);
    assert_eq!(rows[0].uuid, "<script>alert(1)</script>; rm -rf /");
    assert_eq!(rows[0].container_tab_id, usize::MAX);
}
