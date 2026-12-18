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

// --- B220: the tab-lifecycle state family (ZenGlanceManager.mjs
// --- :217/:419/:1881/:1894/:2050) — Q1211/Q1224/Q1287/Q1288/
// --- Q1295 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 4/5/9/13/9 — у easy-прокси (prepare_tab_for_full_open 13 —
// --- border; тело ПЛОСКОЕ линейное) — flat-family default
// --- (QUESTIONS #15 precedent; probe b220_probe.js PROBE_OK).
// --- The PINNING PAIR (handle_zen_folder_pinning +
// --- handle_zen_folder_pinning_for_split) — IDENTICAL bodies
// --- (the chain source: field vs PARAMETER).

/// Clean-room port: the observer setup (`#setupObservers()` —
/// `src/zen/glance/ZenGlanceManager.mjs:217`, Q1211 — size 4):
/// the «quit-application-requested» app-observer + the «unload»
/// window listener with the VERBATIM {once: true} option — 2 legs
/// (probe P1). The leading-`#` dropped (B171).
pub fn setup_observers(
    add_observer: impl FnOnce(&str),
    add_unload_listener: impl FnOnce(&str, bool),
) {
    // JS: Services.obs.addObserver(this, "quit-application-requested");
    // — the VERBATIM topic literal (the port owns it).
    add_observer("quit-application-requested");
    // JS: window.addEventListener("unload", this.onUnload.bind(this),
    // { once: true }); — the VERBATIM event + the once option
    // (the port owns the literals; the seam carries them).
    add_unload_listener("unload", true);
}

/// Clean-room port: the overlay fill (`fillOverlay(browser)` —
/// `src/zen/glance/ZenGlanceManager.mjs:419`, Q1224 — size 5 —
/// PUBLIC method): the THREE closest() queries with the VERBATIM
/// selectors (the assignments are UNCONDITIONAL — a null result
/// is a value — probe P2 null witness) — 3 legs; the return tuple
/// is the host-side field store (overlay / browserWrapper /
/// contentWrapper). The B219 set_glance_states sibling (the
/// fill_overlay delegation).
pub fn fill_overlay(
    browser: u64,
    mut closest: impl FnMut(u64, &str) -> Option<u64>,
) -> (Option<u64>, Option<u64>, Option<u64>) {
    // JS: this.overlay = browser.closest(".browserSidebarContainer");
    let overlay = closest(browser, ".browserSidebarContainer");
    // JS: this.browserWrapper = browser.closest(".browserContainer");
    let browser_wrapper = closest(browser, ".browserContainer");
    // JS: this.contentWrapper = browser.closest(".browserStack");
    let content_wrapper = closest(browser, ".browserStack");
    // The THREE field assignments — the return tuple (host-side).
    (overlay, browser_wrapper, content_wrapper)
}

/// Clean-room port: the folder-pinning guard
/// (`#handleZenFolderPinning()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1881`, Q1287 — size 9):
/// the OPTIONAL parentTab chain (None → the seam NEVER called —
/// short-circuit) + the getBoolPref «zen.folders.owned-tabs-in-folder»
/// VERBATIM + the && left-to-right short-circuit + the pinTab of
/// the CURRENT tab — 1/2/3 legs (probe P3 witnesses). The
/// leading-`#` dropped (B171).
pub fn handle_zen_folder_pinning(
    current_parent_tab: Option<u64>,
    current_tab: u64,
    is_zen_folder: impl FnOnce(u64) -> bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
    pin_tab: impl FnOnce(u64),
) {
    // JS: const isZenFolder = this.#currentParentTab?.group?.isZenFolder;
    // — the OPTIONAL chain (None → the seam NEVER called — the
    // B215 optional-chain shape; probe P3 null-parent witness).
    let is_zen_folder = match current_parent_tab {
        Some(tab) => is_zen_folder(tab),
        None => false,
    };
    // JS: if (Services.prefs.getBoolPref("zen.folders.owned-tabs-in-folder")
    // && isZenFolder) { gBrowser.pinTab(this.#currentTab); } — the
    // && left-to-right (the pref seam runs BEFORE the flag check;
    // the VERBATIM pref literal — the port owns it).
    if get_bool_pref("zen.folders.owned-tabs-in-folder") && is_zen_folder {
        // JS: gBrowser.pinTab(this.#currentTab); — the CURRENT tab
        // (NOT the parent — the pair invariant).
        pin_tab(current_tab);
    }
}

/// Clean-room port: the full-open preparation
/// (`#prepareTabForFullOpen()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1894`, Q1288 — size 13):
/// the «zen-glance-tab» removal + the clearContainerStyles of the
/// browserWrapper + the «glance-id» removals ×2 (tab + parent) +
/// the selectedTab set + the closest «.browserSidebarContainer» +
/// the «zen-glance-background» class removal + the
/// _visuallySelected false + the TabStateFlusher.flush — 9 legs
/// (probe P4). The leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn prepare_tab_for_full_open(
    current_tab: u64,
    current_parent_tab: u64,
    browser_wrapper: u64,
    current_tab_linked_browser: u64,
    mut remove_attribute: impl FnMut(u64, &str),
    clear_container_styles: impl FnOnce(u64),
    set_selected_tab: impl FnOnce(u64),
    closest_sidebar: impl FnOnce(u64, &str) -> u64,
    remove_class: impl FnOnce(u64, &str),
    set_visually_selected: impl FnOnce(u64, bool),
    flush_tab_state: impl FnOnce(u64),
) {
    // JS: this.#currentTab.removeAttribute("zen-glance-tab");
    remove_attribute(current_tab, "zen-glance-tab");
    // JS: this.#clearContainerStyles(this.browserWrapper); — the
    // B219-family sibling (the manager_accessors port).
    clear_container_styles(browser_wrapper);
    // JS: this.#currentTab.removeAttribute("glance-id");
    remove_attribute(current_tab, "glance-id");
    // JS: this.#currentParentTab.removeAttribute("glance-id");
    remove_attribute(current_parent_tab, "glance-id");
    // JS: gBrowser.selectedTab = this.#currentTab;
    set_selected_tab(current_tab);
    // JS: this.#currentParentTab.linkedBrowser.closest
    // (".browserSidebarContainer").classList.remove
    // ("zen-glance-background"); — the chain (the host resolves
    // linkedBrowser.closest internally) + the VERBATIM class.
    let sidebar = closest_sidebar(current_parent_tab, ".browserSidebarContainer");
    remove_class(sidebar, "zen-glance-background");
    // JS: this.#currentParentTab._visuallySelected = false; — the
    // VERBATIM false.
    set_visually_selected(current_parent_tab, false);
    // JS: gBrowser.TabStateFlusher.flush(this.#currentTab.linkedBrowser);
    // — the CURRENT tab's linkedBrowser (NOT the parent's).
    flush_tab_state(current_tab_linked_browser);
}

/// Clean-room port: the split-view folder-pinning guard
/// (`#handleZenFolderPinningForSplit(parentTab)` —
/// `src/zen/glance/ZenGlanceManager.mjs:2050`, Q1295 — size 9):
/// the PINNING PAIR sibling — the body is IDENTICAL to the field
/// variant (the chain source is the PARAMETER parentTab; the pin
/// target remains the CURRENT tab) — 1/2/3 legs (probe P5
/// witnesses). The leading-`#` dropped (B171).
pub fn handle_zen_folder_pinning_for_split(
    parent_tab: Option<u64>,
    current_tab: u64,
    is_zen_folder: impl FnOnce(u64) -> bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
    pin_tab: impl FnOnce(u64),
) {
    // JS: const isZenFolder = parentTab?.group?.isZenFolder; — the
    // OPTIONAL chain on the PARAMETER (None → the seam NEVER
    // called — probe P5 null-parent witness).
    let is_zen_folder = match parent_tab {
        Some(tab) => is_zen_folder(tab),
        None => false,
    };
    // JS: if (Services.prefs.getBoolPref("zen.folders.owned-tabs-in-folder")
    // && isZenFolder) { gBrowser.pinTab(this.#currentTab); } — the
    // && left-to-right + the VERBATIM pref literal.
    if get_bool_pref("zen.folders.owned-tabs-in-folder") && is_zen_folder {
        // JS: gBrowser.pinTab(this.#currentTab); — the CURRENT tab
        // (the pair invariant — NOT the parentTab parameter).
        pin_tab(current_tab);
    }
}

// --- B221: the open/configure lifecycle family (ZenGlanceManager.mjs
// --- :208/:387/:1481/:1800/:1814) — Q1210/Q1222/Q1270/Q1284/
// --- Q1285 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 8/10/12/10/10 — у easy-прокси (configure_glance_elements 12
// --- — border) — flat-family default (QUESTIONS #16 precedent;
// --- probe b221_probe.js PROBE_OK).

/// Clean-room port: the lazy-preference setup
/// (`#setupPreferences()` — `src/zen/glance/ZenGlanceManager.mjs:208`,
/// Q1210 — size 8): the XPCOMUtils.defineLazyPreferenceGetter with
/// the THREE VERBATIM literals (the JS constant name + the pref
/// path + the false default) — 1 leg (probe P1). The
/// leading-`#` dropped (B171).
pub fn setup_preferences(
    lazy_pref: u64,
    define_lazy_preference_getter: impl FnOnce(u64, &str, &str, bool),
) {
    // JS: XPCOMUtils.defineLazyPreferenceGetter(this._lazyPref,
    // "SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE",
    // "zen.glance.open-essential-external-links", false); — ALL
    // THREE literals VERBATIM (the port owns them; the seam
    // carries them).
    define_lazy_preference_getter(
        lazy_pref,
        "SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE",
        "zen.glance.open-essential-external-links",
        false,
    );
}

/// Clean-room port: the new-tab configurator
/// (`#configureNewTab(newTab, currentTab, glanceId)` —
/// `src/zen/glance/ZenGlanceManager.mjs:387`, Q1222 — size 10):
/// the zenDefaultUserContextId hasAttribute GUARD (the conditional
/// set) + the «.tab-content» querySelector + the appendChild +
/// the setAttribute trio (zen-glance-tab + glance-id ×2 owners) —
/// 6/7 legs (probe P2 witnesses). The leading-`#` dropped (B171).
pub fn configure_new_tab(
    new_tab: u64,
    current_tab: u64,
    glance_id: u64,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    // The VALUE is a STRING — the DOM setAttribute stringifies
    // every value (the JS `true` leg carries «true»; the id leg
    // carries the decimal form). One seam, four calls → FnMut.
    mut set_attribute: impl FnMut(u64, &str, &str),
    query_content: impl FnOnce(u64, &str) -> u64,
    append_child: impl FnOnce(u64, u64),
) {
    // JS: if (currentTab.hasAttribute("zenDefaultUserContextId")) {
    // newTab.setAttribute("zenDefaultUserContextId", true); } —
    // the GUARD first (the VERBATIM attr literal ×2).
    if has_attribute(current_tab, "zenDefaultUserContextId") {
        set_attribute(new_tab, "zenDefaultUserContextId", "true");
    }
    // JS: currentTab.querySelector(".tab-content").appendChild(newTab);
    // — the VERBATIM selector (the host resolves the chain; the
    // appendChild carries the CONTENT element + the new tab).
    let content = query_content(current_tab, ".tab-content");
    append_child(content, new_tab);
    // JS: newTab.setAttribute("zen-glance-tab", true);
    set_attribute(new_tab, "zen-glance-tab", "true");
    // JS: newTab.setAttribute("glance-id", glanceId); — the
    // decimal string form (the seam carries the stringified id).
    let glance_id_str = glance_id.to_string();
    set_attribute(new_tab, "glance-id", &glance_id_str);
    // JS: currentTab.setAttribute("glance-id", glanceId); — the
    // SECOND owner (the current tab — the pair).
    set_attribute(current_tab, "glance-id", &glance_id_str);
}

/// Clean-room port: the glance-elements configurator
/// (`#configureGlanceElements()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1481`, Q1270 — size 12):
/// the closest «.browserSidebarContainer» chain + the classList
/// add «zen-glance-background» + remove «zen-glance-overlay» +
/// add «deck-selected» (container) + add «deck-selected» +
/// add «zen-glance-overlay» (overlay) — 6 legs (probe P3). The
/// leading-`#` dropped (B171).
pub fn configure_glance_elements(
    parent_tab: u64,
    overlay: u64,
    closest_sidebar: impl FnOnce(u64, &str) -> u64,
    // Both class seams run MULTIPLE times (add ×4 / remove ×1)
    // → FnMut declared mut.
    mut class_add: impl FnMut(u64, &str),
    mut class_remove: impl FnMut(u64, &str),
) {
    // JS: const parentBrowserContainer = this.#currentParentTab
    // .linkedBrowser.closest(".browserSidebarContainer"); — the
    // chain (the host resolves linkedBrowser.closest internally).
    let container = closest_sidebar(parent_tab, ".browserSidebarContainer");
    // JS: parentBrowserContainer.classList.add("zen-glance-background");
    class_add(container, "zen-glance-background");
    // JS: parentBrowserContainer.classList.remove("zen-glance-overlay");
    class_remove(container, "zen-glance-overlay");
    // JS: parentBrowserContainer.classList.add("deck-selected");
    class_add(container, "deck-selected");
    // JS: this.overlay.classList.add("deck-selected");
    class_add(overlay, "deck-selected");
    // JS: this.overlay.classList.add("zen-glance-overlay");
    class_add(overlay, "zen-glance-overlay");
}

/// Clean-room port: the tab-open delegation
/// (`#openGlanceForTab(tab)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1800`, Q1284 — size 10):
/// the openGlance({url: undefined}, tab, tab.owner) delegation —
/// 1 leg (probe P4). The comment quirk «No need for
/// triggeringPrincipal here» documents the ABSENT option (the
/// port owns the shape — the url is the VERBATIM undefined/None).
/// The leading-`#` dropped (B171).
pub fn open_glance_for_tab(
    tab: u64,
    tab_owner: u64,
    open_glance: impl FnOnce(Option<u64>, u64, u64),
) {
    // JS: this.openGlance({ url: undefined,
    // // No need for triggeringPrincipal here }, tab, tab.owner);
    // — the {url: undefined} VERBATIM (the None shape; the
    // triggeringPrincipal is ABSENT — the comment quirk).
    open_glance(None, tab, tab_owner);
}

