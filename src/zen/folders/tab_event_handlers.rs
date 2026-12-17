// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `on_TabPinned(event)` (Q1129 —
/// `src/zen/folders/ZenFolders.mjs:472`): the tab-PIN handler
/// — the tab.group property read (undefined = None — the &&
/// truthiness), the guard `group && group.hasAttribute("split-view-group")`
/// (the VERBATIM attribute name), then `group.pinned = true` —
/// the VERBATIM boolean (P1a/P1e). The && SHORT-CIRCUITS: an
/// absent group skips the attribute probe entirely (P2b —
/// short-circuit pin). The event target is host-resolved (the
/// handler receives it as a param). The family PAIR (B128
/// scheme): on_tab_unpinned (Q1130 — the SAME guard, the
/// FALSE literal). QUEUE-COLLISION NOTE: the canonical names
/// have ZenWindowSync counterparts (Q2149/Q2150 — name-only
/// mention per the B138 lesson); the test citation confirms
/// the ZenFolders row ONLY.
pub fn on_tab_pinned(
    event_target: u64,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    set_group_pinned: impl FnOnce(u64, bool),
) {
    // JS: const tab = event.target; — host-resolved (param).
    // JS: const group = tab.group; — undefined = None.
    let group = get_tab_group(event_target);
    // JS: if (group && group.hasAttribute("split-view-group")) {
    if let Some(group) = group {
        if has_attribute(group, "split-view-group") {
            // JS: group.pinned = true;
            set_group_pinned(group, true);
        }
    }
}

/// Clean-room `on_TabUnpinned(event)` (Q1130 —
/// `src/zen/folders/ZenFolders.mjs:480`): the tab-UNPIN
/// handler — the SAME guard structure as the pair member
/// (group read + the && short-circuit + the VERBATIM attribute
/// probe); the ONLY difference is the literal:
/// `group.pinned = false` (P2a/P2b — the pair diff pin).
pub fn on_tab_unpinned(
    event_target: u64,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    set_group_pinned: impl FnOnce(u64, bool),
) {
    // JS: const tab = event.target; — host-resolved (param).
    // JS: const group = tab.group; — undefined = None.
    let group = get_tab_group(event_target);
    // JS: if (group && group.hasAttribute("split-view-group")) {
    if let Some(group) = group {
        if has_attribute(group, "split-view-group") {
            // JS: group.pinned = false;
            set_group_pinned(group, false);
        }
    }
}

/// Clean-room `async on_TabGroupCollapse(event)` (Q1132 —
/// `src/zen/folders/ZenFolders.mjs:498`): the group-COLLAPSE
/// handler — the guard `!group.isZenFolder` RETURNS with ZERO
/// effects (P3b); then `await this.animateCollapse(group)` —
/// the AWAIT point (the Q1182 animateCollapse seam — queued;
/// the host chains the Promise; the port LINEARIZES at the
/// call — the B133 precedent, open question 28 stands); then
/// `this.finishedAnimating(group)` — the Q1138 private-method
/// seam (the B100 precedent: queued methods are seams) — runs
/// AFTER the resolution (P3d — the linearization contract).
/// The FIXED order: animate BEFORE finished (P3c). The family
/// PAIR (B128 scheme): on_tab_group_expand (Q1137 — the SAME
/// guard + finishedAnimating; the animateExpand seam differs).
pub fn on_tab_group_collapse(
    event_target: u64,
    get_is_zen_folder: impl FnOnce(u64) -> bool,
    animate_collapse: impl FnOnce(u64),
    finished_animating: impl FnOnce(u64),
) {
    // JS: const group = event.target; — host-resolved (param).
    let group = event_target;
    // JS: if (!group.isZenFolder) { return; }
    if !get_is_zen_folder(group) {
        return;
    }
    // JS: await this.animateCollapse(group); — the AWAIT point
    // (host chains the Promise; linearization at the call — B133).
    animate_collapse(group);
    // JS: this.finishedAnimating(group); — the private method
    // (written WITHOUT the JS private marker — the B138 lesson).
    finished_animating(group);
}

