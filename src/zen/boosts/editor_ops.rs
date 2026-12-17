// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure data carrier of the observed chain `openerWindow.gZenThemePicker`
/// (`ZenBoostsEditor.mjs:66-68`). Field names observed; the carrier type
/// guarantees the chain level exists — JavaScript throws a `TypeError` when
/// the opener window or the theme picker is absent (no `?.` guards observed;
/// recorded: no fabricated absence semantics). No opener-window, no DOM,
/// no FFI fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenerThemePicker {
    /// Clean-room port: The observed leaf `isDarkMode`. Type `bool` recorded as inference: naming convention plus the sibling canonical position Q1637
    /// details: archive/FINDINGS_early_per_function.md.
    pub is_dark_mode: bool,
}

/// Clean-room `get isDarkMode()` of the boosts editor. Original `src/zen/boosts/ZenBoostsEditor.mjs:66-68` (Q0441,Q1637)
/// details: archive/FINDINGS_early_per_function.md.
#[must_use]
pub fn is_dark_mode(opener_theme_picker: &OpenerThemePicker) -> bool {
    opener_theme_picker.is_dark_mode
}

/// Clean-room `onInspectorButtonPressed()`. Original `src/zen/boosts/ZenBoostsEditor.mjs:641-643`
/// details: FUNCTIONS.md (on_inspector_button_pressed).
pub fn on_inspector_button_pressed(send_query: impl FnOnce()) {
    send_query();
}

/// Clean-room `onClosePressed()`. Original `src/zen/boosts/ZenBoostsEditor.mjs:1573-1575`
/// details: FUNCTIONS.md (on_close_pressed).
pub fn on_close_pressed(close_window: impl FnOnce()) {
    close_window();
}

/// Observed generic font-family labels — the
/// `nsZenBoostEditor.GENERIC_FONT_LABELS` static field
/// (`ZenBoostsEditor.mjs:440-448`). Embedded as observed data (a static
/// field is not a separate function position — the audit captures
/// functions); `resolve_font_slot` reads it exactly as the original reads
/// the static. The six keys are verbatim from the source.
const GENERIC_FONT_LABELS: [&str; 6] = [
    "system-ui",
    "sans-serif",
    "serif",
    "monospace",
    "cursive",
    "fantasy",
];

/// Clean-room `resolveFontSlot(slot, installed)`. Original `src/zen/boosts/ZenBoostsEditor.mjs:431-439` (Q0461)
/// details: archive/FINDINGS_batches_B033.md.
#[must_use]
pub fn resolve_font_slot(slot: &[&str], installed: &[&str]) -> Option<String> {
    for &candidate in slot {
        if GENERIC_FONT_LABELS.contains(&candidate) || installed.contains(&candidate) {
            return Some(candidate.to_string());
        }
    }
    slot.last().map(|last| last.to_string())
}

/// Clean-room `toXY` — the polar-to-cartesian local helper of `updateArcFill` (Q0486)
/// details: archive/FINDINGS_batches_B006-B015.md.
#[must_use]
pub fn to_xy(deg: f64, ra: f64, cx: f64, cy: f64) -> (f64, f64) {
    let rad = ((deg - 90.0) * std::f64::consts::PI) / 180.0;
    (cx + ra * rad.cos(), cy + ra * rad.sin())
}

/// Observed query-message literal (`ZenBoostsEditor.mjs:617`).
pub const PICKER_MODE_TOGGLE_QUERY: &str = "ZenBoost:TogglePickerMode";

/// Clean-room `async onPickerButtonPressed()` (`ZenBoostsEditor.mjs:616-619`, Q0469)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn on_picker_button_pressed(send_query: impl FnOnce(&str), focus_opener_window: impl FnOnce()) {
    send_query(PICKER_MODE_TOGGLE_QUERY);
    focus_opener_window();
}

/// Observed query-message literal (`ZenBoostsEditor.mjs:604`, `:610` —
/// the button pair; the picker sibling constant sits at `:75`).
pub const ZAP_MODE_TOGGLE_QUERY: &str = "ZenBoost:ToggleZapMode";

