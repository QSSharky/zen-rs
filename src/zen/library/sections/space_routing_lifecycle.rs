// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenLibrarySpaceRoutingSection LIFECYCLE
//! hooks (B317): the element connector/disconnector + the shown/
//! opened hooks (Q1682/Q1683/Q1686/Q1687). Original:
//! `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs`
//! (:60-63, :65-70, :80-84, :86-89). The port lives in its OWN
//! module and is NOT glob-re-exported from sections/mod.rs — the
//! B215/B167/B179 precedent: the names `connected_callback` /
//! `disconnected_callback` collide with the same-named functions
//! the zen::spaces glob already exports (space_element.rs), and
//! `on_shown` collides with the ZenLibrarySpacesSection `on_shown`
//! (sections/spaces.rs) — the ambiguous glob would break the
//! EXISTING `zen::library::on_shown` consumers (the 1-arg spaces
//! form). The full module path is the reached one:
//! `zen::library::sections::space_routing_lifecycle::*`.

// --- Q1682: connectedCallback (ZenLibrarySpaceRoutingSection.mjs:60) ---

/// Clean-room port: the element-connector (`connectedCallback()` —
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:60-63`,
/// Q1682 — size 4): TWO legs in order — the `super.connectedCallback()`
/// host-chained base leg (the spaces_lifecycle.rs precedent — the
/// host provides the super call; the port keeps the ORDER) + the
/// `#load()` leg (the in-family Q1688 `load` port rides as a seam —
/// the consumer-ports-take-seams rule; the route reload — routes
/// can be added from a tab's menu while the library is elsewhere,
/// the :82 comment family). NO guards — both legs ALWAYS fire.
/// Legs: 2 (probe b317_probe.js C1-C4 witnesses).
pub fn connected_callback(super_connected: impl FnOnce(), load_routes: impl FnOnce()) {
    // JS: super.connectedCallback(); — the base-class leg.
    super_connected();
    // JS: this.#load();
    load_routes();
}

// --- Q1683: disconnectedCallback (ZenLibrarySpaceRoutingSection.mjs:65) ---

/// Clean-room port: the element-disconnector
/// (`disconnectedCallback()` —
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:65-70`,
/// Q1683 — size 6): FOUR legs in order — the super host-chained
/// base leg + the OPTIONAL picker chain (`this.#picker?.remove()` —
/// None = the picker absent: the remove leg is SKIPPED) + the
/// UNCONDITIONAL `this.#picker = null` write (the Q1698
/// `nullify_timer` write-seam precedent — the nullify leg fires
/// EVEN when the picker is absent) + the in-family Q1698
/// `cancel_draft_timer` leg via seam (ALWAYS — both picker
/// branches). QUIRKS (probe b317_probe.js 18/18): the null/
/// undefined picker skips ONLY the remove leg (probe D2/D3 — the
/// nullify + cancel legs STILL run); the picker handle rides
/// VERBATIM into the remove leg (probe D4). Legs: 3 (null picker)
/// / 4 (picker present) (probe D1-D7 witnesses).
pub fn disconnected_callback(
    super_disconnected: impl FnOnce(),
    picker: Option<u64>,
    remove_picker: impl FnOnce(u64),
    nullify_picker: impl FnOnce(),
    cancel_draft_timer: impl FnOnce(),
) {
    // JS: super.disconnectedCallback(); — the base-class leg.
    super_disconnected();
    // JS: this.#picker?.remove(); — the OPTIONAL chain: None skips
    //     ONLY this leg (the nullify/cancel legs are unconditional).
    if let Some(handle) = picker {
        // JS: the handle rides VERBATIM (probe D4).
        remove_picker(handle);
    }
    // JS: this.#picker = null; — the UNCONDITIONAL write (the Q1698
    //     nullify-seam precedent — fires even for a None picker).
    nullify_picker();
    // JS: this.#cancelDraftTimer(); — the in-family Q1698 leg.
    cancel_draft_timer();
}

