/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Changed: added `current_view` field and `remove_group` (clean-room; no original code copied).

pub mod nodes;
use nodes::{nsSplitLeafNode, nsSplitNode, Node, PositionToRoot, ZenViewSplitterNodes};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitData {
    /// Original `group.groupId` (set by `splitTabs` from the DOM group
    /// element — `ZenViewSplitter.mjs:1539/:1549`; `createEmptySplit`
    /// groups carry NONE — `:2616`). DOM-side: the clean-room core
    /// leaves it `None`; host wiring fills it. B329 structural
    /// completion (the session-store serialization reads it).
    pub group_id: Option<String>,
    pub tabs: Vec<String>,
    pub grid_type: String,
    pub layout_tree: Option<usize>,
}

pub struct ZenViewSplitter {
    pub nodes: ZenViewSplitterNodes,
    pub can_split: bool,
    pub selected_tab: Option<String>,
    pub empty_tab: Option<String>,
    pub data: Vec<SplitData>,
    /// Index of the currently active split group, or `-1` when none is active.
    /// Clean-room mirror of original `currentView` (initialized to `-1`).
    pub current_view: i64,
    pub max_tabs: usize,
    pub split_view_tabs: std::collections::HashSet<String>,
    /// Clean-room mirror of original `_lastOpenedTab` (field init
    /// `null` — `ZenViewSplitter.mjs:85`; set by `onTabSelect`,
    /// cleared by `handleTabClose`). B329.
    pub last_opened_tab: Option<String>,
    /// Clean-room mirror of original `_canDrop` (NO field
    /// initializer — undefined until the first write at
    /// `ZenViewSplitter.mjs:417`/`:531`; cleared at `:578`/`:2189`;
    /// `delete this._canDrop` at `:2166` — EVERY falsy state
    /// (undefined/false/deleted) collapses to `false` at every
    /// read site :194/:364/:537). B374.
    pub can_drop: bool,
}

impl ZenViewSplitter {
    pub fn new() -> Self {
        Self {
            nodes: ZenViewSplitterNodes::new(),
            can_split: true,
            selected_tab: None,
            empty_tab: None,
            data: Vec::new(),
            current_view: -1,
            max_tabs: 4,
            split_view_tabs: std::collections::HashSet::new(),
            last_opened_tab: None,
            can_drop: false,
        }
    }

    pub fn create_empty_split(&mut self, side: &str) {
        if !self.can_split {
            return;
        }
        let selected_tab = self.selected_tab.clone().unwrap_or_default();
        let empty_tab = self.empty_tab.clone().unwrap_or_default();
        let grid_type = if side == "top" || side == "bottom" {
            "hsep"
        } else {
            "vsep"
        };
        let top_or_left = side == "top" || side == "left";
        let tabs = if top_or_left {
            vec![empty_tab.clone(), selected_tab.clone()]
        } else {
            vec![selected_tab.clone(), empty_tab.clone()]
        };
        let layout_tree = self.calculate_layout_tree(tabs.clone(), grid_type);
        let data = SplitData {
            group_id: None, // createEmptySplit groups carry no groupId (:2616)
            tabs,
            grid_type: grid_type.to_string(),
            layout_tree,
        };
        self.data.push(data);
        // activateSplitView, gBrowser.selectedTab = emptyTab, setTimeout(...)
        // are UI/DOM side effects not implemented in clean-room core.
    }

    pub fn calculate_layout_tree(&mut self, tabs: Vec<String>, grid_type: &str) -> Option<usize> {
        if grid_type == "vsep" || (tabs.len() == 2 && grid_type == "grid") {
            let root_node_idx = self.nodes.add_split("row", 100.0);
            let mut children = Vec::new();
            let size = if tabs.is_empty() {
                0.0
            } else {
                100.0 / tabs.len() as f32
            };
            for tab in &tabs {
                children.push(self.nodes.add_leaf(tab.clone(), size));
            }
            self.nodes.set_children(root_node_idx, children);
            Some(root_node_idx)
        } else if grid_type == "hsep" {
            let root_node_idx = self.nodes.add_split("column", 100.0);
            let mut children = Vec::new();
            let size = if tabs.is_empty() {
                0.0
            } else {
                100.0 / tabs.len() as f32
            };
            for tab in &tabs {
                children.push(self.nodes.add_leaf(tab.clone(), size));
            }
            self.nodes.set_children(root_node_idx, children);
            Some(root_node_idx)
        } else if grid_type == "grid" {
            let root_node_idx = self.nodes.add_split("row", 100.0);
            let row_width = 100.0 / ((tabs.len() as f32 / 2.0).ceil().max(1.0));

            let mut i = 0;
            while i + 1 < tabs.len() {
                let column_node_idx = self.nodes.add_split("column", row_width);
                let c1 = self.nodes.add_leaf(tabs[i].clone(), 50.0);
                let c2 = self.nodes.add_leaf(tabs[i + 1].clone(), 50.0);
                self.nodes.set_children(column_node_idx, vec![c1, c2]);
                self.nodes.add_child(root_node_idx, column_node_idx, false);
                i += 2;
            }

            if tabs.len() % 2 != 0 && !tabs.is_empty() {
                let last_tab_idx = self.nodes.add_leaf(tabs[tabs.len() - 1].clone(), row_width);
                self.nodes.add_child(root_node_idx, last_tab_idx, false);
            }
            Some(root_node_idx)
        } else {
            // Original JS returns undefined (None) for unknown grid types
            None
        }
    }

    /// Clean-room rewrite of `removeGroup(groupIndex)`. Evidence (reading only; original NOT executed), original
    /// details: FUNCTIONS.md.

    /// `resetTabState(tab, forUnsplit)` core: `tab.splitView=false`. DOM attribute/header/style/listener omitted.
    /// `for_unsplit` does not affect `splitView` in original; `docShellIsActive=false` when `!forUnsplit` omitted.
    pub fn reset_tab_state(&mut self, tab: &str, _for_unsplit: bool) {
        self.split_view_tabs.remove(tab);
    }

    /// `applyGridToTabs(tabs)` core: `tab.splitView=true`. DOM `setAttribute`/`_createHeader`/`styleContainer` omitted.
    pub fn apply_grid_to_tabs(&mut self, tabs: &[String]) {
        for t in tabs {
            if !t.is_empty() {
                self.split_view_tabs.insert(t.clone());
            }
        }
    }

    /// `existingSplitTab = tabs.find(tab => tab.splitView);` from `splitTabs`.
    /// `tab.splitView` is modeled as membership in `_data` (`split_tabs` marks tabs).
    pub fn existing_split_tab(&self, tabs: &[String]) -> Option<String> {
        tabs.iter()
            .find(|t| self.data.iter().any(|g| g.tabs.iter().any(|x| x == *t)))
            .cloned()
    }

    /// `splitTabs` clean-room core (no DOM/gBrowser/gZenGlanceManager).
    /// Original filters `!hidden && !zen-empty-tab`, maps glance parent, removes duplicates.
    /// Here `tabs` are already ids; `filter_split_tabs` extracted for testing.
    pub fn split_tabs(
        &mut self,
        tabs: Vec<String>,
        grid_type: Option<String>,
        initial_index: i32,
    ) -> Option<SplitData> {
        if !self.can_split {
            return None;
        }
        let tab_index_to_use = initial_index.max(0) as usize;
        let filtered = filter_split_tabs(tabs, self.max_tabs);
        if filtered.len() < 2 {
            return None;
        }
        let grid = grid_type.unwrap_or_else(|| "grid".to_string());
        let layout_tree = self.calculate_layout_tree(filtered.clone(), &grid);
        let data = SplitData {
            // JS splitTabs sets `groupId` from the DOM group element
            // (:1539/:1549) — DOM-side; the clean-room core leaves None,
            // host wiring fills it. B329.
            group_id: None,
            tabs: filtered,
            grid_type: grid,
            layout_tree,
        };
        self.data.push(data.clone());
        let _ = tab_index_to_use; // gBrowser.selectedTab = tabs[tabIndexToUse] ?? tabs[0]; DOM omitted
        self.data.last().cloned()
    }