/// Clean-room port: the opening finisher
/// (`finishOpeningGlance()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1814`, Q1285 — size 10 —
/// PUBLIC method): the _invalidateCachedTabs + the
/// updateTabsContainers + the «zen-glance-overlay» class removal +
/// the clearContainerStyles + the animatingFullOpen false + the
/// closeGlance({noAnimation: true, skipPermitUnload: true}) + the
/// deleteGlance of the CURRENT id — 7 legs (probe P5; the
/// `const glanceID = this.#currentGlanceID` read is a host-side
/// value flow — NO observable leg).
#[allow(clippy::too_many_arguments)]
pub fn finish_opening_glance(
    overlay: u64,
    browser_wrapper: u64,
    current_glance_id: u64,
    invalidate_cached_tabs: impl FnOnce(),
    update_tabs_containers: impl FnOnce(),
    class_remove: impl FnOnce(u64, &str),
    clear_container_styles: impl FnOnce(u64),
    set_animating_full_open: impl FnOnce(bool),
    close_glance: impl FnOnce(bool, bool),
    delete_glance: impl FnOnce(u64),
) {
    // JS: gBrowser.tabContainer._invalidateCachedTabs();
    invalidate_cached_tabs();
    // JS: gZenWorkspaces.updateTabsContainers();
    update_tabs_containers();
    // JS: this.overlay.classList.remove("zen-glance-overlay");
    class_remove(overlay, "zen-glance-overlay");
    // JS: this.#clearContainerStyles(this.browserWrapper); — the
    // B219/B220-family sibling.
    clear_container_styles(browser_wrapper);
    // JS: this.animatingFullOpen = false; — the VERBATIM false.
    set_animating_full_open(false);
    // JS: const glanceID = this.#currentGlanceID; — the field read
    // (host-side value flow — NO observable leg; the delete leg
    // carries it).
    // JS: this.closeGlance({ noAnimation: true, skipPermitUnload: true });
    // — the VERBATIM option pair (the port owns the literals).
    close_glance(true, true);
    // JS: this.#deleteGlance(glanceID); — the CURRENT id.
    delete_glance(current_glance_id);
}

// --- B222: the element-preview family (ZenGlanceManager.mjs
// --- :700/:717/:1359/:431/:367) — Q1238/Q1239/Q1265/Q1225/
// --- Q1221 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 10/12/8/9/12 — у easy-прокси (handle_element_preview 12 и
// --- create_tab_options 12 — border; тела ПЛОСКИЕ) — flat-family
// --- default (QUESTIONS #17 precedent; probe b222_probe.js
// --- PROBE_OK).
// --- The PREVIEW TRIO: createGlancePreviewElement (the factory) +
// --- handleElementPreview (the !elementData guard + the map set) +
// --- addElementPreview (the JS-truthiness guard variant — БЕЗ map
// --- set; пара-различие в FINDINGS).

/// Clean-room port: the preview-element factory
/// (`#createGlancePreviewElement(src)` —
/// `src/zen/glance/ZenGlanceManager.mjs:700`, Q1238 — size 10):
/// the XUL «image» element + the «src» attribute + the «div»
/// parent with the «zen-glance-element-preview» class + the
/// appendChild — 5 legs; the return value is the PARENT handle
/// (probe P1). The leading-`#` dropped (B171).
pub fn create_glance_preview_element(
    src: u64,
    create_xul_element: impl FnOnce(&str) -> u64,
    set_attribute: impl FnOnce(u64, &str, u64),
    create_element: impl FnOnce(&str) -> u64,
    class_add: impl FnOnce(u64, &str),
    append_child: impl FnOnce(u64, u64),
) -> u64 {
    // JS: const imageDataElement = document.createXULElement("image");
    // — the VERBATIM tag (the port owns it).
    let image = create_xul_element("image");
    // JS: imageDataElement.setAttribute("src", src); — the
    // VERBATIM attr name.
    set_attribute(image, "src", src);
    // JS: const parent = document.createElement("div"); — the
    // eslint-disable no-shadow quirk (the `parent` shadowing is
    // NOT observable — FINDINGS note).
    let parent = create_element("div");
    // JS: parent.classList.add("zen-glance-element-preview");
    class_add(parent, "zen-glance-element-preview");
    // JS: parent.appendChild(imageDataElement);
    append_child(parent, image);
    // JS: return parent; — the PARENT handle (the return value).
    parent
}

/// Clean-room port: the element-preview handler
/// (`#handleElementPreview(data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:717`, Q1239 — size 12):
/// the `!data.elementData` GUARD (None → ZERO legs + None) + the
/// createGlancePreviewElement delegation + the browserWrapper
/// prepend + the glances-map elementImageData field set + the
/// return — 3 legs on the Some path (probe P2 witnesses). The
/// leading-`#` dropped (B171).
pub fn handle_element_preview(
    element_data: Option<u64>,
    browser_wrapper: u64,
    current_glance_id: u64,
    create_preview: impl FnOnce(u64) -> u64,
    prepend: impl FnOnce(u64, u64),
    set_element_image_data: impl FnOnce(u64, u64),
) -> Option<u64> {
    // JS: if (!data.elementData) { return null; } — the GUARD
    // first (None → the seam NEVER called — zero legs; the `?`
    // early return mirrors the JS return-null).
    let data = element_data?;
    // JS: const imageDataElement = this.#createGlancePreviewElement
    // (data.elementData); — the factory DELEGATION (the seam; the
    // factory internals pinned by the create_glance_preview_element
    // port — probe P1).
    let image = create_preview(data);
    // JS: this.browserWrapper.prepend(imageDataElement);
    prepend(browser_wrapper, image);
    // JS: this.#glances.get(this.#currentGlanceID).elementImageData
    // = data.elementData; — the map field set (the host resolves
    // the map get internally).
    set_element_image_data(current_glance_id, data);
    // JS: return imageDataElement;
    Some(image)
}

/// Clean-room port: the add-preview guard variant
/// (`#addElementPreview(elementImageData)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1359`, Q1265 — size 8):
/// the JS-TRUTHINESS guard (`if (elementImageData)` — the falsy
/// corners null/undefined/""/0 → ZERO legs + None — the B218
/// truthiness lesson; the host maps the falsy strings to None) +
/// the factory delegation + the prepend — 2 legs on the truthy
/// path; NOTE: NO glances-map set (the PAIR difference vs
/// handle_element_preview — FINDINGS). The leading-`#` dropped
/// (B171).
pub fn add_element_preview(
    element_image_data: Option<u64>,
    browser_wrapper: u64,
    create_preview: impl FnOnce(u64) -> u64,
    prepend: impl FnOnce(u64, u64),
) -> Option<u64> {
    // JS: if (elementImageData) { ... } — the TRUTHINESS guard
    // (None → the seam NEVER called — zero legs; the falsy
    // «»/0 corners are the host's None mapping; the `?` early
    // return mirrors the JS falsy-skip).
    let data = element_image_data?;
    // JS: const imageDataElement = this.#createGlancePreviewElement
    // (elementImageData); — the factory DELEGATION.
    let image = create_preview(data);
    // JS: this.browserWrapper.prepend(imageDataElement);
    prepend(browser_wrapper, image);
    // JS: return imageDataElement;
    Some(image)
}

/// Clean-room port: the overlay-buttons cloner
/// (`#createNewOverlayButtons()` —
/// `src/zen/glance/ZenGlanceManager.mjs:431`, Q1225 — size 9):
/// the getElementById «zen-glance-sidebar-template» + the
/// querySelector «.zen-glance-sidebar-container» (the host
/// resolves the template.content chain internally) + the
/// importNode deep=true + the style.opacity 0 — 4 legs; the
/// return value is the CONTAINER handle (probe P4). The
/// leading-`#` dropped (B171).
pub fn create_new_overlay_buttons(
    get_element_by_id: impl FnOnce(&str) -> u64,
    query_selector: impl FnOnce(u64, &str) -> u64,
    import_node: impl FnOnce(u64, bool) -> u64,
    set_opacity: impl FnOnce(u64, f64),
) -> u64 {
    // JS: const template = document.getElementById
    // ("zen-glance-sidebar-template"); — the VERBATIM template id.
    let template = get_element_by_id("zen-glance-sidebar-template");
    // JS: const container = document.importNode(template.content
    // .querySelector(".zen-glance-sidebar-container"), true); —
    // the chain (the host resolves template.content internally) +
    // the VERBATIM selector + the deep=true VERBATIM.
    let content = query_selector(template, ".zen-glance-sidebar-container");
    let container = import_node(content, true);
    // JS: container.style.opacity = 0; — the VERBATIM numeric 0.
    set_opacity(container, 0.0);
    // JS: return container;
    container
}

/// Clean-room port: the tab-options builder
/// (`#createTabOptions(currentTab, data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:367`, Q1221 — size 12):
/// the getAttribute «usercontextid» leg + the `|| ""` fallback
/// (None → the empty string — the port owns the literal) + the
/// FIVE fixed fields (skipBackgroundNotify true / insertTab true
/// / skipLoad false / skipAnimation true / skipRoute true) + the
/// ownerTab + the triggeringPrincipal (the host value flow) —
/// 1 leg; the return tuple is the 8-field options record in the
/// JS field order (probe P5). The leading-`#` dropped (B171).
pub fn create_tab_options(
    current_tab: u64,
    triggering_principal: u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
) -> (String, bool, bool, bool, bool, u64, u64, bool) {
    // JS: userContextId: currentTab.getAttribute("usercontextid")
    // || "", — the VERBATIM attr + the || "" fallback (the None
    // → the empty string; the port owns the literal).
    let user_context_id = get_attribute(current_tab, "usercontextid").unwrap_or_default();
    // The RETURN tuple — the 8-field options record in the JS
    // field order: userContextId + skipBackgroundNotify(true) +
    // insertTab(true) + skipLoad(false) + skipAnimation(true) +
    // ownerTab(currentTab) + triggeringPrincipal(data) +
    // skipRoute(true). ALL literals port-owned.
    (
        user_context_id,
        true,
        true,
        false,
        true,
        current_tab,
        triggering_principal,
        true,
    )
}

// --- B223: the listener/event + guard family (ZenGlanceManager.mjs
// --- :54/:320/:521/:640/:678) — Q1205/Q1219/Q1230/Q1234/Q1236 —
// --- 5 ports (tail of manager_lifecycle.rs). Sizes 12/14/15/8/12
// --- — у easy-прокси (isGlanceLoadAllowed 15 — border; тело
// --- ПЛОСКОЕ guard + check) — flat-family default (QUESTIONS
// --- #18 precedent; probe b223_probe.js PROBE_OK).
// --- The LISTENER family: setupEventListeners (the wiring) +
// --- onUnload (the teardown guard pair) + isGlanceLoadAllowed
// --- (the load guard) + prepareGlanceAnimation (the B222 factory
// --- delegation) + setupGlancePositioning (the f64 arithmetic).

/// Clean-room port: the event-listener wiring
/// (`#setupEventListeners()` —
/// `src/zen/glance/ZenGlanceManager.mjs:54`, Q1205 — size 12):
/// the THREE window listeners («TabClose»/«TabSelect»/
/// «MozDOMFullscreen:Entered» — the VERBATIM events incl. the
/// colon) + the «tabbrowser-tabpanels» getElementById + the
/// «click» document listener — 5 legs (probe P1). The
/// leading-`#` dropped (B171).
pub fn setup_event_listeners(
    // The window seam runs THREE times (the three events) →
    // FnMut declared mut (the B221 lesson).
    mut add_window_listener: impl FnMut(&str),
    get_element_by_id: impl FnOnce(&str) -> u64,
    add_document_listener: impl FnOnce(u64, &str),
) {
    // JS: window.addEventListener("TabClose", this.onTabClose.bind(this));
    // — the VERBATIM event (the port owns it).
    add_window_listener("TabClose");
    // JS: window.addEventListener("TabSelect", this.onLocationChange.bind(this));
    add_window_listener("TabSelect");
    // JS: window.addEventListener("MozDOMFullscreen:Entered",
    // this.onFullscreenEntered.bind(this)); — the VERBATIM event
    // (the colon inside the name).
    add_window_listener("MozDOMFullscreen:Entered");
    // JS: document.getElementById("tabbrowser-tabpanels")
    // .addEventListener("click", this.onOverlayClick.bind(this)); —
    // the VERBATIM element id + the «click» event.
    let panels = get_element_by_id("tabbrowser-tabpanels");
    add_document_listener(panels, "click");
}

/// Clean-room port: the unload handler
/// (`onUnload(event)` — `src/zen/glance/ZenGlanceManager.mjs:320`,
/// Q1219 — size 14 — PUBLIC method): the event-type OPTIONAL-chain
/// guard («unload» → the removeObserver «quit-application-requested» +
/// the glances.clear pair; the else → the removeTab loop with the
/// VERBATIM {animate: false} per glance) — 2/2/N legs (probe P2
/// witnesses; the empty-glances else corner → 0 legs).
pub fn on_unload(
    event_type: Option<&str>,
    glance_tabs: &[u64],
    remove_observer: impl FnOnce(&str),
    clear_glances: impl FnOnce(),
    mut remove_tab: impl FnMut(u64, bool),
) {
    // JS: if (event?.type === "unload") { ... } else { ... } — the
    // OPTIONAL-chain guard (None → the else branch; the VERBATIM
    // «unload» type string).
    if event_type == Some("unload") {
        // JS: Services.obs.removeObserver(this,
        // "quit-application-requested"); — the B220 observer topic
        // (the VERBATIM literal — the teardown of the connect-time
        // registration).
        remove_observer("quit-application-requested");
        // JS: this.#glances.clear();
        clear_glances();
    } else {
        // JS: for (const [, glance] of this.#glances) {
        // gBrowser.removeTab(glance.tab, { animate: false }); } —
        // the LOOP (the host provides the ordered tab list; the
        // VERBATIM animate=false option per glance).
        for tab in glance_tabs {
            remove_tab(*tab, false);
        }
    }
}

/// Clean-room port: the load-allowance guard
/// (`#isGlanceLoadAllowed(data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:521`, Q1230 — size 15):
/// the url/principal GUARD (None/empty url → false; the 0-falsy
/// principal — the B218 truthiness lesson) + the try/catch
/// checkLoadURIStrWithPrincipal seam (Err → false; Ok → true) —
/// 0/1 legs (probe P3 witnesses). The `data ?? {}` destructuring
/// quirk is the host's None mapping (FINDINGS). The leading-`#`
/// dropped (B171).
pub fn is_glance_load_allowed(
    url: Option<&str>,
    triggering_principal: u64,
    check_load_uri: impl FnOnce(u64, &str) -> Result<(), ()>,
) -> bool {
    // JS: if (typeof url !== "string" || !url.length ||
    // !triggeringPrincipal) { return false; } — the GUARD (None /
    // empty url → false — ZERO legs; the JS truthiness: 0 is
    // falsy for the principal — the B218 lesson).
    let url = match url {
        Some(u) if !u.is_empty() => u,
        _ => return false,
    };
    if triggering_principal == 0 {
        return false;
    }
    // JS: try { Services.scriptSecurityManager
    // .checkLoadURIStrWithPrincipal(triggeringPrincipal, url); }
    // catch { return false; } — the check seam (the host catches
    // the exception → Err); JS: return true; — the Ok → true.
    check_load_uri(triggering_principal, url).is_ok()
}

