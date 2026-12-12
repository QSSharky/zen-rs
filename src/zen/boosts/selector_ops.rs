// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// JavaScript `Math.max` semantics (`ES Math.max` spec cascade).
///
/// Recorded divergence from Rust's `f64::max`: JS propagates NaN (any NaN
/// argument yields NaN) and resolves signed-zero pairs (+0 unless BOTH are
/// -0); Rust's `f64::max` ignores NaN and returns the non-NaN operand. The
/// cascade below follows the spec steps 1-9 (NaN → NaN; +0 short-circuits;
/// -0 returns the other operand; comparison; equal values return x).
fn js_max(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 && y == 0.0 {
        // Spec steps 3-6: +0 unless both are -0 (then -0).
        return if x.is_sign_negative() && y.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if x > y {
        x
    } else if y > x {
        y
    } else {
        x
    }
}

/// JavaScript `Math.min` semantics (`ES Math.min` spec cascade).
///
/// Same recorded divergences from Rust's `f64::min` as `js_max`; zero pair
/// resolves to -0 unless BOTH are +0 (spec steps 3-6: -0 short-circuits).
fn js_min(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 && y == 0.0 {
        return if x.is_sign_negative() || y.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    if x < y {
        x
    } else if y < x {
        y
    } else {
        x
    }
}

/// Clean-room `clamp(x, min, max)`.
///
/// Original `src/zen/boosts/ZenSelectorComponent.sys.mjs:566-568`:
/// `clamp(x, min, max) { return Math.min(Math.max(x, min), max); }` — doc
/// comment `:560-565`: "A value which always lies between min and max".
/// Parameters are JS `number`s (f64 in Rust). The ES `Math.min`/`Math.max`
/// spec cascades are replicated exactly in `js_max`/`js_min` (NaN
/// propagation and signed-zero pair rules — recorded divergences from Rust's
/// NaN-ignoring `f64::min`/`f64::max`, which is why they are not used
/// directly). Local probe (host-language behavior, NOT an original run):
/// Node v24 `Math.max`/`Math.min` over 17 signed-zero/NaN cases
/// (`max(-0,-5) = -0`, `max(-0,-0) = -0`, `min(+0,+0) = +0`,
/// `min(-0,+0) = -0`, NaN propagation, …) — all match the implemented
/// cascade. No bounds panics (pure f64 comparisons), no overflow (f64),
/// no DOM, no FFI.
///
/// Queue caveat (recorded, not dropped): canonical name `clamp` covers 4
/// original positions — Q0558 here (ZenSelectorComponent.sys.mjs:566, the
/// modeled body) and Q1245 `ZenLittleWindow.sys.mjs:27`, Q1268
/// `ZenLittleWindowChrome.mjs:597`, Q1374 `ZenMigrationUtils.sys.mjs:231`
/// (size=-1, distinct definitions); name-based matching marks all DONE —
/// the other 3 are rework candidates needing their own units.
#[must_use]
pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    js_min(js_max(x, min), max)
}

/// The observed `SelectorComponent.STATES.SELECTING` value.
///
/// Observation `src/zen/boosts/ZenSelectorComponent.sys.mjs:23-26`:
/// `static STATES = { SELECTING: "selecting", SELECTED: "selected" };` —
/// the STATES table is host state (a static class field, not a queue
/// position). Only the SELECTING value is pinned here: it is the sole
/// target of the two cancel units (`cancel_select` Q0577, `cancel_zap`
/// Q0643). The sibling `SELECTED: "selected"` (`:25`) is recorded as
/// observed but not modeled — no cancel path uses it; modeling it would be
/// an unused constant, so it stays a doc observation.
pub const STATE_SELECTING: &str = "selecting";

/// Clean-room `#cancelSelect()`.
///
/// Original `src/zen/boosts/ZenSelectorComponent.sys.mjs:243-245`:
/// `#cancelSelect() { this.setState(SelectorComponent.STATES.SELECTING); }`
/// — doc comment `:240-242`: "Cancels the current selection operation".
/// Observed contract: exactly one `setState` dispatch with the SELECTING
/// constant, no return value, no guard. `setState(newState, data = null)`
/// (`:142-162`) assigns `#currentState = newState` and runs the SELECTING
/// switch arm (`:155-160`: `#selectedElement = null`, `#showHoverDiv()`,
/// `#hideSelectorComponent()`, `removeHighlight()`) — that body is a
/// separate concern, injected here as `impl FnOnce(&str)` (closure-
/// injection precedent); nothing of it is fabricated. Observed binding:
/// `:94` (`this.cancelButton.addEventListener("click",
/// this.#cancelSelect.bind(this))`). The receiver is `this` (contrast
/// `cancel_zap` Q0643, which dispatches through the `#selectorComponent`
/// field). Queue note: canonical name `cancelSelect` covers 1 original
/// position (Q0577). No DOM, no actor, no FFI, no command execution, no
/// panic.
pub fn cancel_select(set_state: impl FnOnce(&str)) {
    set_state(STATE_SELECTING);
}
