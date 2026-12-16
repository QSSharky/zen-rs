// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `updateTabsToolbar` (queue Q0798, original
//! `src/zen/common/modules/ZenUIManager.mjs:380-403`). That DONE
//! row's Rust host is a println! mock in `src/zen/spaces/mocks.rs:23`
//! («Mocking external dependencies for now») — the mock is LEFT
//! UNTOUCHED (P4 common decision 2026-12-16, spaces/welcome/tabs/
//! folders precedent, 24 JS lines = the same scale).
//!
//! Pure data in/out: the XPCOM `getBoundsWithoutFlushing(gURLBar)`
//! height, the two window dimensions, the `fromResizeEvent` argument
//! (JS default `false`) and the current `_preventToolbarRebuild`
//! state value become inputs; the two `setProperty` calls, the
//! `removeAttribute("zen-has-hover")`, `recalculateURLBarHeight`
//! (queue Q0847 NOT_STARTED — recorded seam), the `setTimeout(…, 0)`
//! around `gZenWorkspaces.updateTabsContainers()` (queue Q2756
//! NOT_STARTED — recorded seam; a 0 ms timer always fires and the
//! function holds no cancel path, so the scheduled flag implies the
//! call) and the UNCONDITIONAL trailing state reset become recorded
//! outcomes.
//!
//! Numeric fidelity: the two template literals print via JS
//! Number→String — `js_px` models NaN ("NaNpx"), the infinities
//! ("Infinitypx"/"-Infinitypx") and -0 ("0px"; Rust Display would
//! print "inf"/"-0"). `Math.max`/`Math.min` NaN poisoning is modeled
//! (Rust `f64::max`/`min` ignore NaN); the zero-pair spec rule of
//! `Math.min` is unreachable at the single call site (the constant
//! 750 is never zero) and is not modeled.

pub const FLOATING_URLBAR_MIN_HEIGHT: f64 = 333.0;
pub const FLOATING_URLBAR_MAX_WIDTH: f64 = 750.0;

/// Modeled inputs of one `updateTabsToolbar(fromResizeEvent)` call.
#[derive(Clone, Debug, PartialEq)]
pub struct TabsToolbarInput {
    /// `window.windowUtils.getBoundsWithoutFlushing(gURLBar).height`
    /// (the XPCOM seam — the height value is an input)
    pub bounds_height: f64,
    /// `window.innerHeight`
    pub inner_height: f64,
    /// `window.innerWidth`
    pub inner_width: f64,
    /// the `fromResizeEvent` argument (the JS default `false` is the
    /// caller's choice, resolved before the call)
    pub from_resize_event: bool,
    /// the current `this._preventToolbarRebuild` state value (the
    /// port is pure; the trailing reset is recorded, not applied)
    pub prevent_toolbar_rebuild: bool,
}

/// Modeled outcome of one `updateTabsToolbar` call.
/// (No `Eq`: `urlbar_height` is an f64.)
#[derive(Clone, Debug, PartialEq)]
pub struct TabsToolbarUpdate {
    /// `Math.max(FLOATING_URLBAR_MIN_HEIGHT, bounds height)` — the
    /// clamped urlbar height (NaN in → NaN out, JS poisoning)
    pub urlbar_height: f64,
    /// the `--zen-urlbar-top` value: `${innerHeight / 2 - urlbarHeight / 2}px`
    pub top_value: String,
    /// the `--zen-urlbar-width` value: `${Math.min(innerWidth / 1.5, 750)}px`
    pub width_value: String,
    /// `actualWindowButtons.removeAttribute("zen-has-hover")` recorded
    pub hover_attribute_removed: bool,
    /// `recalculateURLBarHeight()` recorded (Q0847 NOT_STARTED seam)
    pub recalculate_url_bar_height_called: bool,
    /// the guard passed → `setTimeout(callback, 0)` recorded
    pub update_tabs_containers_scheduled: bool,
    /// the 0 ms callback ran → `updateTabsContainers()` recorded
    /// (Q2756 NOT_STARTED seam; equals the scheduled flag — the timer
    /// always fires and nothing cancels it inside the function)
    pub update_tabs_containers_called: bool,
    /// the unconditional trailing `this._preventToolbarRebuild = false`
    /// ran (the new state value is always false; the flag pins that
    /// the assignment executes in EVERY guard combination)
    pub prevent_toolbar_rebuild_reset: bool,
}

/// JS `Math.max`: NaN poisons the result (Rust `f64::max` returns the
/// non-NaN operand instead — the divergence is modeled away).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// JS `Math.min`: NaN poisons the result (same divergence class).
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// JS `${value}px` for a template literal: Number→String semantics —
/// NaN prints "NaN", the infinities "±Infinity" (Rust Display would
/// print "inf"), and -0 prints "0" (Rust would print "-0"). Finite
/// values print via Rust Display, which is the same shortest
/// round-trip decimal JS uses.
fn js_px(value: f64) -> String {
    if value.is_nan() {
        return "NaNpx".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinitypx".to_string()
        } else {
            "Infinitypx".to_string()
        };
    }
    if value == 0.0 {
        return "0px".to_string();
    }
    format!("{}px", value)
}

/// Clean-room `updateTabsToolbar(fromResizeEvent = false)`. Original
/// `ZenUIManager.mjs:380-403`: the height clamp via `Math.max(333,
/// …)`, the two CSS custom properties (top = vertical centering half
/// minus half the height; width = two-thirds of the window clamped to
/// 750), the hover-attribute removal, the height recalculation, the
/// double-flag-guarded `setTimeout(…, 0)` containers update, and the
/// unconditional `_preventToolbarRebuild = false`. details:
/// FUNCTIONS.md (update_tabs_toolbar).
#[must_use]
pub fn update_tabs_toolbar(input: &TabsToolbarInput) -> TabsToolbarUpdate {
    // const urlbarHeight = Math.max(FLOATING_URLBAR_MIN_HEIGHT,
    //   window.windowUtils.getBoundsWithoutFlushing(gURLBar).height);
    let urlbar_height = js_max(FLOATING_URLBAR_MIN_HEIGHT, input.bounds_height);

    // gURLBar.style.setProperty("--zen-urlbar-top",
    //   `${window.innerHeight / 2 - urlbarHeight / 2}px`);
    let top_value = js_px(input.inner_height / 2.0 - urlbar_height / 2.0);

    // gURLBar.style.setProperty("--zen-urlbar-width",
    //   `${Math.min(window.innerWidth / 1.5, FLOATING_URLBAR_MAX_WIDTH)}px`);
    let width_value = js_px(js_min(input.inner_width / 1.5, FLOATING_URLBAR_MAX_WIDTH));

    // gZenVerticalTabsManager.actualWindowButtons.removeAttribute("zen-has-hover");
    // gZenVerticalTabsManager.recalculateURLBarHeight();  (Q0847 seam)
    // — both unguarded, before the timer guard.

    // if (!this._preventToolbarRebuild && !fromResizeEvent) {
    //   setTimeout(() => { gZenWorkspaces.updateTabsContainers(); }, 0);
    // }  (Q2756 seam; 0 ms always fires, no cancel path)
    let scheduled = !input.prevent_toolbar_rebuild && !input.from_resize_event;

    // this._preventToolbarRebuild = false;  (unconditional, after the guard)
    TabsToolbarUpdate {
        urlbar_height,
        top_value,
        width_value,
        hover_attribute_removed: true,
        recalculate_url_bar_height_called: true,
        update_tabs_containers_scheduled: scheduled,
        update_tabs_containers_called: scheduled,
        prevent_toolbar_rebuild_reset: true,
    }
}
