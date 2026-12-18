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
/// (Q0462 — DONE, B209: the DOM getElementById body now lives in this
/// file's tail); `update_current_boost` ← `this.updateCurrentBoost()`
/// (Q0509 — DONE, B210: this file's tail) — the seams followed the
/// unported-covering rule when this port was written; the status
/// refresh lands here (B210 housekeeping). Probe pins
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

// --- B210: the boost-data lifecycle family (ZenBoostsEditor.mjs
// --- :508/:1256/:1474/:1486/:1596/:1711) — Q0466/Q0500/Q0509/
// --- Q0510/Q0515/Q0518 — six ports (editor_ops.rs tail; top-level
// --- pub fn — the B209 precedent). All six names free repo-wide
// --- (collision scan 0); one definition each in the original.

/// Clean-room port: the font-list fetcher
/// (`fetchFontList()` — `src/zen/boosts/ZenBoostsEditor.mjs:508`,
/// Q0466 — size 7): `const enumerator = Cc
/// ["@mozilla.org/gfx/fontenumerator;1"].createInstance(Ci
/// .nsIFontEnumerator); return enumerator.EnumerateFonts(null, null);`
/// — the port carries the VERBATIM contract id
/// «@mozilla.org/gfx/fontenumerator;1» (the ONLY literal here — the
/// Ci interface is a type-level host detail); the `EnumerateFonts`
/// call takes the resolved enumerator handle; the TWO NULL arguments
/// and the font-list shape are host-side (probe P1: the id literal
/// reaches the seam; the resolved list forwards unchanged).
pub fn fetch_font_list(
    create_enumerator: impl FnOnce(&str) -> u64,
    enumerate_fonts: impl FnOnce(u64) -> Vec<String>,
) -> Vec<String> {
    // JS: Cc["@mozilla.org/gfx/fontenumerator;1"].createInstance(...);
    // — the contract id literal is VERBATIM (semicolon + trailing 1).
    let enumerator = create_enumerator("@mozilla.org/gfx/fontenumerator;1");
    // JS: return enumerator.EnumerateFonts(null, null); — the nulls
    // and the list shape are host-side; the handle forwards.
    enumerate_fonts(enumerator)
}

