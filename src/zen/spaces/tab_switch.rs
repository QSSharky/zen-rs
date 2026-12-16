// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `switchTabIfNeeded(tab)` (queue Q2787, original
//! `src/zen/spaces/ZenSpaceManager.mjs:3608-3680`). P4 spaces decision
//! 2026-12-16: the DONE row was backed by a `println!` mock in `mod.rs`
//! (hardcoded `is_valid = true`, dead else-arm); the mock is replaced by
//! this pure data port. Pure data in/out: no DOM, no `gBrowser`, no async
//! (the JS `await` becomes a modeled rejection flag), no console.
//!
//! Modeled JS helpers (observed in the original):
//! - `getActiveWorkspaceFromCache()` = `getWorkspaceFromId(this.activeWorkspace)`;
//! - `getWorkspaceFromId(id)` = `try { getWorkspaces().find(w => w.uuid === id) } catch { return null }`;
//! - `getWorkspaces()` = `[...this._workspaceCache]` — a spread copy that
//!   never throws, so the JS `catch -> null` arm is defensive dead code
//!   (recorded, not modeled).

use super::Workspace;

/// Modeled `tab` argument of `switchTabIfNeeded`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTab {
    /// `tab.closing`
    pub closing: bool,
    /// `tab.documentGlobal` (None = absent); inner bool is `.closed`
    pub document_global: Option<SwitchTabDocumentGlobal>,
    /// `tab.linkedBrowser`
    pub linked_browser: bool,
    /// `tab.getAttribute("zen-workspace-id")` (None = attribute absent → JS null)
    pub zen_workspace_id: Option<String>,
    /// `tab.hasAttribute("zen-essential")`
    pub zen_essential: bool,
    /// `tab.parentNode.getAttribute("container")` (None = attribute absent → JS
    /// null); parsed with JS `parseInt` semantics inside `switch_tab_if_needed`.
    pub parent_container: Option<String>,
}

/// Modeled `tab.documentGlobal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTabDocumentGlobal {
    /// `documentGlobal.closed`
    pub closed: bool,
}

/// Modeled inputs of one `switchTabIfNeeded` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTabInput {
    /// `tab` (None = falsy → first guard warns)
    pub tab: Option<SwitchTab>,
    /// `window.closed`
    pub window_closed: bool,
    /// `this.activeWorkspace`
    pub active_workspace: Option<String>,
    /// `this.containerSpecificEssentials`
    pub container_specific_essentials: bool,
    /// `this._workspaceChangeInProgress` (mutex-like guard)
    pub workspace_change_in_progress: bool,
    /// `this._workspaceCache` — source of both `getWorkspaceFromId` and
    /// `getActiveWorkspaceFromCache` (the `getWorkspaces()` spread copy is
    /// observationally identical for `find`).
    pub workspace_cache: Vec<Workspace>,
    /// `await this.changeWorkspace(...)` rejection flag: true = the promise
    /// rejects and the rejection lands in the outer `catch`; false = resolves.
    pub change_workspace_rejects: bool,
}

/// Modeled outcome of one `switchTabIfNeeded` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTabResult {
    /// `console.warn("switchTabIfNeeded called with null tab")` — also the
    /// message for `window.closed` (the original reuses it; faithful quirk).
    pub warned_null_tab: bool,
    /// `console.warn("Tab is no longer valid, cannot select it")`
    pub warned_invalid_tab: bool,
    /// `console.warn("Workspace change already in progress, deferring tab switch")`
    pub deferred_workspace_change: bool,
    /// `console.error("No workspace found for tab, cannot switch")`
    pub errored_no_workspace: bool,
    /// `console.error("Error in switchTabIfNeeded:", e)` — the TypeError from
    /// reading `containerTabId` on `undefined` (condition B), or a rejecting
    /// `changeWorkspace`.
    pub errored_caught: bool,
    /// uuid handed to `changeWorkspace` (None = not called)
    pub workspace_to_switch: Option<String>,
    /// `changeWorkspace` was awaited (true even when it rejects)
    pub change_workspace_called: bool,
    /// `this._workspaceChangeInProgress` after the `finally` (false once a
    /// change was attempted; otherwise the unchanged input value)
    pub workspace_change_in_progress_final: bool,
    /// `gBrowser.selectedTab = tab` executed (the `!workspaceToSwitch` path
    /// also selects, as a fallback)
    pub selected_tab: bool,
    /// uuid recorded in `lastSelectedWorkspaceTabs[uuid] = getTabOrGlanceParent(tab)`
    /// before the await; only the key is modeled (the value is a DOM node)
    pub last_selected_recorded: Option<String>,
}