/// Clean-room `async on_TabGroupExpand(event)` (Q1137 —
/// `src/zen/folders/ZenFolders.mjs:573`): the group-EXPAND
/// handler — the SAME guard + linearization + finishedAnimating
/// seam as the pair member; the ONLY difference is the animate
/// seam: animateExpand (the Q1185 — queued) instead of
/// animateCollapse (P4a/P4b — the pair diff pin).
pub fn on_tab_group_expand(
    event_target: u64,
    get_is_zen_folder: impl FnOnce(u64) -> bool,
    animate_expand: impl FnOnce(u64),
    finished_animating: impl FnOnce(u64),
) {
    // JS: const group = event.target; — host-resolved (param).
    let group = event_target;
    // JS: if (!group.isZenFolder) { return; }
    if !get_is_zen_folder(group) {
        return;
    }
    // JS: await this.animateExpand(group); — the AWAIT point
    // (host chains the Promise; linearization at the call — B133).
    animate_expand(group);
    // JS: this.finishedAnimating(group); — the private method
    // (written WITHOUT the JS private marker — the B138 lesson).
    finished_animating(group);
}

/// Clean-room `on_FolderUngrouped(event)` (Q1124 —
/// `src/zen/folders/ZenFolders.mjs:392`): the folder-UNGROUP
/// handler — the session-restore guard RETURNS with ZERO
/// effects; otherwise EVERY tab of the folder (event.detail)
/// gets animateUnload(parentFolder, tab, true) — the Q1189
/// seam (queued; the B100 precedent) with the VERBATIM
/// literal true. The event target/detail are host-resolved
/// (params).
pub fn on_folder_ungrouped(
    event_target: u64,
    event_detail: u64,
    session_restoring: bool,
    get_folder_tabs: impl FnOnce(u64) -> Vec<u64>,
    mut animate_unload: impl FnMut(u64, u64, bool),
) {
    // JS: if (this._sessionRestoring) { return; }
    if session_restoring {
        return;
    }
    // JS: const parentFolder = event.target; — host-resolved.
    // JS: const folder = event.detail; — host-resolved.
    // JS: for (const tab of folder.tabs) {
    for tab in get_folder_tabs(event_detail) {
        // JS: this.animateUnload(parentFolder, tab, true);
        animate_unload(event_target, tab, true);
    }
}

/// Clean-room `on_TabOpen(event)` (Q1126 —
/// `src/zen/folders/ZenFolders.mjs:428`): the tab-OPEN
/// handler — the guard `!group?.isZenFolder || tab.pinned`
/// RETURNS (the absent group short-circuits — the B138
/// optional model; the pinned read is SKIPPED when the group
/// is not a folder); then the pref gate
/// `Services.prefs.getBoolPref("zen.folders.owned-tabs-in-folder")`
/// (the VERBATIM pref name — the port owns the literal; the
/// read is a seam) → gBrowser.pinTab(tab) THEN group.addTabs
/// ([tab]) (the FIXED order). QUEUE-COLLISION NOTE: on_TabOpen
/// has a ZenWindowSync counterpart (Q2143 — name-only per the
/// B138 lesson); the test citation confirms the ZenFolders row
/// ONLY.
pub fn on_tab_open(
    event_target: u64,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    get_is_zen_folder: impl FnOnce(u64) -> Option<bool>,
    get_tab_pinned: impl FnOnce(u64) -> bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
    pin_tab: impl FnOnce(u64),
    add_tabs: impl FnOnce(u64, Vec<u64>),
) {
    // JS: const tab = event.target; — host-resolved.
    // JS: const group = tab.group; — read ONCE (undefined = None).
    let Some(group) = get_tab_group(event_target) else {
        // JS: if (!group?.isZenFolder ...) { return; } — the
        // absent group short-circuits the guard (pinned NOT read).
        return;
    };
    // JS: if (!group?.isZenFolder || tab.pinned) { return; }
    if get_is_zen_folder(group) != Some(true) || get_tab_pinned(event_target) {
        return;
    }
    // JS: if (Services.prefs.getBoolPref("zen.folders.owned-tabs-in-folder")) {
    if get_bool_pref("zen.folders.owned-tabs-in-folder") {
        // JS: gBrowser.pinTab(tab);
        pin_tab(event_target);
        // JS: group.addTabs([tab]);
        add_tabs(group, vec![event_target]);
    }
}

