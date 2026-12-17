// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B215 (2026-12-18): the TWO element-lifecycle ports of the
// --- spaces section (Q1717 connected_callback / Q1718
// --- disconnected_callback — ZenLibrarySpacesSection.mjs :162/
// --- :179) live in their OWN module and are NOT re-exported at
// --- the sections level: the zen::spaces glob (zen/mod.rs)
// --- already exports same-named functions (space_element.rs),
// --- and the ambiguous glob re-export warning would fire (the
// --- B167 precedent — tabs/mod.rs withheld essentials_promo::
// --- connected_callback for exactly this reason; the B179
// --- pattern — the parent level does NOT re-export; the full
// --- module path is the reached one: the test binaries and the
// --- audit attribution use exactly
// --- zen::library::sections::spaces_lifecycle::<name>). The
// --- B215 siblings updated (Q1719) / update_drag (Q1758) keep
// --- unique names and stay in spaces.rs (the glob carries
// --- them — the B211-B214 pattern). Cluster-scoping note: the
// --- sizes 16/21 exceed the easy proxy threshold — the bodies
// --- are FLAT linear sequences (listener registration/
// --- removal); ONE lifecycle/drag family iteration.

// B215 module constants (the VERBATIM event lists — the port
// carries them; the JS originals live at ZenLibrarySpacesSection.mjs
// :61-70 (CONTAINED_EVENTS) / :30-44 (STRIP_EVENTS)).
const CONTAINED_EVENTS: [&str; 8] = [
    "TabGrouped",
    "TabUngrouped",
    "TabGroupCreate",
    "TabGroupRemovedFromDOM",
    "FolderGrouped",
    "FolderUngrouped",
    "TabGroupCollapse",
    "TabGroupExpand",
];
const STRIP_EVENTS: [&str; 13] = [
    "TabOpen",
    "TabClose",
    "TabMove",
    "TabPinned",
    "TabUnpinned",
    "TabHide",
    "TabShow",
    "TabAttrModified",
    "TabGrouped",
    "TabUngrouped",
    "TabGroupCreate",
    "TabGroupRemoved",
    "TabGroupMoved",
];

/// Clean-room port: the element-connector (`connectedCallback()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:162`,
/// Q1717 — size 16): `super.connectedCallback();` + the THREE
/// window data-changed listeners («ZenWorkspaceDataChanged» /
/// «ZenWorkspacesUIUpdate» / «ZenCompactMode:Toggled» — the SAME
/// handler forwards three times) + the observer add (the topic
/// «zen-space-gradient-update» VERBATIM, :20) + the resize
/// observe + the «dragend» listener + the «scroll» listener
/// (capture=true) + the EIGHT-event CONTAINED_EVENTS loop
/// (capture=true) + the THIRTEEN-event STRIP_EVENTS loop (NO
/// capture) — the ORDER is port-side (probe P1 witness); the
/// super call is the host-chained base leg (the space_element.rs
/// precedent); the port lives in its OWN module (the collision
/// with the zen::spaces same-name exports forces the own-module
/// placement — the B167/B179 precedent; the full module path is
/// the reached one — the sections/mod.rs note).
#[allow(clippy::too_many_arguments)]
pub fn connected_callback(
    super_connected: impl FnOnce(),
    element: u64,
    mut add_window_listener: impl FnMut(&str, u64),
    data_changed_handler: u64,
    add_observer: impl FnOnce(u64, &str),
    observer: u64,
    resize_observe: impl FnOnce(u64),
    drag_end_handler: u64,
    mut add_self_listener: impl FnMut(&str, u64, bool),
    scroll_handler: u64,
    contain_event_handler: u64,
    strip_event_handler: u64,
) {
    // JS: super.connectedCallback(); — the base-class leg (the
    // host provides the super call; the port keeps the order).
    super_connected();
    // JS: window.addEventListener("ZenWorkspaceDataChanged",
    // this.#onDataChanged); + "ZenWorkspacesUIUpdate" +
    // "ZenCompactMode:Toggled" — the THREE VERBATIM event names
    // (the SAME handler forwards three times — probe P1).
    add_window_listener("ZenWorkspaceDataChanged", data_changed_handler);
    add_window_listener("ZenWorkspacesUIUpdate", data_changed_handler);
    add_window_listener("ZenCompactMode:Toggled", data_changed_handler);
    // JS: Services.obs.addObserver(this.#observer,
    // GRADIENT_TOPIC); — the observer leg; the topic literal is
    // VERBATIM (:20).
    add_observer(observer, "zen-space-gradient-update");
    // JS: this.#resizeObserver.observe(this); — the observe leg
    // (the element handle).
    resize_observe(element);
    // JS: window.addEventListener("dragend", this.#onDragEnd);
    add_window_listener("dragend", drag_end_handler);
    // JS: this.addEventListener("scroll", this.#onScroll, true);
    // — the capture=true VERBATIM literal.
    add_self_listener("scroll", scroll_handler, true);
    // JS: for (const type of CONTAINED_EVENTS) { this
    // .addEventListener(type, this.#containEvent, true); } —
    // the EIGHT-event VERBATIM list (:61-70) + capture=true.
    for event_type in CONTAINED_EVENTS {
        add_self_listener(event_type, contain_event_handler, true);
    }
    // JS: for (const type of STRIP_EVENTS) { window
    // .addEventListener(type, this.#onStripEvent); } — the
    // THIRTEEN-event VERBATIM list (:30-44), NO capture.
    for event_type in STRIP_EVENTS {
        add_window_listener(event_type, strip_event_handler);
    }
}

