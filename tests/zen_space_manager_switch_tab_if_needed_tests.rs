// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO spaces: per-branch tests for the clean-room `switchTabIfNeeded`
// port (queue Q2787, original `ZenSpaceManager.mjs:3608-3680`). The port
// replaced the println mock that previously backed this DONE row (user
// decision 2026-12-16).

use rewritten_rust::zen::spaces::{
    switch_tab_if_needed, SwitchTab, SwitchTabDocumentGlobal, SwitchTabInput, Workspace,
};

fn tab() -> SwitchTab {
    SwitchTab {
        closing: false,
        document_global: Some(SwitchTabDocumentGlobal { closed: false }),
        linked_browser: true,
        zen_workspace_id: Some("w1".into()),
        zen_essential: false,
        parent_container: Some("1".into()),
    }
}

fn base_input() -> SwitchTabInput {
    SwitchTabInput {
        tab: Some(tab()),
        window_closed: false,
        active_workspace: Some("w2".into()),
        container_specific_essentials: false,
        workspace_change_in_progress: false,
        workspace_cache: vec![
            Workspace {
                uuid: "w1".into(),
                container_tab_id: 1,
            },
            Workspace {
                uuid: "w2".into(),
                container_tab_id: 2,
            },
        ],
        change_workspace_rejects: false,
    }
}

fn cache_with_w5() -> Vec<Workspace> {
    let mut cache = base_input().workspace_cache;
    cache.push(Workspace {
        uuid: "w5".into(),
        container_tab_id: 5,
    });
    cache
}

#[test]
fn branch_null_tab_warns_and_selects_nothing() {
    let mut input = base_input();
    input.tab = None;
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_null_tab);
    assert!(!result.selected_tab);
    assert!(!result.change_workspace_called);
    assert!(!result.errored_caught);
    assert!(!result.workspace_change_in_progress_final);
}

#[test]
fn branch_window_closed_reuses_null_tab_warning() {
    // Faithful quirk: the original warns the null-tab message for
    // `window.closed` as well.
    let mut input = base_input();
    input.window_closed = true;
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_null_tab);
    assert!(!result.warned_invalid_tab);
    assert!(!result.selected_tab);
}

#[test]
fn branch_closing_tab_warns_invalid() {
    let mut input = base_input();
    input.tab.as_mut().unwrap().closing = true;
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_invalid_tab);
    assert!(!result.warned_null_tab);
    assert!(!result.selected_tab);
}

#[test]
fn branch_missing_document_global_warns_invalid() {
    let mut input = base_input();
    input.tab.as_mut().unwrap().document_global = None;
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_invalid_tab);
    assert!(!result.selected_tab);
}

#[test]
fn branch_closed_document_global_warns_invalid() {
    let mut input = base_input();
    input.tab.as_mut().unwrap().document_global = Some(SwitchTabDocumentGlobal { closed: true });
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_invalid_tab);
    assert!(!result.selected_tab);
}

#[test]
fn branch_missing_linked_browser_warns_invalid() {
    let mut input = base_input();
    input.tab.as_mut().unwrap().linked_browser = false;
    let result = switch_tab_if_needed(&input);
    assert!(result.warned_invalid_tab);
    assert!(!result.selected_tab);
}

#[test]
fn branch_condition_a_switches_by_workspace_id() {
    // Default: id w1 != active w2, not essential → condition A → uuid lookup.
    let result = switch_tab_if_needed(&base_input());
    assert!(result.change_workspace_called);
    assert_eq!(result.workspace_to_switch.as_deref(), Some("w1"));
    assert_eq!(result.last_selected_recorded.as_deref(), Some("w1"));
    assert!(result.selected_tab);
    assert!(!result.workspace_change_in_progress_final);
    assert!(!result.warned_null_tab);
    assert!(!result.warned_invalid_tab);
    assert!(!result.deferred_workspace_change);
    assert!(!result.errored_no_workspace);
    assert!(!result.errored_caught);
}

#[test]
fn branch_no_switch_needed_selects_tab() {
    // id == active, container matches, !containerSpecificEssentials →
    // both conditions false → plain select.
    let mut input = base_input();
    input.active_workspace = Some("w1".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.selected_tab);
    assert!(!result.change_workspace_called);
    assert!(result.workspace_to_switch.is_none());
}

#[test]
fn branch_condition_b_container_mismatch_switches() {
    // id == active (A false) but container 7 != current 2 with
    // containerSpecificEssentials (B true) → uuid lookup of the same id.
    let mut input = base_input();
    input.active_workspace = Some("w1".into());
    input.container_specific_essentials = true;
    input.tab.as_mut().unwrap().parent_container = Some("7".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.change_workspace_called);
    assert_eq!(result.workspace_to_switch.as_deref(), Some("w1"));
    assert!(result.selected_tab);
}