/// Observed `mode` payload values (`ZenBoostsEditor.mjs:604` `"zap"`,
/// `:611` `"focus"`; the DEFAULT_ZAP_MODE child-side default is a
/// different position).
const TOGGLE_MODE_ZAP: &str = "zap";
const TOGGLE_MODE_FOCUS: &str = "focus";

/// Observed payload object `{ mode }` sent by the button pair
/// (`ZenBoostsEditor.mjs:604`, `:610-612`). Only the one observed
/// field is carried; no other members are fabricated (the
/// ZapSelectorAddPayload four-member precedent shapes the same way).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleZapModePayload<'a> {
    /// Observed field `mode` (`"zap"` at `:604`, `"focus"` at `:611`).
    pub mode: &'a str,
}

/// Clean-room `async onZapButtonPressed()` (`ZenBoostsEditor.mjs:603-607`,
/// Q0470): sends the toggle-zap query with payload `{ mode: "zap" }`,
/// THEN focuses the opener window (observed order). ASYNC-NO-AWAIT
/// QUIRK (recorded, not fixed): the method is declared `async` but
/// never awaits — the two side effects are synchronous and the
/// returned promise resolves after them (probe P3). SEAMS:
/// `send_query` ← `this.zenBoostsParent.sendQuery(name, data)` (the
/// payload-carrying shape is the child_ops `add_zap_selector`
/// precedent); `focus_opener_window` ← `this.openerWindow.focus()`
/// (the on_picker_button_pressed sibling precedent, Q0469 — the port
/// shape mirrors it exactly; the async keyword does not change the
/// synchronous body). Probe pins (/tmp/opencode/b102_probe.js P1/P3;
/// Node v24 host-language reimplementation; NOT original-code runs).
pub fn on_zap_button_pressed(
    send_query: impl FnOnce(&str, ToggleZapModePayload),
    focus_opener_window: impl FnOnce(),
) {
    // JS: this.zenBoostsParent.sendQuery("ZenBoost:ToggleZapMode", { mode: "zap" });
    send_query(
        ZAP_MODE_TOGGLE_QUERY,
        ToggleZapModePayload {
            mode: TOGGLE_MODE_ZAP,
        },
    );
    // JS: this.openerWindow.focus();
    focus_opener_window();
}

/// Clean-room `async onFocusButtonPressed()` (`ZenBoostsEditor.mjs:609-614`,
/// Q0471): the button-pair sibling of `onZapButtonPressed` — the
/// SAME query message with payload `{ mode: "focus" }` (multi-line
/// literal `:610-612`), then the opener focus. Same async-no-await
/// quirk (probe P2/P3). Probe pins (/tmp/opencode/b102_probe.js P2;
/// Node v24 host-language reimplementation; NOT original-code runs).
pub fn on_focus_button_pressed(
    send_query: impl FnOnce(&str, ToggleZapModePayload),
    focus_opener_window: impl FnOnce(),
) {
    // JS: this.zenBoostsParent.sendQuery("ZenBoost:ToggleZapMode", { mode: "focus" });
    send_query(
        ZAP_MODE_TOGGLE_QUERY,
        ToggleZapModePayload {
            mode: TOGGLE_MODE_FOCUS,
        },
    );
    // JS: this.openerWindow.focus();
    focus_opener_window();
}

/// Opaque carrier of the observed click `event` argument
/// (`ZenBoostsEditor.mjs:1403`). The DOM event shape is not observed at
/// this position — opaque carrier (B026 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontClickEvent;

/// Clean-room `onFontButtonClick(event)` (`ZenBoostsEditor.mjs:1403-1406`, Q0502; doc comment `:1398-1402`: "Handles font button clicks to change
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn on_font_button_click(
    event: &FontClickEvent,
    get_font_data: impl FnOnce(&FontClickEvent) -> Option<String>,
    on_font_change: impl FnOnce(&str),
) {
    let font = get_font_data(event).unwrap_or_default();
    on_font_change(&font);
}

/// Clean-room `onFontDropdownSelect(event)`. Original `src/zen/boosts/ZenBoostsEditor.mjs:1413-1416` (Q0506, JSDoc `:1409-1412`): the handler reads `event.target` (the font dropdown — "The change event from the font dropdown") and delegates to `this.onFontChange(select.value)` — the select extraction and the NOT_STARTED `onFontChange` are caller seams (on_close_pressed precedent; the sibling on_font_button_click Q0502 sits directly above).
pub fn on_font_dropdown_select(select_value: &str, on_font_change: impl FnOnce(&str)) {
    on_font_change(select_value);
}