/// Clean-room `async on_TabUngrouped(event)` (Q1127 —
/// `src/zen/folders/ZenFolders.mjs:443`): the tab-UNGROUP
/// handler — the TRIPLE guard `tab.pinned &&
/// group.hasAttribute("split-view-group") &&
/// tab.hasAttribute("had-zen-pinned-changed")` (the &&
/// SHORT-CIRCUITS in that order): when all three pass, the
/// attribute-pair swap — setAttribute("zen-pinned-changed",
/// true) THEN removeAttribute("had-zen-pinned-changed") (the
/// FIXED order). Then `await this.animateUnload(group, tab,
/// true)` — the AWAIT point (the Q1189 seam; the B133
/// linearization: the port is SYNC, the host chains the
/// Promise; open question 28 stands). The animate runs
/// UNCONDITIONALLY (after the guard block). FAMILY PAIR
/// (B128): on_tab_group_create (Q1128 — the attribute-pair
/// exchange). QUEUE-COLLISION NOTE: a ZenWindowSync
/// counterpart exists (Q2162 — name-only per the B138 lesson).
#[allow(clippy::too_many_arguments)]
pub fn on_tab_ungrouped(
    event_detail: u64,
    event_target: u64,
    get_tab_pinned: impl FnOnce(u64) -> bool,
    group_has_attribute: impl FnOnce(u64, &str) -> bool,
    tab_has_attribute: impl FnOnce(u64, &str) -> bool,
    set_attribute: impl FnOnce(u64, &str, bool),
    remove_attribute: impl FnOnce(u64, &str),
    animate_unload: impl FnOnce(u64, u64, bool),
) {
    // JS: const tab = event.detail; — host-resolved.
    // JS: const group = event.target; — host-resolved.
    // JS: if (tab.pinned && group.hasAttribute("split-view-group")
    //     && tab.hasAttribute("had-zen-pinned-changed")) {
    if get_tab_pinned(event_detail)
        && group_has_attribute(event_target, "split-view-group")
        && tab_has_attribute(event_detail, "had-zen-pinned-changed")
    {
        // JS: tab.setAttribute("zen-pinned-changed", true);
        set_attribute(event_detail, "zen-pinned-changed", true);
        // JS: tab.removeAttribute("had-zen-pinned-changed");
        remove_attribute(event_detail, "had-zen-pinned-changed");
    }
    // JS: await this.animateUnload(group, tab, true); — the AWAIT
    // point (host chains the Promise; linearization at the call —
    // B133). UNCONDITIONAL.
    animate_unload(event_target, event_detail, true);
}

/// Clean-room `on_TabGroupCreate(event)` (Q1128 —
/// `src/zen/folders/ZenFolders.mjs:458`): the group-CREATE
/// handler — the tabs are read BEFORE the pinned guard (the
/// FIXED order — the read fires even when the guard fails);
/// `if (!group.pinned) { return; }`; then EVERY tab carrying
/// "zen-pinned-changed" gets the attribute swap —
/// removeAttribute("zen-pinned-changed") THEN
/// setAttribute("had-zen-pinned-changed", true) (the FIXED
/// order). FAMILY PAIR (B128): on_tab_ungrouped (Q1127 — the
/// attribute-pair exchange: this handler MARKS the tabs, the
/// sibling CONSUMES the mark). QUEUE-COLLISION NOTE: a
/// ZenWindowSync counterpart exists (Q2158 — name-only per the
/// B138 lesson).
pub fn on_tab_group_create(
    event_target: u64,
    get_group_tabs: impl FnOnce(u64) -> Vec<u64>,
    get_group_pinned: impl FnOnce(u64) -> bool,
    mut tab_has_attribute: impl FnMut(u64, &str) -> bool,
    mut remove_attribute: impl FnMut(u64, &str),
    mut set_attribute: impl FnMut(u64, &str, bool),
) {
    // JS: const group = event.target; — host-resolved.
    // JS: const tabs = group.tabs; — read BEFORE the guard.
    let tabs = get_group_tabs(event_target);
    // JS: if (!group.pinned) { return; }
    if !get_group_pinned(event_target) {
        return;
    }
    // JS: for (const tab of tabs) {
    for tab in tabs {
        // JS: if (tab.hasAttribute("zen-pinned-changed")) {
        if tab_has_attribute(tab, "zen-pinned-changed") {
            // JS: tab.removeAttribute("zen-pinned-changed");
            remove_attribute(tab, "zen-pinned-changed");
            // JS: tab.setAttribute("had-zen-pinned-changed", true);
            set_attribute(tab, "had-zen-pinned-changed", true);
        }
    }
}

