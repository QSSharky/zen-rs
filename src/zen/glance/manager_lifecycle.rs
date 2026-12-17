// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenGlanceManager lifecycle/registration
//! family (B117): the bootstrap sequencer, the overlay-click guard,
//! the application-observer adapter, the glance registration and the
//! animation-state setter. Original: `src/zen/glance/ZenGlanceManager.mjs`
//! (:47-52, :293-300, :308-312, :405-412, :602-605). Host data (the
//! `#glances` map, the overlay/contentWrapper elements, the fields)
//! is caller-side; every operation is a seam.

/// Clean-room `init`. Original
/// `src/zen/glance/ZenGlanceManager.mjs:47-52` (Q1204): the
/// bootstrap sequencer — FOUR private setup legs in FIXED order
/// (probe P1a): setupEventListeners, setupPreferences, setupObservers,
/// insertIntoContextMenu. Exactly four legs per call (P1b — no
/// guards).
pub fn init(
    setup_event_listeners: impl FnOnce(),
    setup_preferences: impl FnOnce(),
    setup_observers: impl FnOnce(),
    insert_into_context_menu: impl FnOnce(),
) {
    // JS: this.#setupEventListeners();
    setup_event_listeners();
    // JS: this.#setupPreferences();
    setup_preferences();
    // JS: this.#setupObservers();
    setup_observers();
    // JS: this.#insertIntoContextMenu();
    insert_into_context_menu();
}

/// Clean-room `onOverlayClick(event)`. Original
/// `src/zen/glance/ZenGlanceManager.mjs:293-300` (Q1217): the
/// overlay-click guard. The TWO boolean reads are caller-side
/// event decompositions — note the ASYMMETRY: the first is
/// `event.target === this.overlay` (equality), the second is
/// `event.originalTarget !== this.contentWrapper` (INEQUALITY —
/// probe P2c: a click ON the content wrapper yields false). The
/// `&&` gates the close; the `{ onTabClose: true }` payload is the
/// port's identity — the seam receives the VERBATIM `true`.
pub fn on_overlay_click(
    is_overlay_click: bool,
    is_not_content_click: bool,
    close_glance: impl FnOnce(bool),
) {
    // JS: const isOverlayClick = event.target === this.overlay;
    //     const isNotContentClick = event.originalTarget !== this.contentWrapper;
    //     if (isOverlayClick && isNotContentClick) {
    if is_overlay_click && is_not_content_click {
        // JS: this.closeGlance({ onTabClose: true }); — VERBATIM payload.
        close_glance(true);
    }
}

/// Clean-room `observe(subject, topic)`. Original
/// `src/zen/glance/ZenGlanceManager.mjs:308-312` (Q1218): the
/// application-observer adapter — the STRICT `===` comparison
/// against the VERBATIM `"quit-application-requested"` topic
/// (probe P3d: case-sensitive) gates the onUnload leg. QUIRK: the
/// `subject` parameter is DEAD (never read — recorded, not fixed).
pub fn observe(topic: &str, on_unload: impl FnOnce()) {
    // JS: if (topic === "quit-application-requested") {
    if topic == "quit-application-requested" {
        // JS: this.onUnload();
        on_unload();
    }
}

/// Clean-room `registerGlance(newTab, currentTab, glanceId)` (the
/// private method, `ZenGlanceManager.mjs:405-412`, Q1223): the
/// glance registration — the map entry `{ tab: newTab, parentTab:
/// currentTab, browser: newTab.linkedBrowser }` (probe P4b: the
/// linked-browser read comes from the NEW tab) set under the glance
/// id, THEN `this.#currentGlanceID = glanceId` (P4c — the set
/// precedes the current-id write). The entry fields travel through
/// the map-set seam as (glance_id, tab, parent_tab, browser).
pub fn register_glance(
    new_tab: u64,
    current_tab: u64,
    glance_id: u64,
    linked_browser: impl FnOnce(u64) -> u64,
    map_set: impl FnOnce(u64, u64, u64, u64),
    set_current_glance_id: impl FnOnce(u64),
) {
    // JS: this.#glances.set(glanceId, {
    //         tab: newTab,
    //         parentTab: currentTab,
    //         browser: newTab.linkedBrowser,
    //     });
    map_set(glance_id, new_tab, current_tab, linked_browser(new_tab));
    // JS: this.#currentGlanceID = glanceId;
    set_current_glance_id(glance_id);
}

