// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenFolders inline array-method
//! callbacks (the B145 cluster): the tiny arrow-function
//! bodies the JS audit line-matches as definitions. Family
//! convention: ONE port function per JS CALLBACK NAME (the
//! B120 `add_event_listener` precedent — several queue rows,
//! one dispatch). The generic names are NOT re-exported at
//! the folders level (a `for_each` would collide at the zen
//! glob level with the boosts re-export) — module-path
//! access only (the B131/#27 precedent). Probe:
//! /tmp/opencode/b145_probe.js (P1–P6).

/// Clean-room port of the `createFolder` tab-mapping callback
/// (`src/zen/folders/ZenFolders.mjs:744`, Q1146 — size 7):
/// `tabs.map(tab => { gBrowser.pinTab(tab); if
/// (tab?.group?.hasAttribute("split-view-group")) { tab =
/// tab.group; } return tab; })`. The pin fires FIRST, per tab,
/// UNCONDITIONALLY; then the split-view-group swap (the
/// attribute name is the port's VERBATIM literal — the
/// `has_attr` seam receives it, the B143 convention). The
/// optional chain `tab?.group?` — the tabs are DEFINED
/// handles (host contract), the GROUP may be undefined →
/// `get_tab_group` returns None → the swap is SKIPPED (probe
/// P1: order, swap-only-with-attribute, identity otherwise).
pub fn map(
    tabs: &[u64],
    mut pin_tab: impl FnMut(u64),
    mut get_tab_group: impl FnMut(u64) -> Option<u64>,
    mut has_attr: impl FnMut(u64, &str) -> bool,
) -> Vec<u64> {
    tabs.iter()
        .map(|&tab| {
            // JS: gBrowser.pinTab(tab) — FIRST, unconditional.
            pin_tab(tab);
            // JS: if (tab?.group?.hasAttribute("split-view-group")) {
            //        tab = tab.group; }
            if let Some(group) = get_tab_group(tab) {
                if has_attr(group, "split-view-group") {
                    return group;
                }
            }
            tab
        })
        .collect()
}

/// The two `forEach` sites of the cluster (ONE dispatch, the
/// B120 precedent): the flush of the freshly created group's
/// tabs (Q1147) and the collapse indent loop (Q1183).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForEachSite {
    /// `createFolder` state flush (ZenFolders.mjs:796, Q1147 —
    /// size 3): `folder.tabs.forEach(tab =>
    /// gBrowser.TabStateFlusher.flush(tab.linkedBrowser))` —
    /// the bug1953801/bug1954689 fix (the JS comment): the tab
    /// state cache updates IMMEDIATELY after group creation.
    /// Uses `get_linked_browser` + `flush_browser_state` ONLY.
    FlushLinkedBrowser,
    /// The collapse indent loop (ZenFolders.mjs:1777, Q1183 —
    /// size 3): `selectedTabs.forEach(tab =>
    /// this.setFolderIndentation([tab], group, /* for collapse
    /// = */ true))` — the SINGLE-element array + the VERBATIM
    /// literal `true` (the JS «for collapse» comment; the
    /// Q1159 family seam). Uses `group` + `set_indentation`
    /// ONLY.
    IndentForCollapse,
}

/// Clean-room port of the ZenFolders `forEach` callbacks —
/// ONE dispatch, TWO sites (the B120 precedent): per site,
/// only the listed seams fire (the others are ignored —
/// `ForEachSite` documents which). Tab order is preserved
/// (probe P2/P3).
pub fn for_each(
    site: ForEachSite,
    tabs: &[u64],
    group: u64,
    mut get_linked_browser: impl FnMut(u64) -> u64,
    mut flush_browser_state: impl FnMut(u64),
    mut set_indentation: impl FnMut(&[u64], u64, bool),
) {
    match site {
        ForEachSite::FlushLinkedBrowser => {
            // JS: gBrowser.TabStateFlusher.flush(tab.linkedBrowser)
            for &tab in tabs {
                flush_browser_state(get_linked_browser(tab));
            }
        }
        ForEachSite::IndentForCollapse => {
            // JS: this.setFolderIndentation([tab], group, true)
            // — the SINGLE-element array, the captured group,
            // and the VERBATIM literal true.
            for &tab in tabs {
                set_indentation(&[tab], group, true);
            }
        }
    }
}

