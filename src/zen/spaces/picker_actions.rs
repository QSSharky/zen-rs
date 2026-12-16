// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Action-handler family of `ZenGradientGenerator.mjs` (B089 cluster
//! Q2497, Q2503, Q2510): the native-accent-cache invalidation closure
//! (`invalidate` :2314 — an arrow-const inside
//! `#initNativeAccentColorInvalidation()`; B087 `getBrowserBg`
//! precedent: a NAMED definition, not a lambda call-site), the dot-list
//! rebuild loop (`recalculateDots` :2396) and the panel-open handler
//! (`handlePanelOpen` :2501). All three delegate their platform touches
//! to caller seams (observer registration, DOM element creation,
//! timer). NAME COLLISION (gate-relevant): `invalidate` already exists
//! in `zen::sync::model` (`model.rs:412`) and `zen/mod.rs` glob-exports
//! both modules — NOT flat-re-exported (`theme_values::is_dark_mode`
//! B079 precedent): canonical path
//! `zen::spaces::picker_actions::invalidate`. JS semantics (cache →
//! null, call-count + order, verbatim `true`/`200`, the deferred timer
//! firing) pinned by local host-language probes (Node v24,
//! `/tmp/opencode/b089_probe.js`, NOT original-code runs).

use super::theme_structure::GradientColor;

/// The `setTimeout` delay of `handlePanelOpen`
/// (`ZenGradientGenerator.mjs:2505`) — verbatim `200`.
pub const K_PANEL_OPEN_DELAY_MS: f64 = 200.0;

/// `invalidate` (`ZenGradientGenerator.mjs:2314`, Q2497) — the arrow-const
/// `() => { this.#nativeAccentColorCache = null; }`. Probe pins: the
/// cache goes to `null` (Rust seam: `&mut Option<[f64; 3]>` ← the
/// `#nativeAccentColorCache = null` field (:194), consumed by
/// `getNativeAccentColor` (Q2499, not started) as an RGB triple or
/// null); the closure returns `undefined` (Rust: `()`); DOUBLE
/// invalidation is idempotent (no crash). SEAMS: the observer
/// registrations — `Services.obs.addObserver(invalidate,
/// "look-and-feel-changed")` (:2316), `Services.prefs.addObserver
/// ("zen.theme.accent-color", invalidate)` (:2317), the `unload`
/// listener (:2318+) — are the CALLER's; the port is the callback body.
pub fn invalidate(native_accent_color_cache: &mut Option<[f64; 3]>) {
    *native_accent_color_cache = None;
}

/// `recalculateDots` (`ZenGradientGenerator.mjs:2396`, Q2503):
/// `for (const color of colors) { this.createDot(color, true); }`.
/// Probe pins: call-count equals the color count, ORDER preserved, the
/// second argument VERBATIM `true` (fromWorkspace); the empty array →
/// zero calls (no crash). DIVERGENCE recorded: the JS `for..of` THROWS
/// `TypeError` on null/undefined (probe: not iterable) — the Rust slice
/// seam collapses those to the caller passing `&[]` (Rust cannot throw;
/// out of domain — the call sites pass arrays). SEAM: `create_dot` ←
/// `this.createDot` (the DOM method :2410+ — `document.createElement
/// ("div")` + classList; not ported here).
pub fn recalculate_dots(colors: &[GradientColor], create_dot: &dyn Fn(&GradientColor, bool)) {
    for color in colors {
        create_dot(color, true);
    }
}

/// `handlePanelOpen` (`ZenGradientGenerator.mjs:2501`, Q2510):
/// `this.initThemePicker(); setTimeout(() => {
/// this.updateCurrentWorkspace(); }, 200);`. Probe pins: `initThemePicker`
/// fires SYNCHRONOUSLY FIRST, then the timer registers with the VERBATIM
/// delay `200` (`K_PANEL_OPEN_DELAY_MS`); `updateCurrentWorkspace` does
/// NOT fire synchronously — only when the timer fires (the firing is the
/// caller's seam). SEAMS: `init_theme_picker` ← `this.initThemePicker`
/// (:645), `update_current_workspace` ← `this.updateCurrentWorkspace`,
/// `set_timeout` ← `window.setTimeout` (the delay passes through
/// verbatim; the port does not model the async clock).
pub fn handle_panel_open(
    init_theme_picker: &dyn Fn(),
    update_current_workspace: &dyn Fn(),
    set_timeout: &dyn Fn(f64, &dyn Fn()),
) {
    init_theme_picker();
    set_timeout(K_PANEL_OPEN_DELAY_MS, update_current_workspace);
}