/// Clean-room port: the animation preparator
/// (`#prepareGlanceAnimation(data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:640`, Q1234 — size 8):
/// the quickOpenGlance + the B222 createNewOverlayButtons factory
/// delegation + the browserWrapper appendChild + the
/// animateOverlayButtons + the setupGlancePositioning sibling —
/// 5 legs (probe P4; the data flow is host-side). The
/// leading-`#` dropped (B171).
pub fn prepare_glance_animation(
    browser_wrapper: u64,
    quick_open_glance: impl FnOnce(),
    create_new_overlay_buttons: impl FnOnce() -> u64,
    append_child: impl FnOnce(u64, u64),
    animate_overlay_buttons: impl FnOnce(u64),
    setup_glance_positioning: impl FnOnce(),
) {
    // JS: this.quickOpenGlance();
    quick_open_glance();
    // JS: const newButtons = this.#createNewOverlayButtons(); —
    // the B222 factory DELEGATION (the seam).
    let new_buttons = create_new_overlay_buttons();
    // JS: this.browserWrapper.appendChild(newButtons);
    append_child(browser_wrapper, new_buttons);
    // JS: this.#animateOverlayButtons(newButtons);
    animate_overlay_buttons(new_buttons);
    // JS: this.#setupGlancePositioning(data); — the B223
    // positioning sibling (the data flow is host-side).
    setup_glance_positioning();
}

/// Clean-room port: the glance positioning setup
/// (`#setupGlancePositioning(data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:678`, Q1236 — size 12):
/// the f64 arithmetic (top = clientY + height/2; left = clientX +
/// width/2 — IEEE 754 mirrors the JS Number ops) + the
/// «fade-out» removeAttribute + the «animate» true setAttribute +
/// the storeOriginalPosition (top, left, width, height) + the
/// «visible» overflow — 4 legs (probe P5 arithmetic pins). The
/// leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn setup_glance_positioning(
    client_x: f64,
    client_y: f64,
    width: f64,
    height: f64,
    overlay: u64,
    browser_wrapper: u64,
    remove_attribute: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, bool),
    store_original_position: impl FnOnce(f64, f64, f64, f64),
    set_overflow: impl FnOnce(u64, &str),
) {
    // JS: const top = clientY + height / 2; — the f64 arithmetic
    // (the division by 2 is exact in binary; the probe pins the
    // literals).
    let top = client_y + height / 2.0;
    // JS: const left = clientX + width / 2;
    let left = client_x + width / 2.0;
    // JS: this.overlay.removeAttribute("fade-out"); — the
    // VERBATIM attr.
    remove_attribute(overlay, "fade-out");
    // JS: this.browserWrapper.setAttribute("animate", true); —
    // the VERBATIM attr + the true value.
    set_attribute(browser_wrapper, "animate", true);
    // JS: this.#storeOriginalPosition({ top, left, width, height
    // }); — the computed pair + the raw dims (the host-side
    // record).
    store_original_position(top, left, width, height);
    // JS: this.overlay.style.overflow = "visible"; — the
    // VERBATIM value.
    set_overflow(overlay, "visible");
}

// --- B224: the open/delete lifecycle family (ZenGlanceManager.mjs
// --- :1237/:1250/:1464/:1603/:1761) — Q1260/Q1261/Q1269/Q1275/
// --- Q1282 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 12/11/13/11/12 — у easy-прокси (quick_open_glance 13 —
// --- border; тело ПЛОСКОЕ guard + flag-pair) — flat-family
// --- default (QUESTIONS #19 precedent; probe b224_probe.js
// --- PROBE_OK).
// --- The ASYNC shape (QUESTIONS #11 lesson): image_bitmap_to_object_url
// --- — sync port + the await convertToBlob point as an ORDERED
// --- seam (the host wires the real await).

/// Clean-room port: the bitmap-to-object-URL converter
/// (`async #imageBitmapToObjectURL(imageBitmap)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1237`, Q1260 — size 12 —
/// ASYNC): the OffscreenCanvas(width, height) + the getContext
/// «2d» + the drawImage(bitmap, 0, 0) + the AWAIT convertToBlob
/// {type: «image/png»} (the ORDERED seam — sync port; the host
/// wires the real await) + the imageBitmap.close() AFTER the
/// await (the order quirk) + the URL.createObjectURL — 6 legs;
/// the return value is the URL handle (probe P1). The comment
/// quirk (the OffscreenCanvas rationale + the «Callers must
/// release the URL via #deleteGlance») — FINDINGS. The
/// leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn image_bitmap_to_object_url(
    image_bitmap: u64,
    width: u64,
    height: u64,
    create_offscreen_canvas: impl FnOnce(u64, u64) -> u64,
    get_context: impl FnOnce(u64, &str) -> u64,
    draw_image: impl FnOnce(u64, u64, u64, u64),
    convert_to_blob: impl FnOnce(u64, &str) -> u64,
    close_image_bitmap: impl FnOnce(u64),
    create_object_url: impl FnOnce(u64) -> u64,
) -> u64 {
    // JS: const canvas = new OffscreenCanvas(imageBitmap.width,
    // imageBitmap.height); — the dims flow from the bitmap
    // (host-side read).
    let canvas = create_offscreen_canvas(width, height);
    // JS: const ctx = canvas.getContext("2d"); — the VERBATIM
    // 2d context.
    let ctx = get_context(canvas, "2d");
    // JS: ctx.drawImage(imageBitmap, 0, 0); — the VERBATIM 0/0
    // pair.
    draw_image(ctx, image_bitmap, 0, 0);
    // JS: const blob = await canvas.convertToBlob({ type:
    // "image/png" }); — the AWAIT point (the ORDERED seam; the
    // VERBATIM mime literal — the port owns it).
    let blob = convert_to_blob(canvas, "image/png");
    // JS: imageBitmap.close(); — AFTER the await (the order
    // quirk — the comment block documents the release contract).
    close_image_bitmap(image_bitmap);
    // JS: return URL.createObjectURL(blob);
    create_object_url(blob)
}

/// Clean-room port: the glance deleter
/// (`#deleteGlance(glanceID)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1250`, Q1261 — size 11):
/// the `!entry` GUARD (absent entry → ZERO legs) + the glances
/// delete + the `elementData ?? elementImageData` ??-chain (the
/// host resolves) + the typeof-string guard (the host maps
/// None) + the URL.revokeObjectURL — 1/2 legs (probe P2
/// witnesses). The leading-`#` dropped (B171).
pub fn delete_glance(
    glance_id: u64,
    entry_present: bool,
    resolved_url: Option<u64>,
    delete_glance_entry: impl FnOnce(u64),
    revoke_object_url: impl FnOnce(u64),
) {
    // JS: const entry = this.#glances.get(glanceID); if (!entry)
    // { return; } — the GUARD (absent entry → ZERO legs — the
    // host resolves the map get).
    if !entry_present {
        return;
    }
    // JS: this.#glances.delete(glanceID);
    delete_glance_entry(glance_id);
    // JS: const url = entry.elementData ?? entry.elementImageData;
    // if (typeof url === "string") { URL.revokeObjectURL(url); } —
    // the ??-chain + the string guard (the host maps the
    // non-string/absent corners to None).
    if let Some(url) = resolved_url {
        revoke_object_url(url);
    }
}

/// Clean-room port: the quick-opener
/// (`quickOpenGlance()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1464`, Q1269 — size 13 —
/// PUBLIC method): the `!currentBrowser || duringOpening` GUARD
/// (0 legs) + the duringOpening flag pair (true → setGlanceStates
/// → configureGlanceElements → false — the IMPORTANT order quirk
/// comment: states BEFORE configure) — 4 legs on the pass path
/// (probe P3 witnesses). The B219/B221 delegations are seams.
pub fn quick_open_glance(
    current_browser: Option<u64>,
    during_opening: bool,
    mut set_during_opening: impl FnMut(bool),
    set_glance_states: impl FnOnce(),
    configure_glance_elements: impl FnOnce(),
) {
    // JS: if (!this.#currentBrowser || this.#duringOpening) {
    // return; } — the GUARD (None browser OR during-opening →
    // ZERO legs).
    if current_browser.is_none() || during_opening {
        return;
    }
    // JS: this.#duringOpening = true; — the VERBATIM true (the
    // IMPORTANT order quirk: #setGlanceStates() BEFORE
    // #configureGlanceElements() — the comment documents the
    // dependency; FINDINGS note).
    set_during_opening(true);
    // JS: this.#setGlanceStates(); — the B219 port delegation
    // (the seam — the order quirk requires it FIRST).
    set_glance_states();
    // JS: this.#configureGlanceElements(); — the B221 port
    // delegation (the seam — AFTER the states).
    configure_glance_elements();
    // JS: this.#duringOpening = false; — the VERBATIM false
    // (the flag reset).
    set_during_opening(false);
}

/// Clean-room port: the location-change opener
/// (`#onLocationChangeOpenGlance(prevTab)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1603`, Q1275 — size 11):
/// the `!animatingOpen` GUARD (0 legs) + the quickOpenGlance
/// delegation + the prevTab OPTIONAL chain (None → the inner legs
/// SKIPPED) + the docShellIsActive false + the closest
/// «.browserSidebarContainer» + the «deck-selected» removeClass —
/// 1/4 legs (probe P4 witnesses). The leading-`#` dropped (B171).
pub fn on_location_change_open_glance(
    animating_open: bool,
    prev_tab: Option<u64>,
    quick_open_glance: impl FnOnce(),
    set_doc_shell_is_active: impl FnOnce(u64, bool),
    closest_sidebar: impl FnOnce(u64, &str) -> u64,
    class_remove: impl FnOnce(u64, &str),
) {
    // JS: if (!this.animatingOpen) { ... } — the GUARD (the
    // animating state → ZERO legs).
    if animating_open {
        return;
    }
    // JS: this.quickOpenGlance(); — the B224 quick-open
    // DELEGATION (the seam).
    quick_open_glance();
    // JS: if (prevTab && prevTab.linkedBrowser) { ... } — the
    // OPTIONAL chain (None → the inner legs SKIPPED — the host
    // resolves the linkedBrowser presence).
    if let Some(tab) = prev_tab {
        // JS: prevTab.linkedBrowser.docShellIsActive = false; —
        // the VERBATIM false.
        set_doc_shell_is_active(tab, false);
        // JS: prevTab.linkedBrowser.closest(".browserSidebarContainer")
        // .classList.remove("deck-selected"); — the chain + the
        // VERBATIM class.
        let sidebar = closest_sidebar(tab, ".browserSidebarContainer");
        class_remove(sidebar, "deck-selected");
    }
}

/// Clean-room port: the tab-open predicate
/// (`shouldOpenTabInGlance(tab, uri)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1761`, Q1282 — size 12 —
/// PUBLIC method): the SIX-conjunct `&&` chain — the leading
/// truthy checks (host-resolved value flow — NO legs) + the
/// «glance-id» hasAttribute leg + the B221 lazy-pref value (host
/// flow) + the linkedBrowser?.browsingContext?.isAppTab optional
/// chain (host maps None) + the tabDomainsDiffer leg — 0/1/2 legs
/// with the && short-circuit (probe P5 witnesses). The
/// leading-`#` absent (PUBLIC — B171 n/a).
#[allow(clippy::too_many_arguments)]
pub fn should_open_tab_in_glance(
    owner: u64,
    uri: u64,
    owner_present: bool,
    owner_pinned: bool,
    lazy_pref_enabled: bool,
    is_app_tab: Option<bool>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    tab_domains_differ: impl FnOnce(u64, u64) -> bool,
) -> bool {
    // JS: owner && owner.pinned — the leading truthy checks
    // (host-resolved; NO legs — pure value flow).
    if !owner_present || !owner_pinned {
        return false;
    }
    // JS: !owner.hasAttribute("glance-id") — the VERBATIM attr
    // leg (the && short-circuit: present → false AFTER the leg).
    if has_attribute(owner, "glance-id") {
        return false;
    }
    // JS: this._lazyPref.SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE —
    // the B221 lazy-pref value (host flow; NO leg).
    if !lazy_pref_enabled {
        return false;
    }
    // JS: owner.linkedBrowser?.browsingContext?.isAppTab — the
    // OPTIONAL chain (None → falsy → false; NO leg — the host
    // maps the chain corners).
    if is_app_tab != Some(true) {
        return false;
    }
    // JS: this.tabDomainsDiffer(owner, uri) — the final conjunct
    // (the leg; the result IS the return value).
    tab_domains_differ(owner, uri)
}

// --- B225: the create/animate/predicate family (ZenGlanceManager.mjs
// --- :73/:343/:1222/:1338/:1963) — Q1207/Q1220/Q1259/Q1264/Q1291 —
// --- 5 ports (tail of manager_lifecycle.rs). Sizes 15/16/14/15/14 —
// --- у easy-прокси — flat-family default (QUESTIONS #20 precedent;
// --- probe b225_probe.js PROBE_OK). onTabOpen (:1780) DEFERRED —
// --- имя on_tab_open занято (zen::folders + zen::compact_mode —
// --- коллизия канона; QUESTIONS #20 default).
// --- The XUL verbatim: ZEN_GLANCE_DETACHED_XUL — порт-собственная
// --- константа (прецедент ZEN_WELCOME_XUL в zen/welcome/startup.rs);
// --- нога лога несёт литерал.

/// The XUL fragment handed to `parseXULToFragment`
/// (`ZenGlanceManager.mjs:74-81`), VERBATIM — the port owns it
/// (the ZEN_WELCOME_XUL precedent — zen/welcome/startup.rs).
pub const ZEN_GLANCE_DETACHED_XUL: &str = "
      <html:div id=\"zen-glance-detached\">
        <html:div class=\"zen-glance-detached-backdrop\"/>
        <html:div class=\"browserContainer\">
          <html:div class=\"browserStack\"/>
        </html:div>
      </html:div>
    ";