/// Clean-room `get linkedBrowser()` getter. Original
/// `src/zen/boosts/ZenBoostsEditor.mjs:86-91` (Q0451, JSDoc `:83-85`
/// "@returns {MozBrowser} The browser showing the boosted page"):
/// `this.editorWindow.browser ?? this.openerWindow.gBrowser.selectedTab.linkedBrowser`
/// — the FIRST non-nullish value wins (probe P4a short-circuit: the
/// fallback chain is NOT evaluated when the first value is present;
/// P4b/P4c: null AND undefined both fall through; P5: falsy-but-
/// non-nullish values (0, "") are KEPT — `??`, not `||`). The getter
/// becomes a plain function (the queue position); the browser carrier
/// is the GENERIC `<B>` — the concrete MozBrowser element type is DOM
/// infrastructure, deferred (Q2490/Q2491 family; the update_highlight
/// `<S>` precedent); the fallback-chain resolution (the
/// gBrowser.selectedTab.linkedBrowser walk) is caller-side, and the
/// JS short-circuit laziness of that chain is a caller-side decision
/// (the port receives resolved values). Probe pins
/// (/tmp/opencode/b102_probe.js P4/P5; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn linked_browser<B>(editor_browser: Option<B>, selected_browser: B) -> B {
    // JS: this.editorWindow.browser ?? <fallback chain>
    editor_browser.unwrap_or(selected_browser)
}

/// Pure data carrier of the observed writes to `currentBoostData`
/// performed by `onCodeEditorChange` (Q0461): `customCSS` (the editor
/// text, `:335`) and `changeWasMade` (the `true` literal, `:336`).
/// Only the two written members are carried — the full
/// `currentBoostData` object shape is NOT observed at this position
/// (the carrier-scoping convention; the sibling reads at `:227`/`:283`
/// are different positions). The two property writes bundle into one
/// seam call (plain-property writes have no observable interleaving).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoostDataWrite {
    /// Observed member `customCSS` — the editor text (`:335`).
    pub custom_css: String,
    /// Observed member `changeWasMade` — always `true` here (`:336`).
    pub change_was_made: bool,
}

/// Clean-room `onCodeEditorChange()`. Original
/// `src/zen/boosts/ZenBoostsEditor.mjs:334-339` (Q0461): reads the
/// code-editor text, writes it to `currentBoostData.customCSS`, sets
/// `changeWasMade = true`, then `onUpdateCodeButtonVisual()` and
/// `updateCurrentBoost()` (observed order). SEAMS: `get_text` ←
/// `this.editorWindow._editor.getText()`; `apply_boost_data_write` ←
/// the two `currentBoostData` member writes (BoostDataWrite carrier);
/// `update_code_button_visual` ← `this.onUpdateCodeButtonVisual()`
/// (Q0462 NOT_STARTED — s5, DOM getElementById); `update_current_boost`
/// ← `this.updateCurrentBoost()` (Q0509 NOT_STARTED — s8) — both
/// seams per the unported-covering rule. Probe pins
/// (/tmp/opencode/b102_probe.js P6/P7; Node v24 host-language
/// reimplementation; NOT original-code runs): P6 order
/// getText→write→visual→update + the written values; P7 the empty
/// text flows as empty and changeWasMade is ALWAYS true.
pub fn on_code_editor_change(
    get_text: impl FnOnce() -> String,
    apply_boost_data_write: impl FnOnce(BoostDataWrite),
    update_code_button_visual: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) {
    // JS: this.currentBoostData.customCSS = this.editorWindow._editor.getText();
    let text = get_text();
    // JS: this.currentBoostData.changeWasMade = true; — the two writes
    // bundle into the carrier seam (see BoostDataWrite note).
    apply_boost_data_write(BoostDataWrite {
        custom_css: text,
        change_was_made: true,
    });
    // JS: this.onUpdateCodeButtonVisual();
    update_code_button_visual();
    // JS: this.updateCurrentBoost();
    update_current_boost();
}

// --- Q0455: killOtherEditorInstances (ZenBoostsEditor.mjs:201) ---