/// Clean-room `setAnimationState(isAnimating)` (the private method,
/// `ZenGlanceManager.mjs:602-605`, Q1232): the dual animation-flag
/// write — BOTH fields receive the SAME value (probe P5c) in the
/// FIXED order [animatingOpen, _animating] (the distinct field
/// names — P5d — are the host's; the seams mirror them one-to-one).
pub fn set_animation_state(
    is_animating: bool,
    set_animating_open: impl FnOnce(bool),
    set_animating: impl FnOnce(bool),
) {
    // JS: this.animatingOpen = isAnimating;
    set_animating_open(is_animating);
    // JS: this._animating = isAnimating;
    set_animating(is_animating);
}

// --- B219: the glance lifecycle family (ZenGlanceManager.mjs
// --- :1497/:1454/:1208/:1656/:1667) — Q1271/Q1268/Q1258/Q1277/
// --- Q1278 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 9/6/8/5/11 — easy-прокси (≤ ~11; on_fullscreen_entered s=11
// --- — border, тело ПЛОСКОЕ: 2 guard-ветки) — flat-family
// --- default (QUESTIONS #14 precedent; probe b219_probe.js
// --- PROBE_OK). The linkedBrowser resolution of the parent-flag
// --- legs is host-side (the seam receives the parent-tab handle).

/// Clean-room port: the glance-state setter (`#setGlanceStates()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1497`, Q1271 — size 9):
/// the TWO parent linkedBrowser flags + the TWO browser flags +
/// the «zen-glance-selected» attr + the fillOverlay delegation +
/// the _visuallySelected leg — 7 legs (probe P1). The
/// leading-`#` dropped (B171).
pub fn set_glance_states(
    parent_tab: u64,
    browser: u64,
    mut set_parent_flag: impl FnMut(u64, &str, bool),
    mut set_browser_flag: impl FnMut(u64, &str, bool),
    set_attribute: impl FnOnce(u64, &str, bool),
    fill_overlay: impl FnOnce(u64),
    set_visually_selected: impl FnOnce(u64, bool),
) {
    // JS: this.#currentParentTab.linkedBrowser.zenModeActive = true;
    // — the parent-owned flag (the host seam resolves
    // linkedBrowser internally).
    set_parent_flag(parent_tab, "zenModeActive", true);
    // JS: this.#currentParentTab.linkedBrowser.docShellIsActive = true;
    set_parent_flag(parent_tab, "docShellIsActive", true);
    // JS: this.#currentBrowser.zenModeActive = true;
    set_browser_flag(browser, "zenModeActive", true);
    // JS: this.#currentBrowser.docShellIsActive = true;
    set_browser_flag(browser, "docShellIsActive", true);
    // JS: this.#currentBrowser.setAttribute("zen-glance-selected", true);
    // — the VERBATIM attr + the VERBATIM true.
    set_attribute(browser, "zen-glance-selected", true);
    // JS: this.fillOverlay(this.#currentBrowser); — the overlay
    // fill delegation (the B218 sibling shape — the CURRENT
    // browser handle).
    fill_overlay(browser);
    // JS: this.#currentParentTab._visuallySelected = true; — the
    // VERBATIM true.
    set_visually_selected(parent_tab, true);
}

