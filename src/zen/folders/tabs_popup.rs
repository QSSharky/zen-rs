// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of the private `initTabsPopup` initializer (queue
//! Q1117, original `src/zen/folders/ZenFolders.mjs:197-222`). That
//! DONE row's Rust host (`folders_manager.rs:23`) is a println! "To be
//! implemented" mock with zero dedicated tests (P4 decision
//! 2026-12-16, spaces/welcome/tabs precedent). Pure data model: the
//! three DOM lookups become presence flags, and the three registered
//! listeners become modeled event firings, so the registration order
//! and the handler bodies are testable without a DOM.
//!
//! Statement order of the original is preserved exactly: the popup
//! lookup runs first; a null popup makes the SEARCH querySelector line
//! throw a TypeError (reading a property of null), so neither list
//! query nor any listener registration happens. Both querySelectors
//! run BEFORE the first addEventListener, so a missing search element
//! still records the list query, and the throw happens at the input
//! listener registration. Inside the input handler the query is
//! normalized BEFORE the loop; an item whose data-label attribute is
//! absent makes `null.includes(query)` throw MID-LOOP — the offending
//! item keeps its previous hidden state and every later item is never
//! reached (the modeled prefix is returned). The mouseout handler
//! schedules the verbatim 200 ms timer; the timer's hover guard and
//! `hidePopup(true)` are modeled by the optional firing input.
//!
//! Approximation recorded (FINDINGS): `String.prototype.toLowerCase`
//! and Rust `to_lowercase` agree on the ordinary cases but are not
//! byte-identical for every Unicode character.

/// One row of the tabs list: the `data-label` attribute. None means
/// the attribute is absent — the original then throws on
/// `null.includes(query)` mid-loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsPopupItem {
    pub data_label: Option<String>,
}

/// Modeled inputs of one `initTabsPopup()` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsPopupInput {
    /// the popup element id lookup found the popup
    pub popup_present: bool,
    /// the search-input selector inside the popup found the element
    pub search_present: bool,
    /// the tabs-list selector inside the popup found the element
    pub tabs_list_present: bool,
    /// `search.value` when the modeled input event fires (an input
    /// element value is always a string)
    pub search_value: String,
    /// `tabsList.children` — iteration order preserved
    pub items: Vec<TabsPopupItem>,
    /// modeled: the "input" event fires (the filter listener runs)
    pub fire_input: bool,
    /// modeled: the "mouseover" event fires (the timer-clear listener
    /// runs)
    pub fire_mouseover: bool,
    /// modeled: the "mouseout" event fires (the timer-schedule
    /// listener runs)
    pub fire_mouseout: bool,
    /// modeled: the scheduled 200 ms timer actually fires; None = it
    /// does not fire (only the scheduling is observed); Some(state) =
    /// it fires with the popup hovered state at that moment (the
    /// hover-guard input)
    pub mouseout_timer_fires: Option<bool>,
}

/// Modeled outcome of one `initTabsPopup()` call.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TabsPopupResult {
    /// the popup element lookup ran
    pub popup_lookup_done: bool,
    /// the popup was null → the search querySelector line threw a
    /// TypeError; nothing after it runs
    pub popup_null_type_error: bool,
    /// the search-input querySelector ran (only with a non-null popup)
    pub search_query_done: bool,
    /// the tabs-list querySelector ran — it ALSO runs when the search
    /// element is missing (both queries precede the first listener
    /// registration)
    pub tabs_list_query_done: bool,
    /// the search element was null → the input listener registration
    /// threw a TypeError; no listeners are registered
    pub search_null_type_error: bool,
    /// the "input" listener was registered on the search element
    pub input_listener_registered: bool,
    /// the "mouseover" listener was registered on the popup
    pub mouseover_listener_registered: bool,
    /// the "mouseout" listener was registered on the popup
    pub mouseout_listener_registered: bool,
    /// the normalized query (`search.value.toLowerCase()`) when the
    /// modeled input event fired; None = it did not fire
    pub normalized_query: Option<String>,
    /// per-item hidden flags (`!label.includes(query)`) in iteration
    /// order; the length equals the item count when the filter
    /// completed, and stops at the offending item when a missing
    /// data-label threw
    pub hidden_items: Vec<bool>,
    /// a missing data-label made `null.includes(query)` throw mid-loop
    /// (the remaining items keep their previous hidden state)
    pub missing_label_threw: bool,
    /// the mouseover handler ran `clearTimeout` on the popup timer
    pub popup_timer_cleared: bool,
    /// the mouseout handler scheduled the 200 ms hide timer
    pub popup_timer_scheduled: bool,
    /// the fired timer hit the hover guard and returned early
    pub mouseout_hover_guard_returned: bool,
    /// the fired timer passed the hover guard and called
    /// `hidePopup(true)` (the argument is the verbatim true)
    pub hide_popup_called: bool,
}