/// Clean-room port: the editor-instance kill broadcast
/// (`killOtherEditorInstances`, `src/zen/boosts/ZenBoostsEditor.mjs:201-203`,
/// Q0455). One-shot notification: `Services.obs.notifyObservers(null,
/// "zen-boosts-kill-editor")` — the SUBJECT is the literal NULL (NOT
/// undefined — the port passes `None`; probe K1), the TOPIC is the
/// port-owned VERBATIM literal «zen-boosts-kill-editor»; NO return
/// value (JS undefined); ZERO input surface (the method takes
/// NOTHING — the «only one editor instance» policy lives OUTSIDE
/// this unit). Probe b169_probe.js K1–K4, P-K.
pub fn kill_other_editor_instances(notify_observers: impl FnOnce(Option<u64>, &str)) {
    // JS: Services.obs.notifyObservers(null, "zen-boosts-kill-editor");
    notify_observers(None, "zen-boosts-kill-editor");
}

// --- B207: the picker family (ZenBoostsEditor.mjs :636/:657/:666/:674)
// --- — Q0474/Q0477/Q0478/Q0479. The add/remove pair shares the
// --- #pickerObserverAdded flag + the VERBATIM topic
// --- "selector-picker-picked" (the guards are EXACT MIRRORS).

/// Clean-room port: the disable-all-pickers broadcaster
/// (`disableAllPickers()` — `src/zen/boosts/ZenBoostsEditor.mjs:636`,
/// Q0474 — size 4): `Services.obs.notifyObservers(null,
/// "zen-boosts-disable-zap"); Services.obs.notifyObservers(null,
/// "zen-boosts-disable-picker");` — TWO notify legs in the JS
/// statement order (probe P1 witness: zap BEFORE picker — the two
/// VERBATIM topics differ by the suffix only); the subject is the
/// literal NULL (host-side — the seam receives `None`, the
/// kill_other_editor_instances shape); no return value.
pub fn disable_all_pickers(mut notify_observers: impl FnMut(Option<u64>, &str)) {
    // JS: Services.obs.notifyObservers(null, "zen-boosts-disable-zap");
    // — FIRST leg; the topic literal is VERBATIM.
    notify_observers(None, "zen-boosts-disable-zap");
    // JS: Services.obs.notifyObservers(null, "zen-boosts-disable-picker");
    // — SECOND leg.
    notify_observers(None, "zen-boosts-disable-picker");
}

/// Clean-room port: the picker-button visual updater
/// (`onUpdatePickerButtonVisual()` — `src/zen/boosts/ZenBoostsEditor.mjs:657`,
/// Q0477 — size 8): `const pickerButton = this.doc.getElementById
/// ("zen-boost-css-picker"); const selectEnabled = await
/// this.zenBoostsParent.sendQuery("ZenBoost:SelectorPickerModeEnabled");
/// pickerButton.setAttribute("enabled", selectEnabled ? "true" :
/// "false");` — the async await is host-side (the port orchestrates
/// the THREE legs synchronously: get → query → set; probe P2 order
/// witness); the element id + the query topic + the attribute name +
/// the "true"/"false" STRINGS (NOT bools — probe P2: typeof string)
/// are VERBATIM port literals; the doc resolution is host-side (the
/// seam IS the resolved handle — the JS would THROW on a null result;
/// the port's contract makes the handle a host-side precondition,
/// recorded here, not fabricated as a skip).
pub fn on_update_picker_button_visual(
    get_element_by_id: impl FnOnce(&str) -> u64,
    send_query: impl FnOnce(&str) -> bool,
    set_attribute: impl FnOnce(u64, &str, &str),
) {
    // JS: const pickerButton = this.doc.getElementById
    // ("zen-boost-css-picker"); — FIRST leg; the id is VERBATIM.
    let button = get_element_by_id("zen-boost-css-picker");
    // JS: const selectEnabled = await this.zenBoostsParent.sendQuery
    // ("ZenBoost:SelectorPickerModeEnabled"); — SECOND leg (the
    // await completes host-side; the topic is VERBATIM).
    let select_enabled = send_query("ZenBoost:SelectorPickerModeEnabled");
    // JS: pickerButton.setAttribute("enabled", selectEnabled ?
    // "true" : "false"); — THIRD leg; the attribute name + the
    // STRING values are VERBATIM.
    set_attribute(
        button,
        "enabled",
        if select_enabled { "true" } else { "false" },
    );
}

