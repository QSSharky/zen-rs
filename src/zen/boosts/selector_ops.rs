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

// --- B257: the lifecycle quartet starts here (Q0574+Q0585 → this file;
// --- Q0432+Q0435 → share_dialog.rs — the user-confirmed composition).

/// Clean-room port: the initializer (`initialize()` —
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:73`, Q0574 — size 12,
/// ASYNC with NO await: the port orchestrates the legs SYNCHRONOUSLY —
/// the on_update_picker_button_visual / B256 precedent): `if (this
/// .#initialized) { return; } this.#content = this.document
/// .insertAnonymousContent(); this.#content.root.appendChild(this
/// .fragment); this.#initializeElements(); this.setState(Selector
/// Component.STATES.SELECTING); this.#initialized = true;` — the GUARD
/// is the #initialized flag (the early-return witness — SILENT, no legs,
/// probe I1/I7); the insert leg writes the #content field — the
/// WRITTEN-STATE return carries the handle (the B251 convention, probe
/// I5); the `.root.appendChild(fragment)` resolution is HOST-SIDE (the
/// handle-seam convention — the B256 iframe-chain precedent, probe
/// I2/I4); the fragment getter (Q0580 — the parser-heavy queued head)
/// rides as the handle PARAMETER (the host resolves it); #
/// initializeElements (Q0575 — the leading-`#` private convention
/// DROPPED, B171) rides as the seam; the setState literal is the
/// STATE_SELECTING constant ("selecting" VERBATIM — the cancel_select
/// family, probe I3); the flag write rides as the LAST leg (probe I6).
#[allow(clippy::too_many_arguments)]
pub fn initialize(
    initialized: bool,
    doc: u64,
    fragment: u64,
    insert_anonymous_content: impl FnOnce(u64) -> u64,
    append_child: impl FnOnce(u64, u64),
    initialize_elements: impl FnOnce(),
    set_state: impl FnOnce(&str),
    mark_initialized: impl FnOnce(),
) -> Option<u64> {
    // JS: if (this.#initialized) { return; } — the GUARD (probe I1/I7).
    if initialized {
        return None;
    }
    // JS: this.#content = this.document.insertAnonymousContent(); — the
    // insert leg; the content handle flows to the append leg (probe I4).
    let content = insert_anonymous_content(doc);
    // JS: this.#content.root.appendChild(this.fragment); — the .root
    // resolution HOST-SIDE (the handle-seam convention).
    append_child(content, fragment);
    // JS: this.#initializeElements(); — the Q0575 seam (B171 # dropped).
    initialize_elements();
    // JS: this.setState(SelectorComponent.STATES.SELECTING); — the
    // VERBATIM constant (probe I3).
    set_state(STATE_SELECTING);
    // JS: this.#initialized = true; — the flag write LAST (probe I6).
    mark_initialized();
    // The written-state return (the B251 convention): the content handle
    // for the host's #content field (probe I5).
    Some(content)
}

/// Clean-room port: the highlight clearer (`removeHighlight()` —
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:296`, Q0585 — size 8,
/// SYNC): `const highlightContainerDiv = this.getElementById("highlight
/// -container"); highlightContainerDiv.style.display = "none";
/// highlightContainerDiv.innerHTML = ""; this.getElementById("highlight
/// -shadow").style.display = "none";` — the FIVE legs in source order
/// (probe H1): query-container → display-none → innerHTML-clear →
/// query-shadow → display-none; the TWO ids VERBATIM PORT-SIDE (probe
/// H2/H3); the display "none" literal VERBATIM ×2 (probe H4 — the
/// hide_hover_div sibling); the innerHTML clear = the EMPTY STRING
/// (probe H5 — the String::new() model); the query seam carries the
/// WIRED Q0578 DONE method call (getElementById — `:176`; the module
/// fn of the SAME name is its port — the parameter shadow is scoped to
/// this fn body); the null result THROWS in JS (the host precondition —
/// the handle-seam convention). The update_highlight sibling (Q0583
/// DONE) names this method as its first seam — the host now wires it
/// (the B100 update_highlight precedent completed).
pub fn remove_highlight(
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_style_display: impl FnMut(u64, String),
    set_inner_html: impl FnOnce(u64, String),
) {
    // JS: const highlightContainerDiv = this.getElementById
    //     ("highlight-container"); — the FIRST query, id VERBATIM
    // (probe H2).
    let container = get_element_by_id("highlight-container");
    // JS: highlightContainerDiv.style.display = "none"; — the hide
    // (the hide_hover_div sibling literal).
    set_style_display(container, "none".to_string());
    // JS: highlightContainerDiv.innerHTML = ""; — the children clear
    // (the empty-string model).
    set_inner_html(container, String::new());
    // JS: this.getElementById("highlight-shadow").style.display = "none";
    // — the SECOND query + the hide (probe H3/H4).
    let shadow = get_element_by_id("highlight-shadow");
    set_style_display(shadow, "none".to_string());
}

// --- B266: the ZenSelectorComponent selection pair (Q0599/Q0586)
// --- (user-confirmed «Selector-пара ×3» — the third attempt; the
// --- head pressure #15/#21 now leads the non-skip queue).

/// Clean-room port: the selection getter (`getSelection()` —
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:577`, Q0599 — size
/// 12, SYNC): `const selector = this.getSelectionPath(this.document,
/// this.#relatedValueIndex, this.#selectedElement); if (!selector) {
/// return []; } return this.document.querySelectorAll(selector);` —
/// the THREE field reads (document/relatedValueIndex/selectedElement)
/// are HOST-CAPTURED inside the seams (the init_color_picker B256
/// precedent — the port pins the guard STRUCTURE, not the field
/// wiring). The FALSY GUARD is the JS `!selector` on the string:
/// None (null/undefined) AND the EMPTY STRING both yield the EMPTY
/// list — the query_selector_all leg does NOT fire (probe G2/G3 —
/// the witness); «0» is TRUTHY in JS (a non-empty string — probe
/// G4: the guard passes). The surviving selector flows to
/// query_selector_all VERBATIM (probe G5 — the passthrough). The
/// leg order: getPath BEFORE query (probe G6). Probe b266_probe.js
/// G1–G7.
pub fn get_selection(
    get_selection_path: impl FnOnce() -> Option<String>,
    query_selector_all: impl FnOnce(&str) -> Vec<u64>,
) -> Vec<u64> {
    // JS: const selector = this.getSelectionPath(this.document,
    //     this.#relatedValueIndex, this.#selectedElement); — the
    // fields ride host-captured inside the seam (B256 precedent).
    let selector = get_selection_path();
    // JS: if (!selector) { return []; } — the falsy guard on the
    // string: None (null/undefined) OR "" (probe G2/G3); the JS
    // `return [];` maps to the empty Vec.
    let selector = match selector {
        Some(s) if !s.is_empty() => s,
        _ => return Vec::new(),
    };
    // JS: return this.document.querySelectorAll(selector); — the
    // VERBATIM passthrough (probe G5); the NodeList → Vec<u64>
    // handle mapping is host-side.
    query_selector_all(&selector)
}

/// Clean-room port: the path-text-field updater (`#updatePathTextField()`
/// — the leading-`#` private convention DROPPED, B171 —
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:309`, Q0586 — size
/// 16, SYNC): `const maxPathLength = 64; const selection =
/// this.getSelection(); const selectionPath = this.getSelectionPath(
/// this.document, this.#relatedValueIndex, this.#selectedElement);
/// if (!selectionPath) { return; } const pathText = `<b>[${
/// selection.length}]</b> ${selectionPath.substring(0,
/// Math.min(maxPathLength, selectionPath.length))}`;
/// this.getElementById("selector-element-preview-text").setHTML(
/// pathText);` — the getSelection leg (Q0599 DONE port, SAME module)
/// rides as the FnOnce SEAM (the B255 convention — the host wires
/// the port into the seam); the getSelectionPath leg is the DIRECT
/// :312 call — the DOUBLE-CALL QUIRK: the host shares ONE
/// getSelectionPath closure across BOTH ports (the :578 internal +
/// the :312 direct — the harness witness counts the TWO total
/// calls). The maxPathLength 64 is a PORT-SIDE constant; the
/// substring(0, Math.min(64, len)) mirrors chars().take (the
/// ASCII/BMP domain — the UTF-16-vs-code-point divergence for
/// non-BMP is DOCUMENTED, NOT fixed — the B251 trim precedent); the
/// template `<b>[${len}]</b> ${prefix}` is format! (the literal
/// shape VERBATIM — probe U4); the FALSY GUARD on the path: None OR
/// "" → the EARLY RETURN (the setHTML leg does NOT fire — probe
/// U3 — the witness); the id literal
/// «selector-element-preview-text» VERBATIM PORT-SIDE. The
/// getElementById implicit-null-dereference (the JS chains
/// `.setHTML` with NO null check) is host-side (the seam yields the
/// handle — the host guarantees presence). Probe b266_probe.js
/// U1–U7.
pub fn update_path_text_field(
    get_selection: impl FnOnce() -> Vec<u64>,
    get_selection_path: impl FnOnce() -> Option<String>,
    get_element_by_id: impl FnOnce(&str) -> u64,
    set_html: impl FnOnce(u64, String),
) {
    // JS: const selection = this.getSelection(); — the Q0599 DONE
    // port host-wired (the B255 seam convention; the leg order:
    // getSelection BEFORE getSelectionPath — probe U5).
    let selection = get_selection();
    // JS: const selectionPath = this.getSelectionPath(this.document,
    //     this.#relatedValueIndex, this.#selectedElement); — the
    // DIRECT :312 leg (the host shares the closure with the Q0599
    // wiring — the double-call quirk witness, probe U6).
    let selection_path = get_selection_path();
    // JS: if (!selectionPath) { return; } — the falsy guard on the
    // string: None OR "" (probe U3 — the early return; the setHTML
    // leg never fires).
    let selection_path = match selection_path {
        Some(s) if !s.is_empty() => s,
        _ => return,
    };
    // JS: const pathText = `<b>[${selection.length}]</b>
    //     ${selectionPath.substring(0, Math.min(maxPathLength,
    //         selectionPath.length))}`; — the 64 constant + the
    // Math.min structure mirrored (take(64) is equivalent for any
    // length; the ASCII/BMP domain documented in the port doc).
    let max_path_length = 64usize;
    let path_char_count = selection_path.chars().count();
    let limit = max_path_length.min(path_char_count);
    let prefix: String = selection_path.chars().take(limit).collect();
    let path_text = format!("<b>[{}]</b> {}", selection.len(), prefix);
    // JS: this.getElementById("selector-element-preview-text")
    //     .setHTML(pathText); — the id literal VERBATIM; the
    // implicit-null-dereference is host-side (the doc note).
    let preview = get_element_by_id("selector-element-preview-text");
    set_html(preview, path_text);
}

// --- B267: the ZenSelectorComponent dispatcher trio (Q0581/Q0576/
// --- Q0597) — the three-leg call chain: handleClick → handleSelect
// --- (immediate branch) OR setState (non-immediate); handleSelect →
// --- setState (inside the rAF body). Head order #23/#26/#32.

/// Clean-room port: the selection handler (`#handleSelect()` — the
/// leading-`#` private convention DROPPED, B171 —
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:221`, Q0581 — size
/// 18, SYNC scheduling): `const cssPath = this.getSelectionPath(
/// this.document, this.#relatedValueIndex, this.#selectedElement);
/// this.removeHighlight(); this.#resetHoverDiv();
/// this.window.requestAnimationFrame(() => { this.setState(
/// SelectorComponent.STATES.SELECTING); if (cssPath) { this
/// .#onSelect(cssPath); } });` — the getSelectionPath leg (:222
/// direct call) is a seam with the fields HOST-CAPTURED (the
/// init_color_picker B256 precedent — the port pins the structure,
/// not the field wiring); removeHighlight (:228) and resetHoverDiv
/// (:229) are SAME-module DONE ports carried as FnOnce SEAMS (the
/// B255 convention — the host wires the ports); the rAF seam
/// mirrors `window.requestAnimationFrame` (the update_ops.rs:139
/// `Box<dyn FnOnce() + 'static>` precedent — the body DEFERRED).
/// INSIDE the rAF body: setState(STATES.SELECTING) is UNCONDITIONAL
/// (probe L6 — fires even with a falsy cssPath; the set_state seam
/// carries the Q0576 port shape `(&str, Option<u64>)` — the JS
/// one-arg call = data null default → None) and the cssPath FALSY
/// guard (None OR "" skip; «0» is TRUTHY) gates ONLY the onSelect
/// leg (#onSelect = the callback FIELD assigned in the constructor
/// — an NS seam). The TWO seams captured INSIDE the rAF body carry
/// an explicit `'static` bound (the update_ops.rs:139 precedent — a
/// Box'd `dyn FnOnce() + 'static` cannot capture non-`'static`
/// captures). The source comment pins the intent: «The
/// highlight should be gone before the onSelect is called» — the
/// removeHighlight/resetHoverDiv legs run BEFORE the rAF is
/// scheduled (probe L4 — schedule AFTER the legs). Probe
/// b267_probe.js L1–L7.
pub fn handle_select(
    get_selection_path: impl FnOnce() -> Option<String>,
    remove_highlight: impl FnOnce(),
    reset_hover_div: impl FnOnce(),
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    set_state: impl FnOnce(&str, Option<u64>) + 'static,
    on_select: impl FnOnce(&str) + 'static,
) {
    // JS: const cssPath = this.getSelectionPath(this.document,
    //     this.#relatedValueIndex, this.#selectedElement); — the
    // fields ride host-captured inside the seam (B256 precedent).
    let css_path = get_selection_path();
    // JS: this.removeHighlight(); — the Q0585 DONE port host-wired
    // (the B255 seam convention; the leg BEFORE the rAF schedule).
    remove_highlight();
    // JS: this.#resetHoverDiv(); — the DONE port host-wired.
    reset_hover_div();
    // JS: this.window.requestAnimationFrame(() => { ... }); — the
    // body DEFERRED (the host schedules it; the harness runs it
    // synchronously for the order witness — probe L4).
    request_animation_frame(Box::new(move || {
        // JS: this.setState(SelectorComponent.STATES.SELECTING); —
        // UNCONDITIONAL (probe L6); the seam carries the Q0576
        // port shape (data = null default → None).
        set_state(STATE_SELECTING, None);
        // JS: if (cssPath) { this.#onSelect(cssPath); } — the FALSY
        // guard on the string: None OR "" skip the leg (probe
        // L2/L3 — the witness); «0» is TRUTHY; the VERBATIM
        // passthrough.
        if let Some(path) = css_path.as_deref().filter(|s| !s.is_empty()) {
            on_select(path);
        }
    }));
}

/// Clean-room port: the state dispatcher (`setState(newState, data =
/// null)` — `src/zen/boosts/ZenSelectorComponent.sys.mjs:142`,
/// Q0576 — size 21, SYNC): `this.#currentState = newState; switch
/// (newState) { case SelectorComponent.STATES.SELECTED:
/// this.#selectedElement = data; this.#relatedValueIndex = 0; //
/// Reset index  this.#hideHoverDiv(); this.#showSelectorComponent();
/// this.updateHighlight(); this.#updatePathTextField(); break; case
/// SelectorComponent.STATES.SELECTING: this.#selectedElement = null;
/// this.#showHoverDiv(); this.#hideSelectorComponent();
/// this.removeHighlight(); break; }` — the #currentState write is
/// UNCONDITIONAL and FIRST (probe S5 — the cancel_select
/// set_state-seam precedent; the param RENAMED set_current_state —
/// the port name occupies `set_state`). The switch has NO default
/// — a third state fires ONLY the #currentState write (probe S3 —
/// the if/else chain WITHOUT else = fall-through, the B264
/// update_case_button_visuals precedent). The SELECTED branch: data
/// → #selectedElement (the JS `data = null` default → None — probe
/// S4) + the index reset 0 + the FOUR legs in order (probe S1/S6 —
/// all SAME-module DONE ports carried as FnOnce SEAMS — the B255
/// convention). The SELECTING branch: #selectedElement = null — the
/// data argument is IGNORED in this branch (probe S2 — the quirk:
/// data is read ONLY by the SELECTED case) + the THREE legs in
/// order. Probe b267_probe.js S1–S7.
#[allow(clippy::too_many_arguments)]
pub fn set_state(
    new_state: &str,
    data: Option<u64>,
    set_current_state: impl FnOnce(&str),
    set_selected_element: impl FnOnce(Option<u64>),
    set_related_value_index: impl FnOnce(u64),
    hide_hover_div: impl FnOnce(),
    show_selector_component: impl FnOnce(),
    update_highlight: impl FnOnce(),
    update_path_text_field: impl FnOnce(),
    show_hover_div: impl FnOnce(),
    hide_selector_component: impl FnOnce(),
    remove_highlight: impl FnOnce(),
) {
    // JS: this.#currentState = newState; — UNCONDITIONAL + FIRST
    // (probe S5).
    set_current_state(new_state);
    // JS: switch (newState) { case SELECTED: ... break; case
    //     SELECTING: ... break; } — the string equality against the
    // VERBATIM constants (the STATE_SELECTED / STATE_SELECTING
    // mirror pair); NO default branch (probe S3).
    if new_state == STATE_SELECTED {
        // JS: this.#selectedElement = data; — the data argument
        // (the JS `= null` default → None — probe S4).
        set_selected_element(data);
        // JS: this.#relatedValueIndex = 0; // Reset index
        set_related_value_index(0);
        // JS: the FOUR legs in order (probe S6) — all SAME-module
        // DONE ports, host-wired seams (B255).
        hide_hover_div();
        show_selector_component();
        update_highlight();
        update_path_text_field();
    } else if new_state == STATE_SELECTING {
        // JS: this.#selectedElement = null; — the data argument is
        // IGNORED in this branch (probe S2 — the quirk).
        set_selected_element(None);
        // JS: the THREE legs in order (probe S6).
        show_hover_div();
        hide_selector_component();
        remove_highlight();
    }
}

/// Clean-room port: the click router (`#handleClick(event,
/// isZenContent)` — the leading-`#` private convention DROPPED,
/// B171 — `src/zen/boosts/ZenSelectorComponent.sys.mjs:534`,
/// Q0597 — size 25, SYNC): the TWO guard blocks + the immediate
/// branch + the setState fallback. GUARD 1 (the anonymous-content
/// safeguard): `event.target === this.document.documentElement ||
/// event.target === this.document.body ||
/// !this.document.documentElement.contains(event.target)` — the ||
/// SHORT-CIRCUIT: the identity match returns BEFORE the contains
/// seam fires (probe H1 — the witness); the handles (target /
/// documentElement / body) are HOST-EXTRACTED PARAMS (the property
/// reads ride host-side — the guard STRUCTURE is pinned; the
/// contains receiver is the document_element param). GUARD 2:
/// `this.#currentState !== SelectorComponent.STATES.SELECTING ||
/// isZenContent` — the state carrier is the injected `&str` (the
/// handle_page_change raw-state shape — no carrier struct). The
/// IMMEDIATE branch: #selectedElement = event.target +
/// #relatedValueIndex = 0 + #handleSelect() (the Q0581 DONE port —
/// a seam) + RETURN (the setState leg does NOT fire — probe H6).
/// The fallback: `this.setState(SelectorComponent.STATES.SELECTED,
/// event.target)` — the set_state seam carries the Q0576 port shape
/// (probe H7). Probe b267_probe.js H1–H7.
#[allow(clippy::too_many_arguments)]
pub fn handle_click(
    target: u64,
    document_element: u64,
    body: u64,
    current_state: &str,
    is_zen_content: bool,
    immediate: bool,
    contains: impl FnOnce(u64, u64) -> bool,
    set_selected_element: impl FnOnce(Option<u64>),
    set_related_value_index: impl FnOnce(u64),
    handle_select: impl FnOnce(),
    set_state: impl FnOnce(&str, Option<u64>),
) {
    // JS guard 1 (the || short-circuit — probe H1: the identity
    // match skips the contains leg entirely):
    //   if (event.target === this.document.documentElement ||
    //       event.target === this.document.body ||
    //       !this.document.documentElement.contains(event.target))
    //   { return; }
    if target == document_element || target == body || !contains(document_element, target) {
        return;
    }
    // JS guard 2:
    //   if (this.#currentState !== SelectorComponent.STATES
    //       .SELECTING || isZenContent) { return; }
    if current_state != STATE_SELECTING || is_zen_content {
        return;
    }
    // JS: if (this.#immediate) { ...; return; }
    if immediate {
        // JS: this.#selectedElement = event.target;
        set_selected_element(Some(target));
        // JS: this.#relatedValueIndex = 0;
        set_related_value_index(0);
        // JS: this.#handleSelect(); — the Q0581 DONE port
        // host-wired (the B255 seam convention).
        handle_select();
        return;
    }
    // JS: this.setState(SelectorComponent.STATES.SELECTED,
    //     event.target); — the Q0576 DONE port host-wired (the
    // seam carries the port shape; data = the target handle).
    set_state(STATE_SELECTED, Some(target));
}

// --- B269: the ZenSelectorComponent geometry pair (Q0596/Q0584) —
// --- the AUTONOMOUS strongest-link pick (no question round): the
// --- SAME padding-5 four-key geometry idiom, the CONTRASTING assign
// --- key order (top-first here vs left-first there), the mirror
// --- display semantics; both SYNC; both sibling-adjacent to the
// --- B266/B267 DONE cluster (the Q0587–Q0590 + Q0597 ports).

/// Clean-room `#handleMouseMove(event, isZenContent)`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:497` (Q0596 — size
/// 30, SYNC): the hover-tracking handler — guard 1 (the
/// `#lastOverElement` identity match, the field PRE-READ host-side),
/// the zen/non-zen branch (the Q0589/Q0588 DONE show/hide ports
/// host-wired as BARE seams — the B255/B267 convention), guard 2
/// (state + the falsy target = the null handle 0), the geometry
/// write (the padding-5 four-key assign — the Q0590 reset_hover_div
/// chain precedent). The GEOMETRY pair with show_highlight (Q0584,
/// below): the SAME −5/−5/+10/+10 arithmetic, the CONTRASTING key
/// order (TOP first here vs LEFT first there — probe M7/S4). SEAMS:
/// set_last_over_element ← the `#lastOverElement` field write (the
/// initial null = handle 0 — probe M1/M6); show/hide_hover_div ← the
/// Q0589/Q0588 DONE ports; get_element_by_id/get_style/assign_style
/// ← the Q0578 + B266 chain; get_bounding_rect ← the DOMRect
/// (left, top, width, height) tuple (the field order VERBATIM).
/// Probe pins (/tmp/opencode/b269_probe.js M1–M9; Node v24
/// host-language reimplementation; NOT original-code runs): M1
/// identity → SILENT; M2 the write→show→geometry order; M3 the
/// non-SELECTING write-only (guard 2 returns); M4 the zen leg writes
/// NOTHING (the stale field) yet the geometry STILL runs; M5 zen
/// non-SELECTING → hide-only; M6 the null target SHOWS before the
/// guard-2 return; M7 the top-first keys + the arithmetic; M8 the
/// identity check PRECEDES the zen branch; M9 the fractional format.
#[allow(clippy::too_many_arguments)]
pub fn handle_mouse_move(
    event_target: u64,
    is_zen_content: bool,
    last_over_element: u64,
    current_state: &str,
    set_last_over_element: impl FnOnce(u64),
    show_hover_div: impl FnOnce(),
    hide_hover_div: impl FnOnce(),
    get_element_by_id: impl FnOnce(&str) -> u64,
    get_style: impl FnOnce(u64) -> u64,
    assign_style: impl FnOnce(u64, Vec<(&str, String)>),
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
) {
    // JS guard 1 (the identity check PRECEDES the zen branch — probe
    // M8): if (this.#lastOverElement === event.target) { return; } —
    // handle equality; the null-model 0 === 0 matches JS null===null
    // (the initial #lastOverElement = null — :19).
    if last_over_element == event_target {
        return;
    }
    // JS branch: if (!isZenContent) { this.#lastOverElement =
    //     event.target; if (this.#currentState === SELECTING) {
    //     this.#showHoverDiv(); } } else { this.#hideHoverDiv(); } —
    // QUIRK (probe M4): the zen leg does NOT write lastOverElement
    // (the field goes STALE across zen moves).
    if !is_zen_content {
        set_last_over_element(event_target);
        if current_state == STATE_SELECTING {
            show_hover_div();
        }
    } else {
        hide_hover_div();
    }
    // JS guard 2: if (this.#currentState !== SELECTING ||
    //     !event.target) { return; } — the falsy target = the null
    // handle 0; QUIRK (probe M6): the write+show ALREADY ran before
    // this return (the branch precedes the guard).
    if current_state != STATE_SELECTING || event_target == 0 {
        return;
    }
    // JS: const bounds = event.target.getBoundingClientRect(); — the
    // (left, top, width, height) tuple = the DOMRect field order.
    let (left, top, width, height) = get_bounding_rect(event_target);
    // JS: const padding = 5;
    let padding = 5.0;
    // JS: Object.assign(this.getElementById("hover-div").style, {...})
    // — the chain getElementById → .style → assign (the Q0590
    // reset_hover_div precedent). QUIRK (probe M7): the key order is
    // TOP FIRST — the show_highlight sibling assigns LEFT first
    // (probe S4 — the pair contrast).
    let element = get_element_by_id("hover-div");
    let style = get_style(element);
    assign_style(
        style,
        vec![
            ("top", format!("{}px", top - padding)),
            ("left", format!("{}px", left - padding)),
            ("width", format!("{}px", width + padding * 2.0)),
            ("height", format!("{}px", height + padding * 2.0)),
        ],
    );
}

/// Clean-room `showHighlight(selection)`. Original
/// `src/zen/boosts/ZenSelectorComponent.sys.mjs:260` (Q0584 — size
/// 32, SYNC): the highlight builder — the container "initial"
/// display FIRST, the capped per-element loop (the 100-cap; the
/// counter++ PRECEDES the null-measurement skip — a null element
/// CONSUMES a slot), the padding-5 four-key assign (LEFT first —
/// the handle_mouse_move contrast), the appendChild per div, the
/// shadow "initial" display LAST (UNCONDITIONAL — runs even with
/// zero divs / an early cap break). The MIRROR of remove_highlight
/// (Q0585 — the "none" literals, the innerHTML clear); the Q0583
/// update_highlight seam now carries THIS concrete port (the
/// generic `<S>` instantiates to the Q0599 get_selection `Vec<u64>`
/// carrier — the B266 convention). The "initial" literal is the
/// show_hover_div family VERBATIM (NOT "block"/"flex" — the Q0589
/// quirk). SEAMS: create_element/class_list_add ← the fresh-div
/// chain; get_style/assign_style ← the B266 chain; append_child ←
/// the container attach; get_bounding_rect ← the DOMRect tuple, the
/// None = the null element (`element?.` + `?? undefined` — the slot
/// still counts). Probe pins (/tmp/opencode/b269_probe.js S1–S9;
/// Node v24 host-language reimplementation; NOT original-code runs):
/// S1 the container-first/shadow-last order; S2 the 100-cap (101
/// elements → 100 divs); S3 the null slot consumed, no div; S4 the
/// left-first keys; S5 the arithmetic; S6 the per-element chain
/// order; S7 the empty selection → the two display legs only; S8
/// 100 nulls exhaust the cap → 0 divs; S9 the "initial" literal.
// clippy: explicit_counter_loop suggests enumerate() — REJECTED (the
// tools/mod.rs needless_range_loop precedent): the JS counter is a
// CAP GATE (checked BEFORE the increment; a null `continue` still
// consumes the slot — probe S3/S8), NOT an iteration index; the
// verbatim counter++ structure stays.
#[allow(clippy::explicit_counter_loop)]
#[allow(clippy::too_many_arguments)]
pub fn show_highlight(
    selection: Vec<u64>,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_style_display: impl FnMut(u64, String),
    mut create_element: impl FnMut(&str) -> u64,
    mut class_list_add: impl FnMut(u64, &str),
    mut get_style: impl FnMut(u64) -> u64,
    mut assign_style: impl FnMut(u64, Vec<(&str, String)>),
    mut append_child: impl FnMut(u64, u64),
    mut get_bounding_rect: impl FnMut(u64) -> Option<(f64, f64, f64, f64)>,
) {
    // JS: const highlightContainerDiv = this.getElementById
    //     ("highlight-container"); — the FIRST query, id VERBATIM
    // (probe S1/S9).
    let container = get_element_by_id("highlight-container");
    // JS: highlightContainerDiv.style.display = "initial"; — the
    // SHOW (the remove_highlight "none" mirror; the family literal).
    set_style_display(container, "initial".to_string());
    // JS: let counter = 0;
    let mut counter = 0;
    for element in selection {
        // JS: if (counter >= 100) { break; } // Avoid too many
        // instanced objects — the cap check PRECEDES the increment
        // (probe S2: 101 elements → exactly 100 divs).
        if counter >= 100 {
            break;
        }
        // JS: counter++;
        counter += 1;
        // JS: const padding = 5;
        let padding = 5.0;
        // JS: const elementMeasurement = element?.getBoundingClientRect()
        //     ?? undefined; — the None = the null element (probe S3:
        // the slot was ALREADY consumed by the counter++ above).
        let measurement = get_bounding_rect(element);
        // JS: if (elementMeasurement == undefined) { continue; }
        let (left, top, width, height) = match measurement {
            Some(m) => m,
            None => continue,
        };
        // JS: const highlightDiv = this.document.createElement("div");
        let div = create_element("div");
        // JS: highlightDiv.classList.add("highlight"); — VERBATIM.
        class_list_add(div, "highlight");
        // JS: Object.assign(highlightDiv.style, {...}) — the .style
        // chain (the Q0590 precedent). QUIRK (probe S4): LEFT first —
        // the handle_mouse_move sibling assigns TOP first (probe M7).
        let style = get_style(div);
        assign_style(
            style,
            vec![
                ("left", format!("{}px", left - padding)),
                ("top", format!("{}px", top - padding)),
                ("width", format!("{}px", width + padding * 2.0)),
                ("height", format!("{}px", height + padding * 2.0)),
            ],
        );
        // JS: highlightContainerDiv.appendChild(highlightDiv);
        append_child(container, div);
    }
    // JS: this.getElementById("highlight-shadow").style.display =
    //     "initial"; — the SECOND query + the tail is UNCONDITIONAL
    // (probe S7/S8: runs even with zero divs / an early cap break).
    let shadow = get_element_by_id("highlight-shadow");
    set_style_display(shadow, "initial".to_string());
}

// --- B275: the ZenSelectorComponent event dispatcher (Q0594
// --- handleEvent — head #33; the dispatch targets are ALL DONE
// --- same-module ports: handleClick Q0597 / handleMouseMove Q0596 /
// --- handlePageChange Q0595).

/// Clean-room port: the event dispatcher (`handleEvent(event,
/// prevent)` — `src/zen/boosts/ZenSelectorComponent.sys.mjs:440`,
/// Q0594 — size 38, SYNC, dom-flag): the isZenContent chain FIRST
/// (the closest-method guard → the «div» selector VERBATIM
/// port-side — the spaces.rs closest_then_get_attribute precedent →
/// the ?? "" path: closest("div") === null → the id is "" and
/// includes("") IS evaluated — probe H10 quirk), then the event.type
/// switch: «click»/«mousemove» → the branch closures (they carry the
/// COMPUTED is_zen_content — the JS passes (event, isZenContent));
/// «scroll» | «resize» → the page-change branch + RETURN (the
/// or-pattern pair — the B273 close-case precedent; the tail NEVER
/// rides — probe H3/H4); NO DEFAULT — an unknown type rides to the
/// TAIL (probe H5). The tail: the interactable-ids pass-through
/// (isZenContent → return — probe H2) + the prevent block — QUIRK
/// (probe H7/H8): stopImmediatePropagation rides OUTSIDE the inner
/// if — «contextmenu»/«pointerdown» (VERBATIM pair) SKIP
/// preventDefault but STILL stop; prevent=false → NO tail legs at
/// all (probe H6). The three branch targets are DONE same-module
/// ports with WIDE seam signatures (handle_click ×11) — they CANNOT
/// be forwarded from the dispatcher's parameters → the B273 observe
/// precedent: ONE closure per JS branch, the HOST wires the DONE
/// ports inside (the CHAIN-WITNESS test wires the REAL
/// handle_page_change — Q0595). NAME COLLISION: the flat boosts-level
/// `handle_event` is CARRIED by zap_overlay_ops (Q0661 — the
/// handleEvent family ×17 rows); this port is NOT flat-re-exported
/// (the B245/B273 observe rule); canonical path
/// `zen::boosts::selector_ops::handle_event`. Probe b275_probe.js
/// H1–H12.
#[allow(clippy::too_many_arguments)]
pub fn handle_event(
    event_type: &str,
    prevent: bool,
    has_original_target_closest: impl FnOnce() -> bool,
    closest_div_id: impl FnOnce(&str) -> Option<String>,
    zen_content_ids_contains: impl FnOnce(&str) -> bool,
    handle_click_branch: impl FnOnce(bool),
    handle_mouse_move_branch: impl FnOnce(bool),
    handle_page_change_branch: impl FnOnce(),
    prevent_default: impl FnOnce(),
    stop_immediate_propagation: impl FnOnce(),
) {
    // JS: let isZenContent = false;
    //     if (event?.originalTarget?.closest) {
    let mut is_zen_content = false;
    if has_original_target_closest() {
        // JS: const closestID = event.originalTarget.closest("div")?.id ?? "";
        // — the «div» selector VERBATIM port-side; the None leg =
        //     closest("div") returned null → the ?? "" path (probe H10:
        //     the id is "" and includes("") IS evaluated).
        let closest_id = closest_div_id("div").unwrap_or_default();
        // JS: isZenContent = this.#zenContentIDs.includes(closestID); —
        //     the component-state array rides the host seam.
        is_zen_content = zen_content_ids_contains(&closest_id);
    }
    // JS: switch (event.type) { case «click»: ... break; case «mousemove»:
    //     ... break; case «scroll»: ... return; case «resize»: ... return; }
    // — the scroll/resize pair IDENTICAL (or-pattern — the B273
    // precedent); NO DEFAULT: an unknown type rides to the TAIL
    // (probe H5). The branches carry the COMPUTED is_zen_content
    // (the JS passes (event, isZenContent) — event rides host-side).
    match event_type {
        "click" => handle_click_branch(is_zen_content),
        "mousemove" => handle_mouse_move_branch(is_zen_content),
        "scroll" | "resize" => {
            handle_page_change_branch();
            return;
        }
        _ => {}
    }
    // JS: // Let the interactable ids pass through
    //     if (isZenContent) { return; } — probe H2.
    if is_zen_content {
        return;
    }
    // JS: if (prevent) { if (!["contextmenu", "pointerdown"].includes(event.type)) {
    //     event.preventDefault(); } event.stopImmediatePropagation(); } —
    // QUIRK (probe H7/H8): the stop leg rides OUTSIDE the inner if —
    // «contextmenu»/«pointerdown» (VERBATIM pair) SKIP preventDefault
    // but STILL stop; prevent=false → NO tail legs at all (probe H6).
    if prevent {
        if event_type != "contextmenu" && event_type != "pointerdown" {
            prevent_default();
        }
        stop_immediate_propagation();
    }
}

// --- B276: the selector-component positioner (Q0593 — the §9 OPEN
// --- seam this batch CLOSES; the two DONE owners keep their seam
// --- parameters — show_selector_component Q0592 :191 +
// --- handle_page_change Q0595 :238; the host wires the REAL port).

/// Clean-room port: the component positioner (`#setSelectorComponentPosition()`
/// — `src/zen/boosts/ZenSelectorComponent.sys.mjs:388`, Q0593 — size
/// 45, SYNC, dom-flag): the §9 open-seam closer (the registry line
/// «порт Q0593» — CLOSED by this batch; the §9 owner column said
/// «get_element_by_id + show_selector_component» — the REAL owners
/// are show_selector_component (Q0592, the :381 call) +
/// handle_page_change (Q0595, the :488 call) — the B272 owner-
/// correction precedent). The body: the bounds rect read ONCE
/// (shared by the top computation AND targetBottomY — probe P8);
/// «distance» = 8 + «windowPadding» = 10 CONSTANTS PORT-SIDE; the
/// component rect: ONLY width/height ride (left/top UNREAD — probe
/// P1 destructuring); the TOP clamp (bounds.top + height + 8 inside
/// [padding+safe.top, innerH - compH - padding - safe.bottom]) + the
/// LEFT centering clamp ((innerW - compW)/2 inside [padding+safe.left,
/// innerW - compW - padding - safe.right]) — the clamp is the
/// same-module DONE DIRECT (clamp Q0558/Q1245 — js_min(js_max) family);
/// QUIRK (probe P4c): a DEGENERATE clamp (min > max) resolves to
/// MAX — the outer js_min WINS; Object.assign(style, {top, left}) —
/// the style hop + the pair (top FIRST — the key order) with the
/// «{}px» format (the px convention); the transform origin:
/// targetCenterX = bounds.left + width/2 / targetBottomY = bounds.top
/// plus height; originX/originY = clamp(target-delta, 0, compW/compH)
/// (the DIFFERENT min/max pair — [0, component-dims]); the
/// transformOrigin write SEPARATE (after the assign) with the
/// «{}px {}px» SPACE-separated format. safeAreaPadding rides as
/// four host-extract f64 parameters (host state). Probe b276_probe.js
/// P1–P10.
#[allow(clippy::too_many_arguments)]
pub fn set_selector_component_position(
    selected_element: u64,
    selector_component: u64,
    safe_area_top: f64,
    safe_area_bottom: f64,
    safe_area_left: f64,
    safe_area_right: f64,
    inner_width: f64,
    inner_height: f64,
    selected_element_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    selector_component_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    get_style: impl FnOnce(u64) -> u64,
    assign_style: impl FnOnce(u64, Vec<(&str, String)>),
    set_style_transform_origin: impl FnOnce(u64, String),
) {
    // JS: const bounds = this.#selectedElement.getBoundingClientRect();
    // — the read ONCE (shared by the top computation AND
    //     targetBottomY — probe P8: NO re-read).
    let (bounds_left, bounds_top, bounds_width, bounds_height) =
        selected_element_rect(selected_element);
    // JS: const distance = 8; — the constant PORT-SIDE.
    let distance = 8.0;
    // JS: const rect = this.selectorComponent.getBoundingClientRect(); —
    //     ONLY width/height ride (left/top UNREAD — the destructured
    //     underscores document the unused reads).
    let (_component_left, _component_top, zap_component_width, zap_component_height) =
        selector_component_rect(selector_component);
    // JS: const windowWidth = this.window.innerWidth; — host-extract
    //     (inner_width/inner_height parameters).
    // JS: const windowPadding = 10; — the constant PORT-SIDE.
    let window_padding = 10.0;
    // JS: const top = this.clamp(bounds.top + bounds.height + distance,
    //     windowPadding + this.safeAreaPadding.top,
    //     windowHeight - zapComponentHeight - windowPadding -
    //     this.safeAreaPadding.bottom); — the same-module DONE DIRECT
    //     (clamp — the js_min(js_max) family); the DEGENERATE clamp
    //     (min > max) resolves to MAX (probe P4c — the outer js_min
    //     WINS; a quirk, NOT fixed).
    let top = clamp(
        bounds_top + bounds_height + distance,
        window_padding + safe_area_top,
        inner_height - zap_component_height - window_padding - safe_area_bottom,
    );
    // JS: const left = this.clamp((windowWidth - zapComponentWidth) / 2,
    //     windowPadding + this.safeAreaPadding.left,
    //     windowWidth - zapComponentWidth - windowPadding -
    //     this.safeAreaPadding.right); — the horizontal CENTERING.
    let left = clamp(
        (inner_width - zap_component_width) / 2.0,
        window_padding + safe_area_left,
        inner_width - zap_component_width - window_padding - safe_area_right,
    );
    // JS: Object.assign(this.selectorComponent.style, { top: `${top}px`,
    //     left: `${left}px` }); — the style hop + the pair (top FIRST
    //     — the key order — probe P9); the «{}px» format (the px
    //     convention — fractional values render per Rust Display,
    //     probe P7).
    let style = get_style(selector_component);
    assign_style(
        style,
        vec![
            ("top", format!("{}px", top)),
            ("left", format!("{}px", left)),
        ],
    );
    // JS: const targetCenterX = bounds.left + bounds.width / 2;
    //     const targetBottomY = bounds.top + bounds.height;
    let target_center_x = bounds_left + bounds_width / 2.0;
    let target_bottom_y = bounds_top + bounds_height;
    // JS: let originX = this.clamp(targetCenterX - left, 0, zapComponentWidth);
    //     let originY = this.clamp(targetBottomY - top, 0, zapComponentHeight);
    // — the DIFFERENT min/max pair ([0, component-dims] — probe P4b/P5/P6).
    let origin_x = clamp(target_center_x - left, 0.0, zap_component_width);
    let origin_y = clamp(target_bottom_y - top, 0.0, zap_component_height);
    // JS: this.selectorComponent.style.transformOrigin =
    //     `${originX}px ${originY}px`; — the SEPARATE write AFTER the
    //     assign (probe P9b); the «{}px {}px» SPACE-separated format.
    set_style_transform_origin(selector_component, format!("{}px {}px", origin_x, origin_y));
}

// --- B277: the selector-elements initializer (Q0575 — the wiring +
// --- the TWO inline listener bodies PORT-OWNED — the B150/B069/B159
// --- precedent chain).

/// Clean-room port: the elements initializer (`#initializeElements()`
/// — `src/zen/boosts/ZenSelectorComponent.sys.mjs:89`, Q0575 — size
/// 46, SYNC): the FIVE getElementById lookups (the ids VERBATIM
/// PORT-SIDE — «hover-div», «select-component», «select-cancel»,
/// «select-this», «select-related»; the Q0578 DONE method call rides
/// the wired seam — the remove_highlight Q0585 precedent, null = the
/// host precondition) INTERLEAVED with the FIVE addEventListener
/// registrations in SOURCE ORDER. The THREE click listeners carry
/// BOUND handlers (the B252 bind-seam shape — cancelSelect = the
/// Q0582 DONE port host-wired; handleSelect = the Q0581 DONE port
/// host-wired — the bind seam is called TWICE: TWO SEPARATE .bind()
/// objects, one per registration site — probe M3). The TWO INLINE
/// arrow bodies (mousemove + mouseout) are PORT-OWNED — the
/// B150/B069 init_links/init_updater + B159 Q1119 precedent chain
/// (`Box<dyn FnMut(u64) + 'static>`; the boxes fire REPEATEDLY —
/// the listeners persist). The mousemove body: the currentTarget
/// rect (the DOMRect 4-tuple; ONLY left/width ride — top/height
/// UNREAD) + clientX; value = (mouseX - rect.left) / rect.width;
/// QUIRK (probe M5/M6): the clamp nesting is Math.max(0, Math.min(1,
/// value)) — min-INSIDE/max-OUTSIDE (the REVERSE of the clamp helper
/// js_min(js_max(...))) — the js_min/js_max module primitives (the
/// spec-exact cascades — NaN propagates); QUIRK (probe M6): the
/// degenerate rect (width 0, delta 0) yields value NaN — the style
/// string renders «NaN%» and the index guard rides (NaN != NaN is
/// TRUE — the loose != semantics, the same in Rust f64); the style
/// write rides e.TARGET (NOT currentTarget — QUIRK probe M7) with
/// the «--related-elements-value: {}%;» template (the shortest
/// round-trip string — probe M11); the index: last = the field read,
/// new = Math.round(value times 8) — the POSITIVE domain [0,8] so
/// the Rust .round() matches (the editor_ops half-up == half-away
/// precedent); the guard compares last with the WRITTEN field value
/// (new) — UNCHANGED rides SILENT (probe M9). The mouseout body:
/// the currentTarget style removeProperty (the «--related-elements-
/// value» literal VERBATIM PORT-SIDE — QUIRK probe M7: CURRENT-
/// TARGET here, TARGET in the mousemove body — the sources are NOT
/// unified) + the index reset to 0 UNCONDITIONAL + the update
/// highlight + update path text field pair UNCONDITIONAL (no guard
/// — contrast the mousemove guard — probe M8). The written-state
/// return (the B251 convention): the FIVE field handles. NAME
/// COLLISION (the SIXTH initialize_elements family member): the flat
/// boosts-level `initialize_elements` is CARRIED by zap_dissolve
/// (Q0629, B271) — the canonical path is
/// zen::boosts::selector_ops::initialize_elements (NOT flat-re-
/// exported; the B258 initialize-triple precedent). Probe
/// b277_probe.js M1-M11.
#[allow(clippy::too_many_arguments)]
pub fn initialize_elements(
    // — the lookup level (the remove_highlight Q0585 precedent — the
    //   WIRED Q0578 DONE method call; null = the host precondition).
    mut get_element_by_id: impl FnMut(&str) -> u64,
    // — the CLICK registration level (the B252 bind shape — the
    //   cancelSelect bind rides ONCE).
    bind_cancel_select: impl FnOnce() -> u64,
    // — the handleSelect bind: called TWICE (TWO SEPARATE .bind()
    //   objects — one per registration site — probe M3).
    mut bind_handle_select: impl FnMut() -> u64,
    mut add_listener: impl FnMut(u64, &str, u64),
    // — the INLINE registration level (the B159 boxed-body shape).
    add_event_listener: impl Fn(u64, &str, Box<dyn FnMut(u64) + 'static>),
    // — the mousemove body (FIRE-time seams — the B159 shape).
    current_target_rect: impl Fn(u64) -> (f64, f64, f64, f64) + 'static,
    client_x: impl Fn(u64) -> f64 + 'static,
    set_target_style: impl Fn(u64, String) + 'static,
    get_related_value_index: impl Fn() -> f64 + 'static,
    set_related_value_index: impl Fn(f64) + 'static,
    update_highlight: impl Fn() + 'static,
    update_path_text_field: impl Fn() + 'static,
    // — the mouseout body (the shared seams DUPLICATED — the Q25
    //   ownership fork: the second boxed closure needs its own copies).
    remove_current_target_property: impl Fn(u64, &str) + 'static,
    set_related_value_index_out: impl Fn(f64) + 'static,
    update_highlight_out: impl Fn() + 'static,
    update_path_text_field_out: impl Fn() + 'static,
) -> (u64, u64, u64, u64, u64) {
    // JS: this.hoverDiv = this.getElementById("hover-div"); — the id
    //     VERBATIM PORT-SIDE (probe M1/M2).
    let hover_div = get_element_by_id("hover-div");
    // JS: this.selectorComponent = this.getElementById("select-component");
    let selector_component = get_element_by_id("select-component");
    // JS: this.cancelButton = this.getElementById("select-cancel");
    let cancel_button = get_element_by_id("select-cancel");
    // JS: this.cancelButton.addEventListener("click", this
    //     .#cancelSelect.bind(this)); — the bind leg rides BEFORE the
    //     registration (source order — probe M3); the handler is the
    //     BOUND Q0582 DONE port (host-wired — the B252 convention).
    let cancel_bind = bind_cancel_select();
    add_listener(cancel_button, "click", cancel_bind);
    // JS: this.selectThisButton = this.getElementById("select-this");
    let select_this_button = get_element_by_id("select-this");
    // JS: this.selectThisButton.addEventListener("click", this
    //     .#handleSelect.bind(this)); — the FIRST handleSelect bind
    //     (a SEPARATE bound object — probe M3).
    let select_this_bind = bind_handle_select();
    add_listener(select_this_button, "click", select_this_bind);
    // JS: this.selectRelatedSlider = this.getElementById("select-related");
    let select_related_slider = get_element_by_id("select-related");
    // JS: this.selectRelatedSlider.addEventListener("click", this
    //     .#handleSelect.bind(this)); — the SECOND handleSelect bind
    //     (ANOTHER separate bound object — the bind seam rides TWICE).
    let select_related_bind = bind_handle_select();
    add_listener(select_related_slider, "click", select_related_bind);
    // JS: // Initialize the related elements button
    // JS: this.selectRelatedSlider.addEventListener("mousemove", e =>
    //     {...}); — the INLINE body PORT-OWNED (the B159 boxed shape).
    add_event_listener(
        select_related_slider,
        "mousemove",
        Box::new(move |event: u64| {
            // JS: const r = e.currentTarget.getBoundingClientRect(); —
            //     the DOMRect 4-tuple; ONLY left/width ride (top/height
            //     UNREAD — the destructured underscores).
            let (rect_left, _rect_top, rect_width, _rect_height) = current_target_rect(event);
            // JS: const mouseX = e.clientX;
            let mouse_x = client_x(event);
            // JS: let value = (mouseX - r.left) / r.width;
            let mut value = (mouse_x - rect_left) / rect_width;
            // JS: value = Math.max(0, Math.min(1, value)); — QUIRK: the
            //     nesting order min-INSIDE/max-OUTSIDE (the REVERSE of
            //     the clamp helper); the js_min/js_max module primitives
            //     (the spec-exact cascades — NaN propagates — probe M6).
            value = js_max(0.0, js_min(1.0, value));
            // JS: e.target.style = `--related-elements-value: ${value *
            //     100}%;`; — QUIRK: e.TARGET (NOT currentTarget — probe
            //     M7); the template literal is format! (the shortest
            //     round-trip string — probe M11; the degenerate NaN
            //     renders «NaN%» — probe M6).
            set_target_style(
                event,
                format!("--related-elements-value: {}%;", value * 100.0),
            );
            // JS: const lastIndex = this.#relatedValueIndex; — host state.
            let last_index = get_related_value_index();
            // JS: this.#relatedValueIndex = Math.round(value * 8); — the
            //     POSITIVE domain [0,8] so the Rust .round() matches
            //     Math.round (the editor_ops half-up == half-away
            //     precedent); NaN rides NaN (probe M6).
            let new_index = (value * 8.0).round();
            set_related_value_index(new_index);
            // JS: if (lastIndex != this.#relatedValueIndex) { — the FIELD
            //     re-read (the written value = new_index); the loose !=
            //     on f64: NaN != NaN is TRUE (probe M6 — the same as JS);
            //     UNCHANGED rides SILENT (probe M9).
            if last_index != new_index {
                // JS: this.updateHighlight(); — the Q0583 DONE port host-wired.
                update_highlight();
                // JS: this.#updatePathTextField(); — the Q0586 DONE port host-wired.
                update_path_text_field();
            }
        }),
    );
    // JS: this.selectRelatedSlider.addEventListener("mouseout", e =>
    //     {...}); — the SECOND inline body (the shared seams
    //     DUPLICATED — the Q25 ownership fork).
    add_event_listener(
        select_related_slider,
        "mouseout",
        Box::new(move |event: u64| {
            // JS: e.currentTarget.style.removeProperty
            //     ("--related-elements-value"); — QUIRK: e.CURRENT-TARGET
            //     (the mousemove body wrote e.TARGET — probe M7 — the
            //     sources are NOT unified); the literal VERBATIM
            //     PORT-SIDE.
            remove_current_target_property(event, "--related-elements-value");
            // JS: this.#relatedValueIndex = 0; — UNCONDITIONAL (contrast
            //     the mousemove guard — probe M8).
            set_related_value_index_out(0.0);
            // JS: this.updateHighlight(); — UNCONDITIONAL.
            update_highlight_out();
            // JS: this.#updatePathTextField(); — UNCONDITIONAL.
            update_path_text_field_out();
        }),
    );
    // The written-state return (the B251 convention): the FIVE field
    // handles for the host's fields (probe M1b).
    (
        hover_div,
        selector_component,
        cancel_button,
        select_this_button,
        select_related_slider,
    )
}

// --- B294: the best-exact-selector builder (Q0607) — the last live
// --- head of the getSelectionPath lambda cluster (the cluster members
// --- Q0602 isValidNode / Q0603 nthChild / Q0604 getIdentification /
// --- Q0605 traverse / Q0608 forEach are SKIP §8 — the B258 cluster
// --- decision; the internal forEach is the lambda-tail SKIP "covered
// --- by the parent" → the loop IS inline here).

/// Clean-room port: the best-exact-selector builder (`findBestExactSelector`
/// — `src/zen/boosts/ZenSelectorComponent.sys.mjs:676`, Q0607 — size 56,
/// SYNC, dom-flag YES): builds THREE candidate selector paths for the
/// element — the EXACT path (traverse from the element), the TYPE path
/// (the identification at specifity 2 + the " > " + the parent traverse)
/// and the PARENT-EXACT path (the parent traverse alone) — counts how
/// many document elements each built path matches, and returns the path
/// with the FEWEST matches (the most specific / unique selector — the
/// :737-739 doc comment: «Sometimes getting the exact element we want is
/// not guaranteed by one specific path builder. It is best to build
/// multiple possible paths and decide which one is best»). The Map
/// carrier (the JS `Map<length, path>`) is modelled as the Vec of
/// (length, path) pairs — every key is UNIQUE here (the first set is on
/// the EMPTY map; the two later sets are guarded by `!has` — probe H4),
/// so the Vec push order IS the Map insertion order. CALLEE SEAMS (the
/// B285 convention): traverse (the Q0605 SKIP), get_identification (the
/// Q0604 SKIP), is_valid_node (the Q0602 SKIP), build (the Q0606
/// name-match-DONE — the reversed-join semantics), the `.parentNode`
/// property (FOUR per-site reads → get_parent_node ×4 — the port mirrors
/// the CALL COUNT, probe H6), querySelectorAll (the match-count seam)
/// and the INTERNAL forEach (the Q0608 lambda-tail SKIP — the loop IS
/// the body). QUIRKS (probe b294_probe.js 16/16 pins): (1) the STRING
/// truthiness — a built "" is FALSY → length 0 WITHOUT querying (H2);
/// (2) the `!has` GUARD — a colliding length SKIPS the set, the
/// FIRST-inserted path survives (H4); (3) the " > " PREFIX quirk — the
/// `[ident, " > "]` array reversed-joins to a LEADING " > " (H5); (4)
/// the INVALID parent — NO else branch, the parent-exact array stays
/// EMPTY → "" → 0 (H3); (5) the `Number.MAX_VALUE` sentinel modelled as
/// `usize::MAX` (equivalent — any sentinel above the real counts
/// compares identically); (6) the STRICT `<` tie-break (a tie would keep
/// the FIRST — unobservable: the keys are unique); (7) the `null`
/// initial is NEVER observable — the map always holds >= 1 entry and
/// the value is a STRING (possibly "" — H2/H3/H5/H8); (8) the specifity
/// literals 2/0 and the " > " separator VERBATIM PORT-SIDE. The
/// `.parentNode` null-flow mirrors via the handle-0 convention (§3:
/// falsy/null element = handle 0 — the is_valid_node(0) → false host
/// adapter).
#[allow(clippy::too_many_arguments)]
pub fn find_best_exact_selector(
    element: u64,
    doc: u64,
    traverse: impl Fn(u64, usize, &mut Vec<String>),
    get_identification: impl Fn(u64, usize) -> String,
    is_valid_node: impl Fn(u64) -> bool,
    get_parent_node: impl Fn(u64) -> u64,
    build: impl Fn(&[String]) -> String,
    query_selector_all: impl Fn(u64, &str) -> usize,
) -> Option<String> {
    // JS: let buildMap = new Map(); — the insertion-ordered Map carrier
    //     (the Vec of pairs; the keys are unique — see the doc header).
    let mut build_map: Vec<(usize, String)> = Vec::new();

    // JS: let pathExactElement = []; traverse(element, 0, pathExactElement);
    //     — the Q0605 SKIP callee through the seam; the specifity
    //     literal 0 VERBATIM.
    let mut path_exact_element: Vec<String> = Vec::new();
    traverse(element, 0, &mut path_exact_element);

    // JS: const pathExactElementBuilt = build(pathExactElement); — the
    //     Q0606 name-match-DONE callee through the seam.
    let path_exact_built = build(&path_exact_element);
    // JS: const pathExactElementLength = (pathExactElementBuilt
    //     ? doc.querySelectorAll(pathExactElementBuilt) : []).length; —
    //     the STRING truthiness: "" FALSY → [] → 0 (NO query leg —
    //     probe H2); non-empty → the match count.
    let path_exact_length = if path_exact_built.is_empty() {
        0
    } else {
        query_selector_all(doc, &path_exact_built)
    };

    // JS: buildMap.set(pathExactElementLength, pathExactElementBuilt); —
    //     UNCONDITIONAL on the EMPTY map (the append; the Map
    //     overwrite-preserves-position semantics is unobservable here).
    build_map.push((path_exact_length, path_exact_built));

    // JS: let pathTypeElement = [];
    //     pathTypeElement.push(getIdentification(element, 2)); — the
    //     Q0604 SKIP callee; the specifity literal 2 VERBATIM.
    let mut path_type_element: Vec<String> = Vec::new();
    path_type_element.push(get_identification(element, 2));
    // JS: if (isValidNode(element.parentNode)) { pathTypeElement.push(" > ");
    //     traverse(element.parentNode, 0, pathTypeElement); } — the
    //     .parentNode property is read PER SITE (:691 AND :693 — the
    //     port mirrors the CALL COUNT, 4 reads total — probe H6). The
    //     " > " literal VERBATIM (space-greater-space).
    if is_valid_node(get_parent_node(element)) {
        path_type_element.push(" > ".to_string());
        traverse(get_parent_node(element), 0, &mut path_type_element);
    }

    // JS: const pathTypeElementBuilt = build(pathTypeElement); — the
    //     [ident, " > ", ...] array REVERSED-JOINS (the " > " can land
    //     at the FRONT — probe H5 quirk).
    let path_type_built = build(&path_type_element);
    // JS: (pathTypeElementBuilt ? doc.querySelectorAll(...) : []).length —
    //     the same falsy branch.
    let path_type_length = if path_type_built.is_empty() {
        0
    } else {
        query_selector_all(doc, &path_type_built)
    };

    // JS: if (!buildMap.has(pathTypeElementLength)) { buildMap.set(...); } —
    //     the GUARD: a colliding length SKIPS the set (the FIRST-inserted
    //     path survives — probe H4). Under the guard the set can only
    //     APPEND (the key is absent).
    if !build_map.iter().any(|(k, _)| *k == path_type_length) {
        build_map.push((path_type_length, path_type_built));
    }

    // JS: let parentExactElement = []; if (isValidNode(element.parentNode)) {
    //     traverse(element.parentNode, 0, parentExactElement); } — NO else
    //     branch: the INVALID parent leaves the array EMPTY (probe H3);
    //     the .parentNode reads :706 + :707 (the 3rd + 4th).
    let mut parent_exact_element: Vec<String> = Vec::new();
    if is_valid_node(get_parent_node(element)) {
        traverse(get_parent_node(element), 0, &mut parent_exact_element);
    }

    // JS: const pathParentElementBuilt = build(parentExactElement);
    let path_parent_built = build(&parent_exact_element);
    // JS: (pathParentElementBuilt ? doc.querySelectorAll(...) : []).length —
    //     the same falsy branch (the EMPTY array builds "" → 0 —
    //     probe H3/H5).
    let path_parent_length = if path_parent_built.is_empty() {
        0
    } else {
        query_selector_all(doc, &path_parent_built)
    };

    // JS: if (!buildMap.has(pathParentElementLength)) { buildMap.set(...); }
    //     — the same guard (probe H3).
    if !build_map.iter().any(|(k, _)| *k == path_parent_length) {
        build_map.push((path_parent_length, path_parent_built));
    }

    // JS: let smallestLength = Number.MAX_VALUE; — the 2^53-1 sentinel;
    //     the port models it as usize::MAX (EQUIVALENT — any sentinel
    //     above the real querySelectorAll counts compares identically).
    let mut smallest_length = usize::MAX;
    // JS: let smallestLengthPath = null;
    let mut smallest_path: Option<String> = None;
    // JS: buildMap.forEach((buildPath, length) => { if (length < smallestLength) {
    //     smallestLength = length; smallestLengthPath = buildPath; } }); —
    //     the INSERTION order; the STRICT < (a tie would keep the FIRST —
    //     unobservable: the keys are unique). The Q0608 forEach SKIP
    //     (lambda-tail — covered by the parent port): the loop IS the body.
    for (length, path) in &build_map {
        if *length < smallest_length {
            smallest_length = *length;
            smallest_path = Some(path.clone());
        }
    }
    // JS: return smallestLengthPath; — the null initial is NEVER
    //     observable (the map always holds >= 1 entry; the value is a
    //     STRING, possibly "" — probe H2/H3/H5/H8).
    smallest_path
}

// --- B306: the getSelectionPath family (Q0600) — the parent port that
// --- MATERIALISES the SKIP §8 lambda cluster (B258 decision: Q0602
// --- isValidNode / Q0603 nthChild / Q0604 getIdentification / Q0605
// --- traverse ride inline; Q0601 cssescape rides the css_escape seam;
// --- the DONE callees build (Q0606) + findBestExactSelector (Q0607)
// --- ride as BARE seams — the B255/B285 convention).

/// The path separator (VERBATIM literal — space-greater-space,
/// `ZenSelectorComponent.sys.mjs:657` and the family: `:667`, `:692`,
/// `:754`, `:762`, `:784`).
const PATH_SEPARATOR: &str = " > ";

/// The wildcard segment (VERBATIM literal, `ZenSelectorComponent.sys.mjs:783`
/// — the case-6 leading segment).
const PATH_WILD_CARD: &str = "*";

/// The first-child pseudo (VERBATIM literal, `ZenSelectorComponent.sys.mjs:626`).
const NTH_FIRST_CHILD: &str = ":first-child";

/// The last-child pseudo (VERBATIM literal, `ZenSelectorComponent.sys.mjs:629`).
const NTH_LAST_CHILD: &str = ":last-child";

/// The nth-child pseudo prefix (VERBATIM literal,
/// `ZenSelectorComponent.sys.mjs:631` — the `:nth-child(${index})` head).
const NTH_CHILD_PREFIX: &str = ":nth-child(";

/// The body tag literal (VERBATIM, `ZenSelectorComponent.sys.mjs:607` —
/// the isValidNode invalid-tag check; the comparison is on the
/// lower-cased tagName).
const INVALID_TAG_BODY: &str = "body";

/// The html tag literal (VERBATIM, `ZenSelectorComponent.sys.mjs:609`).
const INVALID_TAG_HTML: &str = "html";

/// The id-fragment hash prefix (VERBATIM, `ZenSelectorComponent.sys.mjs:638`).
const ID_HASH_PREFIX: &str = "#";

/// The class-fragment dot separator (VERBATIM,
/// `ZenSelectorComponent.sys.mjs:641` — the leading dot + the join dot).
const CLASS_DOT: &str = ".";

/// Clean-room `getSelectionPath(document, relatedValueIndex, selectedElement)`
/// (`src/zen/boosts/ZenSelectorComponent.sys.mjs:598-794`, Q0600 — size
/// 197, SYNC, dom-flag YES): the selector-path builder — the PARENT port
/// that MATERIALISES the SKIP §8 lambda cluster (the B258 decision —
/// «lambda-кластер | getSelectionPath»): isValidNode (`:604` — the
/// falsy/body/html validity), nthChild (`:615` — the sibling-position
/// pseudo), getIdentification (`:634` — the tag+id+cls identification at
/// the specifity thresholds), traverse (`:647` — the path walk with the
/// const-tempBuild climb loop) ride INLINE; cssescape (`:601`) rides the
/// css_escape seam (the CSS.escape browser API is HOST-SIDE — the FFI);
/// build (Q0606 DONE — the reversed-join) and findBestExactSelector
/// (Q0607 DONE — the 2-arg JS call `:742`) ride as BARE seams (the
/// B255/B285 convention — the host wires them; the find_best lambda
/// supply is the integration-phase concern, recorded in QUESTIONS).
/// PER-SITE READ MODEL (the B294 H6 precedent — «the port mirrors the
/// CALL COUNT»): every JS property-access site is ONE seam call —
/// get_parent_node ×2 in nthChild (`:619`+`:622`), ×4 per traverse loop
/// iteration (`:664`+`:666`+`:668`+`:669`), get_id ×2 in getIdentification
/// (`:638` truthy + template), get_class_list ×2 (`:640` length + `:641`
/// spread), get_tag_name ×2 in isValidNode (`:607`+`:609` short-circuit)
/// and ×2 in getIdentification (`:643` truthy + toLowerCase), get_children
/// ×2 in nthChild (`:623`+`:628`). QUIRKS (probe b306_probe.js 39/39):
/// (1) the HEAD GUARD — `!isValidNode(selectedElement)` → null (U1);
/// (2) the switch — default FALLS THROUGH to case 0 (findBestExactSelector
/// — the 2-arg witness; an UNKNOWN index hits default too — U2); case
/// 1/5/6 return null on the INVALID parent (the parentNode read is
/// per-site ×2 — U3/U5); case 2/3 append « > » + the parent identification
/// ONLY for the VALID parent (U4); case 6 leads with «*» + « > » (U5);
/// (3) nthChild — index 0 (element NOT in parent.children — indexOf -1)
/// with an EMPTY children collection yields «:last-child» (0 === 0 — U6a);
/// a parentless element yields "" (`:619`); (4) getIdentification — the
/// specifity SHORT-CIRCUITS: spec ≥ 2 reads NEITHER id NOR classList;
/// spec ≥ 1 reads no classList (U7); (5) the traverse CLIMB — tempBuild
/// is CONST (`:659` — the loop condition RE-QUERIES the SAME selector
/// every iteration; the climb runs until the parent turns invalid — U8);
/// (6) the leading-separator quirk — [ident, « > », ""] reversed-joins
/// to a LEADING « > » (the B294 H5 family — U9b); (7) the return —
/// null ONLY from the head guard + case 1/5/6; every other path is the
/// built STRING (possibly "" — the empty-path build). The `.parentNode`
/// null-flow mirrors via the handle-0 convention (§3: get_parent_node
/// yields 0 for null — the is_valid_node(0) → false adapter, the B294
/// family). The tagName-undefined TypeError of the ORIGINAL (`:607`
/// unguarded) is UNREACHABLE in-domain (the head guard + the body/html
/// checks keep document-nodes out) — the host contract guarantees the
/// tagName for non-null elements (the get_tag_name seam yields "" for
/// the undefined-case — the divergence is recorded, NOT fixed).
#[allow(clippy::too_many_arguments)]
pub fn get_selection_path(
    document: u64,
    related_value_index: i64,
    selected_element: u64,
    get_tag_name: impl Fn(u64) -> String,
    get_id: impl Fn(u64) -> String,
    get_class_list: impl Fn(u64) -> Vec<String>,
    get_parent_node: impl Fn(u64) -> u64,
    get_children: impl Fn(u64) -> Vec<u64>,
    css_escape: impl Fn(&str) -> String,
    query_selector_all_count: impl Fn(u64, &str) -> usize,
    build: impl Fn(&[String]) -> String,
    find_best_exact_selector: impl Fn(u64, u64) -> Option<String>,
) -> Option<String> {
    // JS: const cssescape = str => CSS.escape(str); — the seam IS the
    //     escape (the browser API is HOST-SIDE; Q0601 → SKIP §8).
    // JS: const isValidNode = element => {...} — the Q0602 SKIP materialised.
    let is_valid_node = |element: u64| -> bool {
        // JS: if (!element) { return false; } — the handle-0 falsy adapter.
        if element == 0 {
            return false;
        }
        // JS: element.tagName.toLowerCase() === "body" → false (:607 —
        //     per-site read 1; the body short-circuit = 1 read total).
        if get_tag_name(element).to_lowercase() == INVALID_TAG_BODY {
            return false;
        }
        // JS: else if (... === "html") { return false; } (:609 — read 2).
        if get_tag_name(element).to_lowercase() == INVALID_TAG_HTML {
            return false;
        }
        true
    };
    // JS: const nthChild = element => {...} — the Q0603 SKIP materialised.
    let nth_child = |element: u64| -> String {
        // JS: if (!element) { return ""; } (:616).
        if element == 0 {
            return String::new();
        }
        // JS: if (!element.parentNode) { return ""; } (:619 — per-site read 1).
        if get_parent_node(element) == 0 {
            return String::new();
        }
        // JS: const parent = element.parentNode; (:622 — per-site read 2).
        let parent = get_parent_node(element);
        // JS: const index = Array.prototype.indexOf.call(parent.children, element) + 1;
        //     (:623 — per-site children read 1; the -1 indexOf + 1 = 0).
        let children = get_children(parent);
        let index = children
            .iter()
            .position(|c| *c == element)
            .map_or(0, |pos| pos + 1);
        // JS: if (index === 1) { return ":first-child"; } (:625-627).
        if index == 1 {
            return NTH_FIRST_CHILD.to_string();
        }
        // JS: if (index === parent.children.length) { return ":last-child"; }
        //     (:628 — per-site children read 2; QUIRK: index 0 === length 0
        //     → «:last-child» — probe U6a).
        if index == get_children(parent).len() {
            return NTH_LAST_CHILD.to_string();
        }
        // JS: return `:nth-child(${index})`; (:631).
        format!("{NTH_CHILD_PREFIX}{index})")
    };
    // JS: const getIdentification = (element, specifity = 0) => {...} —
    //     the Q0604 SKIP materialised (the default-parameter 0 — the
    //     call sites pass it EXPLICITLY; the port mirrors the explicit
    //     usize — the B294 family).
    let get_identification = |element: u64, specifity: usize| -> String {
        // JS: if (!element) { return ""; } (:635).
        if element == 0 {
            return String::new();
        }
        // JS: const id = specifity < 2 && element.id ? `#${cssescape(element.id)}` : "";
        //     (:638 — the spec<2 SHORT-CIRCUIT; per-site id reads ×2:
        //     truthy + template).
        let id_seg = if specifity < 2 {
            let id = get_id(element);
            if !id.is_empty() {
                format!("{ID_HASH_PREFIX}{}", css_escape(&get_id(element)))
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        // JS: const cls = specifity < 1 && element.classList.length
        //     ? "." + [...element.classList].map(c => cssescape(c)).join(".")
        //     : ""; (:639-642 — the spec<1 SHORT-CIRCUIT; per-site
        //     classList reads ×2: length + spread).
        let cls_seg = if specifity < 1 {
            let class_list = get_class_list(element);
            if !class_list.is_empty() {
                let class_list_spread = get_class_list(element);
                format!(
                    "{CLASS_DOT}{}",
                    class_list_spread
                        .iter()
                        .map(|c| css_escape(c))
                        .collect::<Vec<_>>()
                        .join(CLASS_DOT)
                )
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        // JS: const tag = element.tagName ? element.tagName.toLowerCase() : "";
        //     (:643 — the GUARDED read: per-site ×2 truthy + toLowerCase;
        //     the undefined-tagName → "" is the faithful ternary).
        let tag = if !get_tag_name(element).is_empty() {
            get_tag_name(element).to_lowercase()
        } else {
            String::new()
        };
        // JS: return `${tag}${id}${cls}`; (:644).
        format!("{tag}{id_seg}{cls_seg}")
    };
    // JS: const traverse = (element, specifity = 0, pathArray) => {...} —
    //     the Q0605 SKIP materialised (the B258 «covered by the parent»).
    let traverse = |element: u64, specifity: usize, path_array: &mut Vec<String>| {
        // JS: let currentElement = element; if (!isValidNode(currentElement)) { return; }
        let mut current_element = element;
        if !is_valid_node(current_element) {
            return;
        }
        // JS: pathArray.push(nthChild(currentElement)); (:653)
        path_array.push(nth_child(current_element));
        // JS: pathArray.push(getIdentification(currentElement, specifity)); (:654)
        path_array.push(get_identification(current_element, specifity));
        // JS: if (currentElement && currentElement.parentNode) { (:656 —
        //     the per-site parent read 1: the truthy check; the Rust &&
        //     SHORT-CIRCUITS exactly like the JS && — read 2 only when
        //     current_element != 0).
        if current_element != 0 && get_parent_node(current_element) != 0 {
            // JS: pathArray.push(" > "); (:657)
            path_array.push(PATH_SEPARATOR.to_string());
            // JS: pathArray.push(getIdentification(currentElement.parentNode, 0));
            //     (:658 — per-site parent read 2)
            path_array.push(get_identification(get_parent_node(current_element), 0));
            // JS: const tempBuild = build(pathArray); (:659 — the CONST
            //     build: the Q0606 DONE callee through the seam; the
            //     loop RE-QUERIES the SAME string — probe U8b).
            let temp_build = build(path_array);
            // JS: while (tempBuild && document.querySelectorAll(tempBuild).length > 1
            //     && isValidNode(currentElement.parentNode)) { (:661-665 —
            //     the per-site parent read per iteration; the qsa count
            //     seam mirrors the NodeList .length).
            while !temp_build.is_empty()
                && query_selector_all_count(document, &temp_build) > 1
                && is_valid_node(get_parent_node(current_element))
            {
                // JS: currentElement = currentElement.parentNode; (:666 — read)
                current_element = get_parent_node(current_element);
                // JS: pathArray.push(" > "); (:667)
                path_array.push(PATH_SEPARATOR.to_string());
                // JS: pathArray.push(nthChild(currentElement.parentNode)); (:668 — read)
                path_array.push(nth_child(get_parent_node(current_element)));
                // JS: pathArray.push(getIdentification(currentElement.parentNode, 0));
                //     (:669 — read)
                path_array.push(get_identification(get_parent_node(current_element), 0));
            }
        }
    };
    // JS: if (!isValidNode(selectedElement)) { return null; } (:733 — the HEAD GUARD).
    if !is_valid_node(selected_element) {
        return None;
    }
    // JS: let path = []; (:599)
    let mut path: Vec<String> = Vec::new();
    // JS: switch (relatedValueIndex) — the default FALLS THROUGH to case 0
    //     (`default: case 0:` :740-741); an UNKNOWN index hits default too.
    match related_value_index {
        // JS: case 1: Getting the exact parent element (:744-749).
        1 => {
            // JS: if (!isValidNode(selectedElement.parentNode)) { return null; }
            //     (:745 — per-site parent read 1).
            if !is_valid_node(get_parent_node(selected_element)) {
                return None;
            }
            // JS: traverse(selectedElement.parentNode, 0, path); (:748 — read 2).
            traverse(get_parent_node(selected_element), 0, &mut path);
        }
        // JS: case 2: Getting the type of selected element with same exact parent
        //     (:750-757).
        2 => {
            path.push(get_identification(selected_element, 2));
            // JS: if (isValidNode(selectedElement.parentNode)) { (:753 — read 1)
            if is_valid_node(get_parent_node(selected_element)) {
                // JS: path.push(" > "); (:754)
                path.push(PATH_SEPARATOR.to_string());
                // JS: path.push(getIdentification(selectedElement.parentNode, 0));
                //     (:755 — read 2; the leading-separator quirk family — probe U9b)
                path.push(get_identification(get_parent_node(selected_element), 0));
            }
        }
        // JS: case 3: Getting the same type of selected element with same parent type
        //     (:758-765).
        3 => {
            path.push(get_identification(selected_element, 2));
            // JS: if (isValidNode(selectedElement.parentNode)) { (:761 — read 1)
            if is_valid_node(get_parent_node(selected_element)) {
                // JS: path.push(" > "); (:762)
                path.push(PATH_SEPARATOR.to_string());
                // JS: path.push(getIdentification(selectedElement.parentNode, 2));
                //     (:763 — read 2 — the specifity 2, NOT 0!)
                path.push(get_identification(get_parent_node(selected_element), 2));
            }
        }
        // JS: case 4: Getting the same type of selected element (:766-769).
        4 => {
            path.push(get_identification(selected_element, 2));
        }
        // JS: case 5: Getting the same type of the parent (:770-776).
        5 => {
            // JS: if (!isValidNode(selectedElement.parentNode)) { return null; }
            //     (:772 — read 1)
            if !is_valid_node(get_parent_node(selected_element)) {
                return None;
            }
            // JS: path.push(getIdentification(selectedElement.parentNode, 2));
            //     (:775 — read 2)
            path.push(get_identification(get_parent_node(selected_element), 2));
        }
        // JS: case 6: Get any element with same parent (:777-786).
        6 => {
            // JS: if (!isValidNode(selectedElement.parentNode)) { return null; }
            //     (:779 — read 1)
            if !is_valid_node(get_parent_node(selected_element)) {
                return None;
            }
            // JS: path.push("*"); (:783)
            path.push(PATH_WILD_CARD.to_string());
            // JS: path.push(" > "); (:784)
            path.push(PATH_SEPARATOR.to_string());
            // JS: traverse(selectedElement.parentNode, 0, path); (:785 — read 2).
            traverse(get_parent_node(selected_element), 0, &mut path);
        }
        // JS: case 7: Getting elements with similar classes (:787-790).
        7 => {
            // JS: path.push(getIdentification(selectedElement, 1)); (:789 —
            //     the specifity 1: id yes, classes no).
            path.push(get_identification(selected_element, 1));
        }
        // JS: default: case 0: return findBestExactSelector(selectedElement,
        //     document); (:740-742) — the Q0607 DONE callee through the
        //     BARE seam (the 2-arg JS call shape; the host wires the
        //     lambda supply — the integration-phase concern).
        _ => {
            return find_best_exact_selector(selected_element, document);
        }
    }
    // JS: return build(path); (:793) — the Q0606 DONE callee through the
    //     seam (the reversed-join; the result may be "" — probe U9 family).
    Some(build(&path))
}