/// Clean-room `switchTabIfNeeded(tab)`. Original `ZenSpaceManager.mjs:3608-3680`:
/// null-tab/`window.closed` guard, tab-validity guard, workspace-switch condition
/// (attribute mismatch or container mismatch with `containerSpecificEssentials`),
/// change-in-progress mutex, essential→container / otherwise→uuid workspace
/// lookup, no-workspace fallback select, `finally` mutex reset, final
/// `gBrowser.selectedTab = tab`, outer `catch`. details: FUNCTIONS.md
/// (switch_tab_if_needed).
#[must_use]
pub fn switch_tab_if_needed(input: &SwitchTabInput) -> SwitchTabResult {
    let mut result = SwitchTabResult {
        warned_null_tab: false,
        warned_invalid_tab: false,
        deferred_workspace_change: false,
        errored_no_workspace: false,
        errored_caught: false,
        workspace_to_switch: None,
        change_workspace_called: false,
        workspace_change_in_progress_final: input.workspace_change_in_progress,
        selected_tab: false,
        last_selected_recorded: None,
    };

    // `if (!tab || window.closed)` — the original warns the null-tab message
    // for both arms (faithful quirk).
    let Some(tab) = input.tab.as_ref() else {
        result.warned_null_tab = true;
        return result;
    };
    if input.window_closed {
        result.warned_null_tab = true;
        return result;
    }

    // `if (tab.closing || !tab.documentGlobal || tab.documentGlobal.closed || !tab.linkedBrowser)`
    let document_closed = tab
        .document_global
        .as_ref()
        .is_some_and(|document_global| document_global.closed);
    if tab.closing || tab.document_global.is_none() || document_closed || !tab.linked_browser {
        result.warned_invalid_tab = true;
        return result;
    }

    // try block. `getActiveWorkspaceFromCache()` = uuid-find on the cache for
    // `activeWorkspace` (None id never matches a String uuid).
    let current_workspace =
        find_workspace_by_uuid(&input.workspace_cache, input.active_workspace.as_deref());

    // Condition A: `tab.getAttribute("zen-workspace-id") !== this.activeWorkspace &&
    // !tab.hasAttribute("zen-essential")`. JS `!==` on null/string/undefined is
    // plain Option equality here (null == null is true).
    let condition_a = tab.zen_workspace_id != input.active_workspace && !tab.zen_essential;

    // `||` short-circuit: condition B (and its `currentWorkspace.containerTabId`
    // read) is evaluated only when condition A is false. `undefined` there
    // throws the TypeError the outer catch records.
    let needs_switch = condition_a || {
        let current_container = match current_workspace {
            Some(workspace) => workspace.container_tab_id,
            None => {
                result.errored_caught = true;
                return result;
            }
        };
        // `parseInt(parent.getAttribute("container"))`; NaN (`None`) compares
        // unequal to every number, so the mismatch stands. i128 comparisons
        // keep the JS `!==` semantics without usize/i64 cast collisions.
        let parent_container = js_parse_int(tab.parent_container.as_deref());
        let container_mismatch =
            parent_container.is_none_or(|parsed| current_container as i128 != parsed as i128);
        container_mismatch && input.container_specific_essentials
    };

    if !needs_switch {
        result.selected_tab = true;
        return result;
    }

    // `if (this._workspaceChangeInProgress)` — defer.
    if input.workspace_change_in_progress {
        result.deferred_workspace_change = true;
        return result;
    }

    // Essential tabs look up by parsed container id (NaN never matches);
    // everything else by `zen-workspace-id` uuid (`getWorkspaceFromId`).
    let workspace_to_switch = if tab.zen_essential {
        js_parse_int(tab.parent_container.as_deref())
            .and_then(|parsed| find_workspace_by_container(&input.workspace_cache, parsed))
            .map(|workspace| workspace.uuid.clone())
    } else {
        find_workspace_by_uuid(&input.workspace_cache, tab.zen_workspace_id.as_deref())
            .map(|workspace| workspace.uuid.clone())
    };

    // `if (!workspaceToSwitch) { error; gBrowser.selectedTab = tab; return; }`
    let Some(workspace_uuid) = workspace_to_switch else {
        result.errored_no_workspace = true;
        result.selected_tab = true;
        return result;
    };

    // `this._workspaceChangeInProgress = true; try { lastSelected[uuid] = ...;
    // await this.changeWorkspace(workspaceToSwitch); } finally { ... = false; }`
    result.workspace_to_switch = Some(workspace_uuid.clone());
    result.change_workspace_called = true;
    result.last_selected_recorded = Some(workspace_uuid);
    result.workspace_change_in_progress_final = false;
    if input.change_workspace_rejects {
        // The rejection skips `gBrowser.selectedTab = tab` and lands in the
        // outer catch; the `finally` already reset the mutex.
        result.errored_caught = true;
        return result;
    }
    result.selected_tab = true;
    result
}

/// `getWorkspaceFromId`: first cache entry whose `uuid` equals `id`
/// (`None` id matches nothing — JS `uuid === null` is false for String uuids).
fn find_workspace_by_uuid<'a>(cache: &'a [Workspace], id: Option<&str>) -> Option<&'a Workspace> {
    let id = id?;
    cache.iter().find(|workspace| workspace.uuid == id)
}

/// Essential-tab lookup: first cache entry whose `containerTabId` equals the
/// parsed container id (`+ 0` in the original is a numeric no-op).
fn find_workspace_by_container(cache: &[Workspace], container: i64) -> Option<&Workspace> {
    cache
        .iter()
        .find(|workspace| workspace.container_tab_id as i128 == i128::from(container))
}

/// JS `parseInt(string)`: optional leading whitespace, optional sign, decimal
/// digits, truncation at the first non-digit; `None` when there are no digits
/// (NaN) or the attribute is absent (None). Divergences recorded: the `0x`
/// hex-prefix sniff and f64-range digit strings beyond `i64` are not modeled
/// (the container attribute is browser-written decimal; realistic ids are far
/// below `i64::MAX`).
fn js_parse_int(value: Option<&str>) -> Option<i64> {
    let trimmed = value?.trim_start();
    let bytes = trimmed.as_bytes();
    let mut index = 0;
    let mut negative = false;
    if bytes.first() == Some(&b'+') {
        index = 1;
    } else if bytes.first() == Some(&b'-') {
        negative = true;
        index = 1;
    }
    let mut parsed: i64 = 0;
    let mut digits = 0;
    while let Some(&byte) = bytes.get(index) {
        if !byte.is_ascii_digit() {
            break;
        }
        parsed = parsed
            .saturating_mul(10)
            .saturating_add(i64::from(byte - b'0'));
        digits += 1;
        index += 1;
    }
    if digits == 0 {
        return None;
    }
    Some(if negative { -parsed } else { parsed })
}