// --- Q1686: onShown (ZenLibrarySpaceRoutingSection.mjs:80) ---

/// Clean-room port: the shown hook (`onShown()` —
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:80-84`,
/// Q1686 — size 5): TWO legs in order — the `super.onShown()`
/// host-chained base leg + the `#load()` leg (the Q1688 seam; the
/// :82 comment — routes can be added from a tab's menu while the
/// library is elsewhere, so the shown hook RELOADS). NO guards —
/// both legs ALWAYS fire. Legs: 2 (probe b317_probe.js E1-E2
/// witnesses).
pub fn on_shown(super_shown: impl FnOnce(), load_routes: impl FnOnce()) {
    // JS: super.onShown(); — the base-class leg.
    super_shown();
    // JS: this.#load();
    load_routes();
}

// --- Q1687: onLibraryOpened (ZenLibrarySpaceRoutingSection.mjs:86) ---

/// Clean-room port: the library-opened hook (`onLibraryOpened()` —
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:86-89`,
/// Q1687 — size 4): TWO legs in order — the `super.onLibraryOpened()`
/// host-chained base leg + the `#load()` leg (the Q1688 seam — the
/// SAME reload flow as the Q1682/Q1686 hooks: the trio shares the
/// load leg). NO guards — both legs ALWAYS fire. Legs: 2 (probe
/// b317_probe.js F1-F2 + G1 trio-witness).
pub fn on_library_opened(super_opened: impl FnOnce(), load_routes: impl FnOnce()) {
    // JS: super.onLibraryOpened(); — the base-class leg.
    super_opened();
    // JS: this.#load();
    load_routes();
}

// --- Q1699: onLibraryClosing (ZenLibrarySpaceRoutingSection.mjs:258) ---

/// Clean-room port: the library-closing hook (`onLibraryClosing()`
/// — `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:258-263`,
/// Q1699 — size 6): the OPTIONAL super call (`super.onLibraryClosing?.()`
/// — the base class MAY NOT define the method: None = absent ->
/// the leg is SKIPPED (the B312 `Option<impl FnOnce()>` optional-
/// call mirror, lesson 48); Some -> the call fires FIRST) + the
/// THREE UNCONDITIONAL legs — the in-family Q1698
/// `cancel_draft_timer` leg via seam + the `filtersOpen = false`
/// write (the w-seam — the Q1701 close_form `write_filters_open`
/// precedent; the FALSE literal rides port-side) + the
/// `draft = null` nullify (the Q1698 nullify-seam precedent).
/// QUIRKS (probe b319_probe.js 7/7 — Node v24 host-language
/// reimplementation, FIRST run): the absent super skips ONLY the
/// super leg (probe C2/C3 — the other three legs STILL run); the
/// write leg receives the VERBATIM false (C4); all three
/// unconditional legs fire EXACTLY ONCE in both super branches
/// (C5); the super fires EXACTLY ONCE when present (C6). This
/// completes the SIX-hook lifecycle family (Q1682/Q1683/
/// Q1686/Q1687/Q1699/Q1700 — the B317 trio + disconnector + this
/// hook + the DONE onEscape). Legs: 3 (absent super) / 4
/// (present super) (probe C1-C7 witnesses).
pub fn on_library_closing(
    super_closing: Option<impl FnOnce()>,
    cancel_draft_timer: impl FnOnce(),
    write_filters_open: impl FnOnce(bool),
    nullify_draft: impl FnOnce(),
) {
    // JS: super.onLibraryClosing?.(); — the OPTIONAL super call:
    //     None (the base class lacks the method) skips the leg.
    if let Some(super_call) = super_closing {
        super_call();
    }
    // JS: this.#cancelDraftTimer(); — the in-family Q1698 leg.
    cancel_draft_timer();
    // JS: this.filtersOpen = false; — the w-seam (Q1701 precedent).
    write_filters_open(false);
    // JS: this.draft = null; — the nullify seam (Q1698 precedent).
    nullify_draft();
}