/// Clean-room `initTabsPopup()`. Original `ZenFolders.mjs:197-222`:
/// popup lookup, search and list querySelectors, the input filter
/// listener (lowercased query, per-item hidden by label inclusion),
/// the mouseover timer-clear listener, and the mouseout listener that
/// schedules the 200 ms timer whose callback returns while the popup
/// matches the hover pseudo-class and otherwise calls `hidePopup(true)`.
/// details: FUNCTIONS.md (init_tabs_popup).
#[must_use]
pub fn init_tabs_popup(input: &TabsPopupInput) -> TabsPopupResult {
    // The popup lookup is the first unconditional step — the original's
    // `this.popup = document.getElementById(...)`, so its flag is part
    // of the initializer (clippy field_reassign_with_default).
    let mut result = TabsPopupResult {
        popup_lookup_done: true,
        ..TabsPopupResult::default()
    };
    if !input.popup_present {
        // The very next line reads querySelector off the null popup →
        // TypeError; nothing after it runs.
        result.popup_null_type_error = true;
        return result;
    }

    // const search = this.popup.querySelector(<search selector>);
    result.search_query_done = true;
    // const tabsList = this.popup.querySelector(<list selector>);
    // — both queries precede the first addEventListener, so the list
    // query is recorded even when the search element is missing.
    result.tabs_list_query_done = true;

    // search.addEventListener("input", ...) — search may be null here.
    if !input.search_present {
        result.search_null_type_error = true;
        return result;
    }
    result.input_listener_registered = true;
    // popup.addEventListener("mouseover", ...) and
    // popup.addEventListener("mouseout", ...) — the popup is
    // non-null on this path by construction.
    result.mouseover_listener_registered = true;
    result.mouseout_listener_registered = true;

    // --- modeled "input" listener body ---
    if input.fire_input {
        // const query = search.value.toLowerCase();
        let query = input.search_value.to_lowercase();
        result.normalized_query = Some(query.clone());

        // for (const item of tabsList.children) {
        //   item.hidden = !item.getAttribute("data-label").includes(query);
        // }
        for item in &input.items {
            match &item.data_label {
                // JS String.prototype.includes is a substring test; the
                // comparison itself is case-SENSITIVE (the query was
                // lowercased, the label was not).
                Some(label) => result.hidden_items.push(!label.contains(&query)),
                // getAttribute returned null → null.includes(query)
                // throws: this item keeps its previous state and the
                // loop never reaches the rest.
                None => {
                    result.missing_label_threw = true;
                    break;
                }
            }
        }
    }

    // --- modeled "mouseover" listener body ---
    if input.fire_mouseover {
        // clearTimeout(this.popupTimer); — unguarded.
        result.popup_timer_cleared = true;
    }

    // --- modeled "mouseout" listener body ---
    if input.fire_mouseout {
        // this.popupTimer = setTimeout(callback, 200);
        result.popup_timer_scheduled = true;
        if let Some(hovered) = input.mouseout_timer_fires {
            if hovered {
                // if (this.popup.matches(":hover")) { return; }
                result.mouseout_hover_guard_returned = true;
            } else {
                // this.popup.hidePopup(true);
                result.hide_popup_called = true;
            }
        }
    }

    result
}

/// The `#searchPopupOptions` getter record (Q1155 —
/// `src/zen/folders/ZenFolders.mjs:994`, size 14): position +
/// the x/y offsets. The POSITION literals are the port's
/// VERBATIM strings («topleft topright» right-side /
/// «topright topleft» left-side); x = -10 right / +10 left;
/// y = size / -2 where size = min(children, 6) × 48 — the
/// INTEGER domain (the B139 note: JS `0 / -2` is -0 which
/// stringifies «0»; the port's i64 gives 0). Probe
/// b151_probe.js P1–P3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchPopupOptions {
    pub position: String,
    pub x: i64,
    pub y: i64,
}

/// Clean-room `get #searchPopupOptions()` (Q1155 —
/// `src/zen/folders/ZenFolders.mjs:994`, size 14): the popup
/// placement getter — `isRightSide` from the vertical-tabs
/// manager preference; the position ternary; `size =
/// Math.min(list.children.length, 6) * 48`; the record
/// {position, x, y: size / -2}. Probe b151_probe.js P1–P3.
#[must_use]
pub fn search_popup_options(
    is_right_side: bool,
    get_children_length: impl FnOnce() -> u64,
) -> SearchPopupOptions {
    // JS: const position = isRightSide ? "topleft topright" : "topright topleft";
    let position = if is_right_side {
        "topleft topright".to_string()
    } else {
        "topright topleft".to_string()
    };
    // JS: let size = Math.min(this.#popup.querySelector("#zen-folder-tabs-list").children.length, 6);
    //       size *= 48;
    let size = get_children_length().min(6) * 48;
    // JS: return { position, x: isRightSide ? -10 : 10, y: size / -2 };
    SearchPopupOptions {
        position,
        x: if is_right_side { -10 } else { 10 },
        // i64: the size is always a multiple of 48 → the division
        // is exact (the -0 JS note lives in the doc above).
        y: size as i64 / -2,
    }
}