    /// `removeTabFromGroup` clean-room `_data` core.
    /// No DOM/`resetTabState`/`gBrowser`/`#dispatchItemEvent`.
    pub fn remove_tab_from_group(&mut self, tab: &str, group_index: Option<usize>) {
        let group_index = match group_index {
            Some(i) => i,
            None => match self
                .data
                .iter()
                .position(|g| g.tabs.iter().any(|t| t == tab))
            {
                Some(i) => i,
                None => return,
            },
        };
        if group_index >= self.data.len() {
            return;
        } // groupIndex <0 no-op; no panic
        let tab_index = match self.data[group_index].tabs.iter().position(|t| t == tab) {
            Some(i) => i,
            None => return,
        };
        if self.data[group_index].tabs.len() < 3 {
            // remove all remaining + group; DOM reset omitted
            self.remove_group(group_index);
        } else {
            self.data[group_index].tabs.remove(tab_index);
            // resetTabState(tab,...) DOM omitted; gBrowser.ungroupTab omitted
            // applyGridLayout caller can invoke apply_grid_layout on layout_tree
        }
    }

    pub fn remove_group(&mut self, group_index: usize) {
        if group_index >= self.data.len() {
            return;
        }
        let idx = group_index as i64;
        if self.current_view == idx {
            // Original `deactivateCurrentSplitView()` -> `currentView = -1`.
            self.current_view = -1;
        } else if self.current_view > idx {
            self.current_view -= 1;
        }
        self.data.remove(group_index);
    }
}

/// Pure filtering from `splitTabs`: skip empties / `zen-empty-tab`, remove duplicates, cap `MAX_TABS`.
pub fn filter_split_tabs(tabs: Vec<String>, max_tabs: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tabs {
        if t.is_empty() {
            continue;
        }
        if t == "zen-empty-tab" {
            continue;
        }
        if out.iter().any(|x| *x == t) {
            continue;
        }
        out.push(t);
        if out.len() >= max_tabs {
            break;
        }
    }
    out
}

/// `applyGridToTabs` + `resetTabState`. no DOM.
pub fn split_view_tab_mark(splitter: &mut ZenViewSplitter, tab: &str, split_view: bool) {
    if split_view {
        splitter.split_view_tabs.insert(tab.to_string());
    } else {
        splitter.split_view_tabs.remove(tab);
    }
}

/// Requested effects from original `activateSplitView`; no DOM/gBrowser/event is fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitViewActivation {
    pub old_view: i64,
    pub new_view: i64,
    pub reset: bool,
    pub deactivate_current_split_view: bool,
    pub remove_splitters: bool,
    pub apply_grid_layout: bool,
    pub set_tabs_doc_shell_state: bool,
    pub toggle_wrapper_display: bool,
    pub split_view_activated: bool,
}

/// Clean-room `activateSplitView(splitData, reset=false)` core. `splitData` identity is `_data.indexOf(splitData)`; unknown data => `-1`
/// details: FUNCTIONS.md (activate_split_view).
#[must_use]
pub fn activate_split_view(
    splitter: &mut ZenViewSplitter,
    split_data: &SplitData,
    reset: bool,
) -> SplitViewActivation {
    let old_view = splitter.current_view;
    let new_view = splitter
        .data
        .iter()
        .position(|data| data == split_data)
        .map(|index| index as i64)
        .unwrap_or(-1);
    let deactivate_current_split_view = old_view >= 0 && old_view != new_view;
    if deactivate_current_split_view {
        splitter.current_view = -1;
    }
    splitter.current_view = new_view;
    splitter.apply_grid_to_tabs(&split_data.tabs);
    let apply_grid_layout = split_data.layout_tree.is_some();
    if let Some(layout_tree) = split_data.layout_tree {
        splitter.nodes.apply_grid_layout(layout_tree);
    }
    SplitViewActivation {
        old_view,
        new_view,
        reset,
        deactivate_current_split_view,
        remove_splitters: reset,
        apply_grid_layout,
        set_tabs_doc_shell_state: true,
        toggle_wrapper_display: true,
        split_view_activated: true,
    }
}

// B144: nsZenViewSplitter property-accessor cluster — the four
// getters of the class, appended as a SECOND impl block (end of
// file; zero line shift above). Clean-room ports; no original
// code copied. Probe: /tmp/opencode/b144_probe.js (P1–P6).

impl ZenViewSplitter {
    /// Clean-room port of the `tabBrowserPanel` getter
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1235`, Q2842 —
    /// size 3): the ambient tab-panel element passes VERBATIM
    /// through the seam (host reads gBrowser.tabpanels; no
    /// wrapping, NO falsy quirk — handle 0 passes as-is, probe
    /// P1b).
    pub fn tab_browser_panel(&self, get_tabpanels: impl FnOnce() -> u64) -> u64 {
        get_tabpanels()
    }

    /// Clean-room port of the `splitViewActive` getter
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1239`, Q2843 —
    /// size 3): `current_view >= 0` — INCLUSIVE boundary (0 IS
    /// active; the initializer -1 is inactive, probe P2). Pure
    /// field read — no seam.
    pub fn split_view_active(&self) -> bool {
        self.current_view >= 0
    }

