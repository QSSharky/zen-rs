// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `handleUrlbarClose` (queue Q3127, original
//! `src/zen/urlbar/ZenUrlbarController.mjs:208-300`, size 93). That
//! DONE row's Rust host is a println! mock in `src/zen/urlbar/lib.rs:118`
//! (mock LEFT UNTOUCHED — welcome/tabs/folders/common precedent, P4
//! urlbar decision 2026-12-16).
//!
//! Pure data in/out. The three 0 ms timers all always fire and the
//! function holds no cancel paths, so the port models the outer timer
//! body straight-line and the nested timer's body behind the
//! `isFocusedBefore` flag. Seam inventory: the XPCOM/DOM state becomes
//! inputs (`gURLBar.focused`, the `zenHandleUrlbarClose` guard flag,
//! the lastTab/selectedTab guards, the newtab button count, the
//! `_untrimmedValue` string, the `waitToClear` delay, the
//! `prevUrlbarLabel` value, the browser-state existence); the
//! `clearSessionData` (queue Q3125 — ported in B269 as the
//! `UrlbarSessionData` carrier + `clear_session_data` fn below; the
//! recorded-outcome seam stays) and `revert` (queue
//! Q3126 — its own println-mock row) calls become recorded outcomes.
//!
//! isOwner evaluation points: checks 1 and 3 run in the SAME tick and
//! nothing between them mutates the owner field (revert and
//! clearSessionData were read: they touch other fields), so both take
//! the single `is_owner` input. Check 2 runs in the NESTED timer — a
//! later tick where external interference can flip ownership (the
//! original's own comment: «If someone else opened the url bar in the
//! meantime») — so it is a separate input.
//!
//! Fidelity quirk (read from the original, pinned in tests): the
//! onSwitch arm runs `clearSessionData()` FIRST, and that method
//! NULLS the prev-urlbar-label field; the later label check therefore
//! can never fire in the onSwitch arm — the first setURI requires the
//! else arm AND a Some label.

/// Modeled inputs of one `handleUrlbarClose(closeSeq, onSwitch, onElementPicked)` call.
#[derive(Clone, Debug, PartialEq)]
pub struct UrlbarCloseInput {
    /// the `closeSeq` argument (owner-sequence identity)
    pub close_seq: u32,
    /// the `onSwitch` argument (the JS default `false` is the caller's choice)
    pub on_switch: bool,
    /// the `onElementPicked` argument (JS default `false`)
    pub on_element_picked: bool,
    /// `gURLBar._zenHandleUrlbarClose` was set (truthy) at entry — the
    /// leading guard nulls it (recorded outcome)
    pub zen_handle_urlbar_close_was_set: bool,
    /// `gURLBar.focused` captured BEFORE the outer 0 ms timer fires
    pub is_focused_before: bool,
    /// `this.isOwner(closeSeq)` at checks 1 and 3 (same tick; the
    /// owner field cannot change between them — see module docs)
    pub is_owner: bool,
    /// `this.isOwner(closeSeq)` at check 2 — the NESTED timer tick,
    /// where external interference can flip ownership
    pub is_owner_nested: bool,
    /// `const lastTab = this.lastTab` exists
    pub last_tab_exists: bool,
    /// `lastTab.closing`
    pub last_tab_closing: bool,
    /// `lastTab.documentGlobal` exists
    pub last_tab_document_global_exists: bool,
    /// `lastTab.documentGlobal.closed`
    pub last_tab_document_global_closed: bool,
    /// `gBrowser.selectedTab === lastTab`
    pub selected_tab_is_last_tab: bool,
    /// `this.newtabButtons.length` — every button gets
    /// `removeAttribute("in-urlbar")` (the count is recorded out)
    pub newtab_button_count: usize,
    /// `gURLBar._untrimmedValue` (the else arm sets the last-search
    /// state to `value || ""`)
    pub untrimmed_value: Option<String>,
    /// `this.clearTimeout` was set (the else arm clears it first)
    pub had_clear_timeout: bool,
    /// `this.waitToClear` — the deferred-clear delay (opaque value
    /// passthrough; the timer always fires)
    pub wait_to_clear: f64,
    /// `this.prevUrlbarLabel` at entry (the onSwitch arm's
    /// clearSessionData NULLS it — recorded quirk, see module docs)
    pub prev_urlbar_label: Option<String>,
    /// `gBrowser.selectedTab` exists (nested timer tail)
    pub selected_tab_exists: bool,
    /// `selectedTab.linkedBrowser` exists
    pub selected_tab_has_linked_browser: bool,
    /// `selectedTab.closing`
    pub selected_tab_closing: bool,
    /// `gURLBar.getBrowserState(selectedTab.linkedBrowser)` returned
    /// an object (null skips the urlbarFocused reset)
    pub browser_state_exists: bool,
}