/// Clean-room port: the smart-invert toggle
/// (`onToggleInvert(userAction = true)` — `src/zen/boosts/ZenBoostsEditor
/// .mjs:1256`, Q0500 — size 10): `this.currentBoostData.smartInvert =
/// !this.currentBoostData.smartInvert; if (userAction) {
/// this.currentBoostData.changeWasMade = true; }
/// this.updateButtonToggleVisuals(); this.updateCurrentBoost();` —
/// the NEGATION and the CONDITIONAL flag write are port-side logic
/// (probe P2: four corners — negate both ways; the flag becomes true
/// ONLY under a user action, otherwise it is UNTOUCHED); the JS
/// DEFAULT PARAMETER `userAction = true` maps to
/// `Option<bool>::unwrap_or(true)` (None = the default); the TWO
/// trailing legs run in order (visuals → updateCurrentBoost); the
/// written pair (nextSmartInvert, nextChangeWasMade) is RETURNED for
/// the host to apply (the state-carrier convention in tuple form).
pub fn on_toggle_invert(
    smart_invert: bool,
    change_was_made: bool,
    user_action: Option<bool>,
    update_button_toggle_visuals: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> (bool, bool) {
    // JS: this.currentBoostData.smartInvert = !this.currentBoostData
    // .smartInvert; — the negation IS port-side logic.
    let next_smart_invert = !smart_invert;
    // JS: if (userAction) { this.currentBoostData.changeWasMade =
    // true; } — the DEFAULT userAction=true; the flag write is
    // conditional (no action → the member keeps its value).
    let next_change_was_made = if user_action.unwrap_or(true) {
        true
    } else {
        change_was_made
    };
    // JS: this.updateButtonToggleVisuals(); — FIRST trailing leg.
    update_button_toggle_visuals();
    // JS: this.updateCurrentBoost(); — SECOND trailing leg.
    update_current_boost();
    (next_smart_invert, next_change_was_made)
}

/// Clean-room port: the current-boost writer
/// (`updateCurrentBoost()` — `src/zen/boosts/ZenBoostsEditor.mjs:1474`,
/// Q0509 — size 8): `const boost = gZenBoostsManager
/// .loadBoostFromStore(this.boostInfo.domain, this.boostInfo.id);
/// boost.boostEntry.boostData = this.currentBoostData;
/// gZenBoostsManager.updateBoost(boost);` — the THREE-leg order
/// (load → write → commit) is port-side (probe P3 witness); the
/// domain/id pair forwards to the store-load seam; the boost-data
/// handle is the injected `currentBoostData`; the member write
/// `boost.boostEntry.boostData = ...` bundles into the write seam
/// (the carrier convention — plain-member writes have no observable
/// interleaving).
pub fn update_current_boost(
    domain: &str,
    boost_id: &str,
    boost_data: u64,
    load_boost_from_store: impl FnOnce(&str, &str) -> u64,
    write_boost_data: impl FnOnce(u64, u64),
    update_boost: impl FnOnce(u64),
) {
    // JS: const boost = gZenBoostsManager.loadBoostFromStore(...);
    // — FIRST leg (the store-load with the domain/id pair).
    let boost = load_boost_from_store(domain, boost_id);
    // JS: boost.boostEntry.boostData = this.currentBoostData; —
    // SECOND leg (the member write; the handle flows from leg one).
    write_boost_data(boost, boost_data);
    // JS: gZenBoostsManager.updateBoost(boost); — THIRD leg (commit).
    update_boost(boost);
}

/// Clean-room port: the boost deleter
/// (`deleteBoost()` — `src/zen/boosts/ZenBoostsEditor.mjs:1486`,
/// Q0510 — size 10): `const boost = gZenBoostsManager
/// .loadBoostFromStore(this.boostInfo.domain, this.boostInfo.id);
/// gZenBoostsManager.deleteBoost(boost); this.currentBoostData =
/// null; this.editorWindow.close();` — the FOUR-leg order (load →
/// delete → clear → close) is port-side (probe P4 witness); the
/// `currentBoostData = null` write bundles into the clear seam (the
/// carrier convention); the editor-window close is the final leg.
/// The load seam shape MATCHES update_current_boost (sibling
/// load→*→commit pattern — the family pin in the test binary).
pub fn delete_boost(
    domain: &str,
    boost_id: &str,
    load_boost_from_store: impl FnOnce(&str, &str) -> u64,
    delete_boost_from_store: impl FnOnce(u64),
    clear_current_boost_data: impl FnOnce(),
    close_editor_window: impl FnOnce(),
) {
    // JS: const boost = gZenBoostsManager.loadBoostFromStore(...);
    // — FIRST leg (the SAME store-load shape as update_current_boost).
    let boost = load_boost_from_store(domain, boost_id);
    // JS: gZenBoostsManager.deleteBoost(boost); — SECOND leg (the
    // deletion; the loaded handle flows through).
    delete_boost_from_store(boost);
    // JS: this.currentBoostData = null; — THIRD leg (the data clear).
    clear_current_boost_data();
    // JS: this.editorWindow.close(); — FOURTH leg (the window close).
    close_editor_window();
}

/// Clean-room port: the load-boost click handler
/// (`async onLoadBoostClick()` — `src/zen/boosts/ZenBoostsEditor
/// .mjs:1596`, Q0515 — size 8): `const data = await gZenBoostsManager
/// .importBoost(this.editorWindow); if (data) { this
/// .currentBoostData = data; this.updateAllVisuals();
/// this.windowImportAnimation(); }` — the ASYNC import resolution is
/// host-side (the B205 async precedent: the seam delivers the
/// RESOLVED handle; a falsy import result maps to None); the
/// TRUTHY GUARD is port-side (probe P5: None → SILENT — zero legs
/// run; Some(data) → the THREE-leg order set → visuals → anim);
/// the data handle flows verbatim into the set seam.
pub fn on_load_boost_click(
    imported_data: Option<u64>,
    set_current_boost_data: impl FnOnce(u64),
    update_all_visuals: impl FnOnce(),
    window_import_animation: impl FnOnce(),
) {
    // JS: const data = await gZenBoostsManager.importBoost(...);
    // — the await is host-side; falsy results arrive as None.
    // JS: if (data) { ... } — the truthy guard (probe P5 witness).
    if let Some(data) = imported_data {
        // JS: this.currentBoostData = data; — FIRST inner leg.
        set_current_boost_data(data);
        // JS: this.updateAllVisuals(); — SECOND inner leg.
        update_all_visuals();
        // JS: this.windowImportAnimation(); — THIRD inner leg.
        window_import_animation();
    }
}

/// Clean-room port: the boost resetter
/// (`resetBoost()` — `src/zen/boosts/ZenBoostsEditor.mjs:1711`,
/// Q0518 — size 6): `this.currentBoostData = gZenBoostsManager
/// .getEmptyBoostEntry().boostData; this.updateCurrentBoost();
/// this.updateAllVisuals();` — the empty-entry chain resolution is
/// host-side (the seam returns the RESOLVED `.boostData` handle —
/// the zen_boosts_parent forwarding shape); the FOUR-step order
/// (empty → set → updateCurrentBoost → updateAllVisuals) is
/// port-side (probe P6 witness).
pub fn reset_boost(
    get_empty_boost_data: impl FnOnce() -> u64,
    set_current_boost_data: impl FnOnce(u64),
    update_current_boost: impl FnOnce(),
    update_all_visuals: impl FnOnce(),
) {
    // JS: this.currentBoostData = gZenBoostsManager
    // .getEmptyBoostEntry().boostData; — the chain is host-side;
    // the seam yields the resolved empty boostData handle.
    let empty_data = get_empty_boost_data();
    // JS: (the assignment — the set leg of the order).
    set_current_boost_data(empty_data);
    // JS: this.updateCurrentBoost(); — THIRD step.
    update_current_boost();
    // JS: this.updateAllVisuals(); — FOURTH step.
    update_all_visuals();
}

// --- B248: the ZenBoostsEditor/ZenSelectorComponent clean-miss quartet
// --- (Q0473/Q0480/Q0499 here; Q0595 handle_page_change lives in selector_ops).

/// Clean-room port: the picker-picked callback
/// (`onPickerPickedCallback(cssSelector)` — `src/zen/boosts/ZenBoostsEditor.mjs:621`,
/// Q0473 — size 11): `this.disableAllPickers(); this.appendCode(`\n${cssSelector} {\n\n}`);
/// this.#removePickerObserver();` — the THREE-leg order (disable → append →
/// remove) is port-side (probe P1 witness); disableAllPickers ← the Q0474
/// DONE port and removePickerObserver ← the Q0479 DONE port (both wired
/// host-side as seams); appendCode ← the Q0460 queued method = a SEAM
/// receiving the CONSTRUCTED string — the template literal
/// `` `\n${cssSelector} {\n\n}` `` is VERBATIM port-side (the selector line
/// has NO leading whitespace — probe P2/P5 exact bytes; the interpolation is
/// port-side, the B247 is_valid_shared_domain template precedent).
pub fn on_picker_picked_callback(
    css_selector: &str,
    disable_all_pickers: impl FnOnce(),
    append_code: impl FnOnce(&str),
    remove_picker_observer: impl FnOnce(),
) {
    // JS: this.disableAllPickers(); — FIRST leg (Q0474 DONE — host wires).
    disable_all_pickers();
    // JS: this.appendCode(`\n${cssSelector} {\n\n}`); — SECOND leg; the
    // template is VERBATIM port-side: newline + selector + " {" + two
    // newlines + "}" (probe P2/P5 exact bytes).
    append_code(&format!("\n{} {{\n\n}}", css_selector));
    // JS: this.#removePickerObserver(); — THIRD leg (Q0479 DONE — host wires).
    remove_picker_observer();
}

/// Clean-room port: the picker-observer dispatcher
/// (`onUpdatePickerObserver(data)` — `src/zen/boosts/ZenBoostsEditor.mjs:682`,
/// Q0480 — size 11): `if (!data) { return; } if (data == "onenable") {
/// this.#addPickerObserver(); } else if (data == "ondisable") {
/// this.#removePickerObserver(); }` — the FALSY guard `!data` maps to the
/// seam Option<&str> (None = null/undefined → return; the empty-string
/// falsy case is NON-OBSERVABLE — probe U3: JS `!""` returns early, the
/// typed seam carries Some("") through to the two comparisons which are
/// both false → no leg either way, net identical); the two VERBATIM topics
/// "onenable"/"ondisable" are compared with `==` (string equality — probe
/// U7 case-sensitive); addPickerObserver ← the Q0478 DONE port,
/// removePickerObserver ← the Q0479 DONE port (both wired host-side as seams).
pub fn on_update_picker_observer(
    data: Option<&str>,
    add_picker_observer: impl FnOnce(),
    remove_picker_observer: impl FnOnce(),
) {
    // JS: if (!data) { return; } — the falsy guard; None = null/undefined.
    let data = match data {
        None => return,
        Some(d) => d,
    };
    // JS: if (data == "onenable") { this.#addPickerObserver(); } — VERBATIM.
    if data == "onenable" {
        add_picker_observer();
    } else if data == "ondisable" {
        // JS: else if (data == "ondisable") { this.#removePickerObserver(); }
        remove_picker_observer();
    }
}

/// Clean-room port: the color-boost enable/disable toggle
/// (`onToggleDisable(userAction = true)` — `src/zen/boosts/ZenBoostsEditor.mjs:1238`,
/// Q0499 — size 11): `this.currentBoostData.enableColorBoost =
/// !this.currentBoostData.enableColorBoost; if (userAction) {
/// this.currentBoostData.changeWasMade = true; } this.updateButtonToggleVisuals();
/// this.updateCurrentBoost();` — the SIBLING of on_toggle_invert (Q0500 DONE,
/// the SAME shape, the field enableColorBoost instead of smartInvert): the
/// NEGATION and the CONDITIONAL flag write are port-side logic (probe D1/D2:
/// negate both ways; the flag becomes true ONLY under a user action,
/// otherwise UNTOUCHED — D4/D5); the JS DEFAULT PARAMETER `userAction = true`
/// maps to `Option<bool>::unwrap_or(true)` (None = the default — probe D6);
/// the TWO trailing legs run in order (updateButtonToggleVisuals ← the Q0503
/// queued method = a SEAM; updateCurrentBoost ← the Q0509 DONE port wired
/// host-side); the written pair is RETURNED for the host to apply (the
/// on_toggle_invert tuple convention).
pub fn on_toggle_disable(
    enable_color_boost: bool,
    change_was_made: bool,
    user_action: Option<bool>,
    update_button_toggle_visuals: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> (bool, bool) {
    // JS: this.currentBoostData.enableColorBoost = !this.currentBoostData
    // .enableColorBoost; — the negation IS port-side logic.
    let next_enable_color_boost = !enable_color_boost;
    // JS: if (userAction) { this.currentBoostData.changeWasMade = true; } —
    // the DEFAULT userAction=true; the flag write is conditional (no action
    // → the member keeps its value).
    let next_change_was_made = if user_action.unwrap_or(true) {
        true
    } else {
        change_was_made
    };
    // JS: this.updateButtonToggleVisuals(); — FIRST trailing leg (Q0503 seam).
    update_button_toggle_visuals();
    // JS: this.updateCurrentBoost(); — SECOND trailing leg (Q0509 DONE — host wires).
    update_current_boost();
    (next_enable_color_boost, next_change_was_made)
}

// --- B250: the ZenBoostsEditor persistence quartet
// --- (Q0507/Q0514/Q0520/Q0522 — user-confirmed «Персистентность-квартет»).

/// Clean-room port: the font-family change handler
/// (`onFontChange(font)` — `src/zen/boosts/ZenBoostsEditor.mjs:1424`,
/// Q0507 — size 11): `if (this.currentBoostData.fontFamily == font) {
/// this.currentBoostData.fontFamily = ""; } else {
/// this.currentBoostData.fontFamily = font; } this.updateFontButtonVisuals();
/// this.currentBoostData.changeWasMade = true; this.updateCurrentBoost();` —
/// the SAME-FONT-CLEAR branch is port-side logic (the `==` comparison of the
/// two string operands — case-SENSITIVE, probe F3 «Arial» vs «arial» → SET;
/// F1 same → CLEAR to the VERBATIM ""; F7 empty==empty → clear no-op); the
/// undefined-fontFamily JS case (`undefined == font` → false → else-branch) is
/// ABSORBED by the typed `&str` seam (the carrier default "" via
/// getEmptyBoostEntry/updateAllVisuals ??= fill — non-observable at the seam);
/// changeWasMade=true is UNCONDITIONAL (contrast on_toggle_invert's
/// CONDITIONAL flag — probe F5/F5b: true on BOTH branches); the TWO trailing
/// legs run in order (updateFontButtonVisuals ← the Q0508 queued method = a
/// SEAM; updateCurrentBoost ← the Q0509 DONE port wired host-side); the
/// written pair is RETURNED for the host to apply (the on_toggle_invert tuple
/// convention). SEAM-WAITING BONUS: the B079 DONE ports on_font_dropdown_select
/// (Q0506 :171) and on_font_button_click (Q0502 :161) take `on_font_change:
/// impl FnOnce(&str)` — the host wires THIS port into those seams. The
/// returned `&str` borrows from the `font` parameter (the clear-branch `""`
/// is `&'static` and coerces — the E0106 disambiguation).
pub fn on_font_change<'a>(
    font_family: &str,
    font: &'a str,
    update_font_button_visuals: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> (&'a str, bool) {
    // JS: if (this.currentBoostData.fontFamily == font) { ... = ""; } else {
    // ... = font; } — the branch IS port-side logic; `==` on the two string
    // operands (probe F3 case-sensitive; F1/F7 clear-branch).
    let next_font_family = if font_family == font { "" } else { font };
    // JS: this.updateFontButtonVisuals(); — FIRST trailing leg (Q0508 seam).
    update_font_button_visuals();
    // JS: this.currentBoostData.changeWasMade = true; — UNCONDITIONAL write
    // (the tuple convention carries it; probe F5/F5b both branches true).
    // JS: this.updateCurrentBoost(); — SECOND trailing leg (Q0509 DONE — host wires).
    update_current_boost();
    (next_font_family, true)
}

/// Clean-room port: the save-boost click handler
/// (`async onSaveBoostClick()` — `src/zen/boosts/ZenBoostsEditor.mjs:1580`,
/// Q0514 — size 12): `const success = await gZenBoostsManager
/// .exportBoost(this.editorWindow, this.currentBoostData); if (success) {
/// this.openerWindow.gZenUIManager.showToast("zen-panel-ui-boosts-exported-message"); }`
/// — the MIRROR of on_load_boost_click (Q0515 DONE, the SAME async-resolution +
/// truthy-guard shape — probe S6/S7 family pin): the exportBoost (Q0569 queued)
/// await resolution is HOST-SIDE (the seam delivers the RESOLVED bool; the
/// B205 async precedent — falsy resolutions map to false, the non-bool falsy
/// cases are absorbed by the typed bool); the TRUTHY GUARD is port-side
/// (probe S2: false → SILENT — zero legs); the showToast leg carries the
/// VERBATIM l10n id "zen-panel-ui-boosts-exported-message" PORT-SIDE (the
/// openerWindow.gZenUIManager chain is host-side — the B241 set_zoom precedent:
/// chain + terminal call on one seam; probe S3/S5 exact bytes).
pub fn on_save_boost_click(export_success: bool, show_toast: impl FnOnce(&str)) {
    // JS: const success = await gZenBoostsManager.exportBoost(...);
    // — the await is host-side; falsy resolutions arrive as false.
    // JS: if (success) { ... } — the truthy guard (probe S2 witness).
    if export_success {
        // JS: this.openerWindow.gZenUIManager.showToast(
        //   "zen-panel-ui-boosts-exported-message"); — the chain is host-side;
        // the l10n id is VERBATIM port-side (probe S3/S5).
        show_toast("zen-panel-ui-boosts-exported-message");
    }
}

/// Clean-room port: the domain-boost loader
/// (`async loadBoost(domain)` — `src/zen/boosts/ZenBoostsEditor.mjs:1746`,
/// Q0520 — size 12): `const boost = gZenBoostsManager
/// .loadActiveBoostFromStore(domain); this.currentBoostData =
/// boost.boostEntry.boostData; this.boostInfo = { domain, id: boost.id };
/// gZenBoostsManager.saveBoostToStore(boost); await this.initCodeEditor();
/// this.updateAllVisuals();` — ONE seam resolves the single loadActiveBoostFromStore
/// call (the Q0541 DONE port chain, host-wired) PLUS its TWO property reads
/// (`boost.boostEntry.boostData`, `boost.id`) host-side (the registered_boost_for_domain
/// rideback precedent — member reads are host-side): the seam yields the resolved
/// TRIPLE (boost handle, boostData handle, id — the id is the UUID String, the
/// CreatedBoost.id shape); the null-resolve case (`boost.boostEntry` on null →
/// host-side TypeError) is documented NON-MODELLED (the JS crashes — the seam
/// contract assumes the resolved triple); the domain rides RAW (`Option<&str>` —
/// the falsy/null load-position precedent: the Q0541 console.error path is
/// host-side; probe L3/L3b — null and "" flow into the seam); the boostInfo
/// carrier write takes the RAW domain + the RESOLVED id (probe L2); the
/// saveBoostToStore leg receives the SAME handle (Q0551 DONE — host wires;
/// probe L4); the initCodeEditor await is HOST-SIDE (the Q0458 queued method =
/// a SEAM; the B239 async-timing convention; probe L5 — exactly once); the
/// SIX-step order (load → set data → set info → save → init → visuals) is
/// port-side (probe L1 witness; the reset_boost orchestrator shape).
pub fn load_boost(
    domain: Option<&str>,
    load_active_boost: impl FnOnce(Option<&str>) -> (u64, u64, String),
    set_current_boost_data: impl FnOnce(u64),
    set_boost_info: impl FnOnce(Option<&str>, String),
    save_boost_to_store: impl FnOnce(u64),
    init_code_editor: impl FnOnce(),
    update_all_visuals: impl FnOnce(),
) {
    // JS: const boost = gZenBoostsManager.loadActiveBoostFromStore(domain);
    // — ONE call + the two property reads RESOLVED host-side as the triple
    // (handle, boostData, id); the null-resolve crash is host-side (documented).
    let (boost_handle, boost_data, boost_id) = load_active_boost(domain);
    // JS: this.currentBoostData = boost.boostEntry.boostData; — FIRST write leg.
    set_current_boost_data(boost_data);
    // JS: this.boostInfo = { domain, id: boost.id }; — SECOND write leg; the
    // domain is the RAW parameter, the id the RESOLVED UUID (probe L2).
    set_boost_info(domain, boost_id);
    // JS: gZenBoostsManager.saveBoostToStore(boost); — THIRD step (the initial
    // save registers the boost; the SAME handle flows — probe L4; Q0551 DONE).
    save_boost_to_store(boost_handle);
    // JS: await this.initCodeEditor(); — FOURTH step (the await is host-side;
    // Q0458 seam; probe L5 — exactly once).
    init_code_editor();
    // JS: this.updateAllVisuals(); — FIFTH step (Q0521 queued — seam).
    update_all_visuals();
}

/// Clean-room port: the conditional boost saver
/// (`saveBoost()` — `src/zen/boosts/ZenBoostsEditor.mjs:1831`, Q0522 — size 13):
/// `if (this.currentBoostData == null || !this.currentBoostData.changeWasMade) {
/// return; } const boost = gZenBoostsManager.loadBoostFromStore(this.boostInfo
/// .domain, this.boostInfo.id); boost.boostEntry.boostData = this
/// .currentBoostData; gZenBoostsManager.saveBoostToStore(boost);` — the GUARD
/// is the THREE-state model `Option<bool>` (None = the data null/undefined —
/// the loose `== null` covers BOTH, probe V1/V1b; Some(false) = the flag
/// falsy → `!changeWasMade` returns, probe V2; Some(true) = proceed, probe V3);
/// the non-bool falsy flag cases (0/""/undefined flag) are ABSORBED by the
/// typed seam (documented NON-OBSERVABLE); the domain/id ride RAW from the
/// boostInfo carrier (the load-position precedent — probe V4/V4b: null and ""
/// flow into the Q0540-equivalent seam); the write-back leg (the
/// `boost.boostEntry.boostData = this.currentBoostData` assignment — the w-seam
/// B240 convention) runs BEFORE the save leg (probe V5 order witness); the
/// guard is REACHABLE unguarded (the :556 call site — the :1725 site
/// pre-checks the SAME condition).
pub fn save_boost(
    change_state: Option<bool>,
    domain: Option<&str>,
    id: Option<&str>,
    load_boost_from_store: impl FnOnce(Option<&str>, Option<&str>) -> u64,
    set_boost_data: impl FnOnce(u64),
    save_boost_to_store: impl FnOnce(u64),
) {
    // JS: if (this.currentBoostData == null || !this.currentBoostData
    // .changeWasMade) { return; } — the three-state guard (probe V1–V3).
    if !matches!(change_state, Some(true)) {
        return;
    }
    // JS: const boost = gZenBoostsManager.loadBoostFromStore(this.boostInfo
    // .domain, this.boostInfo.id); — the RAW carrier members ride in (probe V4).
    let boost = load_boost_from_store(domain, id);
    // JS: boost.boostEntry.boostData = this.currentBoostData; — the write-back
    // leg (the w-seam B240 convention; the carrier data is host-side state).
    set_boost_data(boost);
    // JS: gZenBoostsManager.saveBoostToStore(boost); — the save leg (Q0551
    // DONE — host wires; the SAME handle flows — probe V5 order).
    save_boost_to_store(boost);
}

// --- B252: the ZenBoostsEditor handler quartet
// --- (Q0487/Q0468/Q0491/Q0519 — user-confirmed «Editor-хендлеры-квартет»).

/// Clean-room port: the text-case toggle handler
/// (`onBoostCasePressed()` — `src/zen/boosts/ZenBoostsEditor.mjs:802`,
/// Q0487 — size 15, SYNC): `if (this.currentBoostData.textCaseOverride ==
/// "uppercase") { = "lowercase"; } else if (== "lowercase") { =
/// "capitalize"; } else if (== "capitalize") { = "none"; } else { =
/// "uppercase"; } this.currentBoostData.changeWasMade = true;
/// this.updateCaseButtonVisuals(); this.updateCurrentBoost();` — the
/// CYCLE MACHINE is port-side (the FOUR-WAY `==` chain — case-SENSITIVE,
/// probe C9 «Uppercase»→else; the ELSE branch is the DEFAULT: "none" AND
/// any other value — undefined/null/""/unknown — all map to "uppercase",
/// probe C4/C5/C6/C6b); changeWasMade=true is UNCONDITIONAL (the
/// on_toggle_invert tuple convention — the written pair is RETURNED for
/// the host to apply); the TWO trailing legs run in order
/// (updateCaseButtonVisuals ← the Q0501 queued method = a SEAM;
/// updateCurrentBoost ← the Q0509 DONE port wired host-side). The
/// returned override is `&'static str` — every cycle value is a literal.
pub fn on_boost_case_pressed(
    text_case_override: &str,
    update_case_button_visuals: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> (&'static str, bool) {
    // JS: the FOUR-WAY == cycle (probe C1–C4; the else-default C5/C6/C6b).
    let next_case_override = if text_case_override == "uppercase" {
        "lowercase"
    } else if text_case_override == "lowercase" {
        "capitalize"
    } else if text_case_override == "capitalize" {
        "none"
    } else {
        "uppercase"
    };
    // JS: this.updateCaseButtonVisuals(); — FIRST trailing leg (Q0501 seam).
    update_case_button_visuals();
    // JS: this.currentBoostData.changeWasMade = true; — UNCONDITIONAL write
    // (the tuple carries it — probe C8 every branch true).
    // JS: this.updateCurrentBoost(); — SECOND trailing leg (Q0509 DONE — host wires).
    update_current_boost();
    (next_case_override, true)
}

/// Clean-room port: the share-boost handler
/// (`onShareBoostPressed()` — `src/zen/boosts/ZenBoostsEditor.mjs:549`,
/// Q0468 — size 17, SYNC): `if (!this.currentBoostData?.changeWasMade) {
/// this.openerWindow.gZenUIManager.showToast("zen-boost-share-nothing-toast");
/// return; } this.saveBoost(); const boost = gZenBoostsManager
/// .loadBoostFromStore(this.boostInfo.domain, this.boostInfo.id); const
/// browser = this.editorWindow.browser ?? this.openerWindow.gBrowser
/// .selectedTab.linkedBrowser; gZenBoostsManager.shareBoost(this
/// .openerWindow, boost, browser);` — the GUARD is the THREE-state model
/// `Option<bool>` (None = the data null/undefined — the OPTIONAL CHAIN
/// `?.` yields undefined → `!undefined` = true → the guard, probe S1/S8;
/// Some(false) = the falsy flag → the guard, probe S2; Some(true) =
/// proceed — the B250 save_boost three-state precedent); the guard leg
/// carries the VERBATIM l10n id "zen-boost-share-nothing-toast" PORT-SIDE
/// (the openerWindow.gZenUIManager chain is host-side — the B250
/// on_save_boost_click precedent; probe S7 exact bytes); the save leg is
/// the B250 DONE save_boost (Q0522) host-wired; the load leg is the Q0540
/// DONE loadBoostFromStore with the RAW carrier members (the B249
/// load-position precedent); the `??` NULLISH chain is port-side via the
/// `Option<u64>` browser parameter (Some = editorWindow.browser resolved;
/// None = the fallback chain `gBrowser.selectedTab.linkedBrowser` — a
/// seam called ONLY on the None path, probe S5 short-circuit witness / S6
/// handle flow); the share leg is the B245 DONE share_boost (Q0562)
/// host-wired (the openerWindow member argument is host-side).
#[allow(clippy::too_many_arguments)]
pub fn on_share_boost_pressed(
    change_state: Option<bool>,
    domain: Option<&str>,
    id: Option<&str>,
    browser: Option<u64>,
    show_toast: impl FnOnce(&str),
    save_boost: impl FnOnce(),
    load_boost_from_store: impl FnOnce(Option<&str>, Option<&str>) -> u64,
    resolve_browser_fallback: impl FnOnce() -> u64,
    share_boost: impl FnOnce(u64, u64),
) {
    // JS: if (!this.currentBoostData?.changeWasMade) { ... } — the
    // three-state guard (probe S1/S2/S8; the B250 save_boost model).
    if !matches!(change_state, Some(true)) {
        // JS: showToast("zen-boost-share-nothing-toast") — the chain is
        // host-side; the l10n id is VERBATIM port-side (probe S7).
        show_toast("zen-boost-share-nothing-toast");
        // JS: return; — the guard exits before every other leg.
        return;
    }
    // JS: this.saveBoost(); — the B250 DONE save_boost (Q0522) host-wired.
    save_boost();
    // JS: const boost = gZenBoostsManager.loadBoostFromStore(this.boostInfo
    // .domain, this.boostInfo.id); — the Q0540 DONE port, RAW members.
    let boost = load_boost_from_store(domain, id);
    // JS: const browser = this.editorWindow.browser ?? this.openerWindow
    //     .gBrowser.selectedTab.linkedBrowser; — the ?? short-circuits:
    // the fallback seam runs ONLY on None (probe S5/S6).
    let browser = match browser {
        Some(browser) => browser,
        None => resolve_browser_fallback(),
    };
    // JS: gZenBoostsManager.shareBoost(this.openerWindow, boost, browser);
    // — the B245 DONE share_boost (Q0562) host-wired (openerWindow member
    // argument host-side).
    share_boost(boost, browser);
}

/// Clean-room port: the theme-picker click handler
/// (`onThemePickerClick(event)` — `src/zen/boosts/ZenBoostsEditor.mjs:880`,
/// Q0491 — size 17, SYNC): `event.preventDefault();
/// this.currentBoostData.changeWasMade = true;
/// this.currentBoostData.enableColorBoost = true; if (event.target.id ==
/// "zen-boost-magic-theme") { this.currentBoostData.autoTheme = !this
/// .currentBoostData.autoTheme; this.updateCurrentBoost(); } else if (this
/// .dragTarget != "zen-boost-color-picker-dot-secondary") { this.setDotPos
/// (event.clientX, event.clientY, !this.wasDragging); }
/// this.updateButtonToggleVisuals(); this.wasDragging = false;` — the
/// ELSE-IF branch machine is port-side with MUTUAL EXCLUSIVITY (probe T6:
/// the magic branch NEVER runs setDotPos; probe T3: the dragTarget ==
/// dot-secondary id skips the setDotPos leg; the default dragTarget "" —
/// the member init :47 — takes the setDotPos path, probe T2/T9); the TWO
/// unconditional carrier writes (changeWasMade=true, enableColorBoost=true)
/// are RETURNED as the written pair prefix (the tuple convention); the
/// autoTheme toggle `!autoTheme` maps to the `Option<bool>` return (None =
/// the non-magic branch — no write); the preventDefault leg runs FIRST
/// always (probe T4); updateButtonToggleVisuals (Q0503 NS seam — the
/// on_toggle_disable sibling) runs LAST always (probe T5); the trailing
/// member reset `wasDragging = false` is host-side state (documented —
/// the port consumes `!wasDragging` for the setDotPos argument, probe T8);
/// the coordinates ride f64 (the share_dialog client_x/client_y
/// convention).
#[allow(clippy::too_many_arguments)]
pub fn on_theme_picker_click(
    target_id: &str,
    drag_target: &str,
    auto_theme: bool,
    client_x: f64,
    client_y: f64,
    was_dragging: bool,
    prevent_default: impl FnOnce(),
    update_current_boost: impl FnOnce(),
    set_dot_pos: impl FnOnce(f64, f64, bool),
    update_button_toggle_visuals: impl FnOnce(),
) -> (bool, bool, Option<bool>) {
    // JS: event.preventDefault(); — FIRST leg, ALWAYS (probe T4).
    prevent_default();
    // JS: this.currentBoostData.changeWasMade = true; — UNCONDITIONAL write
    // #1 (probe T7 both branches);
    // JS: this.currentBoostData.enableColorBoost = true; — UNCONDITIONAL
    // write #2 (probe T7).
    let next_auto_theme = if target_id == "zen-boost-magic-theme" {
        // JS: this.currentBoostData.autoTheme = !this.currentBoostData
        //     .autoTheme; this.updateCurrentBoost(); — the magic branch.
        update_current_boost();
        Some(!auto_theme)
    } else {
        // JS: else if (this.dragTarget != "zen-boost-color-picker-dot-
        //     secondary") { this.setDotPos(event.clientX, event.clientY,
        //     !this.wasDragging); } — the else-if (mutual exclusivity,
        // probe T3/T6/T9).
        if drag_target != "zen-boost-color-picker-dot-secondary" {
            set_dot_pos(client_x, client_y, !was_dragging);
        }
        None
    };
    // JS: this.updateButtonToggleVisuals(); — LAST leg, ALWAYS (probe T5).
    // JS: this.wasDragging = false; — the trailing member reset is
    // host-side state (documented; the port consumed !wasDragging above).
    update_button_toggle_visuals();
    (true, true, next_auto_theme)
}

/// Clean-room port: the editor-window close handler
/// (`handleClose()` — `src/zen/boosts/ZenBoostsEditor.mjs:1722`, Q0519 —
/// size 17, SYNC): `this.uninit(); if (this.currentBoostData != null &&
/// this.currentBoostData.changeWasMade) { this.saveBoost(); } else if (
/// this.currentBoostData != null && !this.currentBoostData.changeWasMade)
/// { const boost = gZenBoostsManager.loadBoostFromStore(this.boostInfo
/// .domain, this.boostInfo.id); gZenBoostsManager.deleteBoost(boost); }
/// this.disableAllPickers();` — the uninit leg runs FIRST always (probe
/// H4); the TWO-BRANCH guard is the THREE-state model `Option<bool>`
/// (None = the data null/undefined — the loose `!= null` covers BOTH and
/// NEITHER branch runs: uninit + disableAllPickers ONLY, probe H1/H1b —
/// the QUIRK; Some(true) = the save path — the B250 DONE save_boost Q0522
/// host-wired, probe H2; Some(false) = the load+delete path — the Q0540
/// DONE loadBoostFromStore with the RAW carrier members + the Q0510 DONE
/// deleteBoost, probe H3/H6 handle flow); the disableAllPickers leg (the
/// Q0474 DONE port — the on_picker_picked_callback sibling) runs LAST
/// always (probe H5). THIS SITE closes the loop of the B250 save_boost
/// doc note — the `:1725` pre-check call site the save_boost guard mirrors
/// (the guard condition here is the SAME three-state shape).
#[allow(clippy::too_many_arguments)]
pub fn handle_close(
    change_state: Option<bool>,
    domain: Option<&str>,
    id: Option<&str>,
    uninit: impl FnOnce(),
    save_boost: impl FnOnce(),
    load_boost_from_store: impl FnOnce(Option<&str>, Option<&str>) -> u64,
    delete_boost: impl FnOnce(u64),
    disable_all_pickers: impl FnOnce(),
) {
    // JS: this.uninit(); — FIRST leg, ALWAYS (probe H4; the Q0453 queued
    // method = a SEAM).
    uninit();
    // JS: if (data != null && changeWasMade) { save } else if (data != null
    // && !changeWasMade) { load + delete } — the three-state guard (probe
    // H1/H1b/H2/H3/H6; the None branch runs NEITHER path — the quirk).
    match change_state {
        Some(true) => {
            // JS: this.saveBoost(); — the B250 DONE save_boost (Q0522)
            // host-wired.
            save_boost();
        }
        Some(false) => {
            // JS: const boost = gZenBoostsManager.loadBoostFromStore(this
            //     .boostInfo.domain, this.boostInfo.id); — the Q0540 DONE
            // port, RAW members;
            // JS: gZenBoostsManager.deleteBoost(boost); — the Q0510 DONE
            // port host-wired; the SAME handle flows (probe H6).
            let boost = load_boost_from_store(domain, id);
            delete_boost(boost);
        }
        // JS: the data-null case — the loose `!= null` guard fails BOTH
        // branches (probe H1/H1b: uninit + disableAllPickers ONLY).
        None => {}
    }
    // JS: this.disableAllPickers(); — LAST leg, ALWAYS (probe H5; the
    // Q0474 DONE port host-wired).
    disable_all_pickers();
}

// --- B254: the ZenBoostsEditor appendCode leg (Q0460)
// --- (user-confirmed «Easy-квартет»; the B248 on_picker_picked_callback
// --- seam NAMES this method as its consumer — the loop closes).

/// Clean-room port: the code-append handler
/// (`appendCode(code)` — `src/zen/boosts/ZenBoostsEditor.mjs:315`, Q0460 —
/// size 18, SYNC): `if (!code) { code = ""; } const cm = this.editorWindow
/// ._editor.codeMirror; const line = cm.lineCount(); const content =
/// this.editorWindow._editor.getText(); const ch = 0; if (content == "") {
/// cm.replaceRange(code, { line, ch }); } else { cm.replaceRange(`\n${code}`,
/// { line, ch }); } cm.focus();` — the FALSY normalization IS port-side
/// logic (the insert_code SIBLING precedent — null/undefined/empty all
/// yield ""); the TWO reads run in ORDER (lineCount FIRST, getText SECOND
/// — the order witness, probe C4); the `ch = 0` constant is PORT-SIDE; the
/// content branch is the STRICT `== ""` comparison (whitespace content is
/// NON-empty — probe C7); the `\n${code}` template is VERBATIM PORT-SIDE
/// (format! — the B247 url / B251 css template precedent; probe C2/C3b);
/// the codeMirror resolution is HOST-SIDE; the focus leg runs LAST (probe
/// C5). The B248 on_picker_picked_callback seam NAMES this method as its
/// consumer — the host wires this port into that seam.
pub fn append_code(
    code: Option<&str>,
    line_count: impl FnOnce() -> u64,
    get_text: impl FnOnce() -> String,
    replace_range: impl FnOnce(&str, u64, u64),
    focus: impl FnOnce(),
) {
    // JS: if (!code) { code = ""; } — the falsy normalization (the
    // insert_code sibling precedent; probe C3/C6/C8).
    let effective = match code {
        Some(c) if !c.is_empty() => c,
        _ => "",
    };
    // JS: const line = cm.lineCount(); — FIRST read (probe C4);
    // JS: const content = this.editorWindow._editor.getText(); — SECOND
    // read (the order witness).
    let line = line_count();
    let content = get_text();
    // JS: const ch = 0; — the port-side constant.
    let ch = 0;
    // JS: if (content == "") { cm.replaceRange(code, { line, ch }); } else
    //     { cm.replaceRange(`\n${code}`, { line, ch }); } — the strict
    // empty-content branch; the template VERBATIM port-side (probe C1/C2).
    if content.is_empty() {
        replace_range(effective, line, ch);
    } else {
        replace_range(&format!("\n{effective}"), line, ch);
    }
    // JS: cm.focus(); — LAST leg (probe C5).
    focus();
}