/// Clean-room `on_TabGrouped(event)` (Q1122 —
/// `src/zen/folders/ZenFolders.mjs:322`): the TAB-GROUPING
/// handler — the LARGEST of the family (size 41). Statement
/// order (FIXED): (1) tab.group read — None = B126 contract:
/// JS would THROW on the direct `group.pinned = ...`
/// dereference (latent — the host contract guarantees a
/// grouped tab fires this; the port is TOTAL-by-contract,
/// None → no-op); (2) the guard groupIsCollapsiblePins(group)
/// → return — the Q1111 REAL port composed directly (family
/// integration — the port owns the tag-name literal); (3)
/// group.pinned = tab.pinned (the copy); (4) isActiveFolder =
/// activeGroups non-empty (JS reads the property TWICE —
/// length + iteration; the port reads ONCE via the seam and
/// reuses — host contract: pure snapshot; absent ≡ empty Vec,
/// behaviourally identical: the loop guard fails either way);
/// (5) the loop per folder: read activeTabs, merge with tab
/// (tab LAST — Set first-occurrence order), STABLE sort by
/// tab.index (JS comparator a.index - b.index ≡ Rust cmp
/// ascending — subtraction avoided: u64 overflow), write-back,
/// THEN setFolderIndentation([tab], folder, true) (the Q1159
/// seam — B100 precedent; the VERBATIM literal true, «for
/// collapse»); (6) the GROUP-level attribute swap: && guard
/// (split-view-group AND zen-pinned-changed — short-circuit in
/// that order) → removeAttribute("zen-pinned-changed") THEN
/// setAttribute("had-zen-pinned-changed", true) (FIXED order —
/// the SAME direction as the Q1128 family pair; Q1127 is the
/// REVERSE direction on tabs); (7) the session branch (the
/// else-if is EXCLUSIVE): owner = isZenFolder ? group :
/// group.group (nested read — undefined = None); collapsedRoot
/// = owner?.rootMostCollapsedFolder (owner None → skip);
/// truthy → queueCollapsedRelayout seam (the Q1133 method —
/// host wraps the port with its queue-state closure; written
/// WITHOUT the JS private marker — B138 lesson); (8) else-if:
/// collapsed && !isLiveFolder && !creating (&& short-circuit
/// in that order) → collapsed = hasAttribute("has-active")
/// (the attribute VALUE is the written literal).
#[allow(clippy::too_many_arguments)]
pub fn on_tab_grouped(
    event_detail: u64,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    get_tag_name: impl Fn(u64) -> String,
    get_tab_pinned: impl FnOnce(u64) -> bool,
    set_group_pinned: impl FnOnce(u64, bool),
    get_active_groups: impl FnOnce(u64) -> Vec<u64>,
    mut get_folder_active_tabs: impl FnMut(u64) -> Vec<u64>,
    mut set_folder_active_tabs: impl FnMut(u64, Vec<u64>),
    mut get_tab_index: impl FnMut(u64) -> u64,
    mut set_folder_indentation: impl FnMut(Vec<u64>, u64, bool),
    mut group_has_attribute: impl FnMut(u64, &str) -> bool,
    remove_attribute: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, bool),
    session_restoring: bool,
    get_is_zen_folder: impl FnOnce(u64) -> bool,
    get_group_group: impl FnOnce(u64) -> Option<u64>,
    get_root_most_collapsed_folder: impl FnOnce(u64) -> Option<u64>,
    queue_collapsed_relayout: impl FnOnce(u64),
    get_group_collapsed: impl FnOnce(u64) -> bool,
    get_is_live_folder: impl FnOnce(u64) -> bool,
    get_is_creating: impl FnOnce(u64) -> bool,
    set_group_collapsed: impl FnOnce(u64, bool),
) {
    // JS: const tab = event.detail; — host-resolved (param).
    let tab = event_detail;
    // JS: const group = tab.group; — undefined = None.
    let group_opt = get_tab_group(tab);
    // JS: if (groupIsCollapsiblePins(group)) { return; }
    // — the Q1111 REAL port (family integration).
    if super::folders_ops::group_is_collapsible_pins(group_opt, &get_tag_name) {
        return;
    }
    // JS: group.pinned = tab.pinned; — the DIRECT dereference:
    // an absent group THROWS in JS (latent — host contract:
    // grouping fires with a group). B126: TOTAL-by-contract —
    // None → no-op.
    let Some(group) = group_opt else {
        return;
    };
    // JS: group.pinned = tab.pinned;
    set_group_pinned(group, get_tab_pinned(tab));
    // JS: const isActiveFolder = group?.activeGroups?.length > 0;
    // — ONE read (host contract: pure snapshot; absent ≡ empty).
    let active_groups = get_active_groups(group);
    // JS: if (isActiveFolder) { for (const folder of group.activeGroups) {
    if !active_groups.is_empty() {
        for folder in active_groups {
            // JS: [...new Set([...folder.activeTabs, tab])] — tab
            // LAST; Set first-occurrence order preserved.
            let mut seen = std::collections::HashSet::new();
            let mut merged: Vec<u64> = Vec::new();
            for item in get_folder_active_tabs(folder).into_iter().chain([tab]) {
                if seen.insert(item) {
                    merged.push(item);
                }
            }
            // JS: .sort((a, b) => a.index - b.index) — STABLE
            // ascending; cmp ≡ the difference for ordering.
            // sort_by_key: the key fires once per element (the
            // host contract: pure snapshot reads — the order is
            // identical to the per-comparison JS comparator).
            merged.sort_by_key(|&t| get_tab_index(t));
            // JS: folder.activeTabs = ...; — write-back BEFORE
            // the indentation call (FIXED order).
            set_folder_active_tabs(folder, merged);
            // JS: this.setFolderIndentation([tab], folder, /* for collapse = */ true);
            set_folder_indentation(vec![tab], folder, true);
        }
    }
    // JS: if (group.hasAttribute("split-view-group")
    //     && group.hasAttribute("zen-pinned-changed")) {
    if group_has_attribute(group, "split-view-group")
        && group_has_attribute(group, "zen-pinned-changed")
    {
        // JS: group.removeAttribute("zen-pinned-changed");
        remove_attribute(group, "zen-pinned-changed");
        // JS: group.setAttribute("had-zen-pinned-changed", true);
        set_attribute(group, "had-zen-pinned-changed", true);
    }
    // JS: if (this._sessionRestoring) { ... } else if (...) { ... }
    if session_restoring {
        // JS: const owner = group.isZenFolder ? group : group.group;
        let owner = if get_is_zen_folder(group) {
            Some(group)
        } else {
            // JS: group.group — the nested read (undefined = None).
            get_group_group(group)
        };
        // JS: const collapsedRoot = owner?.rootMostCollapsedFolder;
        // (owner None → undefined → the truthiness guard skips.)
        if let Some(collapsed_root) = owner.and_then(get_root_most_collapsed_folder) {
            // JS: this.queueCollapsedRelayout(collapsedRoot); — the
            // Q1133 method seam (host wraps the port with its
            // queue-state closure; B100 precedent; the JS private
            // marker written WITHOUT the hash — B138 lesson).
            queue_collapsed_relayout(collapsed_root);
        }
    } else if get_group_collapsed(group) && !get_is_live_folder(group) && !get_is_creating(group) {
        // JS: group.collapsed = group.hasAttribute("has-active");
        // — the attribute VALUE is the written literal (read
        // BEFORE the write — FIXED order).
        set_group_collapsed(group, group_has_attribute(group, "has-active"));
    }
}