/// Clean-room port: the element-disconnector (`disconnectedCallback()`
/// — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:179`,
/// Q1718 — size 21): the MIRROR of the connected removals (the
/// THREE data-changed + the observer remove (the topic VERBATIM) +
/// the resize disconnect + the «dragend» + the «scroll» (capture
/// =true) + the TWO event loops) + the cleanup legs (the refresh-
/// timer clear/null bundle + the sizing-timer clear + the
/// OPTIONAL library chain: «sizing» removeAttribute THEN
/// «--zen-library-content-width» removeProperty — probe P2
/// witness; None → NEITHER library leg); the super call is the
/// host-chained base leg; the OWN-module placement + the
/// full-path reach follow the B167/B179 precedent (the
/// sections/mod.rs note).
#[allow(clippy::too_many_arguments)]
pub fn disconnected_callback(
    super_disconnected: impl FnOnce(),
    mut remove_window_listener: impl FnMut(&str, u64),
    data_changed_handler: u64,
    remove_observer: impl FnOnce(u64, &str),
    observer: u64,
    resize_disconnect: impl FnOnce(),
    mut remove_self_listener: impl FnMut(&str, u64, bool),
    drag_end_handler: u64,
    scroll_handler: u64,
    contain_event_handler: u64,
    strip_event_handler: u64,
    clear_refresh_timer: impl FnOnce(),
    clear_sizing_timer: impl FnOnce(),
    library: Option<u64>,
    remove_sizing_attribute: impl FnOnce(u64, &str),
    remove_content_width_property: impl FnOnce(u64, &str),
) {
    // JS: super.disconnectedCallback(); — the base-class leg.
    super_disconnected();
    // JS: window.removeEventListener("ZenWorkspaceDataChanged",
    // this.#onDataChanged); + "ZenWorkspacesUIUpdate" +
    // "ZenCompactMode:Toggled" — the THREE VERBATIM removals
    // (the mirror of the connected additions).
    remove_window_listener("ZenWorkspaceDataChanged", data_changed_handler);
    remove_window_listener("ZenWorkspacesUIUpdate", data_changed_handler);
    remove_window_listener("ZenCompactMode:Toggled", data_changed_handler);
    // JS: Services.obs.removeObserver(this.#observer,
    // GRADIENT_TOPIC); — the topic literal is VERBATIM.
    remove_observer(observer, "zen-space-gradient-update");
    // JS: this.#resizeObserver.disconnect();
    resize_disconnect();
    // JS: window.removeEventListener("dragend", this.#onDragEnd);
    remove_window_listener("dragend", drag_end_handler);
    // JS: this.removeEventListener("scroll", this.#onScroll,
    // true); — the capture=true VERBATIM literal.
    remove_self_listener("scroll", scroll_handler, true);
    // JS: for (const type of CONTAINED_EVENTS) { this
    // .removeEventListener(type, this.#containEvent, true); }
    // — the EIGHT-event VERBATIM list + capture=true.
    for event_type in CONTAINED_EVENTS {
        remove_self_listener(event_type, contain_event_handler, true);
    }
    // JS: for (const type of STRIP_EVENTS) { window
    // .removeEventListener(type, this.#onStripEvent); } — the
    // THIRTEEN-event VERBATIM list, NO capture.
    for event_type in STRIP_EVENTS {
        remove_window_listener(event_type, strip_event_handler);
    }
    // JS: clearTimeout(this.#refreshTimer); this.#refreshTimer
    // = null; — the refresh-timer clear + null write bundle
    // (host-side timer semantics — the B213 precedent).
    clear_refresh_timer();
    // JS: window.clearTimeout(this.#sizingTimer); — the sizing
    // timer clear.
    clear_sizing_timer();
    // JS: this.library?.removeAttribute("sizing"); this.library
    // ?.style.removeProperty("--zen-library-content-width");
    // — the OPTIONAL library chain: None → NEITHER leg (probe
    // P2 witness); Some → removeAttribute THEN removeProperty
    // (order); BOTH literals VERBATIM.
    if let Some(library) = library {
        remove_sizing_attribute(library, "sizing");
        remove_content_width_property(library, "--zen-library-content-width");
    }
}
