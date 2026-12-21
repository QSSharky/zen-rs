// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3 — the STRUCTURE facts adapter
//! (INTEGRATION-23): the structure/flags READS — the
//! parentElement / .group-chain / getTabForBrowser / isZenFolder /
//! collapsed / isTabGroupLabel decompositions the folder-family
//! ports read. The group series continues; this file is the
//! SEPARATE domain file (the dom_facts/query_facts/geometry_facts
//! precedents — the structure reads are NOT the DOM facts, NOT
//! the query answers, NOT the geometry rects).
//!
//! The structure legs ride the ports as `impl Fn` seams (the
//! census class — INTEGRATION.md §4); the shapes are VERIFIED at
//! the DONE-port call sites (the INTEGRATION-6 lesson — the seam
//! shape rides the PORT; the scope check: ALL 59 owner-port
//! occurrences across 38 owner ports are DONE). The eight seam
//! names: get_parent_element x7 (the folders_ops family:
//! normalize_group_items / map / collect_group_items /
//! reveal_folder + zen_folder reset_button / connected_callback +
//! essentials_promo remove), get_group x11 + get_tab_group x13
//! (the folders family — the .group reads), get_tab_for_browser
//! x6 (close_find_bar + on_focus / on_mute + set_host_tab_subtitle
//! / clear_host_tab_subtitle + switch_if_needed),
//! get_is_zen_folder x9 + get_collapsed x8 + is_tab_group_label
//! x4 (the flags domain).
//!
//! The MERGE-BY-JS-METHOD principle (the INTEGRATION-19/20
//! precedent): get_group AND get_tab_group are BOTH the JS
//! `.group` property reads (the port docs: `const group =
//! tab.group` / `owner = group.group`) — ONE table serves both
//! seam families (the port-side decompositions differ; the table
//! does NOT). The other domains: get_parent_element = the
//! `parentElement` read (the `?.` chain — null models None); the
//! browser-tab lookup = gBrowser.getTabForBrowser (the ()-form
//! carries the host-captured `this.browser` receiver — the
//! AMBIENT domain); get_is_zen_folder = group.isZenFolder
//! (undefined models None — the B145 convention: undefined
//! equals falsy); get_collapsed = group.collapsed;
//! is_tab_group_label = the gBrowser isTabGroupLabel probe (the
//! {true, false} contract domain — the Q1023 port's browser
//! probe).
//!
//! The + 'static seams — RECORDED, NOT served (the host-wiring
//! territory — the Rc-collector precedent): the
//! init_move_tab_to_folder port (zen_folder.rs) takes BOTH the
//! get_tab_group seam AND the get_target_group seam as + 'static
//! (the 29-flat-seams port); the adapter serves the BORROWED
//! seams only.
//!
//! The STYLE: ONE fact-table type (the ElementFacts/QueryFacts/
//! GeometryFacts precedent — the reads only, NO log). The MISS
//! domains CONVERGE (the dom_facts precedent — the unrecorded
//! key reads the same as the recorded-default one): an unrecorded
//! handle reads None (the Option forms — the absent-group/null-
//! parent legs), 0 (the u64-decomposition forms — the absent-
//! handle convention), false (the bool forms — undefined equals
//! falsy, the B145 convention); a miss is a trace gap the
//! layer-4 oracle comparison catches.

use std::collections::BTreeMap;

/// The recorded structure facts: the parent table (the handle ->
/// the parentElement Option — the `?.` chain, None = null parent),
/// the groups table (the handle -> the .group Option — ONE table
/// for BOTH the get_group AND the get_tab_group seam families —
/// the MERGE-by-JS-method principle), the browser-tabs table (the
/// browser handle -> the getTabForBrowser Option), the ambient
/// browser-tab answer (the ()-form receiver — the host-captured
/// `this.browser`), the isZenFolder flags (the handle -> the
/// Option<bool> — None = undefined), the collapsed flags (the
/// handle -> the bool) and the tab-group-label probes (the handle
/// -> the bool). The keys ride VERBATIM (the handles are the
/// opaque u64 domain); the re-record REPLACES.
#[derive(Debug, Clone, Default)]
pub struct StructureFacts {
    parents: BTreeMap<u64, Option<u64>>,
    groups: BTreeMap<u64, Option<u64>>,
    browser_tabs: BTreeMap<u64, Option<u64>>,
    ambient_browser_tab: Option<u64>,
    is_zen_folders: BTreeMap<u64, Option<bool>>,
    collapsed_flags: BTreeMap<u64, bool>,
    tab_group_labels: BTreeMap<u64, bool>,
}