/// Clean-room `on_FolderGrouped(event)` (Q1123 —
/// `src/zen/folders/ZenFolders.mjs:364`): the FOLDER-GROUPING
/// handler — the grouped counterpart of on_folder_ungrouped
/// (Q1124 — FAMILY PAIR: both check _sessionRestoring FIRST).
/// Session branch: parentFolder = event.target; if
/// !groupIsCollapsiblePins (the Q1111 REAL port) → collapsedRoot
/// = parentFolder?.rootMostCollapsedFolder (truthy →
/// queueCollapsedRelayout seam — the Q1133 method, host wraps
/// with its queue-state closure); then UNCONDITIONAL return
/// (the normal-branch effects are EXCLUSIVE to the session
/// branch). Normal branch: the guard collapsible → return;
/// isActiveFolder = activeGroups non-empty (ONE read — absent
/// ≡ empty Vec, behaviourally identical); isSplitView =
/// folder.hasAttribute("split-view-group") (BOTH consts are
/// read UNCONDITIONALLY — no short-circuit before the &&); if
/// both → merged = Set-dedup(parent.activeTabs ++ folder.tabs)
/// (parent FIRST — first-occurrence order) stable-sorted by
/// tab.index (cmp ≡ the JS difference) → write-back to
/// parent.activeTabs; then if !parent.creating →
/// parent.collapsed = isActiveFolder (the bool PERSISTS from
/// the earlier computation — the VERBATIM true/false literal).
#[allow(clippy::too_many_arguments)] // 14 flat seams (the family convention; precedent: zen/spaces/overlay_math.rs:265)
pub fn on_folder_grouped(
    event_target: u64,
    event_detail: u64,
    session_restoring: bool,
    get_tag_name: impl Fn(u64) -> String,
    get_root_most_collapsed_folder: impl FnOnce(u64) -> Option<u64>,
    queue_collapsed_relayout: impl FnOnce(u64),
    get_active_groups: impl FnOnce(u64) -> Vec<u64>,
    folder_has_attribute: impl FnOnce(u64, &str) -> bool,
    get_active_tabs: impl FnOnce(u64) -> Vec<u64>,
    get_folder_tabs: impl FnOnce(u64) -> Vec<u64>,
    mut get_tab_index: impl FnMut(u64) -> u64,
    set_active_tabs: impl FnOnce(u64, Vec<u64>),
    get_is_creating: impl FnOnce(u64) -> bool,
    set_group_collapsed: impl FnOnce(u64, bool),
) {
    // JS: if (this._sessionRestoring) { ... return; }
    if session_restoring {
        // JS: const parentFolder = event.target; — host-resolved.
        // JS: if (!groupIsCollapsiblePins(parentFolder)) {
        if !super::folders_ops::group_is_collapsible_pins(Some(event_target), &get_tag_name) {
            // JS: const collapsedRoot = parentFolder?.rootMostCollapsedFolder;
            // (the optional chain is defensive — event.target is
            // host-resolved; the truthiness guard is below.)
            // JS: if (collapsedRoot) {
            //     this.queueCollapsedRelayout(collapsedRoot);
            // } — the private marker written WITHOUT the hash
            // (B138 lesson).
            if let Some(collapsed_root) = get_root_most_collapsed_folder(event_target) {
                // The Q1133 method seam (B100 precedent; written
                // WITHOUT the JS private marker — B138 lesson).
                queue_collapsed_relayout(collapsed_root);
            }
        }
        // JS: return; — UNCONDITIONAL (the normal branch is
        // skipped entirely — its effects are ZERO here).
        return;
    }
    // JS: const folder = event.detail; — host-resolved.
    let folder = event_detail;
    // JS: const parentFolder = event.target; — host-resolved.
    let parent = event_target;
    // JS: if (groupIsCollapsiblePins(parentFolder)) { return; }
    if super::folders_ops::group_is_collapsible_pins(Some(parent), &get_tag_name) {
        return;
    }
    // JS: const isActiveFolder = parentFolder?.activeGroups?.length > 0;
    // — ONE read (absent activeGroups ≡ empty Vec — behaviourally
    // identical: the && guard fails either way).
    let is_active_folder = !get_active_groups(parent).is_empty();
    // JS: const isSplitView = folder.hasAttribute("split-view-group");
    // — UNCONDITIONAL const: read even when isActiveFolder is false.
    let is_split_view = folder_has_attribute(folder, "split-view-group");
    // JS: if (isActiveFolder && isSplitView) {
    if is_active_folder && is_split_view {
        // JS: [...new Set([...parentFolder.activeTabs, ...folder.tabs])]
        // — parent FIRST, folder AFTER; first-occurrence order.
        let mut seen = std::collections::HashSet::new();
        let mut merged: Vec<u64> = Vec::new();
        for item in get_active_tabs(parent)
            .into_iter()
            .chain(get_folder_tabs(folder))
        {
            if seen.insert(item) {
                merged.push(item);
            }
        }
        // JS: .sort((a, b) => a.index - b.index) — STABLE ascending;
        // cmp ≡ the difference for ordering (u64 overflow avoided).
        // sort_by_key: the key fires once per element (the host
        // contract: pure snapshot reads).
        merged.sort_by_key(|&t| get_tab_index(t));
        // JS: parentFolder.activeTabs = ...; — write-back.
        set_active_tabs(parent, merged);
    }
    // JS: if (!parentFolder.creating) {
    //     parentFolder.collapsed = isActiveFolder;
    // }
    if !get_is_creating(parent) {
        // — the bool PERSISTS from the earlier computation (the
        // VERBATIM true/false literal — NOT an attribute read,
        // unlike the Q1122 else-if branch).
        set_group_collapsed(parent, is_active_folder);
    }
}