/// Clean-room port: the detached-host factory
/// (`#createDetachedHost()` — `src/zen/glance/ZenGlanceManager.mjs:73`,
/// Q1207 — size 15): the parseXULToFragment(XUL) leg (the VERBATIM
/// template — the port-owned constant; the `.firstElementChild`
/// property read is host-side — the host passes the resolved host
/// handle) + the querySelector «.zen-glance-detached-backdrop» + the
/// «click» addEventListener (the closeDetachedGlance delegation —
/// B224 sibling) + the getElementById «zen-main-app-wrapper» + the
/// appendChild(host) — 5 legs (probe P1); the return value is the
/// host handle. The leading-`#` dropped (B171).
pub fn create_detached_host(
    detached_host: u64,
    parse_xul: impl FnOnce(&str) -> u64,
    query_selector: impl FnOnce(u64, &str) -> u64,
    add_event_listener: impl FnOnce(u64, &str),
    get_element_by_id: impl FnOnce(&str) -> u64,
    append_child: impl FnOnce(u64, u64),
) -> u64 {
    // JS: window.MozXULElement.parseXULToFragment(`...`).firstElementChild
    // — the VERBATIM template leg (the port owns the constant; the
    // property read is host-side — the host resolves the handle).
    parse_xul(ZEN_GLANCE_DETACHED_XUL);
    // JS: host.querySelector(".zen-glance-detached-backdrop")
    // .addEventListener("click", () => this.closeDetachedGlance());
    // — the backdrop query + the «click» registration (the lambda
    // body = the B224 close-detached delegation — host-wired).
    let backdrop = query_selector(detached_host, ".zen-glance-detached-backdrop");
    add_event_listener(backdrop, "click");
    // JS: document.getElementById("zen-main-app-wrapper").appendChild(host);
    // — the wrapper query + the host append.
    let wrapper = get_element_by_id("zen-main-app-wrapper");
    append_child(wrapper, detached_host);
    // JS: return host;
    detached_host
}

/// Clean-room port: the browser-element creator
/// (`#createBrowserElement(data, currentTab, existingTab = null)` —
/// `src/zen/glance/ZenGlanceManager.mjs:343`, Q1220 — size 16):
/// the createTabOptions (B222 delegation) + generateUuidv4 + the
/// `_selected = true` field write + the `existingTab ??
/// gBrowser.addTab(Services.io.newURI(url).spec, newTabOptions)`
/// ??-branch (the `.spec` property read is host-side) + the
/// configureNewTab (B221 delegation) + registerGlance + the
/// `gBrowser.selectedTab = newTab` write — 6/8 legs (probe P2
/// witnesses) + the return `this.#currentBrowser` field read
/// (host-side parameter — the B221 finish_opening_glance precedent).
/// The leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn create_browser_element(
    url: &str,
    current_tab: u64,
    data: u64,
    existing_tab: Option<u64>,
    current_browser: u64,
    create_tab_options: impl FnOnce(u64, u64) -> u64,
    generate_uuid: impl FnOnce() -> u64,
    set_tab_selected: impl FnOnce(u64, bool),
    new_uri: impl FnOnce(&str) -> u64,
    add_tab: impl FnOnce(u64, u64) -> u64,
    configure_new_tab: impl FnOnce(u64, u64, u64),
    register_glance: impl FnOnce(u64, u64, u64),
    select_tab: impl FnOnce(u64),
) -> u64 {
    // JS: const url = data.url; — the host-side read (the port
    // receives the url string parameter).
    // JS: const newTabOptions = this.#createTabOptions(currentTab, data);
    // — the B222 factory DELEGATION (the seam).
    let new_tab_options = create_tab_options(current_tab, data);
    // JS: const newUUID = gZenUIManager.generateUuidv4();
    let new_uuid = generate_uuid();
    // JS: currentTab._selected = true; — the VERBATIM true field
    // write.
    set_tab_selected(current_tab, true);
    // JS: const newTab = existingTab ?? gBrowser.addTab(Services.io
    // .newURI(url).spec, newTabOptions); — the ??-branch (the
    // existing tab short-circuits BOTH the newURI and the addTab
    // legs; the `.spec` property read is host-side — the host
    // wires it into the add_tab call).
    let new_tab = match existing_tab {
        Some(existing) => existing,
        None => {
            let uri = new_uri(url);
            add_tab(uri, new_tab_options)
        }
    };
    // JS: this.#configureNewTab(newTab, currentTab, newUUID); —
    // the B221 delegation (the seam).
    configure_new_tab(new_tab, current_tab, new_uuid);
    // JS: this.#registerGlance(newTab, currentTab, newUUID);
    register_glance(new_tab, current_tab, new_uuid);
    // JS: gBrowser.selectedTab = newTab; — the field write (the
    // gBrowser global is implicit host-side).
    select_tab(new_tab);
    // JS: return this.#currentBrowser; — the field read (host-side
    // parameter — returned verbatim).
    current_browser
}

/// Clean-room port: the sidebar-buttons animator
/// (`#animateSidebarButtons(sidebarButtons)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1222`, Q1259 — size 14):
/// the TRUTHINESS guard (None → ZERO legs — the B218 lesson) + the
/// pointerEvents «none» write + the animateSpring (the VERBATIM
/// keyframe pair {opacity: [1, 0]} + the options triple
/// {duration: 120, bounce: 0.25, fill: «forwards»}) + the .then
/// registration (the remove() body is host-wired async — FINDINGS
/// quirk) — 0/3 legs (probe P3 witnesses). The leading-`#` dropped
/// (B171).
pub fn animate_sidebar_buttons(
    sidebar_buttons: Option<u64>,
    set_pointer_events: impl FnOnce(u64, &str),
    animate_spring: impl FnOnce(u64, f64, f64, f64, f64, &str) -> u64,
    promise_then: impl FnOnce(u64),
) {
    // JS: if (sidebarButtons) { ... } — the TRUTHINESS guard (None
    // → ZERO legs — the B218 truthiness lesson).
    let Some(buttons) = sidebar_buttons else {
        return;
    };
    // JS: sidebarButtons.style.pointerEvents = "none"; — the
    // VERBATIM value.
    set_pointer_events(buttons, "none");
    // JS: gZenUIManager.animateSpring(sidebarButtons, { opacity:
    // [1, 0] }, { duration: 120, bounce: 0.25, fill: "forwards" })
    // — the VERBATIM literals (the keyframe pair + the options
    // triple — the port owns them; the seam carries them as args).
    let promise = animate_spring(buttons, 1.0, 0.0, 120.0, 0.25, "forwards");
    // JS: .then(() => { sidebarButtons.remove(); }); — the THEN
    // registration (the remove() body executes on resolve —
    // host-wired async; FINDINGS quirk note).
    promise_then(promise);
}

/// Clean-room port: the closing-data creator
/// (`#createClosingDataFromOriginalPosition(originalPosition)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1338`, Q1264 — size 15):
/// PURE f64 (no legs — the B221 finish_opening_glance precedent):
/// the `parseFloat(x) || 0` TRUTHINESS mirror (the host performs
/// the JS-faithful parseFloat; the port mirrors `|| 0` — 0/-0/NaN
/// falsy → 0) + the clientX = left - width/2 / clientY = top -
/// height/2 arithmetic (IEEE 754 mirrors the JS Number ops) + the
/// return tuple (clientX, clientY, width, height — the JS object
/// field order). The leading-`#` dropped (B171).
pub fn create_closing_data_from_original_position(
    top: f64,
    left: f64,
    width: f64,
    height: f64,
) -> (f64, f64, f64, f64) {
    // JS: const top = parseFloat(originalPosition.top) || 0; — the
    // || 0 TRUTHINESS mirror (0/-0/NaN falsy → 0; the host passes
    // the parseFloat results — NaN possible).
    let top = if top.is_nan() || top == 0.0 { 0.0 } else { top };
    // JS: const left = parseFloat(originalPosition.left) || 0;
    let left = if left.is_nan() || left == 0.0 {
        0.0
    } else {
        left
    };
    // JS: const width = parseFloat(originalPosition.width) || 0;
    let width = if width.is_nan() || width == 0.0 {
        0.0
    } else {
        width
    };
    // JS: const height = parseFloat(originalPosition.height) || 0;
    let height = if height.is_nan() || height == 0.0 {
        0.0
    } else {
        height
    };
    // JS: return { clientX: left - width / 2, clientY: top - height
    // / 2, width, height }; — the f64 arithmetic (the division by
    // 2 is exact in binary) + the JS field order (the tuple 4-ка).
    (left - width / 2.0, top - height / 2.0, width, height)
}

/// Clean-room port: the activation-key predicate
/// (`#isActivationKeyPressed(event, activationMethod)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1963`, Q1291 — size 14):
/// PURE bool (no legs — the event modifier flags are host-resolved
/// booleans): the platform ternary («macosx» → «meta», else
/// «ctrl» — VERBATIM) + the split(+)/trim/toLowerCase + the «accel»
/// substitution + the Set insertion-order dedup + the modifiers
/// validation («ctrl»/«alt»/«shift»/«meta» VERBATIM) + the
/// every-match (`event[keyKey] == wanted.has(key)` — the boolean
/// `==` mirror; the undefined loose-equality corner — FINDINGS
/// quirk). The leading-`#` dropped (B171).
pub fn is_activation_key_pressed(
    platform: &str,
    activation_method: &str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
) -> bool {
    // JS: const accel = AppConstants.platform == "macosx" ? "meta"
    // : "ctrl"; — the VERBATIM literals (the host passes the
    // AppConstants.platform value).
    let accel = if platform == "macosx" { "meta" } else { "ctrl" };
    // JS: const wanted = new Set(activationMethod.split("+")
    // .map(key => key.trim().toLowerCase())
    // .map(key => (key == "accel" ? accel : key))); — the
    // split/trim/lowercase chain + the «accel» substitution + the
    // Set insertion-order dedup (the B222 name-set precedent).
    let mut wanted: Vec<String> = Vec::new();
    for raw_key in activation_method.split('+') {
        let normalized = raw_key.trim().to_lowercase();
        let candidate = if normalized == "accel" {
            accel.to_string()
        } else {
            normalized
        };
        if !wanted.contains(&candidate) {
            wanted.push(candidate);
        }
    }
    // JS: const modifiers = ["ctrl", "alt", "shift", "meta"]; —
    // the VERBATIM array (the port owns it).
    const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];
    // JS: if ([...wanted].some(key => !modifiers.includes(key))) {
    // return false; } — the validation corner.
    for key in &wanted {
        if !MODIFIERS.contains(&key.as_str()) {
            return false;
        }
    }
    // JS: return modifiers.every(key => event[`${key}Key`] ==
    // wanted.has(key)); — the every-match (the event flags are
    // host-resolved booleans — the undefined loose-equality corner
    // is the host's mapping; FINDINGS quirk note).
    MODIFIERS.iter().all(|key| {
        let pressed = match *key {
            "ctrl" => ctrl,
            "alt" => alt,
            "shift" => shift,
            _ => meta,
        };
        pressed == wanted.iter().any(|wanted_key| wanted_key == key)
    })
}

// --- B226: the command/finalizer family (ZenGlanceManager.mjs
// --- :222/:1030/:1150/:1939/:1984) — Q1212/Q1251/Q1256/Q1290/
// --- Q1292 — 5 ports (tail of manager_lifecycle.rs). Sizes
// --- 17/18/19/16/19 — у easy-прокси — flat-family default
// --- (QUESTIONS #21 precedent; probe b226_probe.js PROBE_OK).
// --- onSearchSelectCommand (Q1299 :2128) DEFERRED — канон
// --- on_search_select_command занят lib.rs mock-методом
// --- (коллизия; onTabOpen-прецедент B225; QUESTIONS #21).
// --- The FINALIZER batch quirk: finalizeGlanceOpening — comment
// --- «Batch all style/attribute writes together to avoid
// --- interleaved read/write layout thrashing» — квирк в FINDINGS
// --- (не чинить); browserElement-параметр МЁРТВ в JS-теле (квирк).

/// Clean-room port: the context-menu inserter
/// (`#insertIntoContextMenu()` —
/// `src/zen/glance/ZenGlanceManager.mjs:222`, Q1212 — size 17):
/// the createXULElement «menuitem» + the THREE setAttribute pairs
/// (VERBATIM «id»/«context-zenOpenLinkInGlance» + «hidden»/«true» +
/// «data-l10n-id»/«zen-open-link-in-glance») + the «command»
/// addEventListener (the openGlance-delegate lambda body is
/// host-wired) + the getElementById «context-sep-open» + the
/// insertAdjacentElement «beforebegin» — 7 legs (probe P1). The
/// leading-`#` dropped (B171).
pub fn insert_into_context_menu(
    create_xul_element: impl FnOnce(&str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    add_event_listener: impl FnOnce(u64, &str),
    get_element_by_id: impl FnOnce(&str) -> u64,
    insert_adjacent_element: impl FnOnce(u64, &str, u64),
) {
    // JS: document.createXULElement("menuitem"); — the VERBATIM tag.
    let menu_item = create_xul_element("menuitem");
    // JS: menuitem.setAttribute("id", "context-zenOpenLinkInGlance");
    set_attribute(menu_item, "id", "context-zenOpenLinkInGlance");
    // JS: menuitem.setAttribute("hidden", "true"); — the VERBATIM
    // «true» STRING (the DOM-form value).
    set_attribute(menu_item, "hidden", "true");
    // JS: menuitem.setAttribute("data-l10n-id", "zen-open-link-in-glance");
    set_attribute(menu_item, "data-l10n-id", "zen-open-link-in-glance");
    // JS: menuitem.addEventListener("command", () => this.openGlance
    // ({ url: gContextMenu.linkURL, triggeringPrincipal:
    // gContextMenu.principal })); — the lambda body is host-wired
    // (the openGlance delegation — the seam carries the event name).
    add_event_listener(menu_item, "command");
    // JS: document.getElementById("context-sep-open")
    // .insertAdjacentElement("beforebegin", menuitem); — the
    // VERBATIM position literal.
    let separator = get_element_by_id("context-sep-open");
    insert_adjacent_element(separator, "beforebegin", menu_item);
}

/// Clean-room port: the opening finalizer
/// (`#finalizeGlanceOpening(imageDataElement, browserElement,
/// resolve)` — `src/zen/glance/ZenGlanceManager.mjs:1030`, Q1251 —
/// size 18): the imageData TRUTHINESS guard + the conditional
/// remove + the style/attribute BATCH (the comment quirk: «Batch
/// all style/attribute writes together to avoid interleaved
/// read/write layout thrashing») + the _invalidateCachedTabs + the
/// setAnimationState(false) B223 delegation + the dispatchEvent
/// «GlanceOpen» {bubbles: true} + the resolve(currentTab) — 9/10
/// legs (probe P2 witnesses). The `browserElement` parameter is
/// DEAD in the JS body (the quirk — FINDINGS, не чинить). The
/// leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn finalize_glance_opening(
    image_data_element: Option<u64>,
    _browser_element: u64,
    browser_wrapper: u64,
    overlay: u64,
    tab_container: u64,
    current_tab: u64,
    remove_element: impl FnOnce(u64),
    set_style_height: impl FnOnce(u64, &str),
    set_style_width: impl FnOnce(u64, &str),
    remove_attribute: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, bool),
    remove_style_property: impl FnOnce(u64, &str),
    invalidate_cached_tabs: impl FnOnce(u64),
    set_animation_state: impl FnOnce(bool),
    dispatch_event: impl FnOnce(u64, &str, bool),
    resolve_promise: impl FnOnce(u64),
) {
    // JS: if (imageDataElement) { imageDataElement.remove(); } —
    // the TRUTHINESS guard (None → the remove leg SKIPPED).
    if let Some(image_data) = image_data_element {
        remove_element(image_data);
    }
    // JS: this.browserWrapper.style.height = "100%"; — the batch
    // quirk comment (FINDINGS): the style/attribute writes stay
    // contiguous.
    set_style_height(browser_wrapper, "100%");
    // JS: this.browserWrapper.style.width = "80%";
    set_style_width(browser_wrapper, "80%");
    // JS: this.browserWrapper.removeAttribute("animate");
    remove_attribute(browser_wrapper, "animate");
    // JS: this.browserWrapper.setAttribute("has-finished-animation",
    // true); — the VERBATIM true (the bool form).
    set_attribute(browser_wrapper, "has-finished-animation", true);
    // JS: this.overlay.style.removeProperty("overflow");
    remove_style_property(overlay, "overflow");
    // JS: gBrowser.tabContainer._invalidateCachedTabs();
    invalidate_cached_tabs(tab_container);
    // JS: this.#setAnimationState(false); — the B223 port
    // DELEGATION (the seam — the VERBATIM false).
    set_animation_state(false);
    // JS: this.#currentTab.dispatchEvent(new Event("GlanceOpen",
    // { bubbles: true })); — the VERBATIM event name + the bubbles
    // true (the Event constructor is host-wired into the seam).
    dispatch_event(current_tab, "GlanceOpen", true);
    // JS: resolve(this.#currentTab);
    resolve_promise(current_tab);
}