/// Modeled outcome of one `handleUrlbarClose` call (every timer fires).
#[derive(Clone, Debug, PartialEq)]
pub struct UrlbarCloseUpdate {
    /// the leading guard nulled `gURLBar._zenHandleUrlbarClose`
    pub zen_handle_urlbar_close_nulled: bool,
    // --- outer owner block (isOwner check 1) ---
    /// `gURLBar.removeAttribute("zen-newtab")` ran
    pub zen_newtab_attribute_removed: bool,
    /// the 5-condition lastTab guard passed: `_visuallySelected = true`
    pub last_tab_visually_selected: bool,
    /// the guard passed: `lastTab = null`
    pub last_tab_cleared: bool,
    /// `newtabButtons.length` buttons had `in-urlbar` removed (0 when
    /// the owner block did not run)
    pub newtab_buttons_unmarked: usize,
    /// the onSwitch arm: `clearSessionData()` recorded (Q3125 seam)
    pub clear_session_data_called: bool,
    /// the else arm: last-search state set to `_untrimmedValue || ""`
    /// (None = the arm did not run)
    pub last_search_set_to: Option<String>,
    /// the else arm: the pending clear timeout was cleared (guard)
    pub clear_timeout_cleared: bool,
    /// the else arm: a new deferred clear was scheduled
    pub clear_timeout_scheduled: bool,
    /// the deferred-clear delay passthrough (`waitToClear`)
    pub clear_timeout_delay: f64,
    /// the first setURI ran — requires the ELSE arm AND a Some label
    /// (the onSwitch arm nulls the label first; recorded quirk)
    pub set_uri_first_called: bool,
    /// setURI field `uri` (the label value; None when not called)
    pub set_uri_first_uri: Option<String>,
    /// setURI field `dueToTabSwitch` (equals the onSwitch argument)
    pub set_uri_first_due_to_tab_switch: bool,
    /// setURI field `isSameDocument` (equals `!onSwitch`)
    pub set_uri_first_is_same_document: bool,
    /// `this.revert()` recorded (Q3126 row — its own mock, untouched)
    pub revert_called: bool,
    // --- nested timer (scheduled iff isFocusedBefore; always fires) ---
    /// the ZenURLBarClosed CustomEvent was dispatched (detail below)
    pub zen_urlbar_closed_dispatched: bool,
    /// event detail `onSwitch` (the input, verbatim)
    pub event_detail_on_switch: bool,
    /// event detail `onElementPicked` (the input, verbatim)
    pub event_detail_on_element_picked: bool,
    /// event detail `closeSeq` (the input, verbatim)
    pub event_detail_close_seq: u32,
    /// check 2 FAILED (`!isOwner`) → the nested body early-returned
    pub nested_early_returned: bool,
    /// check 2 passed: `owner = null`
    pub nested_owner_nulled: bool,
    /// `gURLBar.view.close({ elementPicked })` ran
    pub view_close_called: bool,
    /// view.close field `elementPicked` (the input value)
    pub view_close_element_picked: bool,
    /// `gURLBar.updateTextOverflow()` ran
    pub update_text_overflow_called: bool,
    /// the second setURI ran (`onElementPicked && onSwitch` →
    /// `{ dueToTabSwitch: onSwitch }`)
    pub set_uri_second_called: bool,
    /// `getBrowserState(selectedTab.linkedBrowser)` was called (the
    /// 4-condition selectedTab guard passed)
    pub browser_state_fetched: bool,
    /// the guard passed AND the state existed: `urlbarFocused = false`
    pub browser_state_urlbar_focused_nulled: bool,
    // --- else-if branch (only when NOT focused before) ---
    /// `!isFocusedBefore && isOwner`: `owner = null`
    pub owner_nulled_in_else: bool,
}

