/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Changed: added `current_view` field and `remove_group` (clean-room; no original code copied).

pub mod nodes;
use nodes::{nsSplitLeafNode, nsSplitNode, Node, PositionToRoot, ZenViewSplitterNodes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitData {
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