impl StructureFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `parentElement` answer (the handle + the
    /// parent Option — None = the null-parent leg; the re-record
    /// REPLACES).
    pub fn record_parent(&mut self, handle: u64, parent: Option<u64>) {
        self.parents.insert(handle, parent);
    }

    /// Record the oracle `.group` answer (the handle + the group
    /// Option — None = the undefined-group leg; the re-record
    /// REPLACES). ONE recorder serves BOTH the get_group AND the
    /// get_tab_group seam families (the MERGE-by-JS-method).
    pub fn record_group(&mut self, handle: u64, group: Option<u64>) {
        self.groups.insert(handle, group);
    }

    /// Record the oracle `getTabForBrowser` answer (the browser
    /// handle + the tab Option; the re-record REPLACES).
    pub fn record_browser_tab(&mut self, browser: u64, tab: Option<u64>) {
        self.browser_tabs.insert(browser, tab);
    }

    /// Record the ambient-receiver answer (the ()-form — the
    /// host-captured `this.browser` leg of on_focus/on_mute; the
    /// re-record REPLACES).
    pub fn record_ambient_browser_tab(&mut self, tab: Option<u64>) {
        self.ambient_browser_tab = tab;
    }

    /// Record the oracle `isZenFolder` answer (the handle + the
    /// Option<bool> — None = undefined, the B145 convention; the
    /// re-record REPLACES).
    pub fn record_is_zen_folder(&mut self, handle: u64, flag: Option<bool>) {
        self.is_zen_folders.insert(handle, flag);
    }

    /// Record the oracle `collapsed` answer (the handle + the
    /// bool; the re-record REPLACES).
    pub fn record_collapsed(&mut self, handle: u64, flag: bool) {
        self.collapsed_flags.insert(handle, flag);
    }

    /// Record the oracle `isTabGroupLabel` probe answer (the
    /// handle + the bool — the {true, false} contract domain; the
    /// re-record REPLACES).
    pub fn record_tab_group_label(&mut self, handle: u64, flag: bool) {
        self.tab_group_labels.insert(handle, flag);
    }

    /// The `get_parent_element` seam — the U64 form (the
    /// `impl FnMut(u64) -> u64` x3 + `impl FnOnce(u64) -> u64` x1
    /// — the normalize_group_items / map / collect_group_items +
    /// reveal_folder owners; the port assumes the parent exists —
    /// the host contract). An UNRECORDED handle (or a recorded
    /// null parent) yields 0 — the RECORDED default (the absent-
    /// handle convention).
    #[must_use = "the seam closure"]
    pub fn parent_element_seam(&self) -> impl Fn(u64) -> u64 + '_ {
        |handle| match self.parents.get(&handle) {
            Some(Some(parent)) => *parent,
            _ => 0,
        }
    }

    /// The `get_parent_element` seam — the OPTION form (the
    /// `impl FnOnce(u64) -> Option<u64>` x3 — the reset_button /
    /// connected_callback / remove owners; the `?.` chain — null
    /// models None). An UNRECORDED handle yields None — the
    /// RECORDED default.
    #[must_use = "the seam closure"]
    pub fn parent_element_option_seam(&self) -> impl Fn(u64) -> Option<u64> + '_ {
        |handle| self.parents.get(&handle).copied().flatten()
    }

    /// The `.group` seam — the OPTION form (the `impl Fn` closure
    /// satisfies the FnMut/FnOnce/Fn bounds — the x22 owners:
    /// get_group x10 (depth / relayout_collapsed_folders /
    /// normalize_group_items / flush_collapsed_relayout / map /
    /// collect_group_items / is_inside_collapsed_subfolder /
    /// create_subfolder / root_most_collapsed_folder /
    /// on_tab_select) + get_tab_group x12 (the callbacks_ops map /
    /// filter + should_tab_be_active / is_inside_collapsed_subfolder
    /// / on_tab_pinned / on_tab_unpinned / on_tab_open /
    /// on_tab_grouped / handle_tab_pin / handle_tab_unpin /
    /// unpack_tabs / add_tabs); the MERGE-by-JS-method — BOTH
    /// seam families read the SAME `.group` table). An UNRECORDED
    /// handle yields None — the RECORDED default (the undefined-
    /// group leg).
    #[must_use = "the seam closure"]
    pub fn group_seam(&self) -> impl Fn(u64) -> Option<u64> + '_ {
        |handle| self.groups.get(&handle).copied().flatten()
    }

    /// The `.group` seam — the U64 form (the `impl Fn(u64) -> u64`
    /// x1 — change_folder_to_space; the port doc: the
    /// `tab.group.setAttribute(...)` read has NO optional chaining
    /// — the host contract: a folder's tab always has a group).
    /// An UNRECORDED handle (or a recorded undefined group) yields
    /// 0 — the RECORDED default (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn group_handle_seam(&self) -> impl Fn(u64) -> u64 + '_ {
        |handle| match self.groups.get(&handle) {
            Some(Some(group)) => *group,
            _ => 0,
        }
    }

    /// The `get_tab_for_browser` seam (the `impl FnOnce(u64) ->
    /// Option<u64>` x4 — close_find_bar / set_host_tab_subtitle /
    /// clear_host_tab_subtitle / switch_if_needed). An UNRECORDED
    /// browser yields None — the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn tab_for_browser_seam(&self) -> impl Fn(u64) -> Option<u64> + '_ {
        |browser| self.browser_tabs.get(&browser).copied().flatten()
    }

    /// The `get_tab_for_browser` seam — the AMBIENT form (the
    /// `impl FnOnce() -> Option<u64>` x2 — on_focus / on_mute; the
    /// receiver `this.browser` is host-captured — the ()-form
    /// carries NO handle). An UNRECORDED receiver yields None —
    /// the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn tab_for_browser_ambient_seam(&self) -> impl Fn() -> Option<u64> + '_ {
        || self.ambient_browser_tab
    }

    /// The `get_is_zen_folder` seam — the BOOL form (the
    /// `impl FnOnce(u64) -> bool` x4 + `impl FnMut(u64) -> bool`
    /// x3 — animate_group_move / on_tab_group_collapse /
    /// on_tab_group_expand / on_tab_grouped + depth /
    /// relayout_collapsed_folders / flush_collapsed_relayout).
    /// An UNRECORDED handle yields false; a RECORDED undefined
    /// (None) ALSO yields false — undefined equals falsy (the
    /// B145 convention — the RECORDED default).
    #[must_use = "the seam closure"]
    pub fn is_zen_folder_seam(&self) -> impl Fn(u64) -> bool + '_ {
        |handle| match self.is_zen_folders.get(&handle) {
            Some(Some(flag)) => *flag,
            _ => false,
        }
    }

    /// The `get_is_zen_folder` seam — the OPTION form (the
    /// `impl FnOnce(u64) -> Option<bool>` x2 — can_drop_element /
    /// on_tab_open; the optional chain — the absent element/group
    /// models None). An UNRECORDED handle yields None — the
    /// RECORDED default.
    #[must_use = "the seam closure"]
    pub fn is_zen_folder_option_seam(&self) -> impl Fn(u64) -> Option<bool> + '_ {
        |handle| self.is_zen_folders.get(&handle).copied().flatten()
    }

    /// The `get_collapsed` seam (the `impl Fn` closure satisfies
    /// the FnMut/FnOnce/Fn bounds — the x8 owners:
    /// set_all_folders_collapsed / is_inside_collapsed_subfolder /
    /// root_most_collapsed_folder / add_tabs +
    /// relayout_collapsed_folders / flush_collapsed_relayout +
    /// update_folder_icon / connected_callback). An UNRECORDED
    /// handle yields false — the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn collapsed_seam(&self) -> impl Fn(u64) -> bool + '_ {
        |handle| self.collapsed_flags.get(&handle).copied().unwrap_or(false)
    }

    /// The `is_tab_group_label` seam (the `impl Fn` closure
    /// satisfies the FnMut/Fn bounds — the x4 owners:
    /// normalize_group_items / map / collect_group_items +
    /// highlight_group_on_drag_over; the gBrowser isTabGroupLabel
    /// probe — the {true, false} contract domain). An UNRECORDED
    /// handle yields false — the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn tab_group_label_seam(&self) -> impl Fn(u64) -> bool + '_ {
        |handle| self.tab_group_labels.get(&handle).copied().unwrap_or(false)
    }
}