    /// Clean-room port of the `canSplit` getter
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1249`, Q2844 —
    /// size 3): the EXACT single negation of the ambient
    /// hides-tabs-toolbar flag (seam: host reads
    /// gZenVerticalTabsManager; probe P3). The getter is LIVE —
    /// the `can_split` FIELD (the clean-room mirror consulted
    /// by create_empty_split) is NOT read here (field ≠ getter;
    /// the method and the field share a name legally — separate
    /// Rust namespaces).
    pub fn can_split(&self, hides_tabs_toolbar: impl FnOnce() -> bool) -> bool {
        !hides_tabs_toolbar()
    }

    /// Clean-room port of the `splitViewBrowsers` getter
    /// (`src/zen/split-view/ZenViewSplitter.mjs:2694`, Q2894 —
    /// size 6): the guard `current_view < 0` returns EMPTY —
    /// the EXACT COMPLEMENT of split_view_active (probe P5);
    /// otherwise each tab of the active group maps through the
    /// linked-browser seam (ONCE PER TAB, order preserved —
    /// probe P4b/P6; FnMut — N calls). LATENT: an out-of-range
    /// current_view would THROW in JS (undefined.tabs) — the
    /// port is TOTAL-by-contract (host invariant: current_view
    /// is a valid split index) → empty (probe P4d; FINDINGS).
    pub fn split_view_browsers(&self, mut get_linked_browser: impl FnMut(&str) -> u64) -> Vec<u64> {
        if self.current_view < 0 {
            return Vec::new();
        }
        match self.data.get(self.current_view as usize) {
            Some(group) => group
                .tabs
                .iter()
                .map(|tab| get_linked_browser(tab))
                .collect(),
            None => Vec::new(),
        }
    }
}

/// Clean-room port: the generic field swap (`_swapField(fieldName,
/// obj1, obj2)` — the leading-`_` convention DROPPED, B171/B202
/// precedent — `src/zen/split-view/ZenViewSplitter.mjs:1111`, Q2835
/// — size 5): `const swap = obj1[fieldName];
/// obj1[fieldName] = obj2[fieldName]; obj2[fieldName] = swap;` — the
/// FOUR-step order (probe P1 witness: read1 → read2 → write1 →
/// write2; the swapped value flows read1 → write2). The field-name
/// passthrough and the object handles are host-resolved; both seams
/// run TWICE (FnMut + mut — the B202/E0382 lesson).
pub fn swap_field(
    field_name: &str,
    obj1: u64,
    obj2: u64,
    mut read_field: impl FnMut(u64, &str) -> String,
    mut write_field: impl FnMut(u64, &str, String),
) {
    // JS: const swap = obj1[fieldName]; — FIRST read.
    let swap = read_field(obj1, field_name);
    // JS: obj1[fieldName] = obj2[fieldName]; — SECOND read, then the
    // FIRST write (obj1 receives obj2's value).
    let other = read_field(obj2, field_name);
    write_field(obj1, field_name, other);
    // JS: obj2[fieldName] = swap; — the SECOND write (obj2 receives
    // the value read FIRST — the swap completes).
    write_field(obj2, field_name, swap);
}

/// Clean-room port: the custom-item event dispatcher
/// (`#dispatchItemEvent(eventName, item)` — the leading-`#` private
/// convention DROPPED, B171 — `src/zen/split-view/
/// ZenViewSplitter.mjs:1144`, Q2837 — size 8): `const event = new
/// CustomEvent(eventName, { detail: { item }, bubbles: true,
/// cancelable: false }); item.dispatchEvent(event);` — the
/// CustomEvent CONSTRUCTION (detail-wrapping + the flag pair) is
/// host-side; the port forwards the event name + the item handle +
/// the VERBATIM flag pair `true`/`false` (bubbles=true,
/// cancelable=false — probe P2 witness).
pub fn dispatch_item_event(
    item: u64,
    event_name: &str,
    dispatch_event: impl FnOnce(u64, &str, bool, bool),
) {
    // JS: new CustomEvent(eventName, { detail: { item }, bubbles:
    // true, cancelable: false }) + item.dispatchEvent(event) — the
    // construction is host-side; the port carries the VERBATIM flag
    // pair to the dispatch seam.
    dispatch_event(item, event_name, true, false);
}

/// Clean-room port: the container mouse-listener attacher
/// (`styleContainer(container)` — `src/zen/split-view/
/// ZenViewSplitter.mjs:1889`, Q2869 — size 3):
/// `container.addEventListener("mousedown", this.handleTabEvent);`
/// — the VERBATIM event name `mousedown` lives in the port (probe
/// P3); the `handleTabEvent` method reference is host-resolved (the
/// seam receives the container handle + the event name).
pub fn style_container(container: u64, add_event_listener: impl FnOnce(u64, &str)) {
    // JS: container.addEventListener("mousedown", this.handleTabEvent);
    // — the event literal is VERBATIM (lowercase, single word).
    add_event_listener(container, "mousedown");
}

/// Clean-room port: the container-style restorer
/// (`resetContainerStyle(container, removeDeckSelected = false)` —
/// `src/zen/split-view/ZenViewSplitter.mjs:2026`, Q2872 — size 6):
/// `container.removeAttribute("zen-split"); if (removeDeckSelected)
/// { container.classList.remove("deck-selected"); }` — the attribute
/// leg runs UNCONDITIONALLY with the VERBATIM name `zen-split`; the
/// class leg is GUARDED by the default-off flag (probe P4: off → 1
/// literal, on → 2 literals; the default `false` is the host-side
/// parameter default, the port takes the resolved bool).
pub fn reset_container_style(
    container: u64,
    remove_deck_selected: bool,
    remove_attribute: impl FnOnce(u64, &str),
    class_list_remove: impl FnOnce(u64, &str),
) {
    // JS: container.removeAttribute("zen-split"); — UNCONDITIONAL,
    // the attribute literal is VERBATIM (hyphenated).
    remove_attribute(container, "zen-split");
    // JS: if (removeDeckSelected) { container.classList.remove(
    // "deck-selected"); } — the guard gates the second literal.
    if remove_deck_selected {
        class_list_remove(container, "deck-selected");
    }
}

/// Clean-room port: the computed-style flush reader (`#flushStyle()`
/// — the leading-`#` private convention DROPPED, B171 —
/// `src/zen/split-view/ZenViewSplitter.mjs:2583`, Q2889 — size 3):
/// `return window.getComputedStyle(this.tabBrowserPanel).
/// transitionProperty;` — the getComputedStyle resolution AND the
/// `tabBrowserPanel` element read are host-side (the seam IS the
/// resolved `transitionProperty` string — documented wiring, the
/// B201 check_permit_unload forwarding shape; probe P5).
pub fn flush_style(get_computed_transition_property: impl FnOnce() -> String) -> String {
    // JS: window.getComputedStyle(this.tabBrowserPanel).transitionProperty
    // — the host resolves the panel + the computed style; the port
    // forwards the property string.
    get_computed_transition_property()
}

/// Clean-room port: the side mirror (`_oppositeSide(side)` — the
/// leading-`_` convention DROPPED, the B171/B202 module precedent
/// (`_swapField` -> `swap_field` Q2835) — `src/zen/split-view/
/// ZenViewSplitter.mjs:990-999`, Q2831 — size 10, SYNC, dom=no
/// ffi=no). The PURE lookup over the VERBATIM `OPPOSITE_SIDES` map
/// (the B308 MODIFIERS/LINK_ACTIONS constants-verbatim precedent):
/// the map is CONSTRUCTED PER CALL in JS — the Rust `const` array
/// is observationally identical (the string values are immutable).
/// QUIRKS (probe b313_probe.js 33/33 — Node v24 host-language
/// reimplementation, pairs with `calculate_hover_side`): (1) the
/// four sides map to their mirrors (top<->bottom, left<->right —
/// probe O1); (2) an UNKNOWN side yields JS `undefined` — the Rust
/// `Option<&'static str>` None (the LOOSE-guard convention folds
/// null+undefined into None, B258 precedent; "center" — the
/// calculateHoverSide fallback — is the realistic unknown, probe
/// O2); (3) the keys are CASE-SENSITIVE JS object properties
/// (probe O3); (4) PROTOTYPE keys ("toString"/"constructor" —
/// the object literal inherits Object.prototype) yield the
/// INHERITED values in JS, NOT undefined (probe O4 records the JS
/// truth) — OUTSIDE the port domain: the realistic `side` input is
/// a calculateHoverSide output (the five literals left/right/top/
/// bottom/center); the divergence is RECORDED, not modelled
/// (the quirks-not-fixed rule).
pub fn opposite_side(side: &str) -> Option<&'static str> {
    // JS: const OPPOSITE_SIDES = { top: "bottom", bottom: "top",
    //     left: "right", right: "left" }; — VERBATIM (key order
    //     irrelevant: the keys are unique).
    const OPPOSITE_SIDES: [(&str, &str); 4] = [
        ("top", "bottom"),
        ("bottom", "top"),
        ("left", "right"),
        ("right", "left"),
    ];
    // JS: return OPPOSITE_SIDES[side]; — the lookup; a missing key
    //     yields undefined -> None.
    OPPOSITE_SIDES
        .iter()
        .find(|(key, _)| *key == side)
        .map(|(_, value)| *value)
}

/// Clean-room port: the hover-side classifier (`calculateHoverSide
/// (x, y, elementRect)` — `src/zen/split-view/ZenViewSplitter.mjs:
/// 1001-1018`, Q2832 — size 19, SYNC, dom=no ffi=no). The PURE
/// geometry: the pointer (x, y) against the element rect with the
/// `_edgeHoverSize` percentage band — the host state rides as a
/// PARAMETER (the B308 ACCEL host-state precedent). The rect is
/// the DOMRect 4-tuple (left, top, width, height — the convention);
/// right = left + width / bottom = top + height are DERIVED (the
/// DOMRect relation — the probe mirror constructs the same way, so
/// the f64 round-trip `(right - left)` matches the JS operand-for-
/// operand). QUIRKS (probe b313_probe.js 33/33 — Node v24
/// host-language reimplementation): (1) the check ORDER left ->
/// right -> top -> bottom -> center (probe H5/H6: an x-hit wins
/// over a y-hit); (2) the <= vs > ASYMMETRY — the left/top bounds
/// are INCLUSIVE (`x <= left + h`), the right/bottom bounds are
/// STRICT (`x > right - h`) — a point exactly ON the right bound
/// is NOT "right" (probe H3/H4); (3) the band size scales by
/// `edge / 100` (probe H7: edge=20 doubles the band; H8: edge=0
/// collapses it — only the exact edges match); (4) the fallback
/// is the "center" literal (probe H2); (5) the literals
/// "left"/"right"/"top"/"bottom"/"center" are VERBATIM; (6) the
/// fractional-input domain rides the f64 arithmetic (probe H11).
/// The SIBLING of `opposite_side` — the same drop-zone resize flow
/// (`ZenViewSplitter.mjs:941-955`: the hover side feeds
/// `_oppositeSide`).
pub fn calculate_hover_side(
    x: f64,
    y: f64,
    element_rect: (f64, f64, f64, f64),
    edge_hover_size: f64,
) -> &'static str {
    // JS: elementRect — the DOMRect 4-tuple (left, top, width,
    //     height — the convention); the derived bounds:
    let (rect_left, rect_top, rect_width, rect_height) = element_rect;
    let rect_right = rect_left + rect_width;
    let rect_bottom = rect_top + rect_height;
    // JS: const hPixelHoverSize = ((elementRect.right -
    //     elementRect.left) * this._edgeHoverSize) / 100;
    let h_pixel_hover_size = ((rect_right - rect_left) * edge_hover_size) / 100.0;
    // JS: const vPixelHoverSize = ((elementRect.bottom -
    //     elementRect.top) * this._edgeHoverSize) / 100;
    let v_pixel_hover_size = ((rect_bottom - rect_top) * edge_hover_size) / 100.0;
    // JS: if (x <= elementRect.left + hPixelHoverSize) { return "left"; }
    if x <= rect_left + h_pixel_hover_size {
        return "left";
    }
    // JS: if (x > elementRect.right - hPixelHoverSize) { return "right"; }
    if x > rect_right - h_pixel_hover_size {
        return "right";
    }
    // JS: if (y <= elementRect.top + vPixelHoverSize) { return "top"; }
    if y <= rect_top + v_pixel_hover_size {
        return "top";
    }
    // JS: if (y > elementRect.bottom - vPixelHoverSize) { return "bottom"; }
    if y > rect_bottom - v_pixel_hover_size {
        return "bottom";
    }
    // JS: return "center";
    "center"
}