/// Clean-room port: the glance-state resetter
/// (`#resetGlanceState(setNewID)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1454`, Q1268 — size 6):
/// the «glance-id» attr removal + the deleteGlance of the OLD id
/// + the NEW-id store + the duringOpening clear — 4 legs (probe P2).
///
/// NOTE: the SINGULAR form — the PLURAL `#resetGlanceStates`
/// (:1563, Q1274) is a SEPARATE queue row (not this port). The
/// leading-`#` dropped (B171).
pub fn reset_glance_state(
    parent_tab: u64,
    current_glance_id: u64,
    set_new_id: u64,
    remove_attribute: impl FnOnce(u64, &str),
    delete_glance: impl FnOnce(u64),
    set_glance_id: impl FnOnce(u64),
    set_during_opening: impl FnOnce(bool),
) {
    // JS: this.#currentParentTab.removeAttribute("glance-id"); —
    // the VERBATIM attr literal.
    remove_attribute(parent_tab, "glance-id");
    // JS: this.#deleteGlance(this.#currentGlanceID); — the OLD id
    // (the pre-store value).
    delete_glance(current_glance_id);
    // JS: this.#currentGlanceID = setNewID; — the NEW id store.
    set_glance_id(set_new_id);
    // JS: this.#duringOpening = false; — the VERBATIM false.
    set_during_opening(false);
}

/// Clean-room port: the closing preparation
/// (`#prepareGlanceForClosing()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1208`, Q1258 — size 8):
/// the «Critical: this line must not be touched» display leg
/// FIRST + the «glance-closing»/«fade-out» attrs + the
/// pointerEvents style + the quickCloseGlance delegation with
/// the VERBATIM {justAnimateParent: true, clearID: false} — 5
/// legs (probe P3). The leading-`#` dropped (B171).
pub fn prepare_glance_for_closing(
    current_tab: u64,
    overlay: u64,
    mut set_style: impl FnMut(u64, &str, &str),
    mut set_attribute: impl FnMut(u64, &str, bool),
    quick_close_glance: impl FnOnce(bool, bool),
) {
    // JS: this.#currentTab.style.display = "none"; — the «Critical:
    // This line must not be touched - it works for unknown
    // reasons» comment line — the FIRST leg (the VERBATIM «none»).
    set_style(current_tab, "display", "none");
    // JS: this.#currentTab.setAttribute("glance-closing", true);
    set_attribute(current_tab, "glance-closing", true);
    // JS: this.overlay.setAttribute("fade-out", true);
    set_attribute(overlay, "fade-out", true);
    // JS: this.overlay.style.pointerEvents = "none";
    set_style(overlay, "pointerEvents", "none");
    // JS: this.quickCloseGlance({ justAnimateParent: true,
    // clearID: false }); — the VERBATIM option pair (the port
    // owns the literals; the seam carries them).
    quick_close_glance(true, false);
}

/// Clean-room port: the tab-close event filter
/// (`onTabClose(event)` — `src/zen/glance/ZenGlanceManager.mjs:1656`,
/// Q1277 — size 5): the STRICT target reference equality + the
/// closeGlance({onTabClose: true}) delegation — 0/1 legs (probe
/// P4 witnesses). The PUBLIC method (no `#` — the B117 event-
/// handler shape; the host binds it at :55).
pub fn on_tab_close(event_target: u64, parent_tab: u64, close_glance: impl FnOnce(bool)) {
    // JS: if (event.target === this.#currentParentTab) { — the
    // STRICT reference equality (the B217 on_end sibling shape).
    if event_target == parent_tab {
        // JS: this.closeGlance({ onTabClose: true }); — the
        // VERBATIM option literal (the port owns it).
        close_glance(true);
    }
}

/// Clean-room port: the fullscreen-entered event filter
/// (`onFullscreenEntered(event)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1667`, Q1278 — size 11):
/// the browser-FALSY guard (None → ZERO legs — the equality NEVER
/// runs) + the STRICT target equality + the fullyOpenGlance
/// delegation — 0/1 legs (probe P5 witnesses). The PUBLIC method
/// (no `#`; the host binds it at :59).
pub fn on_fullscreen_entered(
    event_target: u64,
    browser: Option<u64>,
    fully_open_glance: impl FnOnce(),
) {
    // JS: const browser = this.#currentBrowser; if (!browser) {
    // return; } — the FALSY guard (the B215 optional-chain shape:
    // None → the seam NEVER called).
    let browser = match browser {
        Some(v) => v,
        None => return,
    };
    // JS: if (event.target === browser) { — the STRICT reference
    // equality.
    if event_target == browser {
        // JS: this.fullyOpenGlance(); — the full-open delegation.
        fully_open_glance();
    }
}
