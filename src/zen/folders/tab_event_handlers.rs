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
