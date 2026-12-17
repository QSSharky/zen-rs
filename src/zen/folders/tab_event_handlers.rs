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