/// Clean-room port: the confirmation-timeout handler
/// (`#handleConfirmationTimeout(onTabClose, hasFocused,
/// sidebarButtons)` — `src/zen/glance/ZenGlanceManager.mjs:1150`,
/// Q1256 — size 19): the 4-condition guard (ANY false → 0 legs +
/// false; the `!confirmationTimeout` corner — an existing timeout
/// blocks) + the querySelector «.zen-glance-sidebar-close» + the
/// setAttribute «waitconfirmation» true + the setTimeout 3000 seam
/// (the lambda body — the removeAttribute + the null-reset — is
/// host-wired async) — 0/3 legs + the bool return (probe P3
/// witnesses). The leading-`#` dropped (B171).
pub fn handle_confirmation_timeout(
    on_tab_close: bool,
    has_focused: bool,
    has_confirmation_timeout: bool,
    sidebar_buttons: Option<u64>,
    query_selector: impl FnOnce(u64, &str) -> u64,
    set_attribute: impl FnOnce(u64, &str, bool),
    set_timeout: impl FnOnce(u64),
) -> bool {
    // JS: if (onTabClose && hasFocused && !this.#confirmationTimeout
    // && sidebarButtons) — the 4-condition guard (the
    // confirmationTimeout field-read is host-side — the bool
    // parameter).
    if !on_tab_close || !has_focused || has_confirmation_timeout {
        return false;
    }
    let Some(buttons) = sidebar_buttons else {
        return false;
    };
    // JS: const cancelButton = sidebarButtons.querySelector
    // (".zen-glance-sidebar-close"); — the VERBATIM class.
    let cancel_button = query_selector(buttons, ".zen-glance-sidebar-close");
    // JS: cancelButton.setAttribute("waitconfirmation", true); —
    // the VERBATIM attr + the true (the bool form).
    set_attribute(cancel_button, "waitconfirmation", true);
    // JS: this.#confirmationTimeout = setTimeout(() => {
    // cancelButton.removeAttribute("waitconfirmation");
    // this.#confirmationTimeout = null; }, 3000); — the 3000 seam
    // (the lambda body + the field write are host-wired — FINDINGS
    // quirk note).
    set_timeout(3000);
    // JS: return true;
    true
}

/// Clean-room port: the bookmark opener
/// (`openGlanceForBookmark(event)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1939`, Q1290 — size 16 —
/// PUBLIC method): the getStringPref VERBATIM pair («zen.glance.
/// activation-method»/«shift») + the B225 isActivationKeyPressed
/// DELEGATION guard (false → 2 legs + early return) + the
/// preventDefault/stopPropagation pair + the createGlanceDataFrom
/// Bookmark delegate + the openGlance delegate — 2/6 legs (probe
/// P4 witnesses). The leading-`#` absent (PUBLIC — B171 n/a).
pub fn open_glance_for_bookmark(
    event: u64,
    get_string_pref: impl FnOnce(&str, &str) -> String,
    is_activation_key_pressed: impl FnOnce(&str) -> bool,
    prevent_default: impl FnOnce(u64),
    stop_propagation: impl FnOnce(u64),
    create_glance_data: impl FnOnce(u64) -> u64,
    open_glance: impl FnOnce(u64),
) {
    // JS: Services.prefs.getStringPref("zen.glance.activation-method",
    // "shift"); — the VERBATIM pref name + default (the port owns
    // them; the result flows into the guard).
    let activation_method = get_string_pref("zen.glance.activation-method", "shift");
    // JS: if (!this.#isActivationKeyPressed(event, activationMethod))
    // { return; } — the B225 DELEGATION guard (false → early
    // return; the event flags are host-side).
    if !is_activation_key_pressed(&activation_method) {
        return;
    }
    // JS: event.preventDefault();
    prevent_default(event);
    // JS: event.stopPropagation();
    stop_propagation(event);
    // JS: const data = this.#createGlanceDataFromBookmark(event);
    // — the B226 sibling DELEGATION (the seam).
    let data = create_glance_data(event);
    // JS: this.openGlance(data); — the openGlance DELEGATION (the
    // NS-sibling seam).
    open_glance(data);
}

/// Clean-room port: the bookmark data creator
/// (`#createGlanceDataFromBookmark(event)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1984`, Q1292 — size 19):
/// the getBoundsWithoutFlushing pair (the target + the tabpanels —
/// the seam returns the (top, left, width, height) quadruples; the
/// property reads are host-side) + the NEGATIVE-NUMBER arithmetic
/// quirk (the comment: «the bookmark is most likely outisde the
/// tabpanel, so we need to give a negative number so it can be
/// corrected later» — FINDINGS, не чинить) + the
/// getSystemPrincipal leg + the 6-field return tuple (url, clientX
/// = left, clientY = top, width, height, triggeringPrincipal — the
/// JS field order). The leading-`#` dropped (B171).
pub fn create_glance_data_from_bookmark(
    target: u64,
    tabpanels: u64,
    url: u64,
    mut get_bounds: impl FnMut(u64) -> (f64, f64, f64, f64),
    get_system_principal: impl FnOnce() -> u64,
) -> (u64, f64, f64, f64, f64, u64) {
    // JS: const rect = window.windowUtils.getBoundsWithoutFlushing
    // (event.target); — the target bounds (the seam returns the
    // (top, left, width, height) quadruple; the host wires the
    // call + the property reads).
    let (rect_top, rect_left, rect_width, rect_height) = get_bounds(target);
    // JS: const tabPanelRect = window.windowUtils
    // .getBoundsWithoutFlushing(gBrowser.tabpanels);
    let (panel_top, panel_left, _panel_width, _panel_height) = get_bounds(tabpanels);
    // JS: let top = rect.top - tabPanelRect.top; — the
    // NEGATIVE-NUMBER quirk (the comment block documents it —
    // FINDINGS, не чинить).
    let top = rect_top - panel_top;
    // JS: let left = rect.left - tabPanelRect.left;
    let left = rect_left - panel_left;
    // JS: triggeringPrincipal: Services.scriptSecurityManager
    // .getSystemPrincipal(); — the call leg.
    let principal = get_system_principal();
    // JS: return { url: event.target._placesNode.uri, clientX:
    // left, clientY: top, width: rect.width, height: rect.height,
    // triggeringPrincipal }; — the 6-field tuple (the JS field
    // order; the url property-chain is host-side).
    (url, left, top, rect_width, rect_height, principal)
}

// --- B227: the animate family (ZenGlanceManager.mjs
// --- :447/:652/:1178/:1267) — Q1226/Q1235/Q1257/Q1262 — 4 ports
// --- (tail of manager_lifecycle.rs). Sizes 19/20/21/19 — у
// --- easy-прокси — flat-family default (QUESTIONS #22
// --- precedent; probe b227_probe.js PROBE_OK).
// --- animateGlanceOpening (Q1233 :614) DEFERRED — async-Promise
// --- executor + await getElementPreviewData + Map-get (medium
// --- форма; отдельная итерация B228; QUESTIONS #22).
// --- The module constants GLANCE_BACKGROUND_SCALE = 0.97 (:9) +
// --- GLANCE_OPEN_BOUNCE = 0.2 (:10) — порт-собственные VERBATIM
// --- константы (прецедент ZEN_GLANCE_DETACHED_XUL B225).

/// Clean-room port: the GLANCE_BACKGROUND_SCALE constant
/// (`src/zen/glance/ZenGlanceManager.mjs:9` — `const
/// GLANCE_BACKGROUND_SCALE = 0.97;`) — the port-owned VERBATIM
/// constant (the B225 ZEN_GLANCE_DETACHED_XUL precedent).
pub const ZEN_GLANCE_BACKGROUND_SCALE: f64 = 0.97;

/// Clean-room port: the GLANCE_OPEN_BOUNCE constant
/// (`src/zen/glance/ZenGlanceManager.mjs:10` — `const
/// GLANCE_OPEN_BOUNCE = 0.2;`) — the port-owned VERBATIM constant.
pub const ZEN_GLANCE_OPEN_BOUNCE: f64 = 0.2;

/// Clean-room port: the overlay-buttons animator
/// (`#animateOverlayButtons(container)` —
/// `src/zen/glance/ZenGlanceManager.mjs:447`, Q1226 — size 19):
/// the xOffset platform-тернар (_prefsRightSide → 20 else -20
/// VERBATIM) + the animateSpring (the keyframe pairs {opacity: [0,
/// 1]} + {x: [xOffset, 0]} + the options pair {duration: 200,
/// delay: #GLANCE_ANIMATION_DURATION - 200} — the port owns the
/// literals; the seam carries them as args) + the .then
/// registration (the opacity-reset body is host-wired async —
/// FINDINGS quirk) — 2 legs (probe P1 witnesses). The
/// #GLANCE_ANIMATION_DURATION field-read (getIntPref «zen.glance.
/// animation-duration») is host-side — the f64 parameter. The
/// leading-`#` dropped (B171).
pub fn animate_overlay_buttons(
    container: u64,
    prefs_right_side: bool,
    animation_duration: f64,
    animate_spring: impl FnOnce(u64, f64, f64, f64, f64, f64, f64) -> u64,
    promise_then: impl FnOnce(u64),
) {
    // JS: const xOffset = gZenVerticalTabsManager._prefsRightSide
    // ? 20 : -20; — the platform-тернар (the VERBATIM pair; the
    // flag is host-side field-read).
    let x_offset = if prefs_right_side { 20.0 } else { -20.0 };
    // JS: gZenUIManager.animateSpring(container, { opacity: [0, 1],
    // x: [xOffset, 0] }, { duration: 200, delay:
    // this.#GLANCE_ANIMATION_DURATION - 200 }) — the VERBATIM
    // literals (the keyframe pairs + the duration; the delay is
    // the field MINUS 200 — the arithmetic in-port).
    let promise = animate_spring(
        container,
        0.0,
        1.0,
        x_offset,
        0.0,
        200.0,
        animation_duration - 200.0,
    );
    // JS: .then(() => { container.style.opacity = ""; }); — the
    // THEN registration (the opacity-reset body executes on
    // resolve — host-wired async; FINDINGS quirk note).
    promise_then(promise);
}

/// Clean-room port: the parent-background animator
/// (`#animateParentBackground()` —
/// `src/zen/glance/ZenGlanceManager.mjs:652`, Q1235 — size 20):
/// the closest «.browserSidebarContainer» + the transform
/// scale-template (the port-owned VERBATIM constant 0.97 — the
/// `scale(0.97)` string) + the opacity 0.3 + the animateSpring
/// (the THREE keyframe pairs {scaleX: [1, 0.97]} + {scaleY: [1,
/// 0.97]} + {opacity: [1, 0.3]} + the options pair {duration:
/// #openingVisualDuration, bounce: 0.2} — the getter is
/// host-side computed — the f64 parameter) — 4 legs (probe P2
/// witnesses). The #currentParentTab.linkedBrowser chain is
/// host-side — the u64 parameter. The leading-`#` dropped (B171).
pub fn animate_parent_background(
    linked_browser: u64,
    opening_visual_duration: f64,
    closest: impl FnOnce(u64, &str) -> u64,
    set_style_transform: impl FnOnce(u64, &str),
    set_style_opacity: impl FnOnce(u64, f64),
    animate_spring: impl FnOnce(u64, f64, f64, f64, f64, f64, f64, f64, f64),
) {
    // JS: const parentSidebarContainer = this.#currentParentTab
    // .linkedBrowser.closest(".browserSidebarContainer"); — the
    // VERBATIM class.
    let parent_sidebar_container = closest(linked_browser, ".browserSidebarContainer");
    // JS: parentSidebarContainer.style.transform =
    // `scale(${GLANCE_BACKGROUND_SCALE})`; — the VERBATIM constant
    // 0.97 inside the template (the port formats it — the f64
    // Display form «0.97»).
    set_style_transform(
        parent_sidebar_container,
        &format!("scale({})", ZEN_GLANCE_BACKGROUND_SCALE),
    );
    // JS: parentSidebarContainer.style.opacity = 0.3;
    set_style_opacity(parent_sidebar_container, 0.3);
    // JS: gZenUIManager.animateSpring(parentSidebarContainer, {
    // scaleX: [1, GLANCE_BACKGROUND_SCALE], scaleY: [1,
    // GLANCE_BACKGROUND_SCALE], opacity: [1, 0.3] }, { duration:
    // this.#openingVisualDuration, bounce: GLANCE_OPEN_BOUNCE }) —
    // the VERBATIM constants + literals (the port owns them; the
    // seam carries them as args).
    animate_spring(
        parent_sidebar_container,
        1.0,
        ZEN_GLANCE_BACKGROUND_SCALE,
        1.0,
        ZEN_GLANCE_BACKGROUND_SCALE,
        1.0,
        0.3,
        opening_visual_duration,
        ZEN_GLANCE_OPEN_BOUNCE,
    );
}