/// Clean-room port: the split-view drop-side classifier
/// (`_calculateDropSide(event, panelsRect)`,
/// `src/zen/split-view/ZenViewSplitter.mjs:288-325`, Q2820 — size
/// 38; POOL-FILTER RECONSIDERATION #4 batch — B384 step-0 triage of
/// the ZenViewSplitter size>20 tier: getSplitters Q2866 (Map
/// mutation + createSplitter DOM generation), useTabsToSplit Q2852
/// (gBrowser.duplicateTab FFI + in-place mutation), _getSplitView-
/// Group Q2880 (gBrowser.addTabGroup FFI + DOM attrs) REJECTED): the
/// PURE geometry — the pointer (clientX, clientY) against the panels
/// rect with the quarter-width/height bands: the four edges
/// (left/right/top/bottom — the array ORDER is the tie-break) each
/// carry dist (the pointer-to-edge distance) + threshold (a quarter
/// of the rect width/height); the walk keeps the SMALLEST dist among
/// the edges with `dist < threshold`; the answer is the winning side
/// or null. CARRIER (the `calculate_hover_side` Q2832 HOUSE precedent
/// — the sibling side-classifier): the DOMRect 4-tuple (left, top,
/// width, height); right = left + width / bottom = top + height
/// DERIVED (the DOMRect relation — the caller :379 builds the rect via
/// getBoundingClientRect(), so the relation holds; the probe mirror
/// constructs the same way). The host state (event.clientX/clientY +
/// the rect) rides as PARAMETERS (the B308 host-state precedent).
/// NAMING: the leading underscore is DROPPED (the split_view house
/// convention — `_oppositeSide` -> `opposite_side`; canonical_name
/// strips it anyway — the B378 mirror). QUIRKS (probe b384_probe.js
/// 12/12 — Node v24 host-language reimplementation): (1) the check is
/// the closest-edge walk with the STRICT < on BOTH the threshold AND
/// the min-dist — an edge exactly ON its threshold is EXCLUDED (probe
/// P9); (2) TIES go to the FIRST edge in array order (left, right,
/// top, bottom — the strict < on the min-dist — probe P6/P10);
/// (3) NEGATIVE distances (the pointer OUTSIDE the rect) PASS the
/// threshold check (negative < positive) AND < Infinity — the
/// outside point COUNTS (probe P7); (4) for outside points the walk
/// picks the SMALLEST dist = the MOST NEGATIVE = the FURTHEST-
/// OUTSIDE edge, NOT the nearest (probe P8 — the quirk; UNREACHABLE
/// in practice: the caller :382-388 guards the 10px margin BEFORE the
/// call); (5) the literals "left"/"right"/"top"/"bottom" are VERBATIM
/// (the B115 precedent); (6) null (no edge qualifies) -> None (the
/// B258 loose-guard convention folds null+undefined into None); (7)
/// the fractional-input domain rides the f64 arithmetic (probe P11).
#[must_use]
pub fn calculate_drop_side(
    client_x: f64,
    client_y: f64,
    panels_rect: (f64, f64, f64, f64),
) -> Option<&'static str> {
    // JS: const { width, height } = panelsRect; — the DOMRect 4-tuple
    //     (left, top, width, height — the calculate_hover_side
    //     convention); the derived bounds (the DOMRect relation):
    let (rect_left, rect_top, rect_width, rect_height) = panels_rect;
    let rect_right = rect_left + rect_width;
    let rect_bottom = rect_top + rect_height;
    // JS: const quarterWidth = width / 4; const quarterHeight =
    //     height / 4;
    let quarter_width = rect_width / 4.0;
    let quarter_height = rect_height / 4.0;
    // JS: const edges = [ {side:"left", dist, threshold}, {right},
    //     {top}, {bottom} ]; — the array ORDER is the tie-break (the
    //     strict < on the min-dist keeps the FIRST of equal dists).
    let edges: [(&'static str, f64, f64); 4] = [
        ("left", client_x - rect_left, quarter_width),
        ("right", rect_right - client_x, quarter_width),
        ("top", client_y - rect_top, quarter_height),
        ("bottom", rect_bottom - client_y, quarter_height),
    ];
    // JS: let closestEdge = null; let minDist = Infinity;
    let mut closest_edge: Option<&'static str> = None;
    let mut min_dist = f64::INFINITY;
    // JS: for (const edge of edges) { if (edge.dist < edge.threshold
    //     && edge.dist < minDist) { minDist = edge.dist;
    //     closestEdge = edge; } }
    for (side, dist, threshold) in edges {
        if dist < threshold && dist < min_dist {
            min_dist = dist;
            closest_edge = Some(side);
        }
    }
    // JS: return closestEdge ? closestEdge.side : null;
    closest_edge
}

/// Clean-room port: the context-menu split-view share action
/// (`contextShareSplitView()`, `src/zen/split-view/
/// ZenViewSplitter.mjs:1296-1301`, Q2847 — size 6, SYNC, dom=no
/// ffi=no): `const group = TabContextMenu.contextTab?.group;
/// if (group?.hasAttribute("split-view-group")) {
/// gZenShareManager.shareSplitView(group); }`. The FIRST `?.` chain
/// (`TabContextMenu.contextTab?.group`) resolves HOST-SIDE — the
/// Q2768 `context_share_workspace` precedent (the
/// `#contextMenuData?.` optional chain rides as a resolved
/// Option; None = the context tab or its group is absent). The
/// SECOND `?.` chain (`group?.hasAttribute(...)`) is the GUARD —
/// the port keeps it: a null/undefined group skips the attribute
/// read WITHOUT calling it (the short-circuit mirror; the B310/B311
/// `and_then` family logic, expressed as the `if let` + guard pair
/// — the B252 guard-then-leg shape). The attribute literal
/// `"split-view-group"` lives IN the port (the B115 selector-
/// template precedent); the `gZenShareManager.shareSplitView` leg
/// rides host-side (the Q2768 shareSpace precedent — the seam
/// receives the resolved group handle). QUIRKS (probe
/// b314_probe.js 13/13 — Node v24 host-language reimplementation,
/// FIRST run): (1) the group handle rides VERBATIM into the share
/// leg (probe P1/P8); (2) the share call happens AT MOST ONCE —
/// there is no loop (probe P7); (3) the attribute read is called
/// EXACTLY ONCE when the group is present (probe P6); (4) the
/// literal is passed EXACTLY (probe P5); (5) the null/undefined
/// group short-circuits BOTH legs (probe P3/P4/P10).
pub fn context_share_split_view(
    context_group: Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    share_split_view: impl FnOnce(u64),
) {
    // JS: const group = TabContextMenu.contextTab?.group; — chain 1
    //     host-resolved (None = the context tab or its group absent).
    // JS: if (group?.hasAttribute("split-view-group")) {
    //     — chain 2 short-circuits: None skips BOTH legs (P3/P4).
    if let Some(group) = context_group {
        // JS: the attribute literal — VERBATIM (B115 precedent).
        if has_attribute(group, "split-view-group") {
            // JS: gZenShareManager.shareSplitView(group); — the
            //     handle rides VERBATIM (P1); AT MOST ONE call (P7).
            share_split_view(group);
        }
    }
}

