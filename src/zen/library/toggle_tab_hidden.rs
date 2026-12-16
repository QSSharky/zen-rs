// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `#toggleTabHidden(id)` (queue Q1335,
//! original `src/zen/library/ZenLibrary.mjs:157-179`, size 23).
//! That DONE row's Rust host is a partial mock —
//! `src/zen/library/zen_library.rs:83` — that only flips the
//! hidden-set membership and SKIPS four things the original does:
//! the rail guard (`sections.length - hidden.size < 2` → early
//! return, "the rail is of no use with nothing left in it"), the
//! pref persistence (`Services.prefs.setStringPref(HIDDEN_TABS_PREF,
//! [...hidden].join(","))`), the active-tab fix-up (when the active
//! tab is hidden, move to the first non-hidden section) and the
//! `requestUpdate()` call. The mock is LEFT UNTOUCHED (P4
//! library decision 2026-12-16, space-routing/Q2381 precedent: the
//! port lives in the function's OWN module, `zen/library/`).
//!
//! Pure data in/out. Seam inventory: `this.#hiddenTabs` is a JS
//! Set — iteration order is INSERTION order, which the pref join
//! `[...hidden].join(",")` depends on — so the hidden ids arrive as
//! an order-carrying `Vec` (membership + order in one);
//! `Object.values(this.zenLibrarySections)` is JS insertion order,
//! another `Vec` (the struct's HashMap cannot model it);
//! `Services.prefs` becomes the recorded pref write (the pref name
//! is the original constant — data, not code; marketplace_child
//! ACTION_BUTTON_ID precedent); `requestUpdate()` becomes a
//! recorded call (no queue row).
//!
//! Numeric fidelity: the guard arithmetic `sections.length -
//! hidden.size` can go NEGATIVE in JS when stale hidden ids (ids
//! no longer in the sections object) outnumber the sections — a
//! `usize` would wrap instead; the port uses `isize` so the
//! negative case lands in the same `< 2` early return as the
//! original (pinned by a test).

/// The pref name constant from the original (`ZenLibrary.mjs:38`) —
/// data, ported verbatim (marketplace_child ACTION_BUTTON_ID
/// precedent).
pub const HIDDEN_TABS_PREF: &str = "zen.library.hidden-tabs";

/// Modeled inputs of one `#toggleTabHidden(id)` call.
#[derive(Clone, Debug, PartialEq)]
pub struct ToggleTabHiddenInput {
    /// the toggled id (`section.id` of the rail entry clicked)
    pub section_id: String,
    /// the `#hiddenTabs` contents in SET INSERTION order (the pref
    /// join depends on it; unique ids — a JS Set invariant)
    pub hidden_ids: Vec<String>,
    /// `Object.values(this.zenLibrarySections)` ids in JS insertion
    /// order (the `find` for the next visible tab depends on it)
    pub section_ids: Vec<String>,
    /// `this.activeTab` at entry
    pub active_tab: String,
}

/// Modeled outcome of one `#toggleTabHidden` call.
#[derive(Clone, Debug, PartialEq)]
pub struct ToggleTabHiddenUpdate {
    /// the hide-branch guard fired (rail would hold < 2 visible
    /// sections): NOTHING else ran — no pref write, no fix-up, no
    /// requestUpdate (the show branch has no guard)
    pub early_returned: bool,
    /// the `#hiddenTabs` contents AFTER the toggle (insertion
    /// order: delete keeps the others' relative order, add appends)
    pub hidden_after: Vec<String>,
    /// the pref write ran (false on early return)
    pub pref_written: bool,
    /// `[...hidden].join(",")` — the Set-order join (empty when the
    /// set ends up empty)
    pub pref_value: String,
    /// `this.activeTab` after the fix-up (unchanged unless the
    /// fix-up ran AND `find` located a next section)
    pub active_tab_after: String,
    /// the fix-up moved the active tab (hidden(active) && next found)
    pub active_tab_moved: bool,
    /// the `find(Section => !hidden.has(Section.id))` result existed
    /// (false when every section is hidden — active stays)
    pub next_section_found: bool,
    /// `this.requestUpdate()` ran (false on early return)
    pub request_update_called: bool,
}

/// Clean-room `#toggleTabHidden(id)`. Original `ZenLibrary.mjs:157-179`:
/// the show arm deletes from the hidden set; the hide arm first
/// checks the rail guard (`sections.length - hidden.size < 2` →
/// early return — possibly NEGATIVE with stale ids, modelled with
/// `isize`); then the pref write joins the set in insertion order;
/// then the active-tab fix-up (hidden active → the first
/// non-hidden section, if any); finally `requestUpdate()`. details:
/// FUNCTIONS.md (toggle_tab_hidden).
#[must_use]
pub fn toggle_tab_hidden(input: &ToggleTabHiddenInput) -> ToggleTabHiddenUpdate {
    // const hidden = this.#hiddenTabs;
    let mut hidden = input.hidden_ids.clone();

    // if (hidden.has(id)) { hidden.delete(id); } else { ...guard... add }
    if hidden.contains(&input.section_id) {
        // SHOW arm: Set.delete — the others keep their relative
        // order (unique-id invariant: one occurrence).
        if let Some(pos) = hidden.iter().position(|h| h == &input.section_id) {
            hidden.remove(pos);
        }
    } else {
        // HIDE arm: the rail guard — sections.length - hidden.size
        // can go negative (stale ids); isize, not usize (a wrap
        // would skip the early return the original takes).
        let visible = input.section_ids.len() as isize - hidden.len() as isize;
        if visible < 2 {
            // return;   (no pref write, no fix-up, no requestUpdate)
            return ToggleTabHiddenUpdate {
                early_returned: true,
                hidden_after: hidden,
                pref_written: false,
                pref_value: String::new(),
                active_tab_after: input.active_tab.clone(),
                active_tab_moved: false,
                next_section_found: false,
                request_update_called: false,
            };
        }
        hidden.push(input.section_id.clone());
    }

    // Services.prefs.setStringPref(HIDDEN_TABS_PREF, [...hidden].join(","));
    let pref_value = hidden.join(",");

    // if (hidden.has(this.activeTab)) {
    //   const next = Object.values(this.zenLibrarySections)
    //     .find(Section => !hidden.has(Section.id));
    //   if (next) { this.activeTab = next.id; }
    // }
    let mut active_tab_after = input.active_tab.clone();
    let mut active_tab_moved = false;
    let mut next_section_found = false;
    if hidden.contains(&input.active_tab) {
        // find the FIRST section (insertion order) not hidden
        next_section_found = input.section_ids.iter().any(|s| !hidden.contains(s));
        if let Some(next) = input.section_ids.iter().find(|s| !hidden.contains(s)) {
            active_tab_after = next.clone();
            active_tab_moved = true;
        }
    }

    // this.requestUpdate();
    ToggleTabHiddenUpdate {
        early_returned: false,
        hidden_after: hidden,
        pref_written: true,
        pref_value,
        active_tab_after,
        active_tab_moved,
        next_section_found,
        request_update_called: true,
    }
}
