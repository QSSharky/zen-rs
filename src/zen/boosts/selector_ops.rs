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

/// Clean-room port: The observed `SelectorComponent.STATES.SELECTED` value. Observation `src/zen/boosts/ZenSelectorComponent.sys.mjs:23-26` (Q0595; sibling of STATE_SELECTING — Q0577,Q0643). VERBATIM "selected".
pub const STATE_SELECTED: &str = "selected";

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

/// Clean-room `hideHoverDiv()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:346` (Q0588): the
/// hover-div HIDE — ONE effect: `this.hoverDiv.style.display =
/// "none"` — the VERBATIM literal (probe P1a/P1b). The hover-div
/// family pair with show_hover_div (Q0589 — the B128 family-pair
/// scheme; P2c: SAME target, DIFFERENT literal).
pub fn hide_hover_div(hover_div: u64, set_style_display: impl FnOnce(u64, String)) {
    // JS: this.hoverDiv.style.display = "none";
    set_style_display(hover_div, "none".to_string());
}

/// Clean-room `showHoverDiv()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:353` (Q0589): the
/// hover-div SHOW — ONE effect: `this.hoverDiv.style.display =
/// "initial"` — QUIRK: NOT "block"/"flex", the VERBATIM "initial"
/// (probe P2b). The family pair with hide_hover_div (Q0588).
pub fn show_hover_div(hover_div: u64, set_style_display: impl FnOnce(u64, String)) {
    // JS: this.hoverDiv.style.display = "initial";
    set_style_display(hover_div, "initial".to_string());
}

/// Clean-room `resetHoverDiv()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:360` (Q0590): the
/// bounds RESET — the chain getElementById("hover-div") → .style
/// → Object.assign with the FOUR ordered pairs top/left/width/
/// height, each the VERBATIM "0px" (the JS backtick template
/// literals — plain strings, no interpolation; probe P3c/P3d).
/// SEAMS (the B100 update_highlight precedent — queued methods
/// are seams): get_element_by_id ← the Q0578 getElementById
/// method (queued); get_style ← the .style property read;
/// assign_style ← Object.assign as ONE seam with ordered pairs
/// (NOT four individual setters — the merge semantics
/// preserved; probe P8e).
pub fn reset_hover_div(
    get_element_by_id: impl FnOnce(&str) -> u64,
    get_style: impl FnOnce(u64) -> u64,
    assign_style: impl FnOnce(u64, Vec<(&str, String)>),
) {
    // JS: Object.assign(this.getElementById("hover-div").style, {
    //       top: `0px`, left: `0px`, width: `0px`, height: `0px` });
    let element = get_element_by_id("hover-div");
    let style = get_style(element);
    assign_style(
        style,
        vec![
            ("top", "0px".to_string()),
            ("left", "0px".to_string()),
            ("width", "0px".to_string()),
            ("height", "0px".to_string()),
        ],
    );
}

/// Clean-room `hideSelectorComponent()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:372` (Q0591): the
/// selector-component HIDE — ONE effect:
/// `this.selectorComponent.style.visibility = "hidden"` — the
/// VERBATIM literal (probe P4a/P4b). The family pair with
/// show_selector_component (Q0592; P5d: SAME target, DIFFERENT
/// literal).
pub fn hide_selector_component(
    selector_component: u64,
    set_style_visibility: impl FnOnce(u64, String),
) {
    // JS: this.selectorComponent.style.visibility = "hidden";
    set_style_visibility(selector_component, "hidden".to_string());
}

/// Clean-room `showSelectorComponent()`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:379` (Q0592): the
/// selector-component SHOW — TWO effects in the FIXED order
/// (probe P5a/P5c): the visibility "visible" write FIRST, then
/// the private setSelectorComponentPosition call — the Q0593
/// method (queued, size 45) — the host-wiring seam (the B100
/// update_highlight precedent: queued methods are seams; probe
/// P8c). The family pair with hide_selector_component (Q0591).
pub fn show_selector_component(
    selector_component: u64,
    set_style_visibility: impl FnOnce(u64, String),
    set_selector_component_position: impl FnOnce(),
) {
    // JS: this.selectorComponent.style.visibility = "visible";
    set_style_visibility(selector_component, "visible".to_string());
    // JS: this.setSelectorComponentPosition(); — the private
    // position method (Q0593 — queued; host-wiring seam).
    set_selector_component_position();
}

// --- Q0578: getElementById (ZenSelectorComponent.sys.mjs:176) ---

/// Clean-room port: the selector content-root element lookup
/// (`getElementById`, `src/zen/boosts/ZenSelectorComponent.sys.mjs:176-178`,
/// Q0578). The `this.content.root` chain is host state — the root
/// hop travels as the injected seam; the `id` forwards VERBATIM
/// (probe E1); the answer returns VERBATIM including `None` (the
/// port NEVER fabricates an element — probe E3) and falsy-but-
/// present `Some(0)` (there is NO `??` here, the pin stays
/// differential — probe E2). FAMILY NOTE: `ZenZapDissolve.sys.mjs:538`
/// carries the IDENTICAL shape (Q0641 — the same body in the sibling
/// module; both ports keep the canonical name in their OWN modules —
/// the pair never cross-wires under interleaving, probe E5).
/// Probe b169_probe.js E1–E5, P-E.
#[must_use]
pub fn get_element_by_id(
    id: &str,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
) -> Option<u64> {
    // JS: return this.content.root.getElementById(id);
    root_get_element_by_id(id)
}

/// Clean-room port: the page-change highlight refresher
/// (`#handlePageChange()` — the leading-`#` private convention DROPPED,
/// B171 — `src/zen/boosts/ZenSelectorComponent.sys.mjs:482`, Q0595 — size 8):
/// `if (this.#currentState !== SelectorComponent.STATES.SELECTED) { return; }
/// this.updateHighlight(); this.#setSelectorComponentPosition();` — the GUARD
/// is a strict `!==` against the VERBATIM "selected" (the STATE_SELECTED
/// constant mirrors STATE_SELECTING; probe H1/H2: selected → BOTH legs in
/// order, any other state → SILENT; H6 case-sensitive); the TWO trailing legs
/// run in order (updateHighlight ← the Q0583 DONE port wired host-side;
/// setSelectorComponentPosition ← the Q0593 queued method = a SEAM, the B100
/// update_highlight precedent); the state carrier is the injected `&str`
/// (the cancel_select raw-state shape — no carrier struct).
pub fn handle_page_change(
    current_state: &str,
    update_highlight: impl FnOnce(),
    set_selector_component_position: impl FnOnce(),
) {
    // JS: if (this.#currentState !== SelectorComponent.STATES.SELECTED) { return; }
    // — the guard is strict !==; probe H6 case-sensitive.
    if current_state != STATE_SELECTED {
        return;
    }
    // JS: this.updateHighlight(); — FIRST trailing leg (Q0583 DONE — host wires).
    update_highlight();
    // JS: this.#setSelectorComponentPosition(); — SECOND trailing leg (Q0593 seam).
    set_selector_component_position();
}