/// Clean-room port: the glance-closing animator
/// (`#animateGlanceClosing(onTabClose, browserSidebarContainer,
/// sidebarButtons, setNewID)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1178`, Q1257 — size 21):
/// the closingGlance GUARD (true → 0 legs + None) + the TWO field
/// writes (closingGlance + _animating — true) + the moveTabAfter +
/// the openTab BRANCH (onTabClose && tabs.length === 1 → 4 legs +
/// None) + the prepareGlanceForClosing/animateSidebarButtons
/// B225/animateParentBackgroundClose B227-sibling delegations +
/// the executeClosingAnimation delegation — 0/4/7 legs + the
/// Option<u64> return (probe P3 witnesses). The field-reads + the
/// gBrowser global are host-side. The leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn animate_glance_closing(
    closing_glance: bool,
    on_tab_close: bool,
    tabs_length: usize,
    current_tab: u64,
    current_parent_tab: u64,
    browser_sidebar_container: u64,
    sidebar_buttons: u64,
    set_new_id: &str,
    set_closing_glance: impl FnOnce(bool),
    set_animating: impl FnOnce(bool),
    move_tab_after: impl FnOnce(u64, u64),
    open_tab: impl FnOnce(),
    prepare_glance_for_closing: impl FnOnce(),
    animate_sidebar_buttons: impl FnOnce(u64),
    animate_parent_background_close: impl FnOnce(u64),
    execute_closing_animation: impl FnOnce(&str, bool) -> u64,
) -> Option<u64> {
    // JS: if (this.closingGlance) { return; } — the GUARD (the
    // field-read is host-side; true → ZERO legs + None).
    if closing_glance {
        return None;
    }
    // JS: this.closingGlance = true; — the FIRST field write.
    set_closing_glance(true);
    // JS: this._animating = true; — the SECOND field write.
    set_animating(true);
    // JS: gBrowser.moveTabAfter(this.#currentTab,
    // this.#currentParentTab); — the tab move (the gBrowser global
    // is implicit host-side).
    move_tab_after(current_tab, current_parent_tab);
    // JS: if (onTabClose && gBrowser.tabs.length === 1) {
    // BrowserCommands.openTab(); return; } — the BRANCH (the tabs
    // length is host-side; STRICT === 1).
    if on_tab_close && tabs_length == 1 {
        open_tab();
        return None;
    }
    // JS: this.#prepareGlanceForClosing(); — the B223-queued
    // sibling DELEGATION (the seam).
    prepare_glance_for_closing();
    // JS: this.#animateSidebarButtons(sidebarButtons); — the B225
    // port DELEGATION (the seam).
    animate_sidebar_buttons(sidebar_buttons);
    // JS: this.#animateParentBackgroundClose(browserSidebarContainer);
    // — the B227 SIBLING DELEGATION (the seam).
    animate_parent_background_close(browser_sidebar_container);
    // JS: return this.#executeClosingAnimation(setNewID,
    // onTabClose); — the delegation RETURN (the promise handle).
    Some(execute_closing_animation(set_new_id, on_tab_close))
}

/// Clean-room port: the parent-background-close animator
/// (`#animateParentBackgroundClose(browserSidebarContainer)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1267`, Q1262 — size 19):
/// the animateSpring (the REVERSED keyframe pairs {scaleX: [0.97,
/// 1]} + {scaleY: [0.97, 1]} + {opacity: [0.3, 1]} + the options
/// {duration: #GLANCE_ANIMATION_DURATION / 1.5} — the division
/// in-port, IEEE 754) + the .then registration (the
/// clearContainerStyles body is host-wired async — FINDINGS
/// quirk) + the browserWrapper.style.opacity = 1 LAST (the
/// synchronous write runs BEFORE the then-callback fires —
/// FINDINGS quirk) — 3 legs (probe P4 witnesses). The leading-`#`
/// dropped (B171).
pub fn animate_parent_background_close(
    browser_sidebar_container: u64,
    browser_wrapper: u64,
    animation_duration: f64,
    animate_spring: impl FnOnce(u64, f64, f64, f64, f64, f64, f64, f64) -> u64,
    promise_then: impl FnOnce(u64),
    set_style_opacity: impl FnOnce(u64, f64),
) {
    // JS: gZenUIManager.animateSpring(browserSidebarContainer, {
    // scaleX: [GLANCE_BACKGROUND_SCALE, 1], scaleY: [
    // GLANCE_BACKGROUND_SCALE, 1], opacity: [0.3, 1] }, { duration:
    // this.#GLANCE_ANIMATION_DURATION / 1.5 }) — the REVERSED
    // pairs (0.97 → 1) + the division-by-1.5 (in-port).
    let promise = animate_spring(
        browser_sidebar_container,
        ZEN_GLANCE_BACKGROUND_SCALE,
        1.0,
        ZEN_GLANCE_BACKGROUND_SCALE,
        1.0,
        0.3,
        1.0,
        animation_duration / 1.5,
    );
    // JS: .then(() => { this.#clearContainerStyles
    // (browserSidebarContainer); }); — the THEN registration (the
    // body executes on resolve — host-wired async; FINDINGS quirk
    // note).
    promise_then(promise);
    // JS: this.browserWrapper.style.opacity = 1; — the LAST
    // statement (synchronous — the quirk: it runs BEFORE the
    // then-callback clears the container styles; FINDINGS).
    set_style_opacity(browser_wrapper, 1.0);
}

// --- B228: the close-flow/tab-close/domains/full-open family
// --- (ZenGlanceManager.mjs :1516/:1685/:1716/:1911) — Q1272/
// --- Q1279/Q1280/Q1289 — 4 порта (tail of manager_lifecycle.rs).
// --- Sizes 21/23/23/22 — у easy-прокси — flat-family default
// --- (QUESTIONS #23 precedent; probe b228_probe.js PROBE_OK).
// --- animateGlanceOpening (Q1233 :614) DEFERRED — async-Promise
// --- executor + await + Map-get (medium форма; B229).
// --- The tabDomainsDiffer try/catch → true mapping is host-wired
// --- (the Rust port cannot observe throws — FINDINGS quirk).

/// Clean-room port: the quick-close orchestrator
/// (`quickCloseGlance({closeCurrentTab = true, closeParentTab =
/// true, justAnimateParent = false, clearID = true} = {})` —
/// `src/zen/glance/ZenGlanceManager.mjs:1516`, Q1272 — size 21 —
/// PUBLIC method): the closest «.browserSidebarContainer» + the
/// UNCONDITIONAL removeParentBackground delegation (the guard is
/// INSIDE the delegate — B225 DONE port) + the TWO-condition guard
/// (!justAnimateParent && overlay TRUTHINESS → resetGlanceStates
/// 4-арг делегация) + the conditional currentGlanceID-null write
/// — 2/3/4 legs (probe P1 witnesses). The JS destructuring DEFAULTS
/// (true/true/false/true) are host-resolved — the port takes the
/// resolved bools. The leading-`#` absent (PUBLIC — B171 n/a).
#[allow(clippy::too_many_arguments)]
pub fn quick_close_glance(
    close_current_tab: bool,
    close_parent_tab: bool,
    just_animate_parent: bool,
    clear_id: bool,
    parent_has_browser: bool,
    linked_browser: u64,
    overlay: Option<u64>,
    closest: impl FnOnce(u64, &str) -> u64,
    remove_parent_background: impl FnOnce(bool, u64),
    reset_glance_states: impl FnOnce(bool, bool, bool, u64),
    set_current_glance_id_null: impl FnOnce(),
) {
    // JS: const browserContainer = this.#currentParentTab
    // .linkedBrowser.closest(".browserSidebarContainer"); — the
    // VERBATIM class (the linkedBrowser chain is host-side).
    let browser_container = closest(linked_browser, ".browserSidebarContainer");
    // JS: this.#removeParentBackground(parentHasBrowser,
    // browserContainer); — the UNCONDITIONAL delegation (the
    // parentHasBrowser guard is INSIDE the B225 DONE port).
    remove_parent_background(parent_has_browser, browser_container);
    // JS: if (!justAnimateParent && this.overlay) { this
    // .#resetGlanceStates(closeCurrentTab, closeParentTab,
    // parentHasBrowser, browserContainer); } — the TWO-condition
    // guard (the overlay TRUTHINESS — None → the delegation
    // SKIPPED; the B218/B225 lesson).
    if !just_animate_parent && overlay.is_some() {
        reset_glance_states(
            close_current_tab,
            close_parent_tab,
            parent_has_browser,
            browser_container,
        );
    }
    // JS: if (clearID) { this.#currentGlanceID = null; } — the
    // conditional field write (the seam — the null form).
    if clear_id {
        set_current_glance_id_null();
    }
}

/// Clean-room port: the tab-close manager
/// (`manageTabClose(tab)` — `src/zen/glance/ZenGlanceManager.mjs
/// :1685`, Q1279 — size 23 — PUBLIC method): the «glance-id»
/// ATTRIBUTE guard (absent → 1 leg + false) + the getAttribute leg +
/// the currentGlanceID field write + the STRICT !== comparison +
/// the ignoreClose guard (set + the RESET write + false) + the
/// closeGlance VERBATIM delegation ({onTabClose: true, setNewID:
/// isDifferent ? oldGlanceID : null} — the ternary in-port) + the
/// !isDifferent return — 1/4/4 legs + the bool return (probe P2
/// witnesses). The #currentGlanceID field-read + the #ignoreClose
/// field-read are host-side parameters. The leading-`#` absent
/// (PUBLIC — B171 n/a).
#[allow(clippy::too_many_arguments)]
pub fn manage_tab_close(
    tab: u64,
    current_glance_id: &str,
    ignore_close: bool,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    get_attribute: impl FnOnce(u64, &str) -> String,
    set_current_glance_id: impl FnOnce(&str),
    set_ignore_close_false: impl FnOnce(),
    close_glance: impl FnOnce(bool, Option<&str>),
) -> bool {
    // JS: if (!tab.hasAttribute("glance-id")) { return false; } —
    // the ATTRIBUTE guard (the VERBATIM attribute name; absent →
    // 1 leg + false).
    if !has_attribute(tab, "glance-id") {
        return false;
    }
    // JS: const oldGlanceID = this.#currentGlanceID; — the field
    // read (host-side parameter — the current_glance_id arg).
    // JS: const newGlanceID = tab.getAttribute("glance-id");
    let new_glance_id = get_attribute(tab, "glance-id");
    // JS: this.#currentGlanceID = newGlanceID; — the field write.
    set_current_glance_id(&new_glance_id);
    // JS: const isDifferent = newGlanceID !== oldGlanceID; — the
    // STRICT comparison (the strings are host-resolved).
    let is_different = new_glance_id != current_glance_id;
    // JS: if (this.#ignoreClose) { this.#ignoreClose = false;
    // return false; } — the guard + the RESET write + false (the
    // field-read is the ignore_close parameter).
    if ignore_close {
        set_ignore_close_false();
        return false;
    }
    // JS: this.closeGlance({ onTabClose: true, setNewID:
    // isDifferent ? oldGlanceID : null }); — the VERBATIM
    // delegation (the onTabClose true literal; the ternary
    // in-port — Some(old) when different, None when same).
    let set_new_id = if is_different {
        Some(current_glance_id)
    } else {
        None
    };
    close_glance(true, set_new_id);
    // JS: return !isDifferent; — the comment quirk («Only continue
    // tab close if we are not on the currently selected tab» —
    // FINDINGS).
    !is_different
}

/// Clean-room port: the tab-domains differ predicate
/// (`tabDomainsDiffer(tab1, url2)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1716`, Q1280 — size 23 —
/// PUBLIC method): the !tab1 TRUTHINESS guard (→ true, 0 legs) +
/// the «about:» startsWith prefix (→ true, 0 legs — pure in-port) +
/// the isValidGlanceUrl B225-queued-sibling DELEGATION guard (→
/// false, 1 leg) + the Services.io.newURI(url1).host leg + the
/// STRICT !== host comparison — 0/1/2 legs + the bool return
/// (probe P3 witnesses). The try/catch → true mapping is
/// host-wired (the Rust port cannot observe throws — FINDINGS
/// quirk; the github-issues-7173 comment documents the http(s)/
/// file whitelist). The leading-`#` absent (PUBLIC — B171 n/a).
pub fn tab_domains_differ(
    tab1_present: bool,
    url1_spec: &str,
    url2_spec: &str,
    url2_host: &str,
    is_valid_glance_url: impl FnOnce(&str) -> bool,
    new_uri_host: impl FnOnce(&str) -> String,
) -> bool {
    // JS: if (!tab1) { return true; } — the TRUTHINESS guard (the
    // tab presence is host-side; absent → true — «differ» by
    // default).
    if !tab1_present {
        return true;
    }
    // JS: const url1 = tab1.linkedBrowser.currentURI.spec; — the
    // host-side chain (the url1_spec parameter). JS: if
    // (url1.startsWith("about:")) { return true; } — the VERBATIM
    // prefix (the pure in-port check).
    if url1_spec.starts_with("about:") {
        return true;
    }
    // JS: const url2Spec = url2.spec; — the host-side read (the
    // url2_spec parameter). JS: if (!this.#isValidGlanceUrl
    // (url2Spec)) { return false; } — the DELEGATION guard (the
    // http(s)/file whitelist — the github-issues-7173 comment).
    if !is_valid_glance_url(url2_spec) {
        return false;
    }
    // JS: return Services.io.newURI(url1).host !== url2.host; —
    // the newURI leg (host-wired — the seam returns the parsed
    // host) + the STRICT comparison.
    new_uri_host(url1_spec) != url2_host
}