/// Clean-room `handleEvent(aEvent)` (Q1121 —
/// `src/zen/folders/ZenFolders.mjs:313`, size 8): the event
/// DISPATCHER — canon #32 (RATIFIED 2026-12-17): the JS `throw`
/// maps to `Result<(), String>`; the PORT owns the `on_{type}`
/// TEMPLATE and the «Unexpected event {type}» MESSAGE; the
/// dispatch is TWO seams — the `methodName in this` existence
/// check and the `this[methodName](aEvent)` call. The event
/// handle travels VERBATIM into the dispatch seam (the method
/// receives the SAME event object). The `in` operator's method
/// set is host state (the port never inspects `this` — it only
/// asks the existence seam about the CONSTRUCTED name, so the
/// template is pinned through the seam argument). Probe
/// b148_probe.js P1–P3.
pub fn handle_event(
    event_type: &str,
    event: u64,
    method_exists: impl FnOnce(&str) -> bool,
    dispatch: impl FnOnce(&str, u64),
) -> Result<(), String> {
    // JS: let methodName = `on_${aEvent.type}`;
    let method_name = format!("on_{event_type}");
    // JS: if (methodName in this) {
    //       this[methodName](aEvent);
    //     } else {
    //       throw new Error(`Unexpected event ${aEvent.type}`);
    //     }
    if method_exists(&method_name) {
        dispatch(&method_name, event);
        Ok(())
    } else {
        // The message is the PORT'S (canon #32): the VERBATIM
        // «Unexpected event » prefix + the event type.
        Err(format!("Unexpected event {event_type}"))
    }
}