// ---------------------------------------------------------------------------
// B329 (2026-12-19): node-tree operations + session serialization
// (ZenViewSplitter.mjs — handleTabClose/swapNodes/splitIntoNode/
// addTabToSplit/storeDataForSessionStore/serializeNode/
// canOpenLinkInSplitView). Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Serialized node tree for the session store (B329 — `serializeNode`
/// closure, `src/zen/split-view/ZenViewSplitter.mjs:2452-2467`, Q2882).
/// Wire keys VERBATIM via serde (the sync-model camelCase precedent,
/// `src/zen/sync/model.rs:311-314`): leaf → `{"type":"leaf","tabId",
/// "sizeInParent"}` (:2454-2458); splitter → `{"type":"splitter",
/// "direction","sizeInParent","children"}` (:2460-2465).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum SerializedNode {
    /// JS `{ type: "leaf", tabId, sizeInParent }` — `node.tab` truthy
    /// branch (:2453-2458). Arena mirror: `Node::Leaf` with a tab.
    #[serde(rename = "leaf", rename_all = "camelCase")]
    Leaf { tab_id: String, size_in_parent: f32 },
    /// JS `{ type: "splitter", direction, sizeInParent, children }` —
    /// the `node.tab` falsy branch (:2460-2465; splitter `.tab = null`
    /// — `super(null, size)` :47). Recursive `children` via
    /// `serializeNode` (:2464).
    #[serde(rename = "splitter", rename_all = "camelCase")]
    Splitter {
        direction: String,
        size_in_parent: f32,
        children: Vec<SerializedNode>,
    },
}

/// Serialized session-store group (B329 — `storeDataForSessionStore`,
/// `src/zen/split-view/ZenViewSplitter.mjs:2451-2478`, Q2881). Wire
/// keys VERBATIM: `groupId`/`gridType`/`layoutTree`/`tabs` (:2471-2474).
/// `group_id` None (JS `undefined` — createEmptySplit groups) is
/// OMITTED from the wire (serde skip — JS `undefined` keys drop).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerializedGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub grid_type: String,
    pub layout_tree: SerializedNode,
    pub tabs: Vec<String>,
}

/// Clean-room port: the `serializeNode` closure
/// (`src/zen/split-view/ZenViewSplitter.mjs:2452-2467`, Q2882 — size
/// 16): `if (node.tab) { return { type: "leaf", tabId: node.tab.id,
/// sizeInParent }; } return { type: "splitter", direction, sizeInParent,
/// children: node._children.map(serializeNode) };`. JS checks
/// `node.tab` TRUTHINESS — the arena mirror is the variant match:
/// `Node::Leaf` with `Some(tab)` is the truthy mirror (splitter `.tab = null`
/// — `super(null, size)` :47 — lands in the splitter branch). QUIRK:
/// a standalone `Node::Leaf` with `None` tab (unreachable —
/// `add_leaf` always sets `Some`) falls through to the splitter
/// branch with an empty direction, mirroring the JS falsy-tab path.
/// `tabId: node.tab.id` — the Rust tab IS the id (the existing
/// model adaptation, `split_tabs` port comment).
fn serialize_node(nodes: &ZenViewSplitterNodes, index: usize) -> SerializedNode {
    let node = &nodes.nodes[index];
    if let Node::Leaf(l) = node {
        if l.tab.is_some() {
            // JS :2454-2458 — leaf branch, tabId + sizeInParent.
            return SerializedNode::Leaf {
                tab_id: l.tab.clone().unwrap_or_default(),
                size_in_parent: l.size_in_parent,
            };
        }
    }
    // JS :2460-2465 — splitter branch: direction + sizeInParent +
    // recursive children (node._children.map, :2464).
    SerializedNode::Splitter {
        direction: node.direction().unwrap_or_default().to_string(),
        size_in_parent: node.size_in_parent(),
        children: node
            .children_indices()
            .iter()
            .map(|&c| serialize_node(nodes, c))
            .collect(),
    }
}

impl ZenViewSplitter {
    /// Clean-room port: `handleTabClose`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:157-170`, Q2815 —
    /// size 13): `const tab = event.target; if (tab ===
    /// this._lastOpenedTab) { this._lastOpenedTab = null; } const
    /// groupIndex = this._data.findIndex(group => group.tabs.
    /// includes(tab)); if (groupIndex < 0) { return; }
    /// this.removeTabFromGroup(tab, groupIndex, { forUnsplit: true });`.
    /// The event target rides host-extracted (the `&str` tab handle).
    /// The CLEAR happens BEFORE the find (probe H3: a match clears
    /// even when the tab is absent from `_data`). The `{ forUnsplit:
    /// true }` options object feeds the DONE `remove_tab_from_group`
    /// port (the flag rides its DOM-omitted `resetTabState` leg —
    /// B328 `reset_tab_state` precedent). QUIRKS (probe b329_probe.js
    /// 83/83 — Node host-language reimplementation, FIRST run after
    /// two expectation fixes — lesson 10): (1) findIndex `-1` →
    /// early return, no removal (H7); (2) 3-tab group → the splice
    /// branch inside `remove_tab_from_group` keeps the group (H5);
    /// (3) `forUnsplit` VERBATIM `true` (H8).
    pub fn handle_tab_close(&mut self, tab: &str) {
        // JS :159-161 — the clear happens FIRST, before the find.
        if self.last_opened_tab.as_deref() == Some(tab) {
            self.last_opened_tab = None;
        }
        // JS :162 — findIndex(group => group.tabs.includes(tab)).
        let group_index = match self
            .data
            .iter()
            .position(|g| g.tabs.iter().any(|t| t == tab))
        {
            Some(i) => i,
            // JS :163-165 — groupIndex < 0 → return.
            None => return,
        };
        // JS :166-168 — removeTabFromGroup(tab, groupIndex,
        // { forUnsplit: true }); the DONE port consumes the call.
        self.remove_tab_from_group(tab, Some(group_index));
    }

    /// Clean-room port: `swapNodes`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1060-1071`, Q2833 —
    /// size 10): `this._swapField("sizeInParent", node1, node2); const
    /// node1Idx = node1.parent.children.indexOf(node1); const node2Idx
    /// = node2.parent.children.indexOf(node2); node1.parent.
    /// children[node1Idx] = node2; node2.parent.children[node2Idx] =
    /// node1; this._swapField("parent", node1, node2);`. ARENA
    /// adaptation: the fields are native (the generic string-seam
    /// `swap_field` — `_swapField` port — serves host-side JS objects;
    /// arena indices own `size_in_parent`/`parent` directly). The JS
    /// SEQUENTIAL-ASSIGN order is mirrored EXACTLY: both indices are
    /// computed BEFORE any mutation (:1063-1064), then `children[i1] =
    /// node2` (:1065) BEFORE `children[i2] = node1` (:1066) — the
    /// same-parent case mutates ONE vec sequentially (probe S3:
    /// [x,y,z] swap 0-2 → [z,y,x]; S7: adjacent 1-2 → [q1,q3,q2]).
    /// QUIRK: JS reads `node1.parent.children` WITHOUT a null check —
    /// a parentless node throws; the port mirrors via `expect`
    /// (callers guarantee parents — probe S1-S7).
    pub fn swap_nodes(&mut self, node1: usize, node2: usize) {
        // JS :1061 — _swapField("sizeInParent", node1, node2):
        // read-read-write-write (the swap_field port ordering).
        let s1 = self.nodes.nodes[node1].size_in_parent();
        let s2 = self.nodes.nodes[node2].size_in_parent();
        *self.nodes.nodes[node1].size_in_parent_mut() = s2;
        *self.nodes.nodes[node2].size_in_parent_mut() = s1;
        // JS :1063-1064 — BOTH indices computed BEFORE mutation.
        let p1 = self.nodes.nodes[node1]
            .parent()
            .expect("swap_nodes: node1 must have a parent");
        let p2 = self.nodes.nodes[node2]
            .parent()
            .expect("swap_nodes: node2 must have a parent");
        let i1 = self.nodes.nodes[p1]
            .children_indices()
            .iter()
            .position(|&c| c == node1)
            .expect("swap_nodes: node1 must be in parent children");
        let i2 = self.nodes.nodes[p2]
            .children_indices()
            .iter()
            .position(|&c| c == node2)
            .expect("swap_nodes: node2 must be in parent children");
        // JS :1065-1066 — sequential assignment; same parent = one vec.
        if p1 == p2 {
            let mut ch = self.nodes.nodes[p1].children_indices();
            ch[i1] = node2;
            ch[i2] = node1;
            self.nodes.set_children(p1, ch);
        } else {
            let mut ch1 = self.nodes.nodes[p1].children_indices();
            ch1[i1] = node2;
            self.nodes.set_children(p1, ch1);
            let mut ch2 = self.nodes.nodes[p2].children_indices();
            ch2[i2] = node1;
            self.nodes.set_children(p2, ch2);
        }
        // JS :1068 — _swapField("parent", node1, node2).
        self.nodes.nodes[node1].set_parent(Some(p2));
        self.nodes.nodes[node2].set_parent(Some(p1));
    }