/// Clean-room port: the full-open animator
/// (`async #animateFullOpen()` —
/// `src/zen/glance/ZenGlanceManager.mjs:1911`, Q1289 — size 22 —
/// ASYNC): the TWO EARLY style writes (width «100%» + height
/// «100%» — the comment: «Write styles early to avoid flickering») +
/// the AWAIT elementAnimate ORDERED seam (the VERBATIM scale
/// triple [1, 1.005, 1] + the options pair {duration: 250, easing:
/// «ease-in-out»} — the B224 async pattern; the port is sync, the
/// host wires the real await) + the FOUR style resets (scale +
/// opacity + width + height = «») + the deactivateCurrentSplitView
/// {removeDeckSelected: true} delegation — 8 legs (probe P4
/// witnesses). The async promise wrapper is host-side (the port
/// returns ()). The leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn animate_full_open(
    browser_wrapper: u64,
    parent_element: u64,
    mut set_style_width: impl FnMut(u64, &str),
    mut set_style_height: impl FnMut(u64, &str),
    element_animate: impl FnOnce(u64, f64, f64, f64, f64, &str),
    set_style_scale: impl FnOnce(u64, &str),
    set_style_opacity: impl FnOnce(u64, &str),
    deactivate_current_split_view: impl FnOnce(bool),
) {
    // JS: this.browserWrapper.style.width = "100%"; — the FIRST
    // EARLY write (the flickering-avoidance comment quirk —
    // FINDINGS).
    set_style_width(browser_wrapper, "100%");
    // JS: this.browserWrapper.style.height = "100%";
    set_style_height(browser_wrapper, "100%");
    // JS: await gZenUIManager.elementAnimate(this.browserWrapper
    // .parentElement, { scale: [1, 1.005, 1] }, { duration: 250,
    // easing: "ease-in-out" }); — the AWAIT ORDERED seam (the
    // VERBATIM triple + the options pair — the port owns the
    // literals; the B224 async-ORDERED pattern).
    element_animate(parent_element, 1.0, 1.005, 1.0, 250.0, "ease-in-out");
    // JS: this.browserWrapper.style.scale = ""; — the FIRST reset
    // (the 4 contiguous resets — the empty-string form).
    set_style_scale(browser_wrapper, "");
    // JS: this.browserWrapper.style.opacity = "";
    set_style_opacity(browser_wrapper, "");
    // JS: this.browserWrapper.style.width = "";
    set_style_width(browser_wrapper, "");
    // JS: this.browserWrapper.style.height = "";
    set_style_height(browser_wrapper, "");
    // JS: gZenViewSplitter.deactivateCurrentSplitView({ removeDeckSelected: true });
    // — the VERBATIM delegation option.
    deactivate_current_split_view(true);
}

// --- B229: the opening-executor + preview-data pair
// --- (ZenGlanceManager.mjs :614/:474) — Q1233/Q1227 — 2 порта
// --- (хвост manager_lifecycle.rs). Размеры 20/22 — medium
// --- (1–2 за итерацию; QUESTIONS #24; проба b229_probe.js
// --- PROBE_OK).
// --- ОБА порта СИНХРОННЫ — async-Promise executor / await-точки
// --- как ORDERED-швы (B224-паттерн; host навешивает реальные
// --- await'ы).

/// Clean-room port: the glance opening animator
/// (`#animateGlanceOpening(data, browserElement)` —
/// `src/zen/glance/ZenGlanceManager.mjs:614`, Q1233 — size 20 —
/// ASYNC): the prepareGlanceAnimation leg (ДО промиса — sync) +
/// the async executor body (host навешивает реальный async-Promise
/// executor — FIXME(cheffy) comment quirk): onLocationChange
/// (gZenViewSplitter делегация) + the NUMERIC TRUTHINESS guard
/// (data.width && data.height — 0 falsy, NaN TRUTHY — f64 != 0.0
/// зеркало) с contentWrapper opacity = 0 записью +
/// getElementPreviewData ORDERED await швом + Map-get
/// (#glances.get(#currentGlanceID)) + elementData field write +
/// executeGlanceAnimation делегация с resolve-хендлом — 5/7 ног
/// (probe P1 witnesses). data-чтения (width/height/elementData) +
/// #currentGlanceID/#glances/#contentWrapper host-side.
/// Leading-`#` сброшен (B171).
#[allow(clippy::too_many_arguments)]
pub fn animate_glance_opening(
    data: u64,
    browser_element: u64,
    current_glance_id: u64,
    content_wrapper: u64,
    data_width: f64,
    data_height: f64,
    data_element_data: u64,
    resolve: u64,
    prepare_glance_animation: impl FnOnce(u64),
    on_location_change: impl FnOnce(u64),
    set_opacity: impl FnOnce(u64, f64),
    get_element_preview_data: impl FnOnce(u64) -> u64,
    glances_get: impl FnOnce(u64) -> u64,
    set_entry_element_data: impl FnOnce(u64, u64),
    execute_glance_animation: impl FnOnce(u64, u64, u64),
) {
    // JS: this.#prepareGlanceAnimation(data); — ДО промиса (sync
    // нога; quickOpenGlance + overlay-кнопки + positioning ВНУТРИ
    // B213 DONE-порта).
    prepare_glance_animation(data);
    // --- async executor body (host навешивает реальный промис —
    // FIXME(cheffy): колбэк ОБЯЗАН быть async — B224 ORDERED-
    // паттерн) ---
    // JS: gZenViewSplitter.onLocationChange(browserElement); —
    // пересчёт локации (pinned-tabs comment quirk).
    on_location_change(browser_element);
    // JS: if (data.width && data.height) { ... } — NUMERIC
    // TRUTHINESS guard (0 falsy; NaN TRUTHY — f64 != 0.0 зеркало;
    // урок B218/B225).
    let mut element_data = data_element_data;
    if data_width != 0.0 && data_height != 0.0 {
        // JS: this.contentWrapper.style.opacity = 0; — число 0
        // (opacity-animation guarantee comment quirk).
        set_opacity(content_wrapper, 0.0);
        // JS: data.elementData = await this.#getElementPreviewData
        // (data); — ORDERED await шов (B224-паттерн; Q1227-порт
        // host-wired).
        element_data = get_element_preview_data(data);
    }
    // JS: this.#glances.get(this.#currentGlanceID).elementData =
    // data.elementData; — Map-get нога + field write.
    let entry = glances_get(current_glance_id);
    set_entry_element_data(entry, element_data);
    // JS: this.#executeGlanceAnimation(data, browserElement,
    // resolve); — делегация с resolve-хендлом промиса (Q1240-порт
    // — B223-делегационный прецедент).
    execute_glance_animation(data, browser_element, resolve);
}

/// Clean-room port: the element preview data extractor
/// (`async #getElementPreviewData(data)` —
/// `src/zen/glance/ZenGlanceManager.mjs:474`, Q1227 — size 22 —
/// ASYNC): the getBoundingClientRect нога (gBrowser.tabpanels
/// цепь — tabpanels-relative rect comment quirk) + in-port IEEE 754
/// арифметика (clientX / zoomLevel + rect.left; clientY / zoomLevel +
/// rect.top; width / zoomLevel; height / zoomLevel) + DOMRect
/// конструктор-шов + scale-произведение (zoomLevel *
/// devicePixelRatio — «|| 1» fallback host-side) + drawSnapshot
/// ПЕРВЫЙ ORDERED await шов («transparent» VERBATIM-формат;
/// undefined 4-й аргумент host-side) + imageBitmapToObjectURL
/// ВТОРОЙ ORDERED await шов (B224 DONE-sibling делегация) + return
/// URL-хендл — 4 ноги (probe P2 witnesses). zoomLevel +
/// devicePixelRatio host-resolved (#currentParentTab?.linkedBrowser
/// .browsingContext.fullZoom || 1 цепь). Leading-`#` сброшен
/// (B171).
#[allow(clippy::too_many_arguments)]
pub fn get_element_preview_data(
    client_x: f64,
    client_y: f64,
    width: f64,
    height: f64,
    zoom_level: f64,
    device_pixel_ratio: f64,
    get_tab_panels_rect: impl FnOnce() -> (f64, f64),
    new_dom_rect: impl FnOnce(f64, f64, f64, f64) -> u64,
    draw_snapshot: impl FnOnce(u64, f64, &str) -> u64,
    image_bitmap_to_object_url: impl FnOnce(u64) -> u64,
) -> u64 {
    // JS: const tabPanelsRect = gBrowser.tabpanels
    // .getBoundingClientRect(); — rect нога (шов возвращает (left,
    // top); scroll-relative comment quirk — FINDINGS).
    let (rect_left, rect_top) = get_tab_panels_rect();
    // JS: const rect = new DOMRect(data.clientX / zoomLevel +
    // tabPanelsRect.left, data.clientY / zoomLevel + tabPanelsRect
    // .top, data.width / zoomLevel, data.height / zoomLevel); —
    // in-port IEEE 754 арифметика + DOMRect конструктор-шов.
    let x = client_x / zoom_level + rect_left;
    let y = client_y / zoom_level + rect_top;
    let w = width / zoom_level;
    let h = height / zoom_level;
    let rect = new_dom_rect(x, y, w, h);
    // JS: await window.browsingContext.currentWindowGlobal
    // .drawSnapshot(rect, zoomLevel * (window.devicePixelRatio || 1),
    // "transparent", undefined); — ПЕРВЫЙ ORDERED await (scale-
    // произведение в порту; «|| 1» dpr-fallback host-side;
    // «transparent» VERBATIM; undefined 4-й аргумент host-side —
    // шов несёт три аргумента).
    let scale = zoom_level * device_pixel_ratio;
    let bitmap = draw_snapshot(rect, scale, "transparent");
    // JS: return await this.#imageBitmapToObjectURL(...); — ВТОРОЙ
    // ORDERED await (B224 DONE-sibling делегация — return URL-
    // хендл; null-вероятность host-side — FINDINGS quirk).
    image_bitmap_to_object_url(bitmap)
}

// --- B230: the closing-finalizer/states-reset/split/search-open
// --- family (ZenGlanceManager.mjs :1375/:1563/:2017/:2165) —
// --- Q1266/Q1274/Q1294/Q1301 — 4 порта (хвост manager_lifecycle
// --- .rs). Размеры 28/29/27/22 — flat-family default (QUESTIONS
// --- #25; проба b230_probe.js PROBE_OK).
// --- splitGlance ASYNC — await-точка как ORDERED-шов (B224
// --- паттерн). shouldShowDeckSelected (Q1298 :2095) DEFERRED —
// --- канон should_show_deck_selected ЗАНЯТ lib.rs mock-методом
// --- (прецедент B225/B226).

/// Clean-room port: the closing finalizer
/// (`#finalizeGlanceClosing(setNewID, resolve, onTabClose)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1375`, Q1266 — size 28 —
/// ASYNC tail): the browserWrapper removeAttribute «animate» + the
/// GUARD corner (!currentParentTab → closingGlance=false write +
/// 2 legs + early return) + the quickCloseGlance {clearID: false}
/// VERBATIM delegation (B228) + the overlay display «none» + the
/// «fade-out» removal + the DUPLICATE «animate» removal (the QUIRK
/// — NOT fixed) + the cleanupGlanceElements Q1267 delegation + the
/// resetGlanceState B213 delegation + the setAnimationState B225
/// delegation + the closingGlance=false write + the quickOpenGlance
/// conditional (STRING TRUTHINESS) + the resolve tail — 2/9/10/11
/// legs (probe P1 witnesses). The #currentGlanceID truthiness +
/// lastCurrentTab read host-side. Leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn finalize_glance_closing(
    set_new_id: u64,
    on_tab_close: bool,
    parent_tab_present: bool,
    current_glance_id_present: bool,
    browser_wrapper: u64,
    overlay: u64,
    current_tab: u64,
    mut remove_attribute: impl FnMut(u64, &str),
    set_closing_glance_false: impl FnOnce(),
    quick_close_glance: impl FnOnce(bool),
    set_display: impl FnOnce(u64, &str),
    cleanup_glance_elements: impl FnOnce(u64),
    reset_glance_state: impl FnOnce(u64),
    set_animation_state: impl FnOnce(bool),
    quick_open_glance: impl FnOnce(),
    resolve: impl FnOnce(),
) {
    // JS: this.browserWrapper.removeAttribute("animate"); — the
    // FIRST «animate» removal.
    remove_attribute(browser_wrapper, "animate");
    // JS: if (!this.#currentParentTab) { this.closingGlance =
    // false; return; } — the GUARD corner (2 legs + early return).
    if !parent_tab_present {
        set_closing_glance_false();
        return;
    }
    // JS: if (!onTabClose) { this.quickCloseGlance({ clearID:
    // false }); } — the VERBATIM options literal (the B228 DONE
    // delegation; the clearID false in-port).
    if !on_tab_close {
        quick_close_glance(false);
    }
    // JS: this.overlay.style.display = "none"; — the display none.
    set_display(overlay, "none");
    // JS: this.overlay.removeAttribute("fade-out"); — the VERBATIM
    // attr.
    remove_attribute(overlay, "fade-out");
    // JS: this.browserWrapper.removeAttribute("animate"); — the
    // DUPLICATE «animate» removal (the QUIRK — FINDINGS; NOT
    // fixed — the JS calls it twice).
    remove_attribute(browser_wrapper, "animate");
    // JS: this.#cleanupGlanceElements(lastCurrentTab); — the Q1267
    // delegation (unported — B223-делегационный прецедент; the
    // lastCurrentTab = #currentTab read host-side).
    cleanup_glance_elements(current_tab);
    // JS: this.#resetGlanceState(setNewID); — the B213 DONE
    // delegation (the setNewID host-resolved).
    reset_glance_state(set_new_id);
    // JS: this.#setAnimationState(false); — the B225 DONE
    // delegation.
    set_animation_state(false);
    // JS: this.closingGlance = false; — the field write.
    set_closing_glance_false();
    // JS: if (this.#currentGlanceID) { this.quickOpenGlance(); } —
    // the STRING TRUTHINESS guard (the B213 DONE delegation;
    // null/«» falsy — host-resolved presence).
    if current_glance_id_present {
        quick_open_glance();
    }
    // JS: resolve(); — the promise resolve tail (the ASYNC
    // function's resolve handle — host-wired).
    resolve();
}

