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

/// Clean-room `clamp(x, min, max)`. Original `src/zen/boosts/ZenSelectorComponent.sys.mjs:566-568` (Q0558,Q1245,Q1268,Q1374)
/// details: archive/FINDINGS_early_per_function.md.
#[must_use]
pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    js_min(js_max(x, min), max)
}

/// Clean-room port: The observed `SelectorComponent.STATES.SELECTING` value. Observation `src/zen/boosts/ZenSelectorComponent.sys.mjs:23-26` (Q0577,Q0643)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub const STATE_SELECTING: &str = "selecting";

/// Clean-room `cancelSelect()`. Original `src/zen/boosts/ZenSelectorComponent.sys.mjs:243-245` (Q0577,Q0643)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn cancel_select(set_state: impl FnOnce(&str)) {
    set_state(STATE_SELECTING);
}

/// Clean-room `updateHighlight()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:250-253` (Q0583): the
/// rebuild sequence — `removeHighlight()` FIRST, then
/// `showHighlight(this.getSelection())` (the JS argument evaluation:
/// `getSelection()` completes BEFORE the `showHighlight` call — probe
/// T2 pin). SEAMS (QUESTIONS #18): `remove_highlight` ← the Q0585
/// method (queued); `get_selection` ← the Q0599 method (queued —
/// returns the selected-element list); `show_highlight` ← the Q0584
/// method (queued — consumes the list). The selection carrier is the
/// GENERIC `<S>` — nothing fabricated (the members are NOT observed
/// here — pure pass-through, probe T8; the concrete element carrier
/// awaits the deferred DOM-infrastructure decision, Q2490/Q2491
/// family); the seam shape is the local `impl FnOnce` precedent
/// (`cancel_select` above). Probe pins (/tmp/opencode/b100_probe.js
/// T1–T8; Node v24 host-language reimplementation; NOT original-code
/// runs): T1 order remove→get→show + identity passthrough; T2 get
/// BEFORE show; T3 once-per-call; T4 the empty selection flows
/// UNFILTERED (the 100-cap lives in showHighlight, queued); T5 pure;
/// T6 the unit carrier flows; T7 1000 calls total; T8 members not
/// observed.
pub fn update_highlight<S>(
    remove_highlight: impl FnOnce(),
    get_selection: impl FnOnce() -> S,
    show_highlight: impl FnOnce(S),
) {
    // JS: this.removeHighlight();
    remove_highlight();
    // JS: this.showHighlight(this.getSelection()); — the argument
    // (getSelection()) evaluates BEFORE the showHighlight call.
    let selection = get_selection();
    show_highlight(selection);
}
