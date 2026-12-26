// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B231: the ZenCompactMode «flash pair» (Q0964 + Q0984) ---
// The two flash-dispatch readers of the compact-mode manager
// (`src/zen/compact-mode/ZenCompactMode.mjs`): `flashSidebarIfNecessary`
// (:241) gates the flash; `flashSidebar` (:634) conducts it past the
// split-view guard. The deeper `flashElement` (:641, queue Q0985 —
// NOT_STARTED) rides timer/rAF FFI (clearTimeout/requestAnimationFrame/
// setTimeout) — recorded seam, host conducts.

/// Clean-room `flashSidebarIfNecessary(aInstant)`. Original
/// `src/zen/compact-mode/ZenCompactMode.mjs:241-255` (queue Q0964 —
/// size 15): the FIRST independent `if (aInstant)` calling
/// `gZenVerticalTabsManager.recalculateURLBarHeight()` (the Q0847
/// NOT_STARTED row — a P5 RECORDED seam: the `tabs_toolbar.rs`
/// precedent records the call as a witness field, NOT a port); THEN
/// the SECOND `if` over the FOUR-condition conjunction
/// `!aInstant && this.preference && lazy.COMPACT_MODE_FLASH_ENABLED
/// && !gZenGlanceManager._animating` calling `this.flashSidebar()`.
/// The sibling call rides the `flash_sidebar` leg (host conducts it
/// with its own resolved duration — the P5 precedent; Q0984 IS ported
/// beside this one, but its inputs are host values, so the call
/// itself cannot be a plain Rust call). The ambient reads
/// (`lazy.COMPACT_MODE_FLASH_ENABLED` pref, `gZenGlanceManager
/// ._animating`) are host-supplied bools (the B228 `libraryOnRight`
/// ambient-seam precedent). QUIRKS (recorded, NOT fixed): (1) the
/// DEFAULT ARGUMENT `aInstant = false` resolves at the port boundary
/// (the port takes the resolved bool); (2) the two ifs are
/// INDEPENDENT (NOT else-if) — mutual exclusion comes from the
/// `!aInstant` guard inside the conjunction (probe P1.1/P1.6);
/// (3) the `&&` SHORT-CIRCUIT order — `!aInstant`, `preference`,
/// `flash_enabled`, `!animating` (leg calls observe only the FINAL
/// truth); (4) no return (the implicit undefined maps to unit).
/// Probe b231_probe.js P1.1-P1.8.
pub fn flash_sidebar_if_necessary(
    a_instant: bool,
    preference: bool,
    flash_enabled: bool,
    animating: bool,
    recalc_url_bar_height: impl FnOnce(),
    flash_sidebar: impl FnOnce(),
) {
    // JS: if (aInstant) {
    //       gZenVerticalTabsManager.recalculateURLBarHeight();
    //     }
    if a_instant {
        recalc_url_bar_height();
    }
    // JS: if (
    //       !aInstant &&
    //       this.preference &&
    //       lazy.COMPACT_MODE_FLASH_ENABLED &&
    //       !gZenGlanceManager._animating
    //     ) {
    if !a_instant && preference && flash_enabled && !animating {
        // JS: this.flashSidebar(); — Q0984 ported beside; the call
        // itself is host-conducted (its inputs are host values).
        flash_sidebar();
    }
}

/// Clean-room `flashSidebar(duration)`. Original
/// `src/zen/compact-mode/ZenCompactMode.mjs:634-639` (queue Q0984 —
/// size 6): the `document.getElementById("tabbrowser-tabpanels")`
/// read + the `matches("[zen-split-view='true']")` guard — BOTH DOM
/// FFI reads are HOST-conducted (the P5 recorded-seam precedent;
/// the literals `"tabbrowser-tabpanels"` and
/// `"[zen-split-view='true']"` are VERBATIM witnesses recorded here
/// and pinned by probe P2.5); the port receives the matches RESULT.
/// The `this.flashElement(this.sidebar, duration, this.sidebar.id)`
/// call rides the `flash_element` leg (Q0985 NOT_STARTED — timer/rAF
/// FFI cluster; the element and id arguments stay host-side). QUIRKS
/// (recorded, NOT fixed): (1) the DEFAULT ARGUMENT
/// `duration = lazy.COMPACT_MODE_FLASH_DURATION` (pref
/// `"zen.view.compact.toolbar-flash-popup.duration"`, default 800 —
/// :9-13) resolves at the port boundary (the port carries the
/// resolved value; the `u32` carrier assumes the setTimeout
/// milliseconds domain >= 0 — a JS negative duration clamps to 0 on
/// the host side); (2) the guard is the NEGATION of the matches
/// result — split-view ACTIVE silences the flash; (3) the duration
/// is CARRIED, never interpreted, by this port. Probe
/// b231_probe.js P2.1-P2.6.
pub fn flash_sidebar(split_view_matches: bool, duration: u32, flash_element: impl FnOnce(u32)) {
    // JS: let tabPanels = document.getElementById("tabbrowser-tabpanels");
    // JS: if (!tabPanels.matches("[zen-split-view='true']")) {
    // Both DOM reads are host-conducted; the port takes the result.
    if !split_view_matches {
        // JS: this.flashElement(this.sidebar, duration, this.sidebar.id);
        // Q0985 NOT_STARTED: host leg; element/id stay host-side.
        flash_element(duration);
    }
}