/// Clean-room `#shouldAppearOnTabSearch(tab, group)` (Q1156 —
/// `src/zen/folders/ZenFolders.mjs:1009`, size 11): the search
/// visibility predicate — `!tabIsInActiveGroup && !(tab.hidden
/// || tab.hasAttribute("zen-empty-tab"))`. The ORIGINAL comment
/// (:1010-1014) is the pin's rationale: `tab.hidden` is the
/// LITERAL attribute representation (NOT the computed
/// visibility), so an already-visible tab in the active group
/// is excluded by the FIRST clause, and the hidden/empty-tab
/// checks exclude the rest. The «zen-empty-tab» literal is the
/// port's. Probe b151_probe.js P4–P7.
#[must_use]
// The JS form `!A && !(B || C)` is kept VERBATIM — the De Morgan
// rewrite would be read-order-equivalent but changes the
// expression shape (the short-circuit pins live in the tests).
#[allow(clippy::nonminimal_bool)]
pub fn should_appear_on_tab_search(
    tab: u64,
    group: u64,
    get_active_tabs: impl FnOnce(u64) -> Vec<u64>,
    get_hidden: impl FnOnce(u64) -> bool,
    has_attribute: impl FnOnce(u64, &str) -> bool,
) -> bool {
    // JS: const tabIsInActiveGroup = group.activeTabs.includes(tab);
    let tab_is_in_active_group = get_active_tabs(group).contains(&tab);
    // JS: return !tabIsInActiveGroup &&
    //          !(tab.hidden || tab.hasAttribute("zen-empty-tab"));
    !tab_is_in_active_group && !(get_hidden(tab) || has_attribute(tab, "zen-empty-tab"))
}

/// Clean-room `onSearchInput()` (Q1152 —
/// `src/zen/folders/ZenFolders.mjs:911`, size 13): the search
/// input handler — the query is lowercased BEFORE the loop
/// (the tabs_popup initTabsPopup model already pins that order;
/// here the LOOP BODY is ported seam-style): per item,
/// `found = item.getAttribute("data-label").includes(query)` —
/// the CASE-SENSITIVE substring test (the query was lowercased,
/// the label was NOT — «BAR» does NOT match «bar»); then
/// `item.hidden = !found`; the found counter; AFTER the loop
/// `document.getElementById("zen-folder-tabs-search-no-results")
/// .hidden = foundTabs > 0` (the no-results element is SHOWN
/// exactly when nothing matched). The «zen-folder-tabs-search-
/// no-results» id literal is the port's. Probe b151_probe.js
/// P8–P10.
pub fn on_search_input(
    search_value: &str,
    items: &[(u64, Option<String>)],
    get_no_results: impl FnOnce() -> u64,
    mut set_item_hidden: impl FnMut(u64, bool),
    mut set_no_results_hidden: impl FnMut(u64, bool),
) {
    // JS: const query = search.value.toLowerCase();
    let query = search_value.to_lowercase();
    // JS: let foundTabs = 0;
    let mut found_tabs = 0;
    // JS: for (const item of tabsList.children) { ... }
    for (item, data_label) in items {
        // JS: const found = item.getAttribute("data-label").includes(query);
        let found = match data_label {
            // getAttribute returned null → null.includes(query)
            // THROWS mid-loop (the tabs_popup initTabsPopup
            // precedent: the offending item keeps its previous
            // state; the rest is never reached; the no-results
            // write NEVER happens).
            None => return,
            Some(label) => label.contains(&query),
        };
        // JS: item.hidden = !found;
        set_item_hidden(*item, !found);
        // JS: if (found) { foundTabs++; }
        if found {
            found_tabs += 1;
        }
    }
    // JS: document.getElementById("zen-folder-tabs-search-no-results")
    //       .hidden = foundTabs > 0;
    set_no_results_hidden(get_no_results(), found_tabs > 0);
}

/// Clean-room `handlePopupHidden(event)` (Q1154 —
/// `src/zen/folders/ZenFolders.mjs:969`, size 9): the popup-
/// hidden handler — the target guard (`event.target !==
/// this.#popup` → return, ZERO effects); then the FOUR-effect
/// sequence in ORDER: `search.value = ""` (the VERBATIM empty
/// string), `target.removeAttribute("open")`,
/// `search.removeEventListener("input", onSearchInput)`,
/// `document.removeEventListener("keydown", onKeyDown)`. The
/// two listener identities are host-side (the port records the
/// removals). The 8-arg shape follows the B143/B148/B149
/// too-many-arguments precedent. Probe b151_probe.js P11–P12.
#[allow(clippy::too_many_arguments)]
pub fn handle_popup_hidden(
    event_target: u64,
    popup: u64,
    search: u64,
    target: u64,
    mut set_search_value: impl FnMut(u64, &str),
    mut remove_attribute: impl FnMut(u64, &str),
    mut remove_search_listener: impl FnMut(u64, &str),
    mut remove_document_listener: impl FnMut(&str),
) {
    // JS: if (event.target !== this.#popup) { return; }
    if event_target != popup {
        return;
    }
    // JS: search.value = "";
    set_search_value(search, "");
    // JS: target.removeAttribute("open");
    remove_attribute(target, "open");
    // JS: search.removeEventListener("input", onSearchInput);
    remove_search_listener(search, "input");
    // JS: document.removeEventListener("keydown", onKeyDown);
    remove_document_listener("keydown");
}
