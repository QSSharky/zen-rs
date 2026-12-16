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