    /// Clean-room port: `splitIntoNode`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1078-1109`, Q2834 —
    /// size 32): direction/position by `side` (left/right → "row",
    /// else "column"; left/top → 0, else 1 — :1079-1081); SAME
    /// direction as `node.parent?.direction` → reuse the parent and
    /// its `sizeInParent` (:1083-1085); ELSE a NEW split node sized
    /// `node.sizeInParent` (:1088) that takes the node's place in the
    /// old parent's children (:1090-1092) — or, for a PARENTLESS root,
    /// replaces the owning group's `layoutTree` (:1094-1095, throws
    /// when no group owns the node) — then `newParent.addChild(node)`
    /// with the DEFAULT prepend=true (:1097). Sizes: node →
    /// `(1-sizeOfInsertedNode)*nodeSize`, insert → `nodeSize*
    /// sizeOfInsertedNode` (:1099-1100). Insert: `splice(index +
    /// splitPosition, 0, nodeToInsert)` (:1103) + parent link (:1104).
    /// QUIRKS (probe b329_probe.js 83/83): (1) `node.parent?.` optional
    /// chaining — a parentless node takes the viewData branch (I6);
    /// (2) a parent WITHOUT direction (leaf parent) — `?.direction`
    /// undefined is-not-equal splitDirection → the NEW-split branch; (3) JS
    /// `children.indexOf` `-1` would `splice(-1+pos)` — unreachable
    /// (the node is a child by construction; the port `expect`s);
    /// (4) JS `children[-1] = x` on a missing index creates a string
    /// key — the port skips (unreachable, no string-keyed arrays).
    pub fn split_into_node(
        &mut self,
        node: usize,
        node_to_insert: usize,
        side: &str,
        size_of_inserted_node: f32,
    ) {
        // JS :1079-1080 — side === "left" || "right" ? "row" : "column".
        let split_direction = if side == "left" || side == "right" {
            "row"
        } else {
            "column"
        };
        // JS :1081 — side === "left" || "top" ? 0 : 1.
        let split_position = if side == "left" || side == "top" {
            0
        } else {
            1
        };
        // JS :1083 — node.parent?.direction (optional chaining).
        let parent = self.nodes.nodes[node].parent();
        let parent_direction =
            parent.and_then(|p| self.nodes.nodes[p].direction().map(String::from));
        // A Some direction REQUIRES a Some parent (and_then over None →
        // None) — the guard mirrors `splitDirection === node.parent?
        // .direction`.
        let same_direction = parent_direction.as_deref() == Some(split_direction);
        let (node_size, new_parent) = if same_direction {
            // JS :1084-1085 — reuse parent + its sizeInParent.
            (
                self.nodes.nodes[node].size_in_parent(),
                parent.expect("split_into_node: direction implies parent"),
            )
        } else {
            // JS :1087-1097 — new split node.
            let node_size = 100.0;
            let node_current_size = self.nodes.nodes[node].size_in_parent();
            // JS :1088 — new nsSplitNode(splitDirection, node.sizeInParent).
            let new_parent = self.nodes.add_split(split_direction, node_current_size);
            match parent {
                Some(p) => {
                    // JS :1090 — newParent.parent = node.parent.
                    self.nodes.nodes[new_parent].set_parent(Some(p));
                    // JS :1091-1092 — replace node with newParent at its
                    // index in the old parent's children. QUIRK: JS
                    // `children[-1] = x` on a missing index creates a
                    // string key — the port skips (unreachable: the
                    // node is a child by construction).
                    if let Some(pos) = self.nodes.nodes[p]
                        .children_indices()
                        .iter()
                        .position(|&c| c == node)
                    {
                        let mut ch = self.nodes.nodes[p].children_indices();
                        ch[pos] = new_parent;
                        self.nodes.set_children(p, ch);
                    }
                }
                // JS :1094-1095 — viewData.layoutTree = newParent;
                // Object.values(_data).find(s => s.layoutTree === node)
                // — undefined viewData THROWS (the port `expect`s).
                None => {
                    let pos = self
                        .data
                        .iter()
                        .position(|s| s.layout_tree == Some(node))
                        .expect("split_into_node: root node must belong to a data group");
                    self.data[pos].layout_tree = Some(new_parent);
                }
            }
            // JS :1097 — newParent.addChild(node) — DEFAULT prepend=true.
            self.nodes.add_child(new_parent, node, true);
            (node_size, new_parent)
        };
        // JS :1099-1100 — the size pair.
        *self.nodes.nodes[node].size_in_parent_mut() = (1.0 - size_of_inserted_node) * node_size;
        *self.nodes.nodes[node_to_insert].size_in_parent_mut() = node_size * size_of_inserted_node;
        // JS :1102-1104 — splice(index + splitPosition, 0, nodeToInsert)
        // + parent link. index ≥ 0 guaranteed (the node is a child);
        // index + splitPosition ≤ len (Vec::insert at len = push).
        let mut ch = self.nodes.nodes[new_parent].children_indices();
        let index = ch
            .iter()
            .position(|&c| c == node)
            .expect("split_into_node: node must be a child of newParent");
        ch.insert(index + split_position, node_to_insert);
        self.nodes.set_children(new_parent, ch);
        // JS :1104 — nodeToInsert.parent = newParent.
        self.nodes.nodes[node_to_insert].set_parent(Some(new_parent));
    }

    /// Clean-room port: `addTabToSplit`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:1570-1575`, Q2854 —
    /// size 5): `const reduce = splitNode.children.length /
    /// (splitNode.children.length + 1); splitNode.children.forEach(c =>
    /// (c.sizeInParent *= reduce)); splitNode.addChild(new
    /// nsSplitLeafNode(tab, (1 - reduce) * 100), prepend);`. The
    /// existing children are scaled BEFORE the new leaf (the leaf is
    /// NOT scaled — probe A5). MODEL adaptation: the arena sizes are
    /// `f32` (JS float64) — the arithmetic mirrors the JS expression
    /// order; tests pin the f32 results. QUIRKS (probe b329_probe.js
    /// 83/83): (1) 0 children → reduce 0, leaf takes 100 (A3);
    /// (2) `prepend` default true → unshift (A1), false → push (A4);
    /// (3) the leaf parent link rides `add_child` (A1).
    pub fn add_tab_to_split(&mut self, tab: String, split_node: usize, prepend: bool) {
        // JS :1571 — reduce = n / (n + 1).
        let children = self.nodes.nodes[split_node].children_indices();
        let n = children.len();
        let reduce = n as f32 / (n + 1) as f32;
        // JS :1572 — scale the EXISTING children (the leaf comes after).
        for &c in &children {
            *self.nodes.nodes[c].size_in_parent_mut() *= reduce;
        }
        // JS :1573 — new nsSplitLeafNode(tab, (1 - reduce) * 100) +
        // addChild(leaf, prepend) — the arena pair.
        let leaf_idx = self.nodes.add_leaf(tab, (1.0 - reduce) * 100.0);
        self.nodes.add_child(split_node, leaf_idx, prepend);
    }

    /// Clean-room port: `storeDataForSessionStore`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:2451-2478`, Q2881 —
    /// size 28): `return this._data.map(group => { const serializedTree
    /// = serializeNode(group.layoutTree); return { groupId:
    /// group.groupId, gridType: group.gridType, layoutTree:
    /// serializedTree, tabs: group.tabs.map(tab => tab.id) }; });`.
    /// MODEL adaptation: the Rust tabs ARE the ids (the existing
    /// `split_tabs` port comment) — `.map(tab => tab.id)` is a clone.
    /// QUIRK: JS `serializeNode(undefined)` THROWS — a group without
    /// a layout tree mirrors via `expect`. The `groupId` undefined
    /// passthrough (createEmptySplit groups) rides `Option` + serde
    /// skip (probe St7). Probe b329_probe.js 83/83.
    pub fn store_data_for_session_store(&self) -> Vec<SerializedGroup> {
        self.data
            .iter()
            .map(|group| {
                // JS :2470 — serializeNode(group.layoutTree).
                let layout_tree = serialize_node(
                    &self.nodes,
                    group
                        .layout_tree
                        .expect("store_data_for_session_store: group must have a layout tree"),
                );
                SerializedGroup {
                    // JS :2471-2474 — the four verbatim keys.
                    group_id: group.group_id.clone(),
                    grid_type: group.grid_type.clone(),
                    layout_tree,
                    tabs: group.tabs.clone(),
                }
            })
            .collect()
    }