/// Clean-room port: the picker-observer installer
/// (`#addPickerObserver()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/boosts/ZenBoostsEditor.mjs:666`, Q0478 —
/// size 7): `if (this.#pickerObserverAdded) { return; }
/// Services.obs.addObserver(this, "selector-picker-picked");
/// this.#pickerObserverAdded = true;` — the GUARD is the idempotence
/// check (probe P3 witness: added=true → SILENT; added=false → the
/// addObserver leg + the flag write); the topic is VERBATIM
/// "selector-picker-picked"; the flag read is the injected bool
/// input, the flag write is the injected closure (the B205
/// preference-shape).
pub fn add_picker_observer(
    added: bool,
    add_observer: impl FnOnce(&str),
    mark_added: impl FnOnce(),
) {
    // JS: if (this.#pickerObserverAdded) { return; } — the guard
    // skips the SECOND time in (idempotence).
    if added {
        return;
    }
    // JS: Services.obs.addObserver(this, "selector-picker-picked");
    // — the subscription leg; the topic is VERBATIM.
    add_observer("selector-picker-picked");
    // JS: this.#pickerObserverAdded = true; — the flag write.
    mark_added();
}

/// Clean-room port: the picker-observer remover
/// (`#removePickerObserver()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/boosts/ZenBoostsEditor.mjs:674`, Q0479 —
/// size 7): `if (!this.#pickerObserverAdded) { return; }
/// Services.obs.removeObserver(this, "selector-picker-picked");
/// this.#pickerObserverAdded = false;` — the EXACT MIRROR guard of
/// add_picker_observer (probe P4 witness: the guards are opposite on
/// the shared flag; the SAME VERBATIM topic "selector-picker-picked").
pub fn remove_picker_observer(
    added: bool,
    remove_observer: impl FnOnce(&str),
    mark_removed: impl FnOnce(),
) {
    // JS: if (!this.#pickerObserverAdded) { return; } — the mirror
    // guard skips when the observer was never added.
    if !added {
        return;
    }
    // JS: Services.obs.removeObserver(this, "selector-picker-picked");
    // — the unsubscription leg; the topic is VERBATIM (same as add).
    remove_observer("selector-picker-picked");
    // JS: this.#pickerObserverAdded = false; — the flag write.
    mark_removed();
}

// --- B209: the editor UI utility family (ZenBoostsEditor.mjs :75/:344/
// --- :867/:299) — Q0450/Q0462/Q0490/Q0459. DEFERRED (QUESTIONS.md #7):
// --- Q0453 uninit (canon occupied ×2 — media + sessionstore ports).

/// Clean-room port: the ZenBoosts actor getter
/// (`get zenBoostsParent()` — `src/zen/boosts/ZenBoostsEditor.mjs:75`,
/// Q0450 — size 7): `const actor = this.linkedBrowser.browsingContext
/// .currentWindowGlobal.getActor("ZenBoosts"); return actor;` — the
/// chain resolution is host-side (the seam IS the resolved actor
/// handle — the documented-forwarding shape); the port carries the
/// VERBATIM actor name "ZenBoosts" (probe P1 witness: the seam
/// receives it; the handle forwards unchanged). The B206
/// downloads_list_wrapper shape (literal-in-port + forwarder).
pub fn zen_boosts_parent(get_actor: impl FnOnce(&str) -> u64) -> u64 {
    // JS: ...currentWindowGlobal.getActor("ZenBoosts"); — the actor
    // name literal is VERBATIM (PascalCase, no separator).
    get_actor("ZenBoosts")
}