/// Clean-room `handleTabPin(tab)` (Q1149 —
/// `src/zen/folders/ZenFolders.mjs:837`, size 24): the tab-PIN
/// method — the `tab.group` read (absent → `return false`, ZERO
/// further effects); the guard `hasAttribute("split-view-group")
/// && !this._piningFolder` (the VERBATIM attribute name + the
/// RE-ENTRANCY FLAG — set true around the loop, back to false
/// after; a nested pin during the loop fails the guard and
/// returns the flag — the port LINEARIZES the re-entrancy, the
/// writes are seam-ordered); the loop over `group.tabs` with
/// TWO order pins: `resetPinChangedUrl(otherTab)` fires for ALL
/// tabs INCLUDING self (BEFORE the `tab === otherTab` continue
/// — the asymmetry vs handleTabUnpin), then the self-tab is
/// SKIPPED for `pinTab`; after the loop: the flag false, the
/// `pinnedTabsContainer.insertBefore(group, lastChild)`
/// reposition (no string literal — ONE opaque seam),
/// `_invalidateCachedTabs()`, `return true`; the guard-fail
/// path returns the FLAG input. The identity `tab === otherTab`
/// is the u64 handle equality (handles are opaque identities).
/// The family PAIR (B128 scheme): handleTabUnpin (Q1150 — the
/// mirror with three asymmetries). Probe b152_probe.js P1–P4,
/// P8–P9.
#[allow(clippy::too_many_arguments)]
pub fn handle_tab_pin(
    tab: u64,
    pining_folder: bool,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut set_pining_folder: impl FnMut(bool),
    get_group_tabs: impl FnOnce(u64) -> Vec<u64>,
    mut reset_pin_changed_url: impl FnMut(u64),
    mut pin_tab: impl FnMut(u64),
    move_group: impl FnOnce(u64),
    invalidate_cached_tabs: impl FnOnce(),
) -> bool {
    // JS: const group = tab.group;
    //       if (!group) { return false; }
    let group = match get_tab_group(tab) {
        Some(group) => group,
        None => return false,
    };
    // JS: if (group.hasAttribute("split-view-group") && !this._piningFolder) {
    if has_attribute(group, "split-view-group") && !pining_folder {
        // JS: this._piningFolder = true;
        set_pining_folder(true);
        // JS: for (const otherTab of group.tabs) {
        //       gZenPinnedTabManager.resetPinChangedUrl(otherTab);
        //       if (tab === otherTab) { continue; }
        //       gBrowser.pinTab(otherTab);
        //     }
        for other_tab in get_group_tabs(group) {
            // (the reset fires for ALL tabs INCLUDING self —
            // BEFORE the continue; the asymmetry vs unpin.)
            reset_pin_changed_url(other_tab);
            if other_tab == tab {
                continue;
            }
            pin_tab(other_tab);
        }
        // JS: this._piningFolder = false;
        set_pining_folder(false);
        // JS: gBrowser.pinnedTabsContainer.insertBefore(group,
        //       gBrowser.pinnedTabsContainer.lastChild);
        move_group(group);
        // JS: gBrowser.tabContainer._invalidateCachedTabs();
        invalidate_cached_tabs();
        // JS: return true;
        return true;
    }
    // JS: return this._piningFolder;
    pining_folder
}