    /// Clean-room port: `canOpenLinkInSplitView`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:2567-2580`, Q2888 —
    /// size 14): `if (!this.canSplit) { return false; } const
    /// currentView = this.currentView; if (currentView < 0) { return
    /// true; } const group = this._data[currentView]; if (!group ||
    /// group.tabs.length >= this.MAX_TABS) { return false; } return
    /// true;`. MAX_TABS = 4 VERBATIM (field init `:87` — the Rust
    /// `max_tabs` default). QUIRKS (probe b329_probe.js 83/83):
    /// (1) `_data[currentView]` out of bounds → undefined → false
    /// (C5); (2) `currentView < 0` is NOT only `-1` (C8: -2 → true);
    /// (3) an EMPTY group (0 tabs) passes the length check (C6).
    pub fn can_open_link_in_split_view(&self) -> bool {
        // JS :2568-2570 — the canSplit gate.
        if !self.can_split {
            return false;
        }
        // JS :2571-2574 — currentView < 0 → true.
        let current_view = self.current_view;
        if current_view < 0 {
            return true;
        }
        // JS :2575 — _data[currentView]; undefined when out of bounds.
        let group = self.data.get(current_view as usize);
        // JS :2576-2578 — !group || tabs.length >= MAX_TABS → false.
        if group.is_none_or(|g| g.tabs.len() >= self.max_tabs) {
            return false;
        }
        // JS :2579.
        true
    }
}

// B365: the connected split-view pair (call-graph): Q2855
// updateSplitView (:1581) DELEGATES to Q2856
// deactivateCurrentSplitView (:1602) in branch 2; both appended
// as FREE FUNCTIONS at the end of the file (zero line shift
// above — the B144 precedent). The DOM legs ride as EFFECT
// FLAGS (the SplitViewActivation precedent — no DOM/gBrowser/
// event is fabricated). Clean-room ports; no original code
// copied. Probe: /tmp/opencode/b365_probe.js (20/20).

/// Requested effects from original `deactivateCurrentSplitView`;
/// no DOM/gBrowser/event is fabricated. The eight leg flags
/// mirror the DOM legs in JS order (:1606-1621); the guard
/// (`currentView < 0`, :1603-1605) answers NONE instead.
/// `remove_deck_selected` is the host-facing echo of the JS
/// options parameter (:1602 — it rides the host-side
/// resetContainerStyle leg at :1609; the live host caller is
/// `ZenGlanceManager.mjs:1931` with `removeDeckSelected: true`)
/// — the SplitViewActivation `reset` precedent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitViewDeactivation {
    /// JS :1606 — setTabsDocShellState(tabs, false).
    pub set_tabs_doc_shell_state: bool,
    /// JS :1607-1610 — the closest(".browserSidebarContainer")
    /// + resetContainerStyle(container, removeDeckSelected) loop.
    pub reset_container_style: bool,
    /// JS :1611 — removeSplitters().
    pub remove_splitters: bool,
    /// JS :1612 — tabBrowserPanel.removeAttribute("zen-split-view").
    pub remove_panel_attribute: bool,
    /// JS :1613-1615 — getElementById("tabbrowser-tabbox")
    /// .removeAttribute("zen-split-view").
    pub remove_tabbox_attribute: bool,
    /// JS :1617 — toggleWrapperDisplay(false).
    pub toggle_wrapper_display: bool,
    /// JS :1618 — maybeDisableOpeningTabOnSplitView().
    pub maybe_disable_opening_tab: bool,
    /// JS :1619-1621 — dispatchEvent(CustomEvent
    /// "ZenViewSplitter:SplitViewDeactivated").
    pub split_view_deactivated: bool,
    /// JS :1602/:1609 — the host-facing echo (see struct doc).
    pub remove_deck_selected: bool,
}

/// Clean-room port: the split-view deactivation core
/// (`deactivateCurrentSplitView({ removeDeckSelected = false } = {})`,
/// `src/zen/split-view/ZenViewSplitter.mjs:1602-1622`, Q2856 —
/// size 21): the guard `this.currentView < 0` (:1603-1605)
/// RETURNS with NO effects and NO write; otherwise the eight
/// DOM legs ride as effect flags (every leg is unconditional
/// after the guard) and the state mirror `this.currentView = -1`
/// (:1616 — the remove_group precedent, mod.rs:234) is the only
/// write. The host seam extracts nothing: the leg data
/// (`_data[this.currentView].tabs`) stays host-side (the host
/// reads the group BEFORE the call — the effects answer tells
/// the host WHAT to run). QUIRKS (recorded, not mirrored-away):
/// the guard is `< 0` — currentView 0 PASSES (probe D3); the
/// write is exactly -1 (probe D7); `removeDeckSelected` never
/// gates the guard (probe D5). Probe b365_probe.js 20/20
/// (pins D1-D8).
#[must_use]
pub fn deactivate_current_split_view(
    splitter: &mut ZenViewSplitter,
    remove_deck_selected: bool,
) -> Option<SplitViewDeactivation> {
    // JS :1603-1605 — if (this.currentView < 0) { return; } —
    // the guard fires BEFORE every leg and the write (probe
    // D2/D4: None, state untouched).
    if splitter.current_view < 0 {
        return None;
    }
    // JS :1616 — this.currentView = -1; — the state mirror (the
    // remove_group precedent comment, mod.rs:234: "Original
    // deactivateCurrentSplitView() -> currentView = -1"). The
    // eight DOM legs (:1606-1621) ride as the flags below — no
    // DOM/gBrowser/event is fabricated here; the flag ORDER
    // keeps the JS leg order.
    splitter.current_view = -1;
    Some(SplitViewDeactivation {
        set_tabs_doc_shell_state: true,
        reset_container_style: true,
        remove_splitters: true,
        remove_panel_attribute: true,
        remove_tabbox_attribute: true,
        toggle_wrapper_display: true,
        maybe_disable_opening_tab: true,
        split_view_deactivated: true,
        remove_deck_selected,
    })
}

/// Requested effects from original `updateSplitView`; no
/// DOM/gBrowser/event is fabricated. Branch shape (the three
/// JS exits): the EMPTY no-op (branch 1, :1585-1587) — all
/// fields default; the deactivation (branch 2, :1588-1591) —
/// `deactivation` SOME, the rest default; the FINAL
/// (:1592-1593) — `disabled_tab_rearrange_view` true +
/// `activation` SOME.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitViewUpdate {
    /// JS :1589 — the branch-2 delegation
    /// `this.deactivateCurrentSplitView()` (the NO-argument
    /// call: removeDeckSelected defaults false, :1602); NONE
    /// on the other branches.
    pub deactivation: Option<SplitViewDeactivation>,
    /// JS :1592 — this.disableTabRearrangeView(); — the
    /// field-arrow method (:747, NOT a queue row) rides as the
    /// flag; true only on the FINAL branch.
    pub disabled_tab_rearrange_view: bool,
    /// JS :1593 — this.activateSplitView(this._data[newView]);
    /// — the composed activation (Q2857); NONE on the other
    /// branches.
    pub activation: Option<SplitViewActivation>,
}