/// Clean-room `handleUrlbarClose(closeSeq, onSwitch = false,
/// onElementPicked = false)`. Original `ZenUrlbarController.mjs:208-300`:
/// the leading `zenHandleUrlbarClose` null-guard; the captured
/// `focused` flag; the owner-gated block (zen-newtab attribute, the
/// 5-condition lastTab visual-selection guard, the newtabButtons
/// attribute loop, the onSwitch immediate-clear vs the else deferred
/// clear with the `_untrimmedValue || ""` fallback, the label-driven
/// setURI, revert); the nested-timer event dispatch with its owner
/// re-check (view close, text overflow, the both-flags setURI, the
/// selectedTab browser-state reset); and the else-if owner null.
/// details: FUNCTIONS.md (handle_urlbar_close).
#[must_use]
pub fn handle_urlbar_close(input: &UrlbarCloseInput) -> UrlbarCloseUpdate {
    // if (gURLBar._zenHandleUrlbarClose) { gURLBar._zenHandleUrlbarClose = null; }
    let zen_handle_urlbar_close_nulled = input.zen_handle_urlbar_close_was_set;

    // const isFocusedBefore = gURLBar.focused;   (captured before the timer)
    // setTimeout(() => { ... }, 0);   (0 ms always fires — the port models the body)

    // if (this.isOwner(closeSeq)) { ... }
    let owner_block = input.is_owner;

    // const lastTab = this.lastTab;
    // if (lastTab && !lastTab.closing && lastTab.documentGlobal &&
    //     !lastTab.documentGlobal.closed && gBrowser.selectedTab === lastTab) { ... }
    let last_tab_guard = owner_block
        && input.last_tab_exists
        && !input.last_tab_closing
        && input.last_tab_document_global_exists
        && !input.last_tab_document_global_closed
        && input.selected_tab_is_last_tab;

    // if (onSwitch) { this.clearSessionData(); }   (Q3125 seam; NULLS the
    // prev-urlbar-label field — see module docs) else { ...deferred clear... }
    let clear_session_data_called = owner_block && input.on_switch;
    let clear_deferred = owner_block && !input.on_switch;

    // if (this.prevUrlbarLabel) { gURLBar.setURI({ uri, dueToTabSwitch: onSwitch,
    //   isSameDocument: !onSwitch }); }
    // — in the onSwitch arm the label is already NULL (clearSessionData ran
    // first), so the first setURI requires the else arm AND a Some label.
    let set_uri_first = owner_block && !input.on_switch && input.prev_urlbar_label.is_some();

    // if (isFocusedBefore) { setTimeout(() => { ... }, 0); }
    // else if (this.isOwner(closeSeq)) { this.owner = null; }
    let nested = input.is_focused_before;
    // The dispatch happens BEFORE the nested owner re-check; the re-check
    // gates everything after it (later tick — interference can flip it).
    let nested_passes = nested && input.is_owner_nested;

    // const selectedTab = gBrowser.selectedTab;
    // if (selectedTab && selectedTab.linkedBrowser && !selectedTab.closing && onSwitch) { ... }
    let selected_tab_guard = nested_passes
        && input.selected_tab_exists
        && input.selected_tab_has_linked_browser
        && !input.selected_tab_closing
        && input.on_switch;

    UrlbarCloseUpdate {
        zen_handle_urlbar_close_nulled,
        zen_newtab_attribute_removed: owner_block,
        last_tab_visually_selected: last_tab_guard,
        last_tab_cleared: last_tab_guard,
        newtab_buttons_unmarked: if owner_block {
            input.newtab_button_count
        } else {
            0
        },
        clear_session_data_called,
        last_search_set_to: clear_deferred
            .then(|| input.untrimmed_value.clone().unwrap_or_default()),
        clear_timeout_cleared: clear_deferred && input.had_clear_timeout,
        clear_timeout_scheduled: clear_deferred,
        clear_timeout_delay: input.wait_to_clear,
        set_uri_first_called: set_uri_first,
        set_uri_first_uri: if set_uri_first {
            input.prev_urlbar_label.clone()
        } else {
            None
        },
        set_uri_first_due_to_tab_switch: input.on_switch,
        set_uri_first_is_same_document: !input.on_switch,
        revert_called: owner_block,
        zen_urlbar_closed_dispatched: nested,
        event_detail_on_switch: input.on_switch,
        event_detail_on_element_picked: input.on_element_picked,
        event_detail_close_seq: input.close_seq,
        nested_early_returned: nested && !input.is_owner_nested,
        nested_owner_nulled: nested_passes,
        view_close_called: nested_passes,
        view_close_element_picked: input.on_element_picked,
        update_text_overflow_called: nested_passes,
        set_uri_second_called: nested_passes && input.on_element_picked && input.on_switch,
        browser_state_fetched: selected_tab_guard,
        browser_state_urlbar_focused_nulled: selected_tab_guard && input.browser_state_exists,
        owner_nulled_in_else: !nested && input.is_owner,
    }
}