/// Clean-room `handleTabUnpin(tab)` (Q1150 —
/// `src/zen/folders/ZenFolders.mjs:862`, size 21): the tab-
/// UNPIN method — the mirror of handleTabPin with THREE
/// ASYMMETRIES (all pinned): (1) `tab.style.removeProperty
/// ("--zen-folder-indent")` fires FIRST — UNCONDITIONALLY,
/// BEFORE the group guard (even without a group the property
/// removal happens, then `return false`; the VERBATIM
/// custom-property literal travels through the seam argument);
/// (2) the loop has NO `resetPinChangedUrl` (the self-tab
/// continue comes FIRST); (3) the reposition target is
/// `gZenWorkspaces.activeWorkspaceStrip.prepend(group)` (ONE
/// opaque seam — no string literal) instead of the pinned
/// container's insertBefore. The flag re-entrancy + the
/// guard-fail flag return + the identity equality mirror the
/// pair member. Probe b152_probe.js P5–P8, P9.
#[allow(clippy::too_many_arguments)]
pub fn handle_tab_unpin(
    tab: u64,
    pining_folder: bool,
    remove_style_property: impl FnOnce(u64, &str),
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut set_pining_folder: impl FnMut(bool),
    get_group_tabs: impl FnOnce(u64) -> Vec<u64>,
    mut unpin_tab: impl FnMut(u64),
    prepend_group: impl FnOnce(u64),
    invalidate_cached_tabs: impl FnOnce(),
) -> bool {
    // JS: tab.style.removeProperty("--zen-folder-indent");
    // (FIRST — UNCONDITIONAL, before the group guard.)
    remove_style_property(tab, "--zen-folder-indent");
    // JS: const group = tab.group;
    //       if (!group) { return false; }
    let group = match get_tab_group(tab) {
        Some(group) => group,
        None => return false,
    };
    // JS: if (group.hasAttribute("split-view-group") && !this._piningFolder) {
    if has_attribute(group, "split-view-group") && !pining_folder {
        // JS: this._piningFolder = true;
        set_pining_folder(true);
        // JS: for (const otherTab of group.tabs) {
        //       if (tab === otherTab) { continue; }
        //       gBrowser.unpinTab(otherTab);
        //     }
        // (NO resetPinChangedUrl — the second asymmetry.)
        for other_tab in get_group_tabs(group) {
            if other_tab == tab {
                continue;
            }
            unpin_tab(other_tab);
        }
        // JS: this._piningFolder = false;
        set_pining_folder(false);
        // JS: gZenWorkspaces.activeWorkspaceStrip.prepend(group);
        prepend_group(group);
        // JS: gBrowser.tabContainer._invalidateCachedTabs();
        invalidate_cached_tabs();
        // JS: return true;
        return true;
    }
    // JS: return this._piningFolder;
    pining_folder
}