/// Clean-room port: the code-button visual updater
/// (`onUpdateCodeButtonVisual()` — `src/zen/boosts/ZenBoostsEditor.mjs:344`,
/// Q0462 — size 5): `const button = this.doc.getElementById
/// ("zen-boost-code"); const hasCode = Boolean(this.currentBoostData?
/// .customCSS?.trim()); button.setAttribute("enabled", hasCode ?
/// "true" : "false");` — SYNC (NO await — DISTINCT from the B207
/// onUpdatePickerButtonVisual async form; the port orchestrates the
/// TWO legs get → set); the hasCode TRIM + emptiness logic IS
/// port-side (probe P2: null/undefined/empty/whitespace-only all
/// FALSE; any non-empty trimmed text TRUE — the JS Boolean of a
/// trimmed string); the element id + the attribute name + the
/// "true"/"false" STRINGS are VERBATIM (the same string literals as
/// the B207 picker port — the sibling visual updaters).
pub fn on_update_code_button_visual(
    get_element_by_id: impl FnOnce(&str) -> u64,
    custom_css: Option<&str>,
    set_attribute: impl FnOnce(u64, &str, &str),
) {
    // JS: const button = this.doc.getElementById("zen-boost-code");
    // — FIRST leg; the id literal is VERBATIM (hyphenated).
    let button = get_element_by_id("zen-boost-code");
    // JS: const hasCode = Boolean(this.currentBoostData?.customCSS
    // ?.trim()); — the TRIM + emptiness test (None stands for the
    // null/undefined chain break; the empty trimmed string is
    // falsy).
    let has_code = custom_css
        .map(str::trim)
        .is_some_and(|trimmed| !trimmed.is_empty());
    // JS: button.setAttribute("enabled", hasCode ? "true" : "false");
    // — SECOND leg; the attr name + the STRING values are VERBATIM.
    set_attribute(button, "enabled", if has_code { "true" } else { "false" });
}

/// Clean-room port: the advanced-color-options popup opener
/// (`openAdvancedColorOptions(event)` — `src/zen/boosts/ZenBoostsEditor
/// .mjs:867`, Q0490 — size 6): `const panel = this.doc.getElementById
/// ("zen-boost-advanced-color-options-panel"); panel.openPopup
/// (event.target, "bottomcenter topcenter", 0, 2);` — the TWO legs
/// (get → openPopup) with THREE VERBATIM literals (the panel id, the
/// anchor string "bottomcenter topcenter", the numeric offsets 0/2 —
/// probe P3: all three reach the seams); the event.target is the
/// injected handle (the host resolves the DOM event).
pub fn open_advanced_color_options(
    target: u64,
    get_element_by_id: impl FnOnce(&str) -> u64,
    open_popup: impl FnOnce(u64, u64, &str, u64, u64),
) {
    // JS: const panel = this.doc.getElementById("zen-boost-advanced-
    // color-options-panel"); — FIRST leg; the id literal is VERBATIM
    // (hyphenated, five segments).
    let panel = get_element_by_id("zen-boost-advanced-color-options-panel");
    // JS: panel.openPopup(event.target, "bottomcenter topcenter",
    // 0, 2); — SECOND leg; the anchor + the offsets are VERBATIM.
    open_popup(panel, target, "bottomcenter topcenter", 0, 2);
}

/// Clean-room port: the code inserter
/// (`insertCode(code)` — `src/zen/boosts/ZenBoostsEditor.mjs:299`,
/// Q0459 — size 10): `if (!code) { code = ""; } const cm =
/// this.editorWindow._editor.codeMirror; const cursor = cm.getCursor();
/// cm.replaceRange(code, cursor); cm.focus();` — the FALSY
/// normalization IS port-side logic (probe P4 witness: a NULL/
/// undefined/EMPTY code becomes "" BEFORE replaceRange — the empty
/// string passes through as-is); the codeMirror resolution is
/// host-side; the THREE-leg order (getCursor → replaceRange → focus)
/// is port-side (order witness).
pub fn insert_code(
    code: Option<&str>,
    get_cursor: impl FnOnce() -> u64,
    replace_range: impl FnOnce(&str, u64),
    focus: impl FnOnce(),
) {
    // JS: if (!code) { code = ""; } — the falsy normalization
    // (null/undefined/empty all yield the empty string).
    let effective = match code {
        Some(c) if !c.is_empty() => c,
        _ => "",
    };
    // JS: const cursor = cm.getCursor(); — FIRST leg (the cursor
    // handle; the { line, ch } shape is host-side).
    let cursor = get_cursor();
    // JS: cm.replaceRange(code, cursor); — SECOND leg (the EFFECTIVE
    // code + the cursor handle).
    replace_range(effective, cursor);
    // JS: cm.focus(); — THIRD leg.
    focus();
}