// --- B269 (Q3125): clearSessionData ------------------------------------------

/// Carrier for the `#clearSessionData()` state leg — the controller's
/// private fields the function TOUCHES (`ZenUrlbarController.mjs:
/// 182-186`, Q3125). ONLY those two: the rest of the controller state
/// is host-side (the probe X4 golden pins the boundary — the `other`
/// field rides outside the carrier and stays untouched).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlbarSessionData {
    /// JS `this.prevUrlbarLabel` — the previous urlbar label; the
    /// clear assigns `null` (JS null -> Rust `None`). The B348 input
    /// carried the SAME field as `prev_urlbar_label` (urlbar_close.rs
    /// input carrier) — the seam and this carrier read one JS field.
    pub prev_urlbar_label: Option<String>,
    /// JS `this.lastSearch` — the last search string; the clear
    /// assigns `""` (-> `String::new()`).
    pub last_search: String,
}

/// Clean-room port: `#clearSessionData()`
/// (`src/zen/urlbar/ZenUrlbarController.mjs:182-186`, Q3125 — size 4,
/// easy): the controller's unconditional two-assignment session
/// clear. The B348 port of `handleUrlbarClose` recorded the CALL-SITE
/// only (the `clear_session_data_called` outcome field + the module
/// doc's «queue Q3125 NOT_STARTED» note); this block ports the
/// SEMANTICS the seam points at — the onSwitch arm's first call (the
/// module-doc fidelity quirk :32-36: the clear NULLS the label field
/// BEFORE the later label check, so the check can never fire in the
/// onSwitch arm).
///
/// QUIRKS (recorded, NOT fixed):
/// - the assignments are UNCONDITIONAL — no guard leg; a prior
///   `Some("")` is overwritten with `None` like any other value
///   (probe X3);
/// - `null` assigned over `null` is a no-op observationally (probe
///   X5) but the port re-assigns anyway (the oracle has no read leg);
/// - the two fields are the WHOLE scope — everything else on the
///   JS controller is untouched (probe X4 boundary).
///
/// Probe b269_probe.js X1-X5 (Node host-language reimplementation;
/// NOT original-code runs).
pub fn clear_session_data(data: &mut UrlbarSessionData) {
    // JS: this.prevUrlbarLabel = null; — UNCONDITIONAL.
    data.prev_urlbar_label = None;
    // JS: this.lastSearch = ""; — UNCONDITIONAL.
    data.last_search = String::new();
}