/// `Node.DOCUMENT_POSITION_FOLLOWING` = 0x04 — «otherNode
/// follows the node» (MDN/MSDN; probe P4).
pub const DOCUMENT_POSITION_FOLLOWING: u32 = 0x04;
/// `Node.DOCUMENT_POSITION_PRECEDING` = 0x02 (MDN: the
/// CONTAINS+PRECEDING combination yields 0x0A — PRECEDING =
/// 0x02; probe P4).
pub const DOCUMENT_POSITION_PRECEDING: u32 = 0x02;

/// Clean-room port of the `storeDataForSessionStore` DOM-order
/// sort comparator (`src/zen/folders/ZenFolders.mjs:1265`,
/// Q1164 — size 10): `allData.sort((a, b) => { const position
/// = a.compareDocumentPosition(b); if (position &
/// Node.DOCUMENT_POSITION_FOLLOWING) { return -1; } if
/// (position & Node.DOCUMENT_POSITION_PRECEDING) { return 1; }
/// return 0; })`. The bit tests follow the JS ORDER (FOLLOWING
/// FIRST — a mask with BOTH bits (6) yields LESS: the
/// precedence is pinned, probe P4d); the sort is STABLE (the
/// V8 `Array.sort` contract, probe P4f). The seam returns the
/// raw position mask; the port owns the two VERBATIM constants.
pub fn sort(items: &mut [u64], mut compare_document_position: impl FnMut(u64, u64) -> u32) {
    items.sort_by(|a, b| {
        // JS: const position = a.compareDocumentPosition(b);
        let position = compare_document_position(*a, *b);
        // JS: if (position & Node.DOCUMENT_POSITION_FOLLOWING) {
        //        return -1; }
        if position & DOCUMENT_POSITION_FOLLOWING != 0 {
            return std::cmp::Ordering::Less;
        }
        // JS: if (position & Node.DOCUMENT_POSITION_PRECEDING) {
        //        return 1; }
        if position & DOCUMENT_POSITION_PRECEDING != 0 {
            return std::cmp::Ordering::Greater;
        }
        // JS: return 0;
        std::cmp::Ordering::Equal
    });
}

/// Clean-room port of the `moveTabToFolderMenu` popupshowing
/// group-filter callback (`src/zen/folders/ZenFolders.mjs:261`,
/// Q1120 — size 13): `gBrowser.tabGroups.filter(group => { ...
/// return !tabs.some(tab => tab.group === group); })`. Keep
/// iff: isZenFolder AND NOT isLiveFolder AND the group's
/// `zen-workspace-id` (the port's VERBATIM literal — the
/// `get_space_id` seam receives it; None ≡ null) EQUALS
/// `gZenWorkspaces.activeWorkspace` AND NO tab's group
/// identity-equals the group. The `||` SHORT-CIRCUITS: the
/// activeWorkspace accessor fires LAZILY — only when the first
/// two reads pass (probe P5b — the accessor is passed AS A
/// FUNCTION, eager argument evaluation would mask the pin).
/// The nested `some` short-circuits on the first identity
/// match. The optional chains `group?.` — the groups are
/// DEFINED handles (host contract); the reads return the
/// falsy-equivalent defaults (undefined ≡ false / None).
#[allow(clippy::too_many_arguments)] // 8 flat seams+inputs (the family convention; precedent: zen/spaces/overlay_math.rs:265)
pub fn filter(
    groups: &[u64],
    tabs: &[u64],
    mut is_zen_folder: impl FnMut(u64) -> bool,
    mut is_live_folder: impl FnMut(u64) -> bool,
    mut get_space_id: impl FnMut(u64, &str) -> Option<u64>,
    mut get_active_workspace: impl FnMut() -> Option<u64>,
    mut get_tab_group: impl FnMut(u64) -> Option<u64>,
) -> Vec<u64> {
    groups
        .iter()
        .copied()
        .filter(|&group| {
            // JS: const isZenFolder = group?.isZenFolder;
            //     const isLiveFolder = group?.isLiveFolder;
            //     const spaceId = group?.getAttribute("zen-workspace-id");
            let zen = is_zen_folder(group);
            let live = is_live_folder(group);
            let space_id = get_space_id(group, "zen-workspace-id");
            // JS: if (!isZenFolder || isLiveFolder ||
            //        spaceId !== gZenWorkspaces.activeWorkspace) {
            //   return false; }
            // The || short-circuits: the activeWorkspace
            // accessor fires ONLY here (lazy — probe P5b).
            if !zen || live || space_id != get_active_workspace() {
                return false;
            }
            // JS: return !tabs.some(tab => tab.group === group);
            !tabs.iter().any(|&tab| get_tab_group(tab) == Some(group))
        })
        .collect()
}