/// Clean-room port: the glance states reset
/// (`#resetGlanceStates(closeCurrentTab, closeParentTab,
/// parentHasBrowser, browserContainer)` —
/// `src/zen/glance/ZenGlanceManager.mjs:1563`, Q1274 — size 29 —
/// PRIVATE): the SHORT-CIRCUIT guard 1 (parentHasBrowser &&
/// !hasAttribute «split-view» — the attr leg ONLY when
/// parentHasBrowser) + the inner closeParentTab classList-remove +
/// the UNCONDITIONAL zenModeActive write + the always
/// currentBrowser zenModeActive + the closeParent && parentHasBrowser
/// docShell + the closeCurrentTab THREE-write block + the
/// !visuallySelected && closeParentTab write + the final
/// «zen-glance-selected» removal — 2/5/6/8/10 legs (probe P2
/// witnesses). The #currentParentTab/#currentBrowser/#overlay/
/// #currentTab chain reads host-side. Leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn reset_glance_states(
    close_current_tab: bool,
    close_parent_tab: bool,
    parent_has_browser: bool,
    visually_selected: bool,
    browser_container: u64,
    parent_tab: u64,
    parent_browser: u64,
    current_browser: u64,
    overlay: u64,
    current_tab: u64,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut class_list_remove: impl FnMut(u64, &str),
    mut set_zen_mode_active: impl FnMut(u64, bool),
    mut set_doc_shell_active: impl FnMut(u64, bool),
    set_tab_selected: impl FnOnce(u64, bool),
    set_visually_selected: impl FnOnce(u64, bool),
    remove_attribute: impl FnOnce(u64, &str),
) {
    // JS: if (parentHasBrowser && !this.#currentParentTab
    // .hasAttribute("split-view")) { ... } — the SHORT-CIRCUIT
    // guard (the attr leg ONLY when parentHasBrowser; the VERBATIM
    // attr «split-view»).
    if parent_has_browser && !has_attribute(parent_tab, "split-view") {
        // JS: if (closeParentTab) { browserContainer.classList
        // .remove("deck-selected"); } — the VERBATIM class.
        if close_parent_tab {
            class_list_remove(browser_container, "deck-selected");
        }
        // JS: this.#currentParentTab.linkedBrowser.zenModeActive
        // = false; — UNCONDITIONAL within guard 1 (the
        // linkedBrowser chain host-side).
        set_zen_mode_active(parent_browser, false);
    }
    // JS: this.#currentBrowser.zenModeActive = false;
    set_zen_mode_active(current_browser, false);
    // JS: if (closeParentTab && parentHasBrowser) {
    // this.#currentParentTab.linkedBrowser.docShellIsActive =
    // false; }
    if close_parent_tab && parent_has_browser {
        set_doc_shell_active(parent_browser, false);
    }
    // JS: if (closeCurrentTab) { THREE writes: docShell + overlay
    // classList + _selected }
    if close_current_tab {
        set_doc_shell_active(current_browser, false);
        class_list_remove(overlay, "deck-selected");
        set_tab_selected(current_tab, false);
    }
    // JS: if (!this.#currentParentTab._visuallySelected &&
    // closeParentTab) { this.#currentParentTab._visuallySelected =
    // false; }
    if !visually_selected && close_parent_tab {
        set_visually_selected(parent_tab, false);
    }
    // JS: this.#currentBrowser.removeAttribute
    // ("zen-glance-selected"); — the VERBATIM attr (ALWAYS).
    remove_attribute(current_browser, "zen-glance-selected");
}

/// Clean-room port: the glance splitter
/// (`async splitGlance()` — `src/zen/glance/ZenGlanceManager.mjs
/// :2017`, Q1294 — size 27 — ASYNC): the STRING TRUTHINESS guard
/// (!currentGlanceID — null OR «» → 0 legs + early return) + the
/// handleZenFolderPinningForSplit B225 delegation + the AWAIT
/// fullyOpenGlance {forSplit: true} ORDERED seam (B224 pattern; the
/// port is sync, the host wires the real await) + the splitTabs
/// leg + the TWO in-port ternaries (the tab order swap + the
/// index 0/1 + the VERBATIM «vsep») + the optional-chaining
/// closest «.browserSidebarContainer» + the !gReduceMotion &&
/// container guard + animateBrowserDrop — 0/3/4/5 legs (probe P3
/// witnesses). The #currentTab/#currentParentTab/gZenVerticalTabs
/// Manager._prefsRightSide/gReduceMotion reads host-side.
/// Leading-`#` absent (PUBLIC method — B171 n/a).
#[allow(clippy::too_many_arguments)]
pub fn split_glance(
    current_glance_id: Option<&str>,
    current_tab: u64,
    parent_tab: u64,
    is_right_sidebar: bool,
    reduce_motion: bool,
    linked_browser: Option<u64>,
    handle_zen_folder_pinning_for_split: impl FnOnce(u64),
    fully_open_glance: impl FnOnce(bool),
    split_tabs: impl FnOnce(u64, u64, &str, u64),
    closest: impl FnOnce(u64, &str) -> Option<u64>,
    animate_browser_drop: impl FnOnce(u64),
) {
    // JS: if (!this.#currentGlanceID) { return; } — the STRING
    // TRUTHINESS guard (null OR «» falsy — the B218/B225 lesson;
    // 0 legs + early return).
    if current_glance_id.is_none_or(str::is_empty) {
        return;
    }
    // JS: this.#handleZenFolderPinningForSplit(currentParentTab);
    // — the B225 DONE delegation.
    handle_zen_folder_pinning_for_split(parent_tab);
    // JS: await this.fullyOpenGlance({ forSplit: true }); — the
    // AWAIT ORDERED seam (the VERBATIM option true — the B224
    // async pattern; the port is sync, the host wires the await).
    fully_open_glance(true);
    // JS: gZenViewSplitter.splitTabs(isRightSidebar ? [currentTab,
    // currentParentTab] : [currentParentTab, currentTab], "vsep",
    // isRightSidebar ? 0 : 1); — the TWO in-port ternaries (the
    // tab order + the index) + the VERBATIM «vsep».
    if is_right_sidebar {
        split_tabs(current_tab, parent_tab, "vsep", 0);
    } else {
        split_tabs(parent_tab, current_tab, "vsep", 1);
    }
    // JS: const browserContainer = currentTab.linkedBrowser?.
    // closest(".browserSidebarContainer"); — the OPTIONAL CHAINING
    // (the closest leg ONLY when linkedBrowser exists; the
    // VERBATIM class).
    let mut container = None;
    if let Some(browser) = linked_browser {
        container = closest(browser, ".browserSidebarContainer");
    }
    // JS: if (!gReduceMotion && browserContainer) {
    // gZenViewSplitter.animateBrowserDrop(browserContainer); }
    if !reduce_motion {
        if let Some(handle) = container {
            animate_browser_drop(handle);
        }
    }
}

/// Clean-room port: the search open-glance launcher
/// (`#openGlanceForSearch(currentTab, parentTab)` —
/// `src/zen/glance/ZenGlanceManager.mjs:2165`, Q1301 — size 22 —
/// PRIVATE): the getBoundsWithoutFlushing(gBrowser.tabbox) bounds
/// leg (the B226 quadruple convention — only width/height used) +
/// the IN-PORT fallback arithmetic (_lastClickPosition || {clientX:
/// width / 2, clientY: height / 2} — IEEE 754 /2 exact) + the
/// openGlance delegation + the port-owned literals (url undefined
/// — None form; width 0; height 0; triggeringPrincipal
/// getSystemPrincipal host-side) + currentTab + parentTab — 2 legs
/// (probe P4 witnesses). The _lastClickPosition read + the
/// gBrowser.tabbox chain host-side. Leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn open_glance_for_search(
    current_tab: u64,
    parent_tab: u64,
    tabbox: u64,
    principal: u64,
    last_click_position: Option<(f64, f64)>,
    get_bounds_without_flushing: impl FnOnce(u64) -> (f64, f64, f64, f64),
    open_glance: impl FnOnce(Option<u64>, f64, f64, f64, f64, u64, u64, u64),
) {
    // JS: const browserRect = window.windowUtils
    // .getBoundsWithoutFlushing(gBrowser.tabbox); — the bounds leg
    // (the B226 quadruple (top, left, width, height) — only
    // width/height used here).
    let (_rect_top, _rect_left, rect_width, rect_height) = get_bounds_without_flushing(tabbox);
    // JS: const clickPosition = gZenUIManager._lastClickPosition ||
    // { clientX: browserRect.width / 2, clientY: browserRect.height
    // / 2 }; — the IN-PORT fallback arithmetic (the IEEE 754 /2 —
    // exact; the stored position flows verbatim).
    let (client_x, client_y) = match last_click_position {
        Some(position) => position,
        None => (rect_width / 2.0, rect_height / 2.0),
    };
    // JS: this.openGlance({ url: undefined, ...clickPosition,
    // width: 0, height: 0, triggeringPrincipal: Services
    // .scriptSecurityManager.getSystemPrincipal() }, currentTab,
    // parentTab); — the port-owned literals (url undefined — the
    // None form; width 0; height 0 — FINDINGS quirk) + the
    // principal host-resolved.
    open_glance(
        None,
        client_x,
        client_y,
        0.0,
        0.0,
        principal,
        current_tab,
        parent_tab,
    );
}

/// Clean-room port: the glance closer (`closeGlance({ noAnimation,
/// onTabClose, setNewID, hasFocused, skipPermitUnload })` —
/// `src/zen/glance/ZenGlanceManager.mjs:1071`, Q1253 — size 39):
/// the THREE-GUARD cascade (canCloseGlance -> the skipPermitUnload-
/// gated checkPermitUnload -> handleConfirmationTimeout — ANY
/// guard short-circuits with the JS undefined BEFORE the
/// removeAttribute leg) + the browserWrapper removeAttribute
/// «has-finished-animation» + the TWO-way branch: noAnimation ->
/// clearContainerStyles(container) + quickCloseGlance({
/// closeCurrentTab: false }) + undefined; the animated path ->
/// setAttribute «animate» true + the animateGlanceClosing
/// delegation RETURN (the Option<u64> promise handle — the JSDoc
/// «Promise|undefined»). ALL SIX callees DONE (canCloseGlance
/// Q1254 / checkPermitUnload Q1255 / handleConfirmationTimeout
/// Q1256 / clearContainerStyles Q1252 / quickCloseGlance Q1272 /
/// animateGlanceClosing Q1257) — the seams carry the JS CALL SHAPE
/// (the B287 setDotPos precedent): the DONE ports' member-read
/// params are host-wired. The currentParentTab?.linkedBrowser?
/// .closest OPTIONAL CHAIN is HOST-RESOLVED (the
/// browser_sidebar_container parameter — the TWO ?. levels are
/// INDISTINGUISHABLE in JS — both yield undefined; the closest
/// call + the null-container policy are host-side — the FINDINGS
/// quirk: the JS noAnimation path with a null container reaches
/// container.style.inset — a TypeError crash path, NOT fixed).
/// Probe b289_probe.js H1-H9 (21/21). The leading-`#` dropped
/// (B171).
#[allow(clippy::too_many_arguments)]
pub fn close_glance(
    no_animation: bool,
    on_tab_close: bool,
    set_new_id: Option<&str>,
    has_focused: bool,
    skip_permit_unload: bool,
    browser_wrapper: u64,
    browser_sidebar_container: Option<u64>,
    can_close_glance: impl FnOnce(bool) -> bool,
    check_permit_unload: impl FnOnce() -> bool,
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    handle_confirmation_timeout: impl FnOnce(bool, bool, Option<u64>) -> bool,
    remove_attribute: impl FnOnce(u64, &str),
    clear_container_styles: impl FnOnce(Option<u64>),
    quick_close_glance: impl FnOnce(bool),
    set_attribute: impl FnOnce(u64, &str, bool),
    animate_glance_closing: impl FnOnce(bool, Option<u64>, Option<u64>, Option<&str>) -> Option<u64>,
) -> Option<u64> {
    // JS: if (!this.#canCloseGlance(onTabClose)) { return; } — the
    // FIRST guard (the seam carries the JS call shape — onTabClose
    // only; the DONE can_close_glance port's 4 member-read params
    // are host-wired).
    if !can_close_glance(on_tab_close) {
        return None;
    }
    // JS: if (!skipPermitUnload && !this.#checkPermitUnload()) {
    //     return; } — the SECOND guard (the && SHORT-CIRCUIT:
    //     skipPermitUnload true -> the check leg NEVER fires —
    //     probe H3b).
    if !skip_permit_unload && !check_permit_unload() {
        return None;
    }
    // JS: const browserSidebarContainer =
    //     this.#currentParentTab?.linkedBrowser?.closest(
    //         ".browserSidebarContainer"); — the HOST-RESOLVED
    //     OPTIONAL CHAIN (the browser_sidebar_container parameter —
    //     the port doc).
    // JS: const sidebarButtons = this.browserWrapper
    //     .querySelector(".zen-glance-sidebar-container"); — the
    //     VERBATIM class (the Option result — querySelector may
    //     yield null; it flows into the handle_confirmation seam).
    let sidebar_buttons = query_selector(browser_wrapper, ".zen-glance-sidebar-container");
    // JS: if (this.#handleConfirmationTimeout(onTabClose,
    //     hasFocused, sidebarButtons)) { return; } — the THIRD
    //     guard (the seam carries the JS call shape — 3 args; the
    //     DONE port's confirmationTimeout member-read + 3 sub-seams
    //     are host-wired).
    if handle_confirmation_timeout(on_tab_close, has_focused, sidebar_buttons) {
        return None;
    }
    // JS: this.browserWrapper.removeAttribute(
    //     "has-finished-animation"); — the VERBATIM attribute (the
    //     leg fires ONLY after ALL THREE guards — probe H2/H3/H4).
    remove_attribute(browser_wrapper, "has-finished-animation");
    // JS: if (noAnimation) {
    //     this.#clearContainerStyles(browserSidebarContainer);
    //     this.quickCloseGlance({ closeCurrentTab: false });
    //     return; } — the IMMEDIATE branch (the container Option
    //     forwards VERBATIM — the null-container TypeError path is
    //     the port-doc quirk, NOT fixed; the quickCloseGlance
    //     payload literal closeCurrentTab false is PORT-OWNED).
    if no_animation {
        clear_container_styles(browser_sidebar_container);
        quick_close_glance(false);
        return None;
    }
    // JS: this.browserWrapper.setAttribute("animate", true); — the
    // VERBATIM attribute + the BOOLEAN value (the family bool form
    // — the waitconfirmation precedent).
    set_attribute(browser_wrapper, "animate", true);
    // JS: return this.#animateGlanceClosing(onTabClose,
    //     browserSidebarContainer, sidebarButtons, setNewID); — the
    //     delegation RETURN (the Option<u64> promise handle —
    //     None = the JS undefined of the early animator paths —
    //     probe H8; the setNewID Option<&str> rides the manageTabClose
    //     call-shape precedent).
    animate_glance_closing(
        on_tab_close,
        browser_sidebar_container,
        sidebar_buttons,
        set_new_id,
    )
}