#[test]
fn branch_mutex_in_progress_defers() {
    let mut input = base_input();
    input.workspace_change_in_progress = true;
    let result = switch_tab_if_needed(&input);
    assert!(result.deferred_workspace_change);
    assert!(!result.selected_tab);
    assert!(!result.change_workspace_called);
    // The mutex flag itself is untouched on the defer path.
    assert!(result.workspace_change_in_progress_final);
}

#[test]
fn branch_essential_matches_container_in_cache() {
    // Essential + container mismatch (2 != 5) + containerSpecific →
    // container lookup finds w5.
    let mut input = base_input();
    input.container_specific_essentials = true;
    input.workspace_cache = cache_with_w5();
    input.tab.as_mut().unwrap().zen_essential = true;
    input.tab.as_mut().unwrap().parent_container = Some("5".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.change_workspace_called);
    assert_eq!(result.workspace_to_switch.as_deref(), Some("w5"));
    assert!(result.selected_tab);
}

#[test]
fn branch_essential_unparseable_container_errors_with_fallback() {
    // parseInt("abc") / parseInt(null) → NaN: the container find never
    // matches → error + fallback select (both arms of the same branch).
    for parent in [Some("abc".to_string()), None] {
        let mut input = base_input();
        input.container_specific_essentials = true;
        input.workspace_cache = cache_with_w5();
        input.tab.as_mut().unwrap().zen_essential = true;
        input.tab.as_mut().unwrap().parent_container = parent;
        let result = switch_tab_if_needed(&input);
        assert!(result.errored_no_workspace);
        assert!(result.selected_tab);
        assert!(!result.change_workspace_called);
        assert!(result.workspace_to_switch.is_none());
    }
}

#[test]
fn branch_id_not_in_cache_errors_with_fallback() {
    let mut input = base_input();
    input.tab.as_mut().unwrap().zen_workspace_id = Some("wX".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.errored_no_workspace);
    assert!(result.selected_tab);
    assert!(!result.change_workspace_called);
}

#[test]
fn branch_null_workspace_id_never_matches_uuid() {
    // JS `uuid === null` is false for String uuids → no workspace.
    let mut input = base_input();
    input.tab.as_mut().unwrap().zen_workspace_id = None;
    let result = switch_tab_if_needed(&input);
    assert!(result.errored_no_workspace);
    assert!(result.selected_tab);
    assert!(!result.change_workspace_called);
}

#[test]
fn branch_undefined_current_workspace_caught() {
    // A false (id == active) → B evaluates `undefined.containerTabId` →
    // TypeError → outer catch; nothing selected.
    let mut input = base_input();
    input.active_workspace = Some("w1".into());
    input.workspace_cache = Vec::new();
    input.container_specific_essentials = true;
    let result = switch_tab_if_needed(&input);
    assert!(result.errored_caught);
    assert!(!result.selected_tab);
    assert!(!result.change_workspace_called);
    assert!(!result.errored_no_workspace);
}

#[test]
fn branch_change_rejection_caught_after_record() {
    // The rejection skips the final select; the `finally` reset and the
    // lastSelected record already happened.
    let mut input = base_input();
    input.change_workspace_rejects = true;
    let result = switch_tab_if_needed(&input);
    assert!(result.change_workspace_called);
    assert_eq!(result.last_selected_recorded.as_deref(), Some("w1"));
    assert!(!result.workspace_change_in_progress_final);
    assert!(result.errored_caught);
    assert!(!result.selected_tab);
}

#[test]
fn branch_parse_int_truncates_trailing_garbage() {
    // parseInt("5xyz") = 5 → container find hits w5.
    let mut input = base_input();
    input.container_specific_essentials = true;
    input.workspace_cache = cache_with_w5();
    input.tab.as_mut().unwrap().zen_essential = true;
    input.tab.as_mut().unwrap().parent_container = Some("5xyz".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.change_workspace_called);
    assert_eq!(result.workspace_to_switch.as_deref(), Some("w5"));
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Command-like strings are inert data: unmatched uuid → error path,
    // unparsable container → NaN path; no panic, no command.
    let mut input = base_input();
    input.tab.as_mut().unwrap().zen_workspace_id = Some("<script>alert(1)</script>".into());
    let result = switch_tab_if_needed(&input);
    assert!(result.errored_no_workspace);
    assert!(result.selected_tab);

    let mut other = base_input();
    other.container_specific_essentials = true;
    other.tab.as_mut().unwrap().zen_essential = true;
    other.tab.as_mut().unwrap().parent_container = Some("; rm -rf /".into());
    let result = switch_tab_if_needed(&other);
    assert!(result.errored_no_workspace);
    assert!(!result.change_workspace_called);
}