/// Clean-room port: the split-view branch orchestrator
/// (`updateSplitView(tab)`, `src/zen/split-view/ZenViewSplitter.mjs:1581-1594`,
/// Q2855 — size 14): oldView = currentView (:1582); newView =
/// the _data.findIndex of the group whose tabs include tab
/// (:1583 — String identity, the host seam); branch 1
/// (:1585-1587) newView === oldView && oldView < 0 -> the
/// EMPTY no-op; branch 2 (:1588-1591) — newView < 0 while the
/// old view is active -> the deactivate delegation (the JS
/// call carries NO arguments: removeDeckSelected defaults
/// false, :1602) +
/// return; the FINAL (:1592-1593) -> the rearrange flag + the
/// composed activate_split_view (reset=false — the JS
/// single-argument call). newView >= 0 is GUARANTEED at the
/// final branch (the two guards cover every newView < 0 case:
/// findIndex yields exactly -1); the group CLONE sidesteps the
/// borrow conflict (the group reads from splitter, activate
/// takes &mut). QUIRK (recorded, not mirrored-away): same-view
/// re-activation — newView === oldView >= 0 FALLS THROUGH to
/// the final branch (branch 1 demands old < 0 — probe U4). The
/// clone inherits activate_split_view's EQUALITY identity
/// (position over the cloned group — an earlier structurally
/// equal group would match first; the JS indexOf is reference
/// identity — recorded, the existing Q2857 semantics). Probe
/// b365_probe.js 20/20 (pins U1-U7, W1-W3).
#[must_use]
pub fn update_split_view(splitter: &mut ZenViewSplitter, tab: &str) -> SplitViewUpdate {
    // JS :1582 — const oldView = this.currentView;
    let old_view = splitter.current_view;
    // JS :1583 — const newView = this._data.findIndex(group =>
    // group.tabs.includes(tab)); — String identity (the host
    // seam models the tab reference).
    let new_view = splitter
        .data
        .iter()
        .position(|group| group.tabs.iter().any(|t| t == tab))
        .map(|index| index as i64)
        .unwrap_or(-1);
    // JS :1585-1587 — if (newView === oldView && oldView < 0) {
    // return; } — the EMPTY no-op (probe U3).
    if new_view == old_view && old_view < 0 {
        return SplitViewUpdate {
            deactivation: None,
            disabled_tab_rearrange_view: false,
            activation: None,
        };
    }
    // JS :1588-1591 — if (newView < 0 && oldView >= 0) {
    // this.deactivateCurrentSplitView(); return; } — the
    // NO-argument call: removeDeckSelected defaults false
    // (:1602; probe U2/W1).
    if new_view < 0 && old_view >= 0 {
        let deactivation = deactivate_current_split_view(splitter, false);
        return SplitViewUpdate {
            deactivation,
            disabled_tab_rearrange_view: false,
            activation: None,
        };
    }
    // JS :1592 — this.disableTabRearrangeView(); — the
    // field-arrow method (:747, NOT a queue row) rides as the
    // flag.
    // JS :1593 — this.activateSplitView(this._data[newView]);
    // — new_view >= 0 is GUARANTEED here (the guards above
    // cover every new_view < 0 case); the clone sidesteps the
    // borrow conflict (&mut splitter + the group read).
    let group = splitter.data[new_view as usize].clone();
    let activation = activate_split_view(splitter, &group, false);
    SplitViewUpdate {
        deactivation: None,
        disabled_tab_rearrange_view: true,
        activation: Some(activation),
    }
}

impl ZenViewSplitter {
    /// Clean-room port: `handleTabBrowserDiscarded`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:175-185`, Q2816 —
    /// size 11): the group guard (:177 — `tab.group?
    /// .hasAttribute("split-view-group")`; the optional-chaining
    /// collapse is host-side: an absent group answers false —
    /// the B372 host-resolution anchor) -> the WHOLE-list
    /// explicitUnloadTabs FFI call (:178 — the B372 unload seam
    /// shape, but `Fn` NOT `FnOnce`: the 1+N call pattern — the
    /// whole list PLUS one per glance tab; the ffi=no queue
    /// flag is the systemic lie — the Q2714 precedent) -> the per-glance loop (:179-183 — one
    /// seam call PER glance tab, each a SINGLE-element list;
    /// falsy glanceTab skips — the host collapses
    /// undefined/null to None). The `async` keyword (:175) has
    /// NO await inside — the port is a plain fn; the await
    /// rides on the seam IF the host wraps it (the B366/B369
    /// precedent). The body reads NO `this.*` — the
    /// impl-method shape rides per the B329 class-method
    /// convention (the W1 witness). Probe b374_probe.js 33/33
    /// (pins D1-D8, W1).
    pub fn handle_tab_browser_discarded(
        &mut self,
        has_split_view_group: bool,
        group_tabs: &[String],
        get_glance_tab: impl Fn(&str) -> Option<String>,
        explicit_unload_tabs: impl Fn(&[String]),
    ) {
        // JS :177 — if (tab.group?.hasAttribute("split-view-group"))
        if has_split_view_group {
            // JS :178 — gBrowser.explicitUnloadTabs(tab.group.tabs)
            // — the whole list rides as-is (the B372
            // caller-owned-list anchor shape).
            explicit_unload_tabs(group_tabs);
            // JS :179-183 — for (const t of tab.group.tabs) {
            // if (t.glanceTab) { gBrowser.explicitUnloadTabs(
            // [t.glanceTab]); } } — the per-glance wrap.
            for tab in group_tabs {
                if let Some(glance) = get_glance_tab(tab) {
                    explicit_unload_tabs(&[glance]);
                }
            }
        }
    }

    /// Clean-room port: `onTabSelect`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:192-201`, Q2817 —
    /// size 10): the EARLY return (:194-196 — `previousTab ===
    /// gBrowser.selectedTab && this._canDrop` — BOTH operands;
    /// the String-id equality mirrors the JS object identity
    /// under unique ids; `selectedTab` rides host-extracted —
    /// the gBrowser global) -> the write-guard (:197-199 —
    /// `previousTab &&` the truthy leg +
    /// `!previousTab.hasAttribute("zen-empty-tab")` — the name
    /// VERBATIM, B115; the write :198 — `this._lastOpenedTab =
    /// previousTab` rides as the struct field, the B329 mirror)
    /// -> onLocationChange (:200 — `event.target.linkedBrowser`
    /// host-extracted; the Q2850 NS seam, the host wires it —
    /// ALWAYS on the non-early path). The `_canDrop` field
    /// (NO initializer — the undefined->falsy collapse; the B374
    /// struct mirror). Probe b374_probe.js 33/33 (pins T1-T7,
    /// W2).
    pub fn on_tab_select(
        &mut self,
        previous_tab: Option<&str>,
        selected_tab: &str,
        has_attribute: impl Fn(&str, &str) -> bool,
        linked_browser: &str,
        on_location_change: impl FnOnce(&str),
    ) {
        // JS :194-196 — if (previousTab === gBrowser.selectedTab
        // && this._canDrop) { return; } — the guard needs BOTH
        // (the T2/T6 witnesses); None never equals Some(id)
        // (the B372 Q2714 P3 strict-equality shape).
        if previous_tab == Some(selected_tab) && self.can_drop {
            return;
        }
        // JS :197-199 — if (previousTab &&
        // !previousTab.hasAttribute("zen-empty-tab")) {
        // this._lastOpenedTab = previousTab; } — the falsy
        // previousTab skips the write (the T3 witness) but NOT
        // the location leg.
        if let Some(previous) = previous_tab {
            if !has_attribute(previous, "zen-empty-tab") {
                self.last_opened_tab = Some(previous.to_owned());
            }
        }
        // JS :200 — this.onLocationChange(event.target
        // .linkedBrowser); — the delegation seam (the Q2850 NS
        // callee — the host wires the DONE port when it lands).
        on_location_change(linked_browser);
    }

    /// Clean-room port: `onAfterWorkspaceSessionRestore`
    /// (`src/zen/split-view/ZenViewSplitter.mjs:2543-2552`, Q2886 —
    /// size 10): the guard (:2544-2547 — `gBrowser.selectedTab
    /// .group?.hasAttribute("split-view-group") &&
    /// !gBrowser.selectedTab.pinned` — BOTH gBrowser-global legs
    /// ride host-extracted: the optional-chaining collapse +
    /// the `.pinned` read; the B372 host-resolution anchor) ->
    /// the UNCONDITIONAL write inside the guard (:2549 —
    /// `this.currentView = -1`; even when already -1 — the R5
    /// idempotence witness; the struct mirror `current_view` —
    /// the -1 = none-active semantics) -> onLocationChange
    /// (:2550 — `gBrowser.selectedTab.linkedBrowser`
    /// host-extracted; the Q2850 NS seam). Probe b374_probe.js
    /// 33/33 (pins R1-R6).
    pub fn on_after_workspace_session_restore(
        &mut self,
        has_split_view_group: bool,
        selected_tab_pinned: bool,
        linked_browser: &str,
        on_location_change: impl FnOnce(&str),
    ) {
        // JS :2544-2547 — if (gBrowser.selectedTab.group?
        // .hasAttribute("split-view-group") &&
        // !gBrowser.selectedTab.pinned) { — the && chain
        // short-circuits per operand (the R3 witness).
        if has_split_view_group && !selected_tab_pinned {
            // JS :2549 — this.currentView = -1; — the
            // «Activate all browsers in the split view» comment
            // (:2548) is recorded, not mirrored.
            self.current_view = -1;
            // JS :2550 — this.onLocationChange(gBrowser
            // .selectedTab.linkedBrowser);
            on_location_change(linked_browser);
        }
    }
}
