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
