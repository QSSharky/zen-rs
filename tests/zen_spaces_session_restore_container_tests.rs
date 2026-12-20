// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `session_restore_container` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (II1-II9; Node v24 host-language reimplementation; NOT
// original-code runs). The resolver picks the session-restore
// container: essential gate → element-or-active fallback → pinned
// ternary. The port is TOTAL (a null active element yields None —
// the JS would throw).
use rewritten_rust::zen::spaces::session_restore_container;
use rewritten_rust::zen::spaces::{SessionTabData, SpaceContainers};

fn tab_data(essential: bool, uc: Option<i64>, ws: Option<&str>, pinned: bool) -> SessionTabData {
    SessionTabData {
        zen_essential: essential,
        user_context_id: uc,
        zen_workspace: ws.map(|s| s.to_string()),
        pinned,
    }
}

fn containers(pinned: Option<u64>, tabs: Option<u64>) -> SpaceContainers {
    SpaceContainers {
        pinned_tabs_container: pinned,
        tabs_container: tabs,
    }
}

#[test]
fn unit_essential_gate_first() {
    // II1: zenEssential truthy → the essentials seam with the
    // userContextId; the element path is NEVER touched (II1c).
    let mut ess_calls = 0;
    let mut el_calls = 0;
    let r = session_restore_container(
        &tab_data(true, Some(3), Some("ws1"), false),
        |uc| {
            ess_calls += 1;
            assert_eq!(uc, Some(3));
            Some(100)
        },
        |_ws| {
            el_calls += 1;
            None
        },
        || None,
    );
    assert_eq!(r, Some(100));
    assert_eq!(ess_calls, 1);
    assert_eq!(el_calls, 0);
}

#[test]
fn unit_essentials_user_context_passthrough() {
    // II1b/II8: the userContextId passes AS-IS (the undefined leg
    // reaches the delegate — the parseInt-||-0 is host-side).
    let uc = std::cell::RefCell::new(Option::<i64>::None);
    session_restore_container(
        &tab_data(true, None, None, false),
        |u| {
            *uc.borrow_mut() = u;
            Some(1)
        },
        |_ws| None,
        || None,
    );
    assert_eq!(*uc.borrow(), None);
}

#[test]
fn unit_element_pinned_false_tabs_container() {
    // II2: element with a tabsContainer, pinned false → tabsContainer.
    let r = session_restore_container(
        &tab_data(false, None, Some("ws1"), false),
        |_| None,
        |_ws| Some(containers(Some(11), Some(22))),
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, Some(22));
}

#[test]
fn unit_element_pinned_true_pinned_container() {
    // II3: the same element, pinned true → pinnedTabsContainer.
    let r = session_restore_container(
        &tab_data(false, None, Some("ws1"), true),
        |_| None,
        |_ws| Some(containers(Some(11), Some(22))),
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, Some(11));
}

#[test]
fn unit_element_missing_fallback_active() {
    // II4: the element MISSING → the activeWorkspaceElement fallback;
    // the active element's tabsContainer is returned.
    let r = session_restore_container(
        &tab_data(false, None, Some("gone"), false),
        |_| None,
        |_ws| None,
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, Some(44));
}

#[test]
fn unit_tabs_container_falsy_fallback_active() {
    // II5: the element present but the tabsContainer FALSY → the same
    // fallback (the !spaceElement?.tabsContainer gate).
    let r = session_restore_container(
        &tab_data(false, None, Some("ws1"), false),
        |_| None,
        |_ws| Some(containers(Some(11), None)),
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, Some(44));
}

#[test]
fn edge_pinned_container_falsy_no_recheck() {
    // II6 (QUIRK): the fallback condition checks ONLY tabsContainer —
    // a truthy tabsContainer + pinned with a FALSY pinnedTabsContainer
    // passes None through with NO re-check and NO fallback.
    let r = session_restore_container(
        &tab_data(false, None, Some("ws1"), true),
        |_| None,
        |_ws| Some(containers(None, Some(22))),
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, None);
}

#[test]
fn edge_null_active_element_total_none() {
    // II9 (QUIRK): a NULL active fallback element THROWS in the JS
    // (TypeError) — the port is TOTAL: None, no panic.
    let r = session_restore_container(
        &tab_data(false, None, Some("gone"), false),
        |_| None,
        |_ws| None,
        || None,
    );
    assert_eq!(r, None);
}

#[test]
fn unit_undefined_workspace_passthrough() {
    // II8b: the undefined zenWorkspace passes through to the element
    // seam as None (the host resolves the lookup).
    let ws = std::cell::RefCell::new(Option::<String>::None);
    session_restore_container(
        &tab_data(false, None, None, false),
        |_| None,
        |w| {
            *ws.borrow_mut() = w.map(|s| s.to_string());
            Some(containers(Some(1), Some(2)))
        },
        || None,
    );
    assert!(ws.borrow().is_none()); // the undefined leg reached the seam
}

#[test]
fn behavioral_fallback_pinned_uses_active_pinned_container() {
    // II7: the fallback element + pinned → the ACTIVE pinnedTabsContainer.
    let r = session_restore_container(
        &tab_data(false, None, Some("gone"), true),
        |_| None,
        |_ws| None,
        || Some(containers(Some(33), Some(44))),
    );
    assert_eq!(r, Some(33));
}
