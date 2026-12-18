// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::manager_ops::EmptyBoostEntry;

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

// --- B256: the editor-visual quintet (Q0457/Q0476/Q0481/Q0482/Q0483)
// --- (user-confirmed «Editor-visual квинтет»; the SAME module/family as
// --- the on_update_*_button_visual DONE twins — the strongest sister
// --- network of the dom-rows).

/// Clean-room port: the color-scheme updater
/// (`updateColorScheme()` — `src/zen/boosts/ZenBoostsEditor.mjs:244`, Q0457
/// — size 11, SYNC): `const colorScheme = this.isDarkMode ? "dark" :
/// "light"; this.doc.documentElement.style.colorScheme = colorScheme; if
/// (this.codeEditorReady) { const container = this.doc.getElementById
/// ("zen-boost-code-editor"); const editorEl = container.querySelector
/// ("iframe").contentDocument.documentElement; editorEl.className =
/// "theme-" + colorScheme; }` — the TERNARY is PORT-SIDE logic with the
/// «dark»/«light» literals VERBATIM (probe C1/C2); the colorScheme leg runs
/// FIRST and UNCONDITIONALLY (probe C4); the editor block is the
/// CONDITIONAL leg (the codeEditorReady flag — the guard witness, probe
/// C3); the container id «zen-boost-code-editor» VERBATIM (probe C5); the
/// iframe-chain resolution is HOST-SIDE (the handle-seam convention — the
/// JS would THROW on a null result, the port's contract makes the handle a
/// host-side precondition — the on_update_picker_button_visual precedent);
/// the «theme-» + colorScheme CONCATENATION is VERBATIM PORT-SIDE (the
/// format! precedent; probe C3).
pub fn update_color_scheme(
    is_dark_mode: bool,
    code_editor_ready: bool,
    set_color_scheme: impl FnOnce(&str),
    get_element_by_id: impl FnOnce(&str) -> u64,
    query_iframe_document_element: impl FnOnce(u64) -> u64,
    set_class_name: impl FnOnce(u64, &str),
) {
    // JS: const colorScheme = this.isDarkMode ? "dark" : "light"; — the
    // ternary with the literals VERBATIM port-side (probe C1/C2).
    let color_scheme = if is_dark_mode { "dark" } else { "light" };
    // JS: this.doc.documentElement.style.colorScheme = colorScheme; —
    // FIRST leg, UNCONDITIONAL (probe C4).
    set_color_scheme(color_scheme);
    // JS: if (this.codeEditorReady) { ... } — the CONDITIONAL leg (probe C3).
    if code_editor_ready {
        // JS: const container = this.doc.getElementById("zen-boost-code-editor");
        // — the id VERBATIM (probe C5).
        let container = get_element_by_id("zen-boost-code-editor");
        // JS: const editorEl = container.querySelector("iframe").contentDocument
        //     .documentElement; — the chain HOST-SIDE (the handle-seam
        // convention — the on_update_picker_button_visual precedent).
        let editor_el = query_iframe_document_element(container);
        // JS: editorEl.className = "theme-" + colorScheme; — the CONCAT
        // VERBATIM port-side (probe C3).
        set_class_name(editor_el, &format!("theme-{color_scheme}"));
    }
}

/// Clean-room port: the zap-button visual updater
/// (`onUpdateZapButtonVisual()` — `src/zen/boosts/ZenBoostsEditor.mjs:645`,
/// Q0476 — size 11, ASYNC): `const actor = this.zenBoostsParent; for (const
/// mode of ["zap", "focus"]) { const button = this.doc.getElementById
/// (`zen-boost-${mode}`); const enabled = await actor.sendQuery("ZenBoost
/// :ZapModeEnabled", { mode }); const any = await actor.sendQuery
/// ("ZenBoost:ZapModeAny", { mode }); button.setAttribute("enabled",
/// enabled || any ? "true" : "false"); }` — the MODE array order («zap»
/// FIRST, «focus» SECOND — the port-side literal, probe Z1); the TWO awaits
/// are HOST-SIDE (the port orchestrates the legs synchronously: get →
/// enabled-query → any-query → set — the on_update_picker_button_visual
/// DONE twin precedent, probe Z1); the «zen-boost-${mode}» template + the
/// TWO query topics + the «enabled» attribute + the «true»/«false» STRINGS
/// (NOT bools) are VERBATIM PORT-SIDE literals (probe Z4/Z5); the
/// `enabled || any` truthiness is PORT-SIDE (probe Z2/Z3); the per-mode
/// independence (the loop runs both modes to completion — probe Z5).
pub fn on_update_zap_button_visual(
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut send_query: impl FnMut(&str, &str) -> bool,
    mut set_attribute: impl FnMut(u64, &str, &str),
) {
    // JS: for (const mode of ["zap", "focus"]) { — the array order is the
    // port-side literal (probe Z1).
    for mode in ["zap", "focus"] {
        // JS: const button = this.doc.getElementById(`zen-boost-${mode}`);
        // — the template VERBATIM port-side (probe Z4).
        let button = get_element_by_id(&format!("zen-boost-{mode}"));
        // JS: const enabled = await actor.sendQuery("ZenBoost:ZapModeEnabled",
        //     { mode }); — the await HOST-SIDE; the topic + the mode payload
        // flow (the { mode } shape rides as the string).
        let enabled = send_query("ZenBoost:ZapModeEnabled", mode);
        // JS: const any = await actor.sendQuery("ZenBoost:ZapModeAny", { mode });
        let any = send_query("ZenBoost:ZapModeAny", mode);
        // JS: button.setAttribute("enabled", enabled || any ? "true" :
        //     "false"); — the truthiness PORT-SIDE; the STRINGS VERBATIM
        // (probe Z2/Z3/Z5).
        set_attribute(
            button,
            "enabled",
            if enabled || any { "true" } else { "false" },
        );
    }
}

/// Clean-room port: the zap-value updater
/// (`onUpdateZapValue()` — `src/zen/boosts/ZenBoostsEditor.mjs:694`, Q0481
/// — size 12, SYNC): `const counts = { zap: this.currentBoostData
/// .zapSelectors.length, focus: this.currentBoostData.focusSelectors?.
/// length ?? 0 }; for (const [mode, count] of Object.entries(counts)) {
/// const button = this.doc.getElementById(`zen-boost-${mode}`); const
/// valueBox = this.doc.getElementById(`zen-boost-${mode}-value`); valueBox
/// .textContent = count ? count : ""; button.setAttribute("hideicon", count
/// ? "true" : "false"); }` — the counts OBJECT LITERAL insertion order is
/// the Object.entries iteration order («zap» FIRST, «focus» SECOND — the
/// port-side witness, probe V1); the focus optional-chain + NULLISH
/// coalescing (`?.length ?? 0`) is PORT-SIDE (the None rides as the
/// Option; the 0 default — probe V2); the zap length rides RAW (the JS
/// would THROW on a null zapSelectors — the host precondition, the
/// handle-seam convention); the TWO templates («zen-boost-${mode}» +
/// «zen-boost-${mode}-value») VERBATIM (probe V4); the count TRUTHINESS
/// (0 → the empty-string text + «false»; the number coerces via textContent
/// — probe V3/V5); the «hideicon» literal VERBATIM (probe V5); the 4-leg
/// block per mode (probe V6).
pub fn on_update_zap_value(
    zap_selectors_len: usize,
    focus_selectors_len: Option<usize>,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_text_content: impl FnMut(u64, &str),
    mut set_attribute: impl FnMut(u64, &str, &str),
) {
    // JS: focus: this.currentBoostData.focusSelectors?.length ?? 0 — the
    // optional-chain + nullish default PORT-SIDE (probe V2).
    let focus_count = focus_selectors_len.unwrap_or(0);
    // JS: for (const [mode, count] of Object.entries(counts)) { — the
    // insertion order: «zap» FIRST, «focus» SECOND (probe V1).
    for (mode, count) in [("zap", zap_selectors_len), ("focus", focus_count)] {
        // JS: const button = this.doc.getElementById(`zen-boost-${mode}`);
        let button = get_element_by_id(&format!("zen-boost-{mode}"));
        // JS: const valueBox = this.doc.getElementById(`zen-boost-${mode}-value`);
        // — the SECOND template VERBATIM (probe V4).
        let value_box = get_element_by_id(&format!("zen-boost-{mode}-value"));
        // JS: valueBox.textContent = count ? count : ""; — the truthiness
        // (0 → ""; the number coerces via textContent — the to_string model;
        // probe V3).
        if count > 0 {
            set_text_content(value_box, &count.to_string());
        } else {
            set_text_content(value_box, "");
        }
        // JS: button.setAttribute("hideicon", count ? "true" : "false"); —
        // the literal + the STRINGS VERBATIM (probe V5).
        set_attribute(button, "hideicon", if count > 0 { "true" } else { "false" });
    }
}

/// Clean-room port: the color-picker initializer
/// (`initColorPicker()` — `src/zen/boosts/ZenBoostsEditor.mjs:711`, Q0482 —
/// size 13, SYNC): `const themePicker = this.doc.querySelector
/// (".zen-boost-color-picker-gradient"); this.#onMouseMove =
/// this.onMouseMove.bind(this); this.#onMouseUp = this.onMouseUp.bind(this);
/// this.#onMouseDown = this.onMouseDown.bind(this); this.#onThemePickerClick
/// = this.onThemePickerClick.bind(this); this.doc.addEventListener
/// ("mousemove", this.#onMouseMove); this.doc.addEventListener("mouseup",
/// this.#onMouseUp); themePicker.addEventListener("mousedown",
/// this.#onMouseDown); themePicker.addEventListener("click",
/// this.#onThemePickerClick);` — the FOUR bind legs run FIRST in source
/// order (mousemove → mouseup → mousedown → themePickerClick — the probe
/// I1 witness); the FOUR registration legs follow with the TWO targets kept
/// apart — mousemove/mouseup on DOC, mousedown/click on themePicker (the
/// target witness, probe I2); the FOUR event literals VERBATIM PORT-SIDE
/// (probe I5); the themePicker query resolution is HOST-SIDE (the handle
/// rides as u64 — the DOM-effects convention); the bound handles flow bind
/// → registration (probe I4); the WRITTEN-STATE return (the B251
/// convention): the four handles ride back for the host's #onX fields (the
/// uninit sibling consumes them — probe I3). The bound handlers:
/// onThemePickerClick is the Q0491 DONE port (B252 — the host wires it);
/// the three mouse handlers are the Q0484/Q0485/Q0486 attribution-
/// unconfirmed heads (host-side).
pub fn init_color_picker(
    doc: u64,
    theme_picker: u64,
    bind_mouse_move: impl FnOnce() -> u64,
    bind_mouse_up: impl FnOnce() -> u64,
    bind_mouse_down: impl FnOnce() -> u64,
    bind_theme_picker_click: impl FnOnce() -> u64,
    mut add_listener: impl FnMut(u64, &str, u64),
) -> (u64, u64, u64, u64) {
    // JS: this.#onMouseMove = this.onMouseMove.bind(this); — FIRST bind
    // (probe I1).
    let mouse_move = bind_mouse_move();
    // JS: this.#onMouseUp = this.onMouseUp.bind(this);
    let mouse_up = bind_mouse_up();
    // JS: this.#onMouseDown = this.onMouseDown.bind(this);
    let mouse_down = bind_mouse_down();
    // JS: this.#onThemePickerClick = this.onThemePickerClick.bind(this);
    // — the FOURTH bind (the B252 DONE handler host-wired).
    let theme_picker_click = bind_theme_picker_click();
    // JS: this.doc.addEventListener("mousemove", this.#onMouseMove); — the
    // registrations FOLLOW the binds (probe I1/I2); the literals VERBATIM.
    add_listener(doc, "mousemove", mouse_move);
    // JS: this.doc.addEventListener("mouseup", this.#onMouseUp);
    add_listener(doc, "mouseup", mouse_up);
    // JS: themePicker.addEventListener("mousedown", this.#onMouseDown); —
    // the SECOND target (probe I2).
    add_listener(theme_picker, "mousedown", mouse_down);
    // JS: themePicker.addEventListener("click", this.#onThemePickerClick);
    add_listener(theme_picker, "click", theme_picker_click);
    // The written-state return (the B251 convention): the four handles for
    // the host's #onX fields (probe I3).
    (mouse_move, mouse_up, mouse_down, theme_picker_click)
}

/// Clean-room port: the color-picker uninitializer
/// (`uninitColorPicker()` — `src/zen/boosts/ZenBoostsEditor.mjs:728`, Q0483
/// — size 13, SYNC): `const themePicker = this.doc.querySelector
/// (".zen-boost-color-picker-gradient"); this.doc.removeEventListener
/// ("mousemove", this.#onMouseMove); this.doc.removeEventListener("mouseup",
/// this.#onMouseUp); themePicker.removeEventListener("mousedown",
/// this.#onMouseDown); themePicker.removeEventListener("click",
/// this.#onThemePickerClick); this.#onThemePickerClick = null;
/// this.#onMouseMove = null; this.#onMouseUp = null; this.#onMouseDown =
/// null;` — the MIRROR of the init sibling: the FOUR removal legs run in
/// the init REGISTRATION order (the target witness carried — probe U1);
/// the FOUR event literals VERBATIM (probe U5); the FOUR null-writes run
/// AFTER the removals in a DIFFERENT order — themePickerClick FIRST, then
/// mouseMove/mouseUp/mouseDown (the bind order differs — the port-side
/// order witness, probe U2); the handler handles ride as parameters (the
/// host stores the init written-state); the themePicker query resolution
/// is HOST-SIDE (the handle parameter).
#[allow(clippy::too_many_arguments)]
pub fn uninit_color_picker(
    doc: u64,
    theme_picker: u64,
    mouse_move: u64,
    mouse_up: u64,
    mouse_down: u64,
    theme_picker_click: u64,
    mut remove_listener: impl FnMut(u64, &str, u64),
    null_theme_picker_click: impl FnOnce(),
    null_mouse_move: impl FnOnce(),
    null_mouse_up: impl FnOnce(),
    null_mouse_down: impl FnOnce(),
) {
    // JS: this.doc.removeEventListener("mousemove", this.#onMouseMove); —
    // the removal order = the init registration order (probe U1).
    remove_listener(doc, "mousemove", mouse_move);
    // JS: this.doc.removeEventListener("mouseup", this.#onMouseUp);
    remove_listener(doc, "mouseup", mouse_up);
    // JS: themePicker.removeEventListener("mousedown", this.#onMouseDown);
    // — the SECOND target.
    remove_listener(theme_picker, "mousedown", mouse_down);
    // JS: themePicker.removeEventListener("click", this.#onThemePickerClick);
    remove_listener(theme_picker, "click", theme_picker_click);
    // JS: this.#onThemePickerClick = null; — the null-write order DIFFERS
    // from the bind order (themePickerClick FIRST — probe U2).
    null_theme_picker_click();
    // JS: this.#onMouseMove = null;
    null_mouse_move();
    // JS: this.#onMouseUp = null;
    null_mouse_up();
    // JS: this.#onMouseDown = null; — LAST leg (probe U2/U3).
    null_mouse_down();
}

// --- B258: the mouse trio — the color-picker drag handlers bound by
// --- init_color_picker (B256 DONE: Q0484 doc-mousemove + Q0485
// --- themePicker-mousedown + Q0486 doc-mouseup); the host wiring of the
// --- B256 written-state handles completes here.

/// Clean-room port: the mouse-down drag starter (`onMouseDown(event)` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:774`, Q0485 — size 9, SYNC): `if
/// (event.button === 2) { return; } this.mouseDownPosition = { x:
/// event.clientX, y: event.clientY }; this.isMouseDown = true;
/// this.dragTarget = event.target.id;` — the RIGHT-button guard (=== 2 —
/// the strict comparison; SILENT return, probe M1); the THREE field
/// writes in source order: the position pair (clientX, clientY — probe
/// M3), isMouseDown true, dragTarget = the target id VERBATIM flow
/// (probe M2/M4); the event fields ride as PARAMETERS (the host extracts
/// them — the DragPointerEvent carrier precedent, share_dialog.rs:56);
/// the host-state writes ride as SEAMS (the B256/B257 convention); the
/// bound-handler wiring: init_color_picker (B256 DONE) registers this
/// handler on the themePicker mousedown.
pub fn on_mouse_down(
    button: u16,
    client_x: f64,
    client_y: f64,
    target_id: &str,
    set_mouse_down_position: impl FnOnce(f64, f64),
    set_is_mouse_down: impl FnOnce(bool),
    set_drag_target: impl FnOnce(&str),
) {
    // JS: if (event.button === 2) { return; } — the RIGHT-button guard,
    // SILENT (probe M1).
    if button == 2 {
        return;
    }
    // JS: this.mouseDownPosition = { x: event.clientX, y: event.clientY };
    // — the position pair (probe M2/M3).
    set_mouse_down_position(client_x, client_y);
    // JS: this.isMouseDown = true;
    set_is_mouse_down(true);
    // JS: this.dragTarget = event.target.id; — the id VERBATIM flow
    // (probe M4).
    set_drag_target(target_id);
}

/// Clean-room port: the mouse-up drag ender (`onMouseUp(event)` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:789`, Q0486 — size 8, SYNC): `if
/// (event.button === 2) { return; } this.isMouseDown = false;
/// this.wasDragging = false;` — the MIRROR of the Q0485 guard (=== 2 —
/// SILENT, probe M4); the TWO field writes in source order — isMouseDown
/// FALSE then wasDragging FALSE (probe M5); the host-state writes ride as
/// SEAMS; the bound-handler wiring: init_color_picker (B256 DONE)
/// registers this handler on the doc mouseup.
pub fn on_mouse_up(
    button: u16,
    set_is_mouse_down: impl FnOnce(bool),
    set_was_dragging: impl FnOnce(bool),
) {
    // JS: if (event.button === 2) { return; } — the guard, SILENT
    // (probe M4).
    if button == 2 {
        return;
    }
    // JS: this.isMouseDown = false; — FIRST write (probe M5).
    set_is_mouse_down(false);
    // JS: this.wasDragging = false; — SECOND write (probe M5).
    set_was_dragging(false);
}

/// Clean-room port: the mouse-move drag updater (`onMouseMove(event)` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:747`, Q0484 — size 21, SYNC):
/// `const minDragDistance = 4; let nDistance = Math.sqrt((event.clientX -
/// this.mouseDownPosition.x) ** 2 + (event.clientY - this.mouseDownPosition
/// .y) ** 2); if (this.isMouseDown && nDistance > minDragDistance) {
/// this.wasDragging = true; event.preventDefault();
/// this.currentBoostData.changeWasMade = true;
/// this.updateButtonToggleVisuals(); if (this.dragTarget == "zen-boost-
/// color-picker-dot-secondary") { this.setSecondaryDotPos(event.clientX,
/// event.clientY); } else if (event.target.id != "zen-boost-magic-theme")
/// { this.setDotPos(event.clientX, event.clientY, false); } }` — the
/// minDragDistance constant 4 PORT-SIDE (probe M8 — the STRICT > boundary:
/// dist == 4 → SILENT); the distance formula: the JS `** 2` rides as x*x
/// (IEEE-identical for the finite spread; NaN/inf agree too) + the
/// Math.sqrt (IEEE — the Rust f64::sqrt agrees, probe M9/M13); the
/// TWO-part guard (isMouseDown AND distance — probe M6/M7/M8); the FOUR
/// legs in order (wasDragging → preventDefault → changeMade →
/// updateVisuals — probe M9; the changeMade leg writes the SECOND host
/// object — currentBoostData); the dragTarget branch VERBATIM («zen-boost-
/// color-picker-dot-secondary» → setSecondaryDotPos(clientX, clientY) —
/// probe M10) ELSE-IF target.id branch («zen-boost-magic-theme» → NEITHER
/// dot leg — probe M12; otherwise setDotPos(clientX, clientY, false) —
/// probe M11); the host-field READS ride as parameters (the host stores
/// them), the writes as SEAMS; the bound-handler wiring: init_color_picker
/// (B256 DONE) registers this handler on the doc mousemove.
#[allow(clippy::too_many_arguments)]
pub fn on_mouse_move(
    client_x: f64,
    client_y: f64,
    mouse_down_x: f64,
    mouse_down_y: f64,
    is_mouse_down: bool,
    drag_target: &str,
    target_id: &str,
    set_was_dragging: impl FnOnce(bool),
    prevent_default: impl FnOnce(),
    set_change_made: impl FnOnce(bool),
    update_button_toggle_visuals: impl FnOnce(),
    set_secondary_dot_pos: impl FnOnce(f64, f64),
    set_dot_pos: impl FnOnce(f64, f64, bool),
) {
    // JS: const minDragDistance = 4; — the constant VERBATIM port-side.
    let min_drag_distance = 4.0;
    // JS: let nDistance = Math.sqrt((event.clientX - this.mouseDownPosition
    //     .x) ** 2 + (event.clientY - this.mouseDownPosition.y) ** 2); —
    // the `** 2` rides as x*x (IEEE-identical); the Math.sqrt is the Rust
    // f64::sqrt (IEEE agreement — probe M13).
    let dx = client_x - mouse_down_x;
    let dy = client_y - mouse_down_y;
    let n_distance = (dx * dx + dy * dy).sqrt();
    // JS: if (this.isMouseDown && nDistance > minDragDistance) { — the
    // TWO-part guard, STRICT > (probe M6/M7/M8).
    if is_mouse_down && n_distance > min_drag_distance {
        // JS: this.wasDragging = true; — FIRST leg (probe M9).
        set_was_dragging(true);
        // JS: event.preventDefault();
        prevent_default();
        // JS: this.currentBoostData.changeWasMade = true; — the SECOND
        // host object (the boost data — the host stores it).
        set_change_made(true);
        // JS: this.updateButtonToggleVisuals();
        update_button_toggle_visuals();
        // JS: if (this.dragTarget == "zen-boost-color-picker-dot-secondary")
        // { — the branch literal VERBATIM (probe M10).
        if drag_target == "zen-boost-color-picker-dot-secondary" {
            // JS: this.setSecondaryDotPos(event.clientX, event.clientY);
            set_secondary_dot_pos(client_x, client_y);
        // JS: } else if (event.target.id != "zen-boost-magic-theme") { —
        // the else-if literal VERBATIM (probe M11/M12).
        } else if target_id != "zen-boost-magic-theme" {
            // JS: this.setDotPos(event.clientX, event.clientY, false); —
            // the false flag VERBATIM (probe M11).
            set_dot_pos(client_x, client_y, false);
        }
    }
}

/// Clean-room carrier of the three `currentBoostData` member writes
/// performed by `onColorOptionChange` (Q0489): `contrast` (:849),
/// `brightness` (:852), `saturation` (:855). The BoostDataWrite
/// precedent (Q0461): the three plain-property writes bundle into ONE
/// seam call — plain-property writes have no observable interleaving
/// (probe O8 witnesses the equivalence vs the per-statement JS order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorOptionWrite {
    /// Observed member `contrast` — the slider `.value` string (:849).
    pub contrast: String,
    /// Observed member `brightness` — the slider `.value` string (:852).
    pub brightness: String,
    /// Observed member `saturation` — the slider `.value` string (:855).
    pub saturation: String,
}

/// Clean-room port: the color-option slider change handler
/// (`onColorOptionChange()` — `src/zen/boosts/ZenBoostsEditor.mjs:848`,
/// Q0489 — size 13, SYNC): reads the THREE slider `.value` strings
/// (ids «zen-boost-color-contrast»/«zen-boost-color-brightness»/
/// «zen-boost-color-saturation» — the VERBATIM PORT-SIDE literals) into
/// `currentBoostData.contrast/brightness/saturation`, then
/// `updateCurrentBoost()`. SEAMS: `get_element_by_id` ← the THREE
/// getElementById legs (the B256 seam shape — literals port-side);
/// `get_value` ← the THREE `.value` property reads (the handle flows
/// from the lookup leg — probe O1 leg order get/read ×3);
/// `apply_boost_data_write` ← the three member writes (ColorOptionWrite
/// carrier — the BoostDataWrite precedent, probe O8); `update_current_boost`
/// ← `this.updateCurrentBoost()` (Q0509 — DONE; the FnOnce() seam shape
/// follows the Q0461 precedent — the port lacks the domain/boost_id/
/// boost_data the DONE port needs, the host wires the full call). The
/// THREE slider ids are the SAME literals as the mirror sibling
/// update_color_control_slider_visuals (probe O6). The bound-handler
/// host wiring: the three «input» listeners at :106-113. Probe
/// b261_probe.js O1–O8.
pub fn on_color_option_change(
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut get_value: impl FnMut(u64) -> String,
    apply_boost_data_write: impl FnOnce(ColorOptionWrite),
    update_current_boost: impl FnOnce(),
) {
    // JS: this.currentBoostData.contrast = this.doc.getElementById(
    //     "zen-boost-color-contrast").value; — the THREE get+read legs
    // keep source order (the id literals VERBATIM port-side; probe O1/O2).
    let contrast_el = get_element_by_id("zen-boost-color-contrast");
    let contrast = get_value(contrast_el);
    let brightness_el = get_element_by_id("zen-boost-color-brightness");
    let brightness = get_value(brightness_el);
    let saturation_el = get_element_by_id("zen-boost-color-saturation");
    let saturation = get_value(saturation_el);
    // JS: the three member writes — bundled into the carrier seam (the
    // BoostDataWrite convention; plain writes are unobservable — probe O8).
    apply_boost_data_write(ColorOptionWrite {
        contrast,
        brightness,
        saturation,
    });
    // JS: this.updateCurrentBoost(); — the TAIL (probe O4: LAST).
    update_current_boost();
}

/// Clean-room port: the color-control slider visual updater
/// (`updateColorControlSliderVisuals()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1384`, Q0504 — size 13, SYNC):
/// the MIRROR of on_color_option_change — the three `currentBoostData`
/// field values ride back onto the three sliders' `.value`. The three
/// field values ride as PARAMETERS (the host-extract convention). Leg
/// order (probe V1): ALL THREE getElementById legs FIRST (:1385-1391
/// the consts), then the THREE `.value` writes (:1393-1395) — the id
/// literals are the SAME three VERBATIM PORT-SIDE (the mirror witness,
/// probe O6/V2). NO updateCurrentBoost tail (the body ends at :1396 —
/// probe V5). SEAMS: `get_element_by_id` ← the THREE lookup legs;
/// `set_value` ← the THREE `.value` writes (the mirror of the O
/// sibling's read direction — probe V6). Probe b261_probe.js V1–V7.
pub fn update_color_control_slider_visuals(
    contrast: String,
    brightness: String,
    saturation: String,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_value: impl FnMut(u64, &str),
) {
    // JS :1385-1391: the THREE getElementById legs FIRST (the consts;
    // the id literals VERBATIM port-side — probe V1/V2).
    let contrast_slider = get_element_by_id("zen-boost-color-contrast");
    let brightness_slider = get_element_by_id("zen-boost-color-brightness");
    let saturation_slider = get_element_by_id("zen-boost-color-saturation");
    // JS :1393-1395: then the THREE `.value` writes — each field flows
    // to ITS OWN slider (the pairing witness, probe V3).
    set_value(contrast_slider, &contrast);
    set_value(brightness_slider, &brightness);
    set_value(saturation_slider, &saturation);
}

/// Clean-room port: the color-picker dot visual updater
/// (`updateDot()` — `src/zen/boosts/ZenBoostsEditor.mjs:1015`, Q0493 —
/// size 20, SYNC): the TWO querySelector legs («#zen-boost-color-picker-
/// dot-primary»/«-secondary») resolve HOST-SIDE — the init_color_picker
/// B256 precedent (the handles ride as parameters; the selector literals
/// are host-wiring). The THREE field reads (`dotDistance`/`dotAngleDeg`/
/// `secondaryDotAngleDegDelta`) ride as PARAMETERS (the host-extract
/// convention); the `?? 0` NULLISH default is PORT-SIDE (probe D4 —
/// undefined/null/absent all ride as None). The TWO setProperty legs —
/// primary FIRST (:1026), secondary SECOND (:1030) — carry the CSS
/// literal «--zen-theme-picker-dot-color» VERBATIM PORT-SIDE ×2 (probe
/// D2) + the TWO hsl templates PORT-SIDE (probe D3): lightness 55% vs
/// 20%; the delta rides on the ANGLE only (never the distance). The
/// f64 Display == the JS number-to-string for finite values (the B259
/// precedent — probe D5 pins the exact IEEE products/sums); NaN flows
/// as «NaN» (REACHABLE: radius=0 → 0/0 — probe D6); ±Inf and -0 are
/// UNREACHABLE in the domain (the distance clamp :949 keeps
/// dotDistance ∈ [0,1]; +0.0 % 360 = +0.0 — the -0 template divergence
/// is documented, not ported). Probe b261_probe.js D1–D7.
pub fn update_dot(
    dot_distance: f64,
    dot_angle_deg: f64,
    secondary_dot_angle_deg_delta: Option<f64>,
    dot: u64,
    dot_sec: u64,
    mut set_property: impl FnMut(u64, &str, &str),
) {
    // JS: const secondaryDotAngleDelta = this.currentBoostData
    //     .secondaryDotAngleDegDelta ?? 0; — the NULLISH default
    // PORT-SIDE (probe D4).
    let secondary_delta = secondary_dot_angle_deg_delta.unwrap_or(0.0);
    // JS: dot.style.setProperty("--zen-theme-picker-dot-color",
    //     `hsl(${dotAngleDeg}deg, ${dotDistance * 100}%, 55%)`); — the
    // FIRST leg (primary; probe D1); the template VERBATIM port-side
    // (the f64 Display == JS number-to-string — probe D5).
    set_property(
        dot,
        "--zen-theme-picker-dot-color",
        &format!("hsl({dot_angle_deg}deg, {}%, 55%)", dot_distance * 100.0),
    );
    // JS: dotSec.style.setProperty("--zen-theme-picker-dot-color",
    //     `hsl(${dotAngleDeg + secondaryDotAngleDelta}deg,
    //      ${dotDistance * 100}%, 20%)`); — the SECOND leg (secondary;
    // probe D1/D3: the delta on the ANGLE, the lightness 20%).
    set_property(
        dot_sec,
        "--zen-theme-picker-dot-color",
        &format!(
            "hsl({}deg, {}%, 20%)",
            dot_angle_deg + secondary_delta,
            dot_distance * 100.0
        ),
    );
}

/// Clean-room port: the text-case toggle button visual updater
/// (`updateCaseButtonVisuals()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1271`, Q0501 — size 27, SYNC):
/// the case-button styling — the `case-mode` attribute FIRST, then the
/// switch on the text-case override value. Leg order (probe C1/C4):
/// the TWO getElementById legs (the consts; the id literals
/// "zen-boost-case"/"zen-boost-case-text" VERBATIM PORT-SIDE), then
/// the case-mode write (the raw field value passes through — probe
/// C3), then the arm's mode write + display write. The switch arm
/// literals VERBATIM PORT-SIDE: "uppercase" → orange, "lowercase" →
/// orange-red, "capitalize" → red (display "none"), default → none +
/// display "initial" (probe C2). QUIRK (probe C5): the doc comment
/// (:1268-1269) says «none, upper, or lower» — but the switch cases
/// are the FULL words «uppercase»/«lowercase»/«capitalize»: the
/// values "upper"/"lower" FALL TO DEFAULT (the witness — the port
/// keeps the switch structure, not the comment). The field value
/// rides as a PARAMETER (the host-extract convention — the string
/// switch); the display write form follows the welcome_ops
/// set_style_display precedent ((u64, String)). Probe b264_probe.js
/// C1–C7.
pub fn update_case_button_visuals(
    text_case_override: &str,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    mut set_style_display: impl FnMut(u64, String),
) {
    // JS :1272-1273: the TWO getElementById legs FIRST (the consts).
    let case_button = get_element_by_id("zen-boost-case");
    let case_text = get_element_by_id("zen-boost-case-text");
    // JS :1274-1277: the case-mode write — the raw value passthrough.
    set_attribute(case_button, "case-mode", text_case_override);
    // JS :1279-1297: the switch — an if/else chain with the same
    // string-equality semantics; the default arm is the else.
    if text_case_override == "uppercase" {
        set_attribute(case_button, "mode", "orange");
        set_style_display(case_text, "none".to_string());
    } else if text_case_override == "lowercase" {
        set_attribute(case_button, "mode", "orange-red");
        set_style_display(case_text, "none".to_string());
    } else if text_case_override == "capitalize" {
        set_attribute(case_button, "mode", "red");
        set_style_display(case_text, "none".to_string());
    } else {
        set_attribute(case_button, "mode", "none");
        set_style_display(case_text, "initial".to_string());
    }
}

/// Clean-room port: the size-button visual updater
/// (`updateSizeButtonVisuals()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1303`, Q0502 — size 36, SYNC):
/// the size-button styling — the numeric switch on the size override
/// value, then the UNCONDITIONAL percentage tail. Leg order (probe
/// S1/S6): the THREE getElementById legs (the consts; the id
/// literals "zen-boost-size"/"zen-boost-size-text"/"zen-boost-size-value"
/// VERBATIM PORT-SIDE), then the switch arm legs, then the tail setHTML.
/// QUIRK 1 (probe S3): the switch has NO default — values outside the
/// five arms produce NO mode/display legs (the fall-through). The five
/// arm literals VERBATIM PORT-SIDE (probe S2): 1 → none + initial/none,
/// 1.1 → orange, 1.25 → orange-red, 1.5 → red, 0.9 → blue (the arm
/// display pattern: text "none", value "initial" — EXCEPT arm 1:
/// text "initial", value "none"). QUIRK 2 (probe S5): the comparisons
/// are EXACT f64 equality (JS `case` uses ===): 1.1000000000000001 IS
/// the 1.1 arm (it rounds to the same double); a non-arm value like
/// 1.2 falls through. QUIRK 3 (probe S4): the tail is UNCONDITIONAL —
/// `${Math.round(sizeOverride * 100)}%` — for EVERY value including
/// fall-throughs (exact IEEE strings pinned from Node; positive domain
/// — half-up == half-away, the Rust .round() convention). The field
/// value rides as an f64 PARAMETER. Probe b264_probe.js S1–S7.
pub fn update_size_button_visuals(
    size_override: f64,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    mut set_style_display: impl FnMut(u64, String),
    mut set_html: impl FnMut(u64, String),
) {
    // JS :1304-1306: the THREE getElementById legs FIRST (the consts).
    let size_button = get_element_by_id("zen-boost-size");
    let size_text = get_element_by_id("zen-boost-size-text");
    let size_value = get_element_by_id("zen-boost-size-value");
    // JS :1308-1334: the switch — an if/else chain with EXACT f64
    // equality (the JS === semantics); NO else arm (the fall-through
    // quirk — unmatched values produce no legs).
    if size_override == 1.0 {
        set_attribute(size_button, "mode", "none");
        set_style_display(size_text, "initial".to_string());
        set_style_display(size_value, "none".to_string());
    } else if size_override == 1.1 {
        set_attribute(size_button, "mode", "orange");
        set_style_display(size_text, "none".to_string());
        set_style_display(size_value, "initial".to_string());
    } else if size_override == 1.25 {
        set_attribute(size_button, "mode", "orange-red");
        set_style_display(size_text, "none".to_string());
        set_style_display(size_value, "initial".to_string());
    } else if size_override == 1.5 {
        set_attribute(size_button, "mode", "red");
        set_style_display(size_text, "none".to_string());
        set_style_display(size_value, "initial".to_string());
    } else if size_override == 0.9 {
        set_attribute(size_button, "mode", "blue");
        set_style_display(size_text, "none".to_string());
        set_style_display(size_value, "initial".to_string());
    }
    // JS :1335-1337: the UNCONDITIONAL tail — Math.round(x*100) with
    // the "%" suffix; .round() on the positive size domain matches
    // JS Math.round (half-up == half-away).
    set_html(size_value, format!("{}%", (size_override * 100.0).round()));
}

/// Clean-room port: the toggle-buttons visual updater
/// (`updateButtonToggleVisuals()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1344`, Q0503 — size 36, SYNC):
/// the four classList blocks — magic-theme (:1350), smart-invert
/// (:1356), disable (:1362), gradient (:1371) — in source order (probe
/// T6; the class handles do NOT follow get order — the T2 witness).
/// Leg order (probe T1): the THREE getElementById legs FIRST (invert
/// :1345, disable :1346, magic-theme :1347 — the id literals
/// "zen-boost-invert"/"zen-boost-disable"/"zen-boost-magic-theme"
/// VERBATIM PORT-SIDE), then the FOUR if/else blocks. The gradient
/// querySelector (:1348 — ".zen-boost-color-picker-gradient") is
/// HOST-SIDE (the init_color_picker B256 precedent — the handle rides
/// as a PARAMETER; the selector is documented host-wiring). The three
/// field reads ride as bool PARAMETERS. QUIRK (probe T3): the THIRD
/// block's condition is INVERTED — !enableColorBoost ADDs the
/// "zen-boost-button-active-transparent" class (else removes). The
/// gradient block's condition is the disjunction !enable || auto
/// (probe T4). The class literals VERBATIM PORT-SIDE (probe T5):
/// "zen-boost-button-active" ×2 blocks, "zen-boost-button-active-
/// transparent", "zen-boost-panel-disabled". The add/remove seam
/// forms follow the manager_lifecycle precedent ((u64, &str); FnMut —
/// four call sites worst-case each). Probe b264_probe.js T1–T7.
pub fn update_button_toggle_visuals(
    auto_theme: bool,
    smart_invert: bool,
    enable_color_boost: bool,
    gradient: u64,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    mut add_class: impl FnMut(u64, &str),
    mut remove_class: impl FnMut(u64, &str),
) {
    // JS :1345-1347: the THREE getElementById legs FIRST (the consts).
    let invert_button = get_element_by_id("zen-boost-invert");
    let disable_button = get_element_by_id("zen-boost-disable");
    let auto_theme_button = get_element_by_id("zen-boost-magic-theme");
    // JS :1350-1354: the magic-theme block (autoTheme condition).
    if auto_theme {
        add_class(auto_theme_button, "zen-boost-button-active");
    } else {
        remove_class(auto_theme_button, "zen-boost-button-active");
    }
    // JS :1356-1360: the smart-invert block (the SAME active class
    // on the INVERT handle).
    if smart_invert {
        add_class(invert_button, "zen-boost-button-active");
    } else {
        remove_class(invert_button, "zen-boost-button-active");
    }
    // JS :1362-1366: the disable block — INVERTED condition
    // (!enable ADDs the transparent class).
    if !enable_color_boost {
        add_class(disable_button, "zen-boost-button-active-transparent");
    } else {
        remove_class(disable_button, "zen-boost-button-active-transparent");
    }
    // JS :1368-1378: the gradient block — the disjunction condition
    // (the grayscale effect when boost disabled OR theme automatic).
    if !enable_color_boost || auto_theme {
        add_class(gradient, "zen-boost-panel-disabled");
    } else {
        remove_class(gradient, "zen-boost-panel-disabled");
    }
}

// --- B268: the editor code-view MIRROR pair (Q0467/Q0469) — the
// --- strongest remaining structural bond: IDENTICAL prologue
// --- (offset + openRightAligned arithmetic) + MIRRORED guard
// --- attributes («code»/«boost») + MIRRORED deferred legs (rAF vs
// --- promiseDocumentFlushed) + MIRRORED moveTo signs (−offset/+
// --- offset) + MIRRORED resizeTo widths (code/boost). The KEY
// --- contrast quirk: the display legs run INSIDE the rAF body for
// --- the forward direction, but SYNCHRONOUSLY before the flush for
// --- the back direction (+ the disableAllPickers tail).

/// Clean-room port: the code-view opener (`onCodeButtonPressed()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:519`, Q0467 — size 29, SYNC
/// scheduling): `const offset = this.#codeEditorWidth -
/// this.#boostEditorWidth; const openRightAligned =
/// this.openerWindow.screenX + this.openerWindow.outerWidth / 2 <
/// this.editorWindow.screenX; const windowElem =
/// this.doc.getElementById("zenBoostWindow"); if
/// (windowElem.getAttribute("editor") == "code") { return; }
/// windowElem.setAttribute("editor", "code");
/// this.editorWindow.requestAnimationFrame(() => { this
/// .editorWindow.resizeTo(this.#codeEditorWidth, this
/// .editorWindow.outerHeight); if (openRightAligned) { this
/// .editorWindow.moveTo(this.editorWindow.screenX - offset, this
/// .editorWindow.screenY); } this.doc.getElementById(
/// "zen-boost-editor-root").style.display = "none"; this.doc
/// .getElementById("zen-boost-code-editor-root").style.display =
/// "initial"; });` — the prologue arithmetic (offset + the STRICT-<
/// openRightAligned comparison) is mirrored PORT-SIDE from the
/// seven host-extracted f64 geometry params (the window reads ride
/// host-side — the port pins the STRUCTURE; the deferred reads of
/// outerHeight/screenX/screenY inside the rAF body are EAGERLY
/// extracted params — the read-timing divergence is DOCUMENTED, NOT
/// fixed). The guard is the loose `==` against the VERBATIM «code»
/// (null/"" both pass through — the attribute-absent case). The rAF
/// seam mirrors `window.requestAnimationFrame` (the B267
/// `Box<dyn FnOnce() + 'static>` precedent — update_ops.rs:139);
/// the seams captured INSIDE the rAF body carry `'static` bounds
/// (get_element_by_id — FnMut ×3 calls; set_style_display — FnMut ×2
/// calls; resize_to/move_to — FnOnce ×1 each). The display legs
/// («none»/«initial») run INSIDE the body (the MIRROR contrast —
/// the back direction runs them synchronously). Probe b268_probe.js
/// C1–C7.
#[allow(clippy::too_many_arguments)]
pub fn on_code_button_pressed(
    code_editor_width: f64,
    boost_editor_width: f64,
    opener_screen_x: f64,
    opener_outer_width: f64,
    editor_screen_x: f64,
    editor_screen_y: f64,
    editor_outer_height: f64,
    mut get_element_by_id: impl FnMut(&str) -> u64 + 'static,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    set_attribute: impl FnOnce(u64, &str, &str),
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    resize_to: impl FnOnce(f64, f64) + 'static,
    move_to: impl FnOnce(f64, f64) + 'static,
    mut set_style_display: impl FnMut(u64, String) + 'static,
) {
    // JS: const offset = this.#codeEditorWidth - this.#boostEditorWidth;
    let offset = code_editor_width - boost_editor_width;
    // JS: const openRightAligned = this.openerWindow.screenX +
    //     this.openerWindow.outerWidth / 2 < this.editorWindow.screenX;
    //     — the STRICT `<` (the equality boundary → NOT aligned —
    //     probe C7).
    let open_right_aligned = opener_screen_x + opener_outer_width / 2.0 < editor_screen_x;
    // JS: const windowElem = this.doc.getElementById("zenBoostWindow");
    let window_elem = get_element_by_id("zenBoostWindow");
    // JS: if (windowElem.getAttribute("editor") == "code") { return; }
    //     — the loose `==`: null (absent) and "" both PASS (the
    //     guard fires ONLY on the exact «code»).
    if get_attribute(window_elem, "editor").as_deref() == Some("code") {
        return;
    }
    // JS: windowElem.setAttribute("editor", "code");
    set_attribute(window_elem, "editor", "code");
    // JS: this.editorWindow.requestAnimationFrame(() => { ... }); —
    // the body DEFERRED (the host schedules it; the harness runs it
    // synchronously for the order witness — probe C5).
    request_animation_frame(Box::new(move || {
        // JS: this.editorWindow.resizeTo(this.#codeEditorWidth,
        //     this.editorWindow.outerHeight); — the CODE width
        //     (the MIRROR: the back direction resizes to BOOST).
        resize_to(code_editor_width, editor_outer_height);
        // JS: if (openRightAligned) { this.editorWindow.moveTo(
        //     this.editorWindow.screenX - offset,
        //     this.editorWindow.screenY); } — the MINUS sign
        //     (the MIRROR: the back direction PLUSes — probe C4).
        if open_right_aligned {
            move_to(editor_screen_x - offset, editor_screen_y);
        }
        // JS: this.doc.getElementById("zen-boost-editor-root")
        //     .style.display = "none"; — INSIDE the body (the
        //     MIRROR contrast).
        let editor_root = get_element_by_id("zen-boost-editor-root");
        set_style_display(editor_root, "none".to_string());
        // JS: this.doc.getElementById("zen-boost-code-editor-root")
        //     .style.display = "initial";
        let code_root = get_element_by_id("zen-boost-code-editor-root");
        set_style_display(code_root, "initial".to_string());
    }));
}

/// Clean-room port: the code-view back handler (`onCodeBackButtonPressed()`
/// — `src/zen/boosts/ZenBoostsEditor.mjs:570`, Q0469 — size 32,
/// SYNC scheduling): the MIRROR of the forward direction with the
/// THREE sign/width inversions + the display-leg timing inversion:
/// the SAME prologue arithmetic (offset + openRightAligned — the
/// seven host-extracted f64 geometry params), the guard against the
/// VERBATIM «boost» (null/"" pass), setAttribute «boost», the
/// display legs («flex»/«none») SYNCHRONOUSLY BEFORE the deferred
/// leg (the MIRROR contrast — the forward direction runs them
/// INSIDE the rAF body), the `promiseDocumentFlushed` seam (the
/// DIFFERENT deferral method — the B267 Box 'static precedent), the
/// resizeTo BOOST width + the moveTo PLUS sign (−offset/+offset),
/// and the `disableAllPickers()` TAIL (the source comment «Disable
/// picker mode» — the LAST leg, AFTER the flush scheduling — probe
/// B5). The get_element_by_id (FnMut ×3) / set_style_display (FnMut
/// ×2) seams are NOT captured (all calls synchronous) → NO `'static`
/// bounds; resize_to/move_to ARE captured → `'static`. Probe
/// b268_probe.js B1–B7.
#[allow(clippy::too_many_arguments)]
pub fn on_code_back_button_pressed(
    code_editor_width: f64,
    boost_editor_width: f64,
    opener_screen_x: f64,
    opener_outer_width: f64,
    editor_screen_x: f64,
    editor_screen_y: f64,
    editor_outer_height: f64,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    set_attribute: impl FnOnce(u64, &str, &str),
    mut set_style_display: impl FnMut(u64, String),
    promise_document_flushed: impl FnOnce(Box<dyn FnOnce() + 'static>),
    resize_to: impl FnOnce(f64, f64) + 'static,
    move_to: impl FnOnce(f64, f64) + 'static,
    disable_all_pickers: impl FnOnce(),
) {
    // JS: const offset = this.#codeEditorWidth - this.#boostEditorWidth;
    let offset = code_editor_width - boost_editor_width;
    // JS: the SAME openRightAligned strict-< comparison (the
    // mirrored prologue).
    let open_right_aligned = opener_screen_x + opener_outer_width / 2.0 < editor_screen_x;
    // JS: const windowElem = this.doc.getElementById("zenBoostWindow");
    let window_elem = get_element_by_id("zenBoostWindow");
    // JS: if (windowElem.getAttribute("editor") == "boost") { return; }
    //     — the loose `==` against «boost» (null/"" pass).
    if get_attribute(window_elem, "editor").as_deref() == Some("boost") {
        return;
    }
    // JS: windowElem.setAttribute("editor", "boost");
    set_attribute(window_elem, "editor", "boost");
    // JS: this.doc.getElementById("zen-boost-editor-root").style.display
    //     = "flex"; — SYNCHRONOUS (the MIRROR contrast: INSIDE the
    //     rAF body for the forward direction — probe B3).
    let editor_root = get_element_by_id("zen-boost-editor-root");
    set_style_display(editor_root, "flex".to_string());
    // JS: this.doc.getElementById("zen-boost-code-editor-root")
    //     .style.display = "none";
    let code_root = get_element_by_id("zen-boost-code-editor-root");
    set_style_display(code_root, "none".to_string());
    // JS: this.editorWindow.promiseDocumentFlushed(() => { ... }); —
    // the DIFFERENT deferral method (the B267 Box 'static precedent).
    promise_document_flushed(Box::new(move || {
        // JS: this.editorWindow.resizeTo(this.#boostEditorWidth,
        //     this.editorWindow.outerHeight); — the BOOST width
        //     (the MIRROR: the forward direction resizes to CODE).
        resize_to(boost_editor_width, editor_outer_height);
        // JS: if (openRightAligned) { this.editorWindow.moveTo(
        //     this.editorWindow.screenX + offset,
        //     this.editorWindow.screenY); } — the PLUS sign
        //     (the MIRROR: the forward direction MINUSes — probe B4).
        if open_right_aligned {
            move_to(editor_screen_x + offset, editor_screen_y);
        }
    }));
    // JS: // Disable picker mode
    //     this.disableAllPickers(); — the TAIL (the LAST leg —
    //     probe B5; the param shadows the module-level DONE port —
    //     the B169 convention).
    disable_all_pickers();
}

// --- B272: the font-button visual updater (Q0508 — the §9 seam
// --- «updateFontButtonVisuals» ← on_font_change :800 CLOSES HERE).

/// Clean-room port: the font-selection visual updater
/// (`updateFontButtonVisuals()` — `src/zen/boosts/ZenBoostsEditor.mjs:1440`,
/// Q0508 — size 29, SYNC): the TWO-DOMAIN refresh — (1) the font-grid
/// buttons: per child the `font-data` attribute is compared against the
/// family; MATCH → `classList.add("zen-boost-font-button-active")` +
/// `foundActive = true`; NO match → `classList.remove(...)` (BOTH branches
/// carry the class leg — probe P1/P4); (2) the font-select options: the
/// FIRST option whose `.value` == the family WINS — `fontSelect.value =
/// option.value` + `break` (probe P6: a later equal-value option is NEVER
/// read; probe P7: NO match → NO write — the select keeps its previous
/// value, the NO-RESET quirk); (3) the `has-selection` attribute: SET
/// «true» ONLY when family `!== ""` AND `!foundActive`; ELSE removed
/// (probe P8: family "" → REMOVE even with foundActive; probe P5: the SET
/// requires BOTH legs). LOOSE-`==` TRAPS pinned: `null == ""` is FALSE
/// (probe P2 — an ABSENT `font-data` attribute never matches, even an
/// empty family) vs `"" == ""` TRUE (probe P3); the FINAL comparison is
/// the STRICT `!== ""` (probe P8). The family rides as a PARAMETER (the
/// host-extract convention — `this.currentBoostData.fontFamily`); the
/// SEAM owner is on_font_change (Q0507, :800 `update_font_button_visuals`
/// — the FIRST trailing leg; §9-chronicle correction: the open-table owner
/// column said on_toggle_disable, the REAL owner is on_font_change — the
/// :765/:767 comment pair splits the two seams). SEAMS: `get_element_by_id`
/// ← the TWO lookup legs (B261 V-sibling FnMut precedent — called TWICE);
/// `get_children`/`get_options` ← the TWO collection reads (the
/// welcome_ops get_children precedent); `get_attribute` ← the per-child
/// «font-data» read (the Option<String> loose-== shape — the :2084
/// `.as_deref() == Some(...)` precedent); `class_list_add`/`class_list_remove`
/// ← the per-child class legs (the glance manager_lifecycle FnMut precedent);
/// `get_option_value` ← the per-option `.value` property read (the O-sibling
/// get_value precedent :1651); `set_select_value` ← the AT-MOST-ONE write
/// (FnOnce — the break makes the move single-use); `set_attribute`/
/// `remove_attribute` ← the TWO final attribute legs (the
/// on_update_picker_button_visual precedent). Probe b272_probe.js P1–P10.
#[allow(clippy::too_many_arguments)]
pub fn update_font_button_visuals(
    font_family: &str,
    mut get_element_by_id: impl FnMut(&str) -> u64,
    get_children: impl FnOnce(u64) -> Vec<u64>,
    mut get_attribute: impl FnMut(u64, &str) -> Option<String>,
    mut class_list_add: impl FnMut(u64, &str),
    mut class_list_remove: impl FnMut(u64, &str),
    get_options: impl FnOnce(u64) -> Vec<u64>,
    mut get_option_value: impl FnMut(u64) -> String,
    set_select_value: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, &str),
    remove_attribute: impl FnOnce(u64, &str),
) {
    // JS: const fontButtonGroup = this.doc.getElementById
    //     ("zen-boost-font-grid"); — the FIRST leg; the id literal
    //     VERBATIM (probe P1).
    let font_button_group = get_element_by_id("zen-boost-font-grid");
    // JS: for (let i = 0; i < fontButtonGroup.children.length; i++) {
    //         const fontButton = fontButtonGroup.children[i]; ... }
    let font_buttons = get_children(font_button_group);
    // JS: let foundActive = false;
    let mut found_active = false;
    for font_button in font_buttons {
        // JS: if (fontButton.getAttribute("font-data") ==
        //         this.currentBoostData.fontFamily) { — the LOOSE `==`
        //     (probe P2: an ABSENT attribute (null) == "" is FALSE;
        //     probe P3: "" == "" is TRUE).
        if get_attribute(font_button, "font-data").as_deref() == Some(font_family) {
            // JS: fontButton.classList.add("zen-boost-font-button-active");
            //     foundActive = true; — the class literal VERBATIM
            //     (probe P4: MULTIPLE matches → ADD per match).
            class_list_add(font_button, "zen-boost-font-button-active");
            found_active = true;
        } else {
            // JS: } else { fontButton.classList.remove
            //         ("zen-boost-font-button-active"); }
            class_list_remove(font_button, "zen-boost-font-button-active");
        }
    }
    // JS: const fontSelect = this.doc.getElementById("zen-boost-font-select");
    let font_select = get_element_by_id("zen-boost-font-select");
    // JS: for (let i = 0; i < fontSelect.options.length; i++) {
    //         const option = fontSelect.options[i]; ... }
    let font_options = get_options(font_select);
    for option in font_options {
        // JS: if (option.value == this.currentBoostData.fontFamily) {
        //     fontSelect.value = option.value; break; } — the FIRST match
        //     WINS (probe P6); NO match → NO write (probe P7 — the
        //     select keeps its previous value; the NO-RESET quirk).
        let option_value = get_option_value(option);
        if option_value == font_family {
            // JS: fontSelect.value = option.value;
            set_select_value(font_select, &option_value);
            break;
        }
    }
    // JS: if (this.currentBoostData.fontFamily !== "" && !foundActive) {
    //         fontSelect.setAttribute("has-selection", "true");
    //     } else { fontSelect.removeAttribute("has-selection"); } —
    //     the STRICT `!== ""` (probe P8: family "" → REMOVE even with
    //     foundActive; probe P5: the SET requires BOTH legs).
    if !font_family.is_empty() && !found_active {
        set_attribute(font_select, "has-selection", "true");
    } else {
        remove_attribute(font_select, "has-selection");
    }
}

// --- B273: the editor observer dispatcher (Q0456 — the observer-family
// --- dispatcher; the dispatched neighbours are the DONE on_update_* /
// --- on_picker_* / update_color_scheme cluster).

/// Clean-room port: the editor observer callback (`observe(subject,
/// topic, data)` — `src/zen/boosts/ZenBoostsEditor.mjs:213`, Q0456 —
/// size 27, SYNC): the switch-dispatcher over SEVEN VERBATIM topics —
/// «zap-state-update» → onUpdateZapButtonVisual; «selector-picker-
/// state-update» → onUpdatePickerButtonVisual + onUpdatePickerObserver
/// (data); «selector-picker-picked» → onPickerPickedCallback (data);
/// «zap-list-update» → onUpdateZapValue + `currentBoostData
/// .changeWasMade = true` (THE ONLY WRITE arm); «zen-boosts-kill-
/// editor» / «zen-boosts-active-change» → editorWindow.close() (TWO
/// separate JS cases with the IDENTICAL body — the or-pattern arm);
/// «zen-theme-change» → updateColorScheme. NO DEFAULT — the unknown
/// topic falls through SILENT (zero legs; the manager_ops Q0524
/// observe precedent). `subject` is a DEAD PARAMETER — the JS body
/// never reads it (kept `_subject: u64` — the share_dialog::observe
/// B245/B226 signature-fidelity carry; probe P7). THE WRITE SIGNAL:
/// the zap-list-update arm DECIDES port-side and RETURNS true for the
/// host to apply the changeWasMade write (the on_toggle_disable
/// written-pair convention — the port never fabricates the write
/// itself). SEAM GRANULARITY: ONE closure per JS BRANCH (the branch
/// is the delegation unit — the manager_ops Q0524 precedent; the
/// picker-state branch's TWO JS calls ride ONE closure — the host
/// wires both DONE ports inside). In-family DONE ports are reached
/// via the branch seams (the B233/B238 convention — manager_ops
/// observe :the apply_size_override seam); the CHAIN-WITNESS test
/// wires «zap-state-update» → the REAL on_update_zap_button_visual
/// (Q0476) + «zen-theme-change» → the REAL update_color_scheme
/// (Q0457) end-to-end. NAME COLLISION (the B245 record): `observe` is
/// NOT flat-re-exported (zen::mods + manager_ops Q0524 + share_dialog
/// Q0418/Q0424 already carry it) — the canonical path is
/// zen::boosts::editor_ops::observe (the test binaries and the audit
/// attribution use exactly that path). Probe b273_probe.js P1–P10.
#[allow(clippy::too_many_arguments)]
pub fn observe(
    _subject: u64,
    topic: &str,
    data: Option<&str>,
    on_zap_state_update: impl FnOnce(),
    on_picker_state_update: impl FnOnce(Option<&str>),
    on_picker_picked: impl FnOnce(Option<&str>),
    on_zap_list_update: impl FnOnce(),
    close_editor_window: impl FnOnce(),
    on_theme_change: impl FnOnce(),
) -> bool {
    // JS: let changeWasMade = false; — the write SIGNAL (the host
    // applies the write on true; the on_toggle_disable convention).
    let mut change_was_made = false;
    // JS: switch (topic) { ... } — the SEVEN verbatim topics; NO
    // default (the unknown topic falls through — probe P8/P9).
    match topic {
        // JS: case "zap-state-update": this.onUpdateZapButtonVisual();
        //     break; — the in-family DONE port via the branch seam
        //     (the B233/B238 convention).
        "zap-state-update" => on_zap_state_update(),
        // JS: case "selector-picker-state-update": this
        //     .onUpdatePickerButtonVisual(); this.onUpdatePickerObserver
        //     (data); break; — the TWO JS calls ride ONE closure (the
        //     host wires both DONE ports inside; data FLOWS — probe P2).
        "selector-picker-state-update" => on_picker_state_update(data),
        // JS: case "selector-picker-picked": this.onPickerPickedCallback
        //     (data); break; — data FLOWS (probe P3).
        "selector-picker-picked" => on_picker_picked(data),
        // JS: case "zap-list-update": this.onUpdateZapValue();
        //     this.currentBoostData.changeWasMade = true; break; —
        //     THE ONLY WRITE arm (probe P4: the signal TRUE).
        "zap-list-update" => {
            on_zap_list_update();
            change_was_made = true;
        }
        // JS: case "zen-boosts-kill-editor": this.editorWindow.close();
        //     break; case "zen-boosts-active-change": this
        //     .editorWindow.close(); break; — TWO separate cases with
        //     the IDENTICAL body (the or-pattern arm — probe P5/P6).
        "zen-boosts-kill-editor" | "zen-boosts-active-change" => close_editor_window(),
        // JS: case "zen-theme-change": this.updateColorScheme(); break;
        "zen-theme-change" => on_theme_change(),
        // JS: NO default — the unknown topic falls through (probe
        // P8/P9: zero legs, signal false).
        _ => {}
    }
    // The write SIGNAL — the host applies changeWasMade=true on true.
    change_was_made
}

// --- B278: the arc-fill updater (Q0496 — the gradient-arc geometry;
// --- the to_xy Q0497 DONE port DIRECT same-module — the B259/B271
// --- precedent).

/// JS `Math.max`: NaN poisons the result. Rust `f64::max` returns the
/// non-NaN operand instead — the divergence is modeled away here (the
/// `js_max` sibling precedent — `src/zen/boosts/share_dialog.rs:247`).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Clean-room port: the gradient-arc updater (`updateArcFill(cx, cy,
/// radius, color1, color2)` — `src/zen/boosts/ZenBoostsEditor.mjs:1131`,
/// Q0496 — size 48, SYNC, dom-flag): the svg lookup «.zen-boost-color-
/// picker-arc-svg» VERBATIM; the RECURSION branch (`if (!svg) { init;
/// recurse; return; }`) — modelled as ONE retry: init_arc_svg seam +
/// the re-query + CONTINUE within the SAME call; the re-query NULL →
/// EARLY RETURN (the JS infinite-recursion stack-overflow path is NOT
/// modelled — a hang is worse than a divergence — the conservative
/// approximation, probe A3). The angle pair: angle1 = the host-extract
/// dotAngleDeg parameter; angle2 = angle1 + secondary_dot_angle_delta
/// — the SUM ported (the JS double-read of dotAngleDeg — the same
/// field; the undefined delta → the host coerces NaN — the B274 f64-
/// seam lesson — angle2 NaN, probe A7); r = dist * radius; thickness
/// = 2 CONSTANT PORT-SIDE; the TWO dot points via the to_xy Q0497
/// DONE port DIRECT (the same-module call — the B259 precedent); the
/// gradient legs: «#arc-gradient» + «#ag-stop1»/«#ag-stop2» query
/// VERBATIM + the stop-color setAttribute pair (color1/color2 ride) +
/// the x1/y1/x2/y2 setAttribute quadruple — the NUMBERS ride (the JS
/// String() coercion — the shortest round-trip — format! mirrors); the
/// ring sector: outerR = r + thickness/2; innerR = Math.max(r -
/// thickness/2, 1) — the js_max NaN-poisoning (the share_dialog
/// precedent) + the FLOOR at 1 (probe A6); delta = (angle2 - angle1 +
/// 360) % 360 — the TRUNCATED remainder (the Rust % operator matches
/// the JS % — a NEGATIVE delta PASSES THROUGH — probe A5); large =
/// delta > 180 ternary; the FOUR to_xy calls (the ORDER: angle2-inner
/// BEFORE angle1-inner — :1173-1174); the «M ... A ... L ... A ... Z»
/// path template VERBATIM (format!); the «.arc-fill» query + the set
/// attribute «d». Probe b278_probe.js A1-A10.
#[allow(clippy::too_many_arguments)]
pub fn update_arc_fill(
    cx: f64,
    cy: f64,
    radius: f64,
    color1: &str,
    color2: &str,
    angle1: f64,
    secondary_dot_angle_delta: f64,
    dist: f64,
    mut query_arc_svg: impl FnMut() -> Option<u64>,
    init_arc_svg: impl FnOnce(),
    mut query_selector: impl FnMut(u64, &str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, String),
) {
    // JS: const svg = this.doc.querySelector(".zen-boost-color-picker-arc-svg");
    // — the selector VERBATIM PORT-SIDE; the null result is REAL logic
    // (the recursion branch below — NOT a host precondition).
    let mut svg = query_arc_svg();
    // JS: if (!svg) { this.initArcSVG(); this.updateArcFill(cx, cy,
    //     radius, color1, color2); return; } — the RECURSION branch:
    //     init + re-query + CONTINUE (the single retry — the JS
    //     infinite-recursion stack-overflow path is NOT modelled —
    //     probe A2/A3).
    if svg.is_none() {
        init_arc_svg();
        svg = query_arc_svg();
        if svg.is_none() {
            return;
        }
    }
    // The re-query above proved Some — the handle is infallible here.
    let svg =
        svg.expect("update_arc_fill: the re-query above returned Some — the handle is infallible");
    // JS: const angle1 = this.currentBoostData.dotAngleDeg; — the
    //     host-extract parameter (angle1).
    // JS: const angle2 = this.currentBoostData.dotAngleDeg + this
    //     .currentBoostData.secondaryDotAngleDegDelta; — the SUM
    //     ported (the undefined delta → the host coerces NaN — the
    //     B274 f64-seam lesson — probe A7).
    let angle2 = angle1 + secondary_dot_angle_delta;
    // JS: const dist = this.currentBoostData.dotDistance; — the
    //     host-extract parameter (dist).
    // JS: const r = dist * radius;
    let r = dist * radius;
    // JS: const thickness = 2; — the constant PORT-SIDE.
    let thickness = 2.0;
    // JS: const [x1, y1] = toXY(angle1, r); — the Q0497 DONE port
    //     DIRECT (the same-module call — the B259 precedent).
    let (x1, y1) = to_xy(angle1, r, cx, cy);
    // JS: const [x2, y2] = toXY(angle2, r);
    let (x2, y2) = to_xy(angle2, r, cx, cy);
    // JS: const grad = svg.querySelector("#arc-gradient"); — the
    //     selector VERBATIM PORT-SIDE.
    let grad = query_selector(svg, "#arc-gradient");
    // JS: grad.querySelector("#ag-stop1").setAttribute("stop-color", color1);
    let stop1 = query_selector(grad, "#ag-stop1");
    set_attribute(stop1, "stop-color", color1.to_string());
    // JS: grad.querySelector("#ag-stop2").setAttribute("stop-color", color2);
    let stop2 = query_selector(grad, "#ag-stop2");
    set_attribute(stop2, "stop-color", color2.to_string());
    // JS: grad.setAttribute("x1", x1); grad.setAttribute("y1", y1);
    //     grad.setAttribute("x2", x2); grad.setAttribute("y2", y2); —
    //     the NUMBERS ride (the JS String() coercion — the shortest
    //     round-trip — format! mirrors).
    set_attribute(grad, "x1", format!("{}", x1));
    set_attribute(grad, "y1", format!("{}", y1));
    set_attribute(grad, "x2", format!("{}", x2));
    set_attribute(grad, "y2", format!("{}", y2));
    // JS: const outerR = r + thickness / 2;
    let outer_r = r + thickness / 2.0;
    // JS: const innerR = Math.max(r - thickness / 2, 1); — the js_max
    //     NaN-poisoning (the share_dialog precedent) + the FLOOR at 1
    //     (probe A6).
    let inner_r = js_max(r - thickness / 2.0, 1.0);
    // JS: const delta = (angle2 - angle1 + 360) % 360; — the TRUNCATED
    //     remainder (the Rust % operator matches the JS % — a NEGATIVE
    //     delta PASSES THROUGH — probe A5).
    let delta = (angle2 - angle1 + 360.0) % 360.0;
    // JS: const large = delta > 180 ? 1 : 0;
    let large = if delta > 180.0 { 1 } else { 0 };
    // JS: const [ox1, oy1] = toXY(angle1, outerR); const [ox2, oy2] =
    //     toXY(angle2, outerR); const [ix2, iy2] = toXY(angle2, innerR);
    //     const [ix1, iy1] = toXY(angle1, innerR); — the ORDER: the
    //     angle2-inner call BEFORE the angle1-inner (:1173-1174).
    let (ox1, oy1) = to_xy(angle1, outer_r, cx, cy);
    let (ox2, oy2) = to_xy(angle2, outer_r, cx, cy);
    let (ix2, iy2) = to_xy(angle2, inner_r, cx, cy);
    let (ix1, iy1) = to_xy(angle1, inner_r, cx, cy);
    // JS: const d = `M ${ox1} ${oy1} A ${outerR} ${outerR} 0 ${large} 1
    //     ${ox2} ${oy2} L ${ix2} ${iy2} A ${innerR} ${innerR} 0 ${large}
    //     0 ${ix1} ${iy1} Z`; — the template VERBATIM (format!).
    let d = format!(
        "M {} {} A {} {} 0 {} 1 {} {} L {} {} A {} {} 0 {} 0 {} {} Z",
        ox1, oy1, outer_r, outer_r, large, ox2, oy2, ix2, iy2, inner_r, inner_r, large, ix1, iy1
    );
    // JS: svg.querySelector(".arc-fill").setAttribute("d", d); — the
    //     selector VERBATIM PORT-SIDE.
    let arc_fill = query_selector(svg, ".arc-fill");
    set_attribute(arc_fill, "d", d);
}

// --- B279: the arc-SVG initializer (Q0498 — the §9 seam opened by
// --- B278 update_arc_fill; CLOSED by this port — the seam owner
// --- update_arc_fill is the B278 DONE port, same module).

/// Clean-room port: the arc-SVG initializer (`initArcSVG()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1183`, Q0498 — size 49, SYNC,
/// dom-flag, seam:initArcSVG — the B278 §9 registry line CLOSED by
/// this batch): builds the «.zen-boost-color-picker-arc-svg» tree
/// inside the «.zen-boost-color-picker-gradient» container — the
/// structure update_arc_fill (Q0496, B278 DONE) later fills. The NS
/// namespace literal «http://www.w3.org/2000/svg» rides VERBATIM at
/// all SIX createElementNS call sites (the share_dialog.rs:781
/// precedent — inline per call). The container-null result is a HOST
/// PRECONDITION (JS throws TypeError on null.clientWidth — NOT
/// modelled; the B277 get_element_by_id precedent); the
/// clientWidth/clientHeight guard IS real port-owned logic (the
/// integers' ONLY falsy value is 0 — probe B1/B1b). clientWidth/
/// clientHeight are host-extract INTEGERS (u64). w/h ride through
/// format! into width/height/viewBox (the JS String() coercion —
/// integers, no float quirks — probe B6). The cssText string rides
/// VERBATIM (spaces + semicolons — probe B5). The append-child order
/// (:1217-1230) builds the tree: (grad,stop1) (grad,stop2)
/// (defs,grad) (svg,defs) (svg,arcFill) (container,svg) — probe B7;
/// the container style «position:relative» rides BEFORE the final
/// append (:1229-1230 — probe B8). The ids «arc-gradient»/«ag-
/// stop1»/«ag-stop2», the offsets «0%»/«100%», the fill
/// «url(#arc-gradient)», the opacity «0.65» and the gradientUnits
/// «userSpaceOnUse» are VERBATIM (probe B4). Probe b279_probe.js
/// B1-B10; the CHAIN-WITNESS test wires the REAL update_arc_fill
/// (B278) onto the created structure.
#[allow(clippy::too_many_arguments)]
pub fn init_arc_svg(
    client_width: u64,
    client_height: u64,
    query_container: impl FnOnce() -> u64,
    mut create_element_ns: impl FnMut(&str, &str) -> u64,
    mut class_add: impl FnMut(u64, &str),
    mut set_attribute: impl FnMut(u64, &str, String),
    mut set_style: impl FnMut(u64, &str, String),
    mut append_child: impl FnMut(u64, u64),
) {
    // JS: const NS = "http://www.w3.org/2000/svg"; — the namespace
    //     literal rides VERBATIM PORT-SIDE at every createElementNS
    //     call site (the share_dialog.rs:781 inline precedent).
    // JS: const container = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient"); — the null result is a
    //     HOST PRECONDITION (JS TypeError on null.clientWidth — NOT
    //     modelled; the B277 get_element_by_id precedent).
    let container = query_container();
    // JS: if (!container.clientWidth || !container.clientHeight) {
    //     return; } — clientWidth/clientHeight are INTEGERS (host-
    //     extract u64); the ONLY falsy value is 0 — REAL port-owned
    //     logic (probe B1/B1b).
    if client_width == 0 || client_height == 0 {
        return;
    }
    // JS: const w = container.clientWidth; const h = container.clientHeight;
    let w = client_width;
    let h = client_height;
    // JS: const svg = this.doc.createElementNS(NS, "svg");
    let svg = create_element_ns("http://www.w3.org/2000/svg", "svg");
    // JS: svg.classList.add("zen-boost-color-picker-arc-svg");
    class_add(svg, "zen-boost-color-picker-arc-svg");
    // JS: svg.setAttribute("width", w); svg.setAttribute("height", h);
    //     svg.setAttribute("viewBox", `0 0 ${w} ${h}`); — the NUMBERS
    //     ride (the JS String() coercion — integers, no float quirks).
    set_attribute(svg, "width", format!("{}", w));
    set_attribute(svg, "height", format!("{}", h));
    set_attribute(svg, "viewBox", format!("0 0 {} {}", w, h));
    // JS: svg.style.cssText = "position:absolute; top:0; left:0;
    //     pointer-events:none; z-index:3;"; — the string VERBATIM.
    set_style(
        svg,
        "cssText",
        "position:absolute; top:0; left:0; pointer-events:none; z-index:3;".to_string(),
    );
    // JS: const defs = this.doc.createElementNS(NS, "defs");
    let defs = create_element_ns("http://www.w3.org/2000/svg", "defs");
    // JS: const grad = this.doc.createElementNS(NS, "linearGradient");
    let grad = create_element_ns("http://www.w3.org/2000/svg", "linearGradient");
    // JS: grad.setAttribute("id", "arc-gradient");
    //     grad.setAttribute("gradientUnits", "userSpaceOnUse");
    set_attribute(grad, "id", "arc-gradient".to_string());
    set_attribute(grad, "gradientUnits", "userSpaceOnUse".to_string());
    // JS: const stop1 = this.doc.createElementNS(NS, "stop");
    //     stop1.setAttribute("id", "ag-stop1");
    //     stop1.setAttribute("offset", "0%");
    let stop1 = create_element_ns("http://www.w3.org/2000/svg", "stop");
    set_attribute(stop1, "id", "ag-stop1".to_string());
    set_attribute(stop1, "offset", "0%".to_string());
    // JS: const stop2 = this.doc.createElementNS(NS, "stop");
    //     stop2.setAttribute("id", "ag-stop2");
    //     stop2.setAttribute("offset", "100%");
    let stop2 = create_element_ns("http://www.w3.org/2000/svg", "stop");
    set_attribute(stop2, "id", "ag-stop2".to_string());
    set_attribute(stop2, "offset", "100%".to_string());
    // JS: grad.appendChild(stop1); grad.appendChild(stop2);
    //     defs.appendChild(grad); svg.appendChild(defs); — the tree
    //     build order (:1217-1220 — probe B7).
    append_child(grad, stop1);
    append_child(grad, stop2);
    append_child(defs, grad);
    append_child(svg, defs);
    // JS: // Arc fill path — const arcFill = this.doc.createElementNS(NS, "path");
    let arc_fill = create_element_ns("http://www.w3.org/2000/svg", "path");
    // JS: arcFill.classList.add("arc-fill");
    class_add(arc_fill, "arc-fill");
    // JS: arcFill.setAttribute("fill", "url(#arc-gradient)");
    //     arcFill.setAttribute("opacity", "0.65");
    set_attribute(arc_fill, "fill", "url(#arc-gradient)".to_string());
    set_attribute(arc_fill, "opacity", "0.65".to_string());
    // JS: svg.appendChild(arcFill);
    append_child(svg, arc_fill);
    // JS: container.style.position = "relative"; — BEFORE the final
    //     append (:1229-1230 — probe B8).
    set_style(container, "position", "relative".to_string());
    // JS: container.appendChild(svg);
    append_child(container, svg);
}

// --- B280: the circle-radius updater (Q0495 — the BOTTOM-UP
// --- continuation of the picker-dot family: its SOLE callee
// --- update_arc_fill (Q0496) is the B278 DONE port via the
// --- host-wired seam; NO new NS seams opened).

/// Clean-room port: the circle-radius updater (`updateCircleRadius()`
/// — `src/zen/boosts/ZenBoostsEditor.mjs:1097`, Q0495 — size 24,
/// SYNC, dom-flag): scales the «.zen-boost-color-picker-circle» dot
/// to the boost distance + refreshes the gradient arc via the
/// update_arc_fill (Q0496, B278 DONE) seam. The gradient/circle
/// null results are HOST PRECONDITIONS (JS TypeErrors — NOT modelled;
/// the B277/B279 precedent); the rect rides through the
/// get_bounding_rect seam (the gradient handle — no dead seam).
/// QUIRKS pinned: (1) cx = rect.WIDTH / 2 — NO rect.left (contrast
/// setSecondaryDotPos centerX = rect.left + width/2 — probe C4);
/// (2) secondaryDotAngleDegDelta ?? 0 — the nullish coalescing is
/// PORT-SIDE (Option mirror: None → 0; Some(NaN) → NaN — ?? does NOT
/// catch NaN — probes C2/C3); (3) padding = 50 CONSTANT PORT-SIDE;
/// (4) the px template `${v}px` — format! (the px convention — the
/// SAME value dot_distance × radius × 2 on BOTH width/height legs);
/// (5) the hsl templates — dot_angle_deg and dot_distance × 100 ride
/// through format! (shortest round-trip — fractional C6; the SUM
/// angle rides in the SECOND color — Some(NaN) → NaN — C3); (6) the
/// order: setAttribute «animated»/«false» BEFORE the style legs; the
/// styles BEFORE the arc-fill call (:1112-1119 — probe C7). Probe
/// b280_probe.js C1-C9; the CHAIN-WITNESS test wires the REAL
/// update_arc_fill (B278) into the seam.
#[allow(clippy::too_many_arguments)]
pub fn update_circle_radius(
    dot_distance: f64,
    dot_angle_deg: f64,
    secondary_dot_angle_delta: Option<f64>,
    query_gradient: impl FnOnce() -> u64,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    query_circle: impl FnOnce() -> u64,
    mut set_attribute: impl FnMut(u64, &str, String),
    mut set_property: impl FnMut(u64, &str, &str),
    update_arc_fill: impl FnOnce(f64, f64, f64, &str, &str),
) {
    // JS: const gradient = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient"); — the null result is a
    //     HOST PRECONDITION (JS TypeError on getBoundingClientRect —
    //     NOT modelled; the B277/B279 precedent).
    let gradient = query_gradient();
    // JS: const rect = gradient.getBoundingClientRect(); — the rect
    //     provider seam (the DOMRect 4-tuple: left, top, width,
    //     height).
    let rect = get_bounding_rect(gradient);
    // JS: const padding = 50; — the constant PORT-SIDE.
    let padding = 50.0;
    // JS: const radius = (rect.width - padding) / 2;
    let radius = (rect.2 - padding) / 2.0;
    // JS: const cx = rect.width / 2; const cy = rect.height / 2; —
    //     QUIRK: cx takes rect.WIDTH only (NO rect.left — probe C4).
    let cx = rect.2 / 2.0;
    let cy = rect.3 / 2.0;
    // JS: const dotDistance = this.currentBoostData.dotDistance; —
    //     host-extract (parameter).
    // JS: const dotAngleDeg = this.currentBoostData.dotAngleDeg; —
    //     host-extract (parameter).
    // JS: const secondaryDotAngleDelta = this.currentBoostData
    //     .secondaryDotAngleDegDelta ?? 0; — the ?? 0 PORT-SIDE
    //     (Option mirror: None → 0; Some(NaN) → NaN — ?? does NOT
    //     catch NaN — probes C2/C3).
    let secondary_dot_angle_delta = secondary_dot_angle_delta.unwrap_or(0.0);
    // JS: const circle = this.doc.querySelector(
    //     ".zen-boost-color-picker-circle"); — null = HOST
    //     PRECONDITION (TypeError on setAttribute).
    let circle = query_circle();
    // JS: circle.setAttribute("animated", "false"); — the literals
    //     VERBATIM.
    set_attribute(circle, "animated", "false".to_string());
    // JS: circle.style.width = `${dotDistance * radius * 2}px`;
    //     circle.style.height = `${dotDistance * radius * 2}px`; —
    //     the px TEMPLATE; the SAME value on BOTH legs.
    let px_value = dot_distance * radius * 2.0;
    set_property(circle, "width", &format!("{}px", px_value));
    set_property(circle, "height", &format!("{}px", px_value));
    // JS: const dotColor = `hsl(${dotAngleDeg}deg, ${dotDistance *
    //     100}%, 55%)`; — the angle + the ×100 ride (shortest
    //     round-trip — fractional C6).
    let dot_color = format!("hsl({}deg, {}%, 55%)", dot_angle_deg, dot_distance * 100.0);
    // JS: const dotColorSec = `hsl(${dotAngleDeg +
    //     secondaryDotAngleDelta}deg, ${dotDistance * 100}%, 20%)`; —
    //     the SUM (Some(NaN) → NaN rides — C3).
    let dot_color_sec = format!(
        "hsl({}deg, {}%, 20%)",
        dot_angle_deg + secondary_dot_angle_delta,
        dot_distance * 100.0
    );
    // JS: this.updateArcFill(cx, cy, radius, dotColor, dotColorSec);
    //     — the B278 DONE port via the host-wired seam.
    update_arc_fill(cx, cy, radius, &dot_color, &dot_color_sec);
}

// --- B281: the secondary-dot positioner (Q0494 — the picker-dot
// --- family head: ALL FOUR follow-ups are DONE ports (the B280
// --- update_circle_radius closed the circle-radius edge); the
// --- deferred head of the B280 record).

/// Clean-room port: the secondary-dot positioner
/// (`setSecondaryDotPos(pixelX, pixelY)` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1043`, Q0494 — size 50, SYNC,
/// dom-flag): positions the «#zen-boost-color-picker-dot-secondary»
/// dot on the gradient + writes the boost-data fields. The
/// gradient/dotSec null results are HOST PRECONDITIONS (JS
/// TypeErrors — NOT modelled; the B277/B279/B280 precedent). QUIRKS
/// pinned: (1) the «+100» WEIRD constant in the delta formula
/// (verbatim — D4); (2) the TRUNCATED % 360 remainder + the
/// NEGATIVE WRAP += 360 (the wrap normalizes — truncated == euclidean
/// here — D3/D4); (3) the NULL branch: pixelX/Y = center + angle =
/// the CURRENT delta RIDES AS-IS — radians-as-degrees QUIRK (the
/// field is degrees; the formula treats angle as RADIANS — D5); (4)
/// the loose `== null` (null + undefined — the host coerces both) →
/// Option mirrors (D1/D1b); (5) the QUIRK PAIR: rect.left/top ARE
/// used here (contrast updateCircleRadius — no left/top — family);
/// (6) atan2 (y, x) argument order; (7) the LEFT-TO-RIGHT
/// multiplication cos×distance×radius; (8) the px template
/// format!("{}px"); (9) the FOUR follow-ups IN ORDER (toggle → dot →
/// circle → current — ALL DONE ports — :1088-1091); (10) the
/// written-state return (B251): (delta, pos_x, pos_y) — the three
/// currentBoostData writes; (11) the pos division — zero dimensions
/// → NaN/Inf (the JS semantics — f64 identical). Probe
/// b281_probe.js D1-D8; the CHAIN-WITNESS test wires the REAL
/// update_circle_radius (B280 DONE) into the seam.
#[allow(clippy::too_many_arguments)]
pub fn set_secondary_dot_pos(
    pixel_x: Option<f64>,
    pixel_y: Option<f64>,
    dot_distance: f64,
    primary_dot_angle_deg: f64,
    secondary_dot_angle_delta: f64,
    query_gradient: impl FnOnce() -> u64,
    query_dot_sec: impl FnOnce() -> u64,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    mut set_attribute: impl FnMut(u64, &str, String),
    mut set_property: impl FnMut(u64, &str, &str),
    update_button_toggle_visuals: impl FnOnce(),
    update_dot: impl FnOnce(),
    update_circle_radius: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> (f64, f64, f64) {
    // JS: const gradient = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient"); — null = HOST
    //     PRECONDITION (TypeError on getBoundingClientRect).
    let gradient = query_gradient();
    // JS: const dotSec = this.doc.querySelector(
    //     "#zen-boost-color-picker-dot-secondary"); — null = HOST
    //     PRECONDITION (TypeError on setAttribute).
    let dot_sec = query_dot_sec();
    // JS: const rect = gradient.getBoundingClientRect(); — the rect
    //     provider seam (the DOMRect 4-tuple: left, top, width,
    //     height).
    let rect = get_bounding_rect(gradient);
    // JS: const padding = 50; — the constant PORT-SIDE.
    let padding = 50.0;
    // JS: const centerX = rect.left + rect.width / 2;
    //     const centerY = rect.top + rect.height / 2; — QUIRK PAIR:
    //     left/top ARE used here (contrast updateCircleRadius).
    let center_x = rect.0 + rect.2 / 2.0;
    let center_y = rect.1 + rect.3 / 2.0;
    // JS: const radius = (rect.width - padding) / 2;
    let radius = (rect.2 - padding) / 2.0;
    // JS: const dotDistance = ...; const primaryDotAngleDeg = ...; —
    //     host-extract (parameters).
    // JS: let angle = null; if (pixelX == null || pixelY == null) {
    //     pixelX = centerX; pixelY = centerY;
    //     angle = this.currentBoostData.secondaryDotAngleDegDelta; }
    //     — the LOOSE == null (null + undefined — the host coerces
    //     both) → the Option mirrors; the NULL branch: the CENTER +
    //     the CURRENT delta RIDES AS-IS (radians-as-degrees QUIRK).
    //     DE-MORGAN mirror: the PIXEL branch runs ONLY when BOTH are
    //     Some (if-let — no expect needed — clippy clean).
    let (px_final, py_final, angle);
    if let (Some(pxv), Some(pyv)) = (pixel_x, pixel_y) {
        // JS: angle = Math.atan2(pixelY - centerY, pixelX - centerX);
        //     — the (y, x) argument order.
        angle = (pyv - center_y).atan2(pxv - center_x);
        // JS: pixelX = centerX + Math.cos(angle) * dotDistance *
        //     radius; pixelY = centerY + Math.sin(angle) *
        //     dotDistance * radius; — the LEFT-TO-RIGHT
        //     multiplication order.
        px_final = center_x + angle.cos() * dot_distance * radius;
        py_final = center_y + angle.sin() * dot_distance * radius;
    } else {
        px_final = center_x;
        py_final = center_y;
        angle = secondary_dot_angle_delta;
    }
    // JS: // Rad to degree — this.currentBoostData
    //     .secondaryDotAngleDegDelta = ((angle * 180) / Math.PI + 100
    //     - primaryDotAngleDeg) % 360; — the «+100» WEIRD constant
    //     (verbatim) + the TRUNCATED remainder (the Rust % operator
    //     matches the JS %).
    let mut delta_new =
        ((angle * 180.0) / std::f64::consts::PI + 100.0 - primary_dot_angle_deg) % 360.0;
    // JS: if (this.currentBoostData.secondaryDotAngleDegDelta < 0) {
    //     ... += 360; } — the NEGATIVE WRAP.
    if delta_new < 0.0 {
        delta_new += 360.0;
    }
    // JS: const relativeX = pixelX - rect.left;
    //     const relativeY = pixelY - rect.top;
    let relative_x = px_final - rect.0;
    let relative_y = py_final - rect.1;
    // JS: // Capture normalized position of dot for restoring it
    //     correctly later — ...secondaryDotPos.x = relativeX /
    //     rect.width; ... .y = relativeY / rect.height; — the
    //     WRITTEN-STATE values (zero dimensions → NaN/Inf — the JS
    //     semantics — f64 identical).
    let pos_x = relative_x / rect.2;
    let pos_y = relative_y / rect.3;
    // JS: dotSec.setAttribute("animated", "false"); — VERBATIM.
    set_attribute(dot_sec, "animated", "false".to_string());
    // JS: dotSec.style.left = `${relativeX}px`;
    //     dotSec.style.top = `${relativeY}px`; — the px TEMPLATE.
    set_property(dot_sec, "left", &format!("{}px", relative_x));
    set_property(dot_sec, "top", &format!("{}px", relative_y));
    // JS: this.updateButtonToggleVisuals(); this.updateDot();
    //     this.updateCircleRadius(); this.updateCurrentBoost(); —
    //     the FOUR follow-ups IN ORDER (ALL DONE ports — the B280
    //     closed the circle-radius edge).
    update_button_toggle_visuals();
    update_dot();
    update_circle_radius();
    update_current_boost();
    // The written-state return (B251): the THREE currentBoostData
    // writes — (delta, pos_x, pos_y).
    (delta_new, pos_x, pos_y)
}

// --- B282: the boost-size cycle handler (Q0488 — the editor cycle
// --- head: ALL THREE callees are DONE ports (update_size_button_
// --- visuals Q0502 / update_current_boost Q0509 / the manager's
// --- update_boost_size_override Q0529 — host-wired seam to a
// --- DIFFERENT module's DONE port — NO new NS seams opened).

/// Clean-room port: the boost-size cycle handler
/// (`onBoostSizePressed()` — `src/zen/boosts/ZenBoostsEditor.mjs:821`,
/// Q0488 — size 22, SYNC): cycles the boost size override through
/// the FIXED ring 1 → 1.1 → 1.25 → 1.5 → 0.9 → 1 (the WRAP step
/// rides the manager's update_boost_size_override with disable=true —
/// the ONLY step with that call). QUIRKS pinned: (1) the override
/// VALUE argument is read AFTER the assignment → the NEW value 1
/// (NOT the old 0.9 — E5/E9); (2) the LOOSE == on numbers (identical
/// to === — no coercion cases); NaN matches NOTHING → falls through
/// ALL branches → UNCHANGED + the follow legs STILL run (E6/E7);
/// (3) changeWasMade = true — the CONSTANT UNCONDITIONAL write
/// (host-side — the port returns only the DATA write — the B251
/// written-state convention adapted); (4) the follow ORDER: size
/// visuals BEFORE current-boost (:840-841 — E8); (5) the cycle
/// literals 1.1 / 1.25 / 1.5 / 0.9 / 1 VERBATIM (f64 — the same
/// representation on both presses — E8 full-cycle). Probe
/// b282_probe.js E1-E10; the follow-leg ORDER pinned via the harness
/// seams (the callees are established DONE ports — no chain-witness
/// needed this batch).
pub fn on_boost_size_pressed(
    size_override: f64,
    linked_browser: u64,
    update_boost_size_override: impl FnOnce(u64, f64, bool),
    update_size_button_visuals: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> f64 {
    // JS: this.currentBoostData.sizeOverride — host-extract
    //     (parameter).
    let mut size_override = size_override;
    // JS: if (this.currentBoostData.sizeOverride == 1) {
    //     this.currentBoostData.sizeOverride = 1.1; }
    if size_override == 1.0 {
        size_override = 1.1;
    // JS: } else if (... == 1.1) { ... = 1.25; }
    } else if size_override == 1.1 {
        size_override = 1.25;
    // JS: } else if (... == 1.25) { ... = 1.5; }
    } else if size_override == 1.25 {
        size_override = 1.5;
    // JS: } else if (... == 1.5) { ... = 0.9; }
    } else if size_override == 1.5 {
        size_override = 0.9;
    // JS: } else if (... == 0.9) { ... = 1;
    //     gZenBoostsManager.updateBoostSizeOverride(this.linkedBrowser,
    //         this.currentBoostData.sizeOverride, /* disable: */ true); }
    //     — the OVERRIDE CALL RIDES ONLY HERE (the wrap step); the
    //     VALUE argument is read AFTER the assignment → 1 (NOT the
    //     old 0.9 — E5/E9); the disable flag = the literal true.
    } else if size_override == 0.9 {
        size_override = 1.0;
        update_boost_size_override(linked_browser, size_override, true);
    }
    // JS: this.currentBoostData.changeWasMade = true; — the CONSTANT
    //     write UNCONDITIONAL (host-side — no leg; the port returns
    //     only the DATA write — B251 convention).
    // JS: this.updateSizeButtonVisuals(); — DONE port (Q0502).
    update_size_button_visuals();
    // JS: this.updateCurrentBoost(); — DONE port (Q0509).
    update_current_boost();
    // The written-state return (B251): the final sizeOverride
    // (UNCHANGED on the no-match/NaN fall-through).
    size_override
}

// --- B285: the visuals refresher (Q0521 — CLOSES the §9 seam row
// --- load_boost ← updateAllVisuals: the DONE callers
// --- on_load_boost_click + reset_boost (editor_ops.rs) wait on it;
// --- ALL TEN visual callees DONE (Q0462/Q0476/Q0481/Q0493/Q0495/
// --- Q0501/Q0502/Q0503/Q0504/Q0508) + getEmptyBoostEntry Q0536
// --- DONE — host-wired seams, ZERO new NS seams opened (seam
// --- economy — the B283→B284 bottom-up chain continues).

/// Clean-room port: the visuals refresher
/// (`updateAllVisuals()` — `src/zen/boosts/ZenBoostsEditor.mjs:1759`,
/// Q0521 — size 68, SYNC, dom-flag): refreshes the editor UI from
/// the current boost data — the ??= backfill + spread-merge
/// normalization (TYPED NO-OP — the EmptyBoostData fields always
/// exist; the host-boundary default fill === the JS ??= semantics —
/// the on_font_change :786 precedent: "non-observable at the
/// seam"), the editor text sync, the name text, the dot positions
/// (px), and the TEN visual follow-ups IN ORDER. QUIRKS pinned:
/// (1) the ??= backfill + the spread-merge loops are typed no-ops
/// (the getEmptyBoostEntry seam CALL kept verbatim — H11); (2) the
/// `|| ""` customCSS absorbtion (the typed &str rides); (3) the
/// editor text sync CONDITION (getText !== css → setText — H2);
/// (4) the sizeOverride falsy guard (0 / -0 / NaN → 1; Infinity
/// TRUTHY — rides — H3); (5) the normalization STRICT bounds
/// (>1 / <0 — x==1 / x==0 NO; the NaN comparisons FALSE — NaN
/// rides — H4); (6) BOTH axes divide when EITHER is out (the y-leg
/// triggers the x-division too — H4); (7) the zero-dimension
/// division → ±Inf / NaN (f64 === JS — the xPos Inf*0 = NaN →
/// "NaNpx" — H5); (8) the normalize→multiply round-trip (H7);
/// (9) the px template format!("{}px") (the Rust Display: 100.0 →
/// "100" === the JS `${100}` — H6); (10) the SECONDARY pos NOT
/// normalized (the primary dotPos ONLY — H12); (11) the written-
/// state return (B251 — the B281/B282 convention): (size_override,
/// dot_x, dot_y) — the three currentBoostData writes (the guard /
/// normalization unchanged values ride — H10); (12) the TEN visual
/// follow-ups IN ORDER (:1816-1825 — ALL DONE ports — H8). Probe
/// b285_probe.js H1-H13; the CHAIN-WITNESS test wires the REAL
/// update_dot (Q0493) + update_circle_radius (Q0495, B280 DONE)
/// into the CONSECUTIVE seams (the B281 D6 pattern).
#[allow(clippy::too_many_arguments)]
pub fn update_all_visuals(
    custom_css: &str,
    boost_name: &str,
    size_override: f64,
    dot_x: f64,
    dot_y: f64,
    dot_sec_x: f64,
    dot_sec_y: f64,
    get_empty_boost_entry: impl FnOnce() -> EmptyBoostEntry,
    editor_get_text: impl FnOnce() -> String,
    editor_set_text: impl FnOnce(String),
    get_element_by_id: impl FnOnce(&str) -> u64,
    set_text_content: impl FnOnce(u64, &str),
    query_dot_primary: impl FnOnce() -> u64,
    query_dot_secondary: impl FnOnce() -> u64,
    query_gradient: impl FnOnce() -> u64,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    mut set_property: impl FnMut(u64, &str, &str),
    update_font_button_visuals: impl FnOnce(),
    update_case_button_visuals: impl FnOnce(),
    update_size_button_visuals: impl FnOnce(),
    update_color_control_slider_visuals: impl FnOnce(),
    update_button_toggle_visuals: impl FnOnce(),
    update_dot: impl FnOnce(),
    update_circle_radius: impl FnOnce(),
    on_update_zap_value: impl FnOnce(),
    on_update_zap_button_visual: impl FnOnce(),
    on_update_code_button_visual: impl FnOnce(),
) -> (f64, f64, f64) {
    // JS: const defaults = gZenBoostsManager.getEmptyBoostEntry()
    //     .boostData; — the Q0536 DONE seam (host-wired — the CALL
    //     pinned by the probe H11). TYPED-MODEL note: `defaults`
    //     feeds ONLY the two no-op loops below — the typed
    //     EmptyBoostData fields always exist (the ??= backfill
    //     cannot fire) and the DotPos = {x, y} (the spread merge —
    //     current wins both fields — the defaults contribute
    //     nothing); the host-boundary default fill === the JS ??=
    //     semantics (the on_font_change :786 precedent:
    //     "non-observable at the seam"). The CALL rides verbatim;
    //     the value the underscore binding.
    let _defaults = get_empty_boost_entry().boost_data;
    // JS: for (const [key, value] of Object.entries(defaults)) {
    //     this.currentBoostData[key] ??= value; } — TYPED NO-OP
    //     (??= fires only on null/undefined — impossible in the
    //     typed domain — the H11 witness covers the seam call).
    // JS: for (const key of ["dotPos", "secondaryDotPos"]) {
    //     this.currentBoostData[key] = { ...defaults[key],
    //         ...this.currentBoostData[key] }; } — TYPED NO-OP
    //     (the spread: current wins both {x, y} — merged ==
    //     current — no value write; the object-identity churn is
    //     unobservable in the typed domain).
    // JS: const css = this.currentBoostData.customCSS || ""; —
    //     the `|| ""` absorbtion: the typed &str rides verbatim
    //     (the null/undefined cases are host-side — the "" rides
    //     as the "" — probe H2-empty-no-set).
    let css = custom_css;
    // JS: if (this.editorWindow._editor.getText() !== css) {
    //     this.editorWindow._editor.setText(css); } — the
    //     CodeMirror seams (the null _editor = HOST PRECONDITION —
    //     the TypeError precedent B277/B279/B280/B281 — NOT
    //     modelled).
    let current_text = editor_get_text();
    if current_text != css {
        editor_set_text(css.to_string());
    }
    // JS: this.doc.getElementById("zen-boost-name-text")
    //     .textContent = this.currentBoostData.boostName; — the
    //     null = HOST PRECONDITION.
    let name_el = get_element_by_id("zen-boost-name-text");
    set_text_content(name_el, boost_name);
    // JS: const dot = this.doc.querySelector(
    //     "#zen-boost-color-picker-dot-primary");
    //     const dotSec = this.doc.querySelector(
    //     "#zen-boost-color-picker-dot-secondary");
    //     const gradient = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient"); — the nulls = HOST
    //     PRECONDITIONS (TypeError on .style /
    //     getBoundingClientRect). The named zero-arg seams (the
    //     B281 query-gradient/query-dot-sec style — the selector
    //     literals ride the comments + the tests).
    let dot = query_dot_primary();
    let dot_sec = query_dot_secondary();
    let gradient = query_gradient();
    // JS: const rect = gradient.getBoundingClientRect(); — the
    //     DOMRect 4-tuple: (left, top, width, height) — width =
    //     .2, height = .3 (the B280/B281 convention).
    let rect = get_bounding_rect(gradient);
    // JS: if (!this.currentBoostData.sizeOverride) {
    //     this.currentBoostData.sizeOverride = 1; } — the JS
    //     falsy for numbers: 0 / -0 / NaN (the -0.0 == 0.0 —
    //     Rust identical); the Infinity TRUTHY — rides (probe
    //     H3-inf).
    let mut size_final = size_override;
    if size_final == 0.0 || size_final.is_nan() {
        size_final = 1.0;
    }
    // JS: if (this.currentBoostData.dotPos.x > 1 ||
    //     this.currentBoostData.dotPos.x < 0 ||
    //     this.currentBoostData.dotPos.y > 1 ||
    //     this.currentBoostData.dotPos.y < 0) {
    //     this.currentBoostData.dotPos.x =
    //         this.currentBoostData.dotPos.x / rect.width;
    //     this.currentBoostData.dotPos.y =
    //         this.currentBoostData.dotPos.y / rect.height; }
    let mut x_final = dot_x;
    let mut y_final = dot_y;
    // — the STRICT bounds (x==1 / x==0 — NO; probe H4-boundary);
    //     the NaN comparisons FALSE (the NaN x ALONE — no
    //     normalize — probe H4-nan-alone); BOTH axes when EITHER
    //     is out (the y-leg triggers the x-division — probe
    //     H4-y-alone); the zero-dimension division → ±Inf / NaN
    //     (the f64 === the JS IEEE — probe H5). LINT REJECTED:
    //     clippy manual_range_contains suggests
    //     !(0.0..=1.0).contains(&v) — but contains(NaN) = false
    //     → !contains = TRUE → the NaN case WOULD normalize
    //     (DIVERGES from the JS — the NaN comparisons FALSE —
    //     probe H4-nan-alone / H4-nan-y-trigger). The verbatim
    //     ||-chain stays.
    #[allow(clippy::manual_range_contains)]
    let out_of_range = x_final > 1.0 || x_final < 0.0 || y_final > 1.0 || y_final < 0.0;
    if out_of_range {
        x_final /= rect.2;
        y_final /= rect.3;
    }
    // JS: const xPos = this.currentBoostData.dotPos.x *
    //     rect.width; const yPos = this.currentBoostData.dotPos.y
    //     * rect.height; — the normalize→multiply round-trip
    //     (probe H7).
    let x_pos = x_final * rect.2;
    let y_pos = y_final * rect.3;
    // JS: dot.style.left = `${xPos}px`; dot.style.top =
    //     `${yPos}px`; — the px template (the Rust Display:
    //     100.0 → "100" === the JS `${100}` — probe H6; the NaN →
    //     "NaN" both — probe H5).
    set_property(dot, "left", &format!("{}px", x_pos));
    set_property(dot, "top", &format!("{}px", y_pos));
    // JS: const xPosSec = this.currentBoostData
    //     .secondaryDotPos.x * rect.width; const yPosSec = ...;
    //     dotSec.style.left = `${xPosSec}px`;
    //     dotSec.style.top = `${yPosSec}px`; — the SECONDARY pos
    //     NOT normalized (the normalization covers the PRIMARY
    //     dotPos ONLY — probe H12).
    let x_pos_sec = dot_sec_x * rect.2;
    let y_pos_sec = dot_sec_y * rect.3;
    set_property(dot_sec, "left", &format!("{}px", x_pos_sec));
    set_property(dot_sec, "top", &format!("{}px", y_pos_sec));
    // JS: the TEN visual follow-ups IN ORDER (:1816-1825) — ALL
    //     DONE ports (host-wired zero-arg seams — the B281
    //     style): updateFontButtonVisuals (Q0508) →
    //     updateCaseButtonVisuals (Q0501) → updateSizeButtonVisuals
    //     (Q0502) → updateColorControlSliderVisuals (Q0504) →
    //     updateButtonToggleVisuals (Q0503) → updateDot (Q0493) →
    //     updateCircleRadius (Q0495) → onUpdateZapValue (Q0481) →
    //     onUpdateZapButtonVisual (Q0476) → onUpdateCodeButtonVisual
    //     (Q0462).
    update_font_button_visuals();
    update_case_button_visuals();
    update_size_button_visuals();
    update_color_control_slider_visuals();
    update_button_toggle_visuals();
    update_dot();
    update_circle_radius();
    on_update_zap_value();
    on_update_zap_button_visual();
    on_update_code_button_visual();
    // The written-state return (B251 — the B281/B282 convention):
    // (size_override, dot_x, dot_y) — the three currentBoostData
    // writes (the guard / normalization unchanged values ride —
    // probe H10; the host applies the triple).
    (size_final, x_final, y_final)
}

// --- B286: the import-glint animation (ZenBoostsEditor.mjs :1608) —
// --- Q0516 windowImportAnimation. Closes the UNREGISTERED seam of
// --- the DONE on_load_boost_click (editor_ops.rs:631 — the seam was
// --- declared there but never made it into the §9 registry; the
// --- head_scan #34 caught it). The rAF/then legs ride the Box
// --- 'static seams (§2 — the B267/B268/folders_ops precedent); the
// --- promise is NOT modeled (B205/B257 — the seam carries the
// --- handles + the then-box). reduce_motion is the EAGER
// --- host-extract bool (the JS reads it INSIDE the rAF body — the
// --- read-timing divergence is DOCUMENTED, NOT fixed — the B268
// --- on_code_button_pressed precedent; the show_scroll_to_tab
// --- reduce_motion param precedent, space_element.rs:1143).

/// The import-animation keyframe carrier — the ScrollToTabKeyframes
/// precedent (space_element.rs:1095): the literals live in the port
/// bodies; the tests pin them through the seam. The three variants
/// mirror the THREE JS animate() shapes (:1635/:1648/:1658).
#[derive(Debug, Clone, PartialEq)]
pub enum ImportAnimKeyframes {
    /// anim1 (:1635): `[{ top: "100%", opacity: 0.5 },
    /// { top: "-50%", opacity: 1 }]` — the from/to pairs.
    Glint {
        top: (String, String),
        opacity: (f64, f64),
    },
    /// anim2 (:1648): `[{"--background-top": "150%"},
    /// {"--background-top": "-50%"}]` — the CSS custom property
    /// (the field name is the Rust spelling — the host maps it
    /// back to "--background-top").
    Border { background_top: (String, String) },
    /// anim3 (:1658): `[{ opacity: 0 }, { opacity: 1 },
    /// { opacity: 0 }]` — the THREE-value triple (the quirk: the
    /// shape differs from the pair variants).
    Shadow { opacity: (f64, f64, f64) },
}

/// The animate() options carrier (:1640/:1650/:1660): the JS opts
/// objects. The QUIRK: anim3 has NO `delay` key (the JS omits it —
/// the Web Animations default applies) — the Option NONE models the
/// ABSENT key (the host maps None to the default; the key is NOT
/// fabricated as 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImportAnimOptions {
    pub duration: f64,
    pub delay: Option<f64>,
    pub fill: &'static str,
    pub easing: &'static str,
}

/// Clean-room port: the import-glint animation
/// (`windowImportAnimation()` — `src/zen/boosts/ZenBoostsEditor.mjs:1608`,
/// Q0516 — size 66, dom-flag). Closes the UNREGISTERED seam of the
/// DONE on_load_boost_click (editor_ops.rs:631 — the THIRD inner
/// leg: set_current_boost_data → update_all_visuals →
/// window_import_animation). Pins: probe b286_probe.js H1-H8 (Node
/// v24 host-language reimplementation; NOT original-code runs). The
/// rAF body rides the Box 'static seam (§2 — B267/B268 precedent);
/// the Promise.all().then() cleanup is the on_animations_finished
/// seam (the promise is NOT modeled — B205/B257: the seam carries
/// the Vec<u64> handles + the then-box). The falsy wrapper = handle
/// 0 (§3 harness convention — the selector_ops event_target == 0
/// precedent). The EAGER reduce_motion param (the B268 read-timing
/// divergence precedent — the JS reads openerWindow.gReduceMotion
/// INSIDE the rAF body; DOCUMENTED, NOT fixed).
#[allow(clippy::too_many_arguments)] // 9 seams — the B125/B285 precedent
pub fn window_import_animation(
    query_window_wrapper: impl FnOnce() -> u64,
    create_element: impl Fn(&str) -> u64,
    set_element_id: impl Fn(u64, &str),
    reduce_motion: bool,
    remove_element: impl Fn(u64) + 'static,
    append_child: impl Fn(u64, u64) + 'static,
    animate: impl Fn(u64, ImportAnimKeyframes, ImportAnimOptions) -> u64 + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    on_animations_finished: impl FnOnce(Vec<u64>, Box<dyn FnOnce() + 'static>) + 'static,
) {
    // JS: const windowWrapper = this.doc.getElementById("zenBoostWindow");
    let window_wrapper = query_window_wrapper();
    // JS: if (!windowWrapper) { return; } — the falsy guard; null =
    //     handle 0 (§3 harness convention — the selector_ops
    //     event_target == 0 precedent).
    if window_wrapper == 0 {
        return;
    }
    // JS: const element = this.doc.createElement("div");
    //     element.id = "import-animation";
    let element = create_element("div");
    set_element_id(element, "import-animation");
    // JS: const elementBorder = this.doc.createElement("div");
    //     elementBorder.id = "import-animation-border";
    let element_border = create_element("div");
    set_element_id(element_border, "import-animation-border");
    // JS: const elementShadow = this.doc.createElement("div");
    //     elementShadow.id = "import-animation-shadow";
    let element_shadow = create_element("div");
    set_element_id(element_shadow, "import-animation-shadow");
    // JS: this.editorWindow.requestAnimationFrame(() => { ... });
    // — the rAF body: the 'static seams captured via Box (§2 —
    //     B267/B268 precedent). The EAGER reduce_motion (the JS
    //     reads it INSIDE the body — the read-timing divergence
    //     DOCUMENTED, NOT fixed — B268 precedent).
    request_animation_frame(Box::new(move || {
        // JS: if (this.openerWindow.gReduceMotion) {
        //         element.remove(); elementBorder.remove();
        //         elementShadow.remove(); return; }
        if reduce_motion {
            remove_element(element);
            remove_element(element_border);
            remove_element(element_shadow);
            return;
        }
        // JS: windowWrapper.appendChild(element);
        //     windowWrapper.appendChild(elementBorder);
        //     windowWrapper.appendChild(elementShadow);
        append_child(window_wrapper, element);
        append_child(window_wrapper, element_border);
        append_child(window_wrapper, element_shadow);
        // JS: const anim1 = element.animate(
        //       [{ top: "100%", opacity: 0.5 },
        //        { top: "-50%", opacity: 1 }],
        //       { duration: 350, delay: 120, fill: "forwards",
        //         easing: "ease-out" });
        let anim1 = animate(
            element,
            ImportAnimKeyframes::Glint {
                top: ("100%".to_string(), "-50%".to_string()),
                opacity: (0.5, 1.0),
            },
            ImportAnimOptions {
                duration: 350.0,
                delay: Some(120.0),
                fill: "forwards",
                easing: "ease-out",
            },
        );
        // JS: const anim2 = elementBorder.animate(
        //       [{ "--background-top": "150%" },
        //        { "--background-top": "-50%" }],
        //       { duration: 350, delay: 200, fill: "forwards",
        //         easing: "ease-out" });
        let anim2 = animate(
            element_border,
            ImportAnimKeyframes::Border {
                background_top: ("150%".to_string(), "-50%".to_string()),
            },
            ImportAnimOptions {
                duration: 350.0,
                delay: Some(200.0),
                fill: "forwards",
                easing: "ease-out",
            },
        );
        // JS: const anim3 = elementShadow.animate(
        //       [{ opacity: 0 }, { opacity: 1 }, { opacity: 0 }],
        //       { duration: 460, fill: "forwards",
        //         easing: "ease-out" }); — QUIRK: NO delay key
        //     (the Option NONE models the ABSENT key — probe H4).
        let anim3 = animate(
            element_shadow,
            ImportAnimKeyframes::Shadow {
                opacity: (0.0, 1.0, 0.0),
            },
            ImportAnimOptions {
                duration: 460.0,
                delay: None,
                fill: "forwards",
                easing: "ease-out",
            },
        );
        // JS: Promise.all([anim1.finished, anim2.finished,
        //     anim3.finished]).then(() => { element.remove();
        //     elementBorder.remove(); elementShadow.remove(); });
        // — the promise is NOT modeled (B205/B257): the seam
        //     carries the handles (Vec<u64> — §3) + the then-box;
        //     the host fires the box when all finish.
        on_animations_finished(
            vec![anim1, anim2, anim3],
            Box::new(move || {
                remove_element(element);
                remove_element(element_border);
                remove_element(element_shadow);
            }),
        );
    }));
}

// --- B287: the picker-dot positioner (Q0492 — the seam-scan catch:
// --- the set_dot_pos seam of the DONE ports on_mouse_move (Q0484) /
// --- on_theme_picker_click (Q0491) was declared but NEVER registered
// --- in §9 — the B286 registry-gap lesson applied).

/// JS `Math.min`: NaN poisons the result — the `js_max` sibling
/// (the B278 block above) + the `share_dialog.rs:257` precedent.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Clean-room carrier of the `currentBoostData` / `lastDotSetPos`
/// writes performed by `setDotPos` (the B251 written-state convention
/// adapted — the B282 doc note: the port RETURNS the DATA writes;
/// the host applies them). `auto_theme` / `last_dot_set_pos` are
/// CONDITIONAL writes (None = the branch did not touch them — the
/// on_theme_picker_click Option-return precedent).
#[derive(Clone, Debug, PartialEq)]
pub struct SetDotPosWritten {
    /// `currentBoostData.dotAngleDeg` — the degrees write (BOTH
    /// branches write: the NULL branch writes the literal 0).
    pub dot_angle_deg: f64,
    /// `currentBoostData.dotDistance` — the 0-1 normalized distance.
    pub dot_distance: f64,
    /// `currentBoostData.dotPos` — the (x, y) normalized position.
    pub dot_pos: (f64, f64),
    /// `currentBoostData.secondaryDotPos` — the (x, y) normalized
    /// secondary position.
    pub secondary_dot_pos: (f64, f64),
    /// `currentBoostData.autoTheme = false` — the ELSE-branch-only
    /// write (None = the NULL branch — NOT touched).
    pub auto_theme: Option<bool>,
    /// `lastDotSetPos = { x: pixelX, y: pixelY }` — the !animate +
    /// nDistance > 15 write ONLY; the values ride RAW (the inner
    /// None = a stored null — the JS stores the null reference
    /// as-is).
    pub last_dot_set_pos: Option<(Option<f64>, Option<f64>)>,
}

/// Clean-room port: the picker-dot positioner (`setDotPos(pixelX,
/// pixelY, animate = true)` — `src/zen/boosts/ZenBoostsEditor.mjs:906`,
/// Q0492 — size 104, SYNC, dom-flag): the SEAM-SCAN catch — the
/// `set_dot_pos` seam of the DONE ports on_mouse_move (Q0484 :1611,
/// animate=false) / on_theme_picker_click (Q0491 :1095,
/// !wasDragging) + the NS shuffleBoost :1697 (animate=true) — was
/// declared but NEVER registered in §9 (the B286 registry-gap
/// lesson). The `animate` DEFAULT (true) is host-resolved (the
/// parameter carries the resolved value — the call-site literals).
/// QUIRKS pinned: (1) the ATAN2 ROUND-TRIP — the degrees use the
/// SECOND atan2 on the UPDATED coords (NOT the first angle —
/// verbatim; the f64 drift is input-dependent — probe H5
/// output-identical for the pinned input); (2) the `+ 100` WEIRD
/// constant BEFORE the `% 360` + the SIGNED remainder (the Rust %
/// matches the JS %) + the negative wrap; (3) the lastDotSetPos
/// THRESHOLD 15 (STRICT >) + the RAW write (a null pixel rides into
/// the state as None); (4) the NULL→0 COERCION in the !animate
/// distance (the JS null arithmetic — the undefined→NaN divergence
/// DOCUMENTED, unreachable from the current callers); (5) the
/// Math.min CLAMP (the js_min NaN cascade) + dotDistance =
/// distance / radius (zero radius → Inf — f64 identical); (6) the
/// padding 50 + the CENTER from left/top/width (the B280 C4
/// CONTRAST: left/top ARE used here); (7) the autoTheme = false
/// ELSE-branch-only write + the onToggleDisable(false) guard (the
/// Q0499 DONE host-wired). The `secondaryDotAngleDegDelta` rides
/// host-extract f64 (the manager factory initializes 55 —
/// ZenBoostsManager.sys.mjs:207 — always numeric). The FOUR
/// follow-ups (updateButtonToggleVisuals / updateDot /
/// updateCircleRadius / updateCurrentBoost — ALL DONE) run LAST in
/// order. Probe b287_probe.js H1-H10 (38/38).
#[allow(clippy::too_many_arguments)]
pub fn set_dot_pos(
    pixel_x: Option<f64>,
    pixel_y: Option<f64>,
    animate: bool,
    enable_color_boost: bool,
    secondary_dot_angle_deg_delta: f64,
    last_dot_x: Option<f64>,
    last_dot_y: Option<f64>,
    query_gradient: impl FnOnce() -> u64,
    query_dot: impl FnOnce() -> u64,
    query_dot_sec: impl FnOnce() -> u64,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    mut set_attribute: impl FnMut(u64, &str, String),
    mut set_property: impl FnMut(u64, &str, &str),
    on_toggle_disable: impl FnOnce(bool),
    update_button_toggle_visuals: impl FnOnce(),
    update_dot: impl FnOnce(),
    update_circle_radius: impl FnOnce(),
    update_current_boost: impl FnOnce(),
) -> SetDotPosWritten {
    // JS: const gradient = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient");
    // JS: const dot = this.doc.querySelector(
    //     "#zen-boost-color-picker-dot-primary");
    // JS: const dotSec = this.doc.querySelector(
    //     "#zen-boost-color-picker-dot-secondary"); — null = HOST
    //     PRECONDITION (TypeError on getBoundingClientRect /
    //     setAttribute — the B281 precedent).
    let gradient = query_gradient();
    let dot = query_dot();
    let dot_sec = query_dot_sec();
    // JS: const rect = gradient.getBoundingClientRect(); — the rect
    //     provider seam (the DOMRect 4-tuple: left, top, width,
    //     height).
    let rect = get_bounding_rect(gradient);
    // JS: const padding = 50; — the constant PORT-SIDE.
    let padding = 50.0;
    // JS: const centerX = rect.left + rect.width / 2;
    //     const centerY = rect.top + rect.height / 2; — the B280 C4
    //     CONTRAST: left/top ARE used here (with width/height).
    let center_x = rect.0 + rect.2 / 2.0;
    let center_y = rect.1 + rect.3 / 2.0;
    // JS: const radius = (rect.width - padding) / 2;
    let radius = (rect.2 - padding) / 2.0;
    // JS: let pixelXSec = pixelX; let pixelYSec = pixelY; — the
    //     INITIAL values are DEAD (both branches reassign before
    //     any read — probe H1/H3) — the port binds per-branch.
    // JS: if (!animate) { let nDistance = Math.sqrt(
    //     (pixelX - this.lastDotSetPos.x) ** 2 +
    //     (pixelY - this.lastDotSetPos.y) ** 2); — the `** 2`
    //     rides as x*x (IEEE-identical — the on_mouse_move :1584
    //     precedent); the LOOSE null arithmetic: null coerces to 0
    //     (unwrap_or(0.0); the undefined→NaN divergence DOCUMENTED —
    //     unreachable from the current callers); if (nDistance
    //     > 15) { this.lastDotSetPos = { x: pixelX, y: pixelY }; }
    //     — the STRICT > + the RAW write (the null pixel rides as
    //     None).
    let mut last_dot_written: Option<(Option<f64>, Option<f64>)> = None;
    if !animate {
        let dx = pixel_x.unwrap_or(0.0) - last_dot_x.unwrap_or(0.0);
        let dy = pixel_y.unwrap_or(0.0) - last_dot_y.unwrap_or(0.0);
        let n_distance = (dx * dx + dy * dy).sqrt();
        if n_distance > 15.0 {
            last_dot_written = Some((pixel_x, pixel_y));
        }
    }
    // JS: if (pixelX == null || pixelY == null) { pixelX = centerX;
    //     pixelY = centerY; pixelXSec = centerX; pixelYSec =
    //     centerY; this.currentBoostData.dotAngleDeg = 0;
    //     this.currentBoostData.dotDistance = 0; } else { ... } —
    //     the LOOSE == null (null + undefined — the host coerces
    //     both) → the Option mirrors; DE-MORGAN mirror: the PIXEL
    //     branch runs ONLY when BOTH are Some (if-let — no expect
    //     needed — clippy clean).
    let (px_final, py_final, px_sec_final, py_sec_final, dot_angle_deg, dot_distance, auto_theme);
    if let (Some(pxv), Some(pyv)) = (pixel_x, pixel_y) {
        // JS: let distance = Math.sqrt((pixelX - centerX) ** 2 +
        //     (pixelY - centerY) ** 2); — the `** 2` as x*x.
        let dx = pxv - center_x;
        let dy = pyv - center_y;
        let mut distance = (dx * dx + dy * dy).sqrt();
        // JS: distance = Math.min(distance, radius); // Clamp
        //     distance
        distance = js_min(distance, radius);
        // JS: const angle = Math.atan2(pixelY - centerY, pixelX -
        //     centerX); — the (y, x) argument order.
        let angle = (pyv - center_y).atan2(pxv - center_x);
        // JS: pixelX = centerX + Math.cos(angle) * distance;
        //     pixelY = centerY + Math.sin(angle) * distance; — the
        //     LEFT-TO-RIGHT multiplication order.
        let px_new = center_x + angle.cos() * distance;
        let py_new = center_y + angle.sin() * distance;
        // JS: this.currentBoostData.dotAngleDeg = ((Math.atan2(
        //     pixelY - centerY, pixelX - centerX) * 180) /
        //     Math.PI + 100) % 360; — the ATAN2 ROUND-TRIP: the
        //     SECOND call on the UPDATED coords (NOT the first
        //     angle — verbatim; the f64 drift is input-dependent —
        //     probe H5); the `+ 100` WEIRD constant; the SIGNED
        //     remainder (the Rust % matches the JS % — the B281
        //     :2771 precedent).
        let mut deg = ((py_new - center_y).atan2(px_new - center_x) * 180.0 / std::f64::consts::PI
            + 100.0)
            % 360.0;
        // JS: if (this.currentBoostData.dotAngleDeg < 0) {
        //     ... += 360; } — the NEGATIVE WRAP.
        if deg < 0.0 {
            deg += 360.0;
        }
        // JS: this.currentBoostData.dotDistance = distance /
        //     radius; — the 0-1 map (zero/negative radius →
        //     Inf/NaN — the JS semantics — f64 identical).
        let dist_written = distance / radius;
        // JS: const angleSec = (angle + (this.currentBoostData
        //     .secondaryDotAngleDegDelta * Math.PI) / 180) %
        //     (Math.PI * 2); — the FIRST angle + the delta RADIANS
        //     conversion; the SIGNED % (a negative sum keeps its
        //     sign — cos/sin absorb it — probe H10).
        let angle_sec = (angle + (secondary_dot_angle_deg_delta * std::f64::consts::PI) / 180.0)
            % (std::f64::consts::PI * 2.0);
        // JS: pixelXSec = centerX + Math.cos(angleSec) * distance;
        //     pixelYSec = centerY + Math.sin(angleSec) * distance;
        let px_sec_new = center_x + angle_sec.cos() * distance;
        let py_sec_new = center_y + angle_sec.sin() * distance;
        // JS: if (!this.currentBoostData.enableColorBoost) {
        //     this.onToggleDisable(false); } — the Q0499 DONE
        //     host-wired guard (the literal false argument).
        if !enable_color_boost {
            on_toggle_disable(false);
        }
        // JS: this.currentBoostData.autoTheme = false; — the
        //     UNCONDITIONAL ELSE-branch write (the B251
        //     written-state — the host applies).
        px_final = px_new;
        py_final = py_new;
        px_sec_final = px_sec_new;
        py_sec_final = py_sec_new;
        dot_angle_deg = deg;
        dot_distance = dist_written;
        auto_theme = Some(false);
    } else {
        // JS: the NULL branch — the CENTER for BOTH dots + the
        //     ZERO data writes (probe H3); autoTheme NOT touched.
        px_final = center_x;
        py_final = center_y;
        px_sec_final = center_x;
        py_sec_final = center_y;
        dot_angle_deg = 0.0;
        dot_distance = 0.0;
        auto_theme = None;
    }
    // JS: const relativeX = pixelX - rect.left;
    //     const relativeY = pixelY - rect.top;
    //     const relativeXSec = pixelXSec - rect.left;
    //     const relativeYSec = pixelYSec - rect.top;
    let relative_x = px_final - rect.0;
    let relative_y = py_final - rect.1;
    let relative_x_sec = px_sec_final - rect.0;
    let relative_y_sec = py_sec_final - rect.1;
    // JS: this.currentBoostData.dotPos.x = relativeX / rect.width;
    //     ...secondaryDotPos.y = relativeYSec / rect.height; — the
    //     WRITTEN-STATE values (zero dimensions → NaN/Inf — the JS
    //     semantics — f64 identical — the B281 :2787 precedent).
    let dot_pos = (relative_x / rect.2, relative_y / rect.3);
    let secondary_dot_pos = (relative_x_sec / rect.2, relative_y_sec / rect.3);
    // JS: dot.setAttribute("animated", animate ? "true" : "false");
    let animated = if animate { "true" } else { "false" };
    set_attribute(dot, "animated", animated.to_string());
    // JS: dot.style.left = `${relativeX}px`;
    //     dot.style.top = `${relativeY}px`; — the px TEMPLATE.
    set_property(dot, "left", &format!("{}px", relative_x));
    set_property(dot, "top", &format!("{}px", relative_y));
    // JS: dotSec.setAttribute("animated", animate ? "true" : "false");
    //     dotSec.style.left = `${relativeXSec}px`;
    //     dotSec.style.top = `${relativeYSec}px`;
    set_attribute(dot_sec, "animated", animated.to_string());
    set_property(dot_sec, "left", &format!("{}px", relative_x_sec));
    set_property(dot_sec, "top", &format!("{}px", relative_y_sec));
    // JS: this.updateButtonToggleVisuals(); this.updateDot();
    //     this.updateCircleRadius(); this.updateCurrentBoost(); —
    //     the FOUR follow-ups IN ORDER (ALL DONE ports — the
    //     picker-dot family circle closed by B280/B285).
    update_button_toggle_visuals();
    update_dot();
    update_circle_radius();
    update_current_boost();
    // The written-state return (B251): the currentBoostData +
    // lastDotSetPos writes.
    SetDotPosWritten {
        dot_angle_deg,
        dot_distance,
        dot_pos,
        secondary_dot_pos,
        auto_theme,
        last_dot_set_pos: last_dot_written,
    }
}

// --- B288: the boost shuffle (Q0517 — the picker-family continuation:
// --- ALL THREE callees DONE — setDotPos B287 / updateCurrentBoost /
// --- updateAllVisuals B285; head_scan #25).

/// Clean-room carrier of the `currentBoostData` writes performed by
/// `shuffleBoost` (the B251 written-state convention; the
/// on_theme_picker_click return precedent adapted).
#[derive(Clone, Debug, PartialEq)]
pub struct ShuffleBoostWritten {
    /// `currentBoostData.fontFamily` — the resolveFontSlot result
    /// (None = the JS null — the font NOT resolved).
    pub font_family: Option<String>,
    /// `currentBoostData.smartInvert` — the rand > 0.5 STRICT test.
    pub smart_invert: bool,
    /// `currentBoostData.autoTheme = false` — the CONSTANT write.
    pub auto_theme: bool,
    /// `currentBoostData.brightness` — the rand.
    pub brightness: f64,
    /// `currentBoostData.contrast` — the rand.
    pub contrast: f64,
    /// `currentBoostData.saturation` — the rand.
    pub saturation: f64,
    /// `currentBoostData.secondaryDotAngleDegDelta` — the
    /// rand * 360 (written BEFORE the setDotPos call — the member
    /// read chain documented in the port doc).
    pub secondary_dot_angle_deg_delta: f64,
    /// `currentBoostData.changeWasMade = true` — the CONSTANT write.
    pub change_was_made: bool,
}

/// Clean-room port: the boost shuffle (`shuffleBoost()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:1678`, Q0517 — size 29, SYNC,
/// dom-flag, head #25): the RANDOM boost reshuffle — ALL THREE
/// callees DONE (setDotPos B287 / updateCurrentBoost / updateAll-
/// Visuals B285). QUIRKS pinned: (1) the RANDOM SLOT SELECTION is
/// HOST-RESOLVED — the JS `commonFonts[Math.floor(Math.random() *
/// commonFonts.length)]` reads the member + the host randomness
/// source; the `font_slot` parameter carries the selected slot (the
/// commonFonts array is the Q0463 NS getter — NOT embedded port-side
/// — the future Q0463 port would duplicate the literal; the
/// host-extract convention); (2) the RANDOM ORDER — the JS consumes
/// EIGHT Math.random() calls IN ORDER (#1 slot, #2 smartInvert,
/// #3 brightness, #4 contrast, #5 saturation, #6 delta, #7 dot-X,
/// #8 dot-Y); the port receives SEVEN (the slot random rides the
/// host resolution — the ORDER documented); (3) the smartInvert
/// STRICT > 0.5 (the 0.5 literal → FALSE — probe H3); (4) the
/// Math.round coords — `.round()` rides (the family precedent
/// editor_ops.rs:1868-1870 — half-up == half-away on the positive
/// domain; the NEGATIVE-HALF divergence DOCUMENTED: JS
/// Math.round(-2.5) = -2 vs Rust -3 — measure-zero on the coord
/// domain); (5) the delta literal `rand * 360` — written BEFORE the
/// setDotPos call (the JS member-read chain — the B251 written-state
/// convention LIMITATION documented: the host applies the writes
/// after the return; the bare set_dot_pos seam does NOT carry the
/// delta — the host-bridge phase resolves the apply-before-call
/// order); (6) the LEG ORDER: fetchFontList() fires BEFORE the
/// resolveFontSlot BODY (the outer call's args evaluate first —
/// probe H1); (7) the fontFamily Option (the JS null — probe H6);
/// (8) the autoTheme/changeWasMade CONSTANT writes. Probe
/// b288_probe.js H1-H7 (25/25).
#[allow(clippy::too_many_arguments)]
pub fn shuffle_boost(
    font_slot: &[&str],
    rand_smart_invert: f64,
    rand_brightness: f64,
    rand_contrast: f64,
    rand_saturation: f64,
    rand_delta: f64,
    rand_dot_x: f64,
    rand_dot_y: f64,
    fetch_font_list: impl FnOnce() -> Vec<String>,
    resolve_font_slot: impl FnOnce(&[&str], &[&str]) -> Option<String>,
    query_gradient: impl FnOnce() -> u64,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    set_dot_pos: impl FnOnce(f64, f64, bool),
    update_current_boost: impl FnOnce(),
    update_all_visuals: impl FnOnce(),
) -> ShuffleBoostWritten {
    // JS: const commonFonts = this.commonFonts;
    //     const slot = commonFonts[Math.floor(Math.random() *
    //     commonFonts.length)]; — the SELECTION host-resolved (the
    //     font_slot parameter — the port doc (1)).
    // JS: this.currentBoostData.fontFamily = this.resolveFontSlot(
    //     slot, this.fetchFontList()); — the ARG evaluation order:
    //     fetchFontList() FIRST (the leg), then the resolve call
    //     (the port doc (6)); the Vec<String> -> &[&str] conversion
    //     is host-neutral.
    let installed = fetch_font_list();
    let installed_refs: Vec<&str> = installed.iter().map(String::as_str).collect();
    let font_family = resolve_font_slot(font_slot, &installed_refs);
    // JS: this.currentBoostData.smartInvert = Math.random() > 0.5;
    //     — the STRICT > (the 0.5 literal -> FALSE — probe H3).
    let smart_invert = rand_smart_invert > 0.5;
    // JS: this.currentBoostData.autoTheme = false; — the CONSTANT.
    let auto_theme = false;
    // JS: this.currentBoostData.brightness = Math.random();
    //     this.currentBoostData.contrast = Math.random();
    //     this.currentBoostData.saturation = Math.random(); — the
    //     THREE rands IN ORDER (the port doc (2)).
    let brightness = rand_brightness;
    let contrast = rand_contrast;
    let saturation = rand_saturation;
    // JS: const gradient = this.doc.querySelector(
    //     ".zen-boost-color-picker-gradient"); — null = HOST
    //     PRECONDITION (TypeError on getBoundingClientRect).
    let gradient = query_gradient();
    // JS: const rect = gradient.getBoundingClientRect();
    let rect = get_bounding_rect(gradient);
    // JS: this.currentBoostData.secondaryDotAngleDegDelta =
    //     Math.random() * 360; — the LITERAL 360 (the port doc (5)).
    let secondary_dot_angle_deg_delta = rand_delta * 360.0;
    // JS: this.setDotPos(
    //     Math.round(rect.left + Math.random() * rect.width),
    //     Math.round(rect.top + Math.random() * rect.height),
    //     true); — the coords computed PORT-SIDE (the rect + the
    //     rands); Math.round rides .round() (the port doc (4)); the
    //     animate literal TRUE (the call-site constant).
    let dot_x = (rect.0 + rand_dot_x * rect.2).round();
    let dot_y = (rect.1 + rand_dot_y * rect.3).round();
    set_dot_pos(dot_x, dot_y, true);
    // JS: this.currentBoostData.changeWasMade = true; — the CONSTANT.
    let change_was_made = true;
    // JS: this.updateCurrentBoost(); this.updateAllVisuals(); — the
    //     TWO follow-ups IN ORDER (ALL DONE ports).
    update_current_boost();
    update_all_visuals();
    // The written-state return (B251): the currentBoostData writes.
    ShuffleBoostWritten {
        font_family,
        smart_invert,
        auto_theme,
        brightness,
        contrast,
        saturation,
        secondary_dot_angle_deg_delta,
        change_was_made,
    }
}

// --- B291: the name-text click handler (Q0511 — the context-menu
// --- popup wiring of the ZenBoostsEditor family; the B287/B288
// --- same-file siblings).

/// Clean-room port: the name-text click handler (`onNameTextClick
/// (event)` — `src/zen/boosts/ZenBoostsEditor.mjs:1502`, Q0511 —
/// size 33, SYNC, dom-flag): the FOUR getElementById queries (the
/// THREE item literals + the popup literal VERBATIM PORT-SIDE, in
/// the source ORDER) + the popupshown listener registration (the
/// «popupshown» literal + the { once: true } flag) + the openPopup
/// call (the placement «bottomcenter topcenter» + the offsets 0/0 +
/// the TWO flags isContextMenu=true / attributesOverride=false +
/// the anchor/event handles — the on_boost_info_button_pressed
/// SIBLING shape). The CALLBACK body rides the Box 'static (the
/// B286 rAF-precedent): the LAZY member read — JS reads
/// currentBoostData.changeWasMade at popupshown FIRE time (AFTER
/// openPopup returned — the read seam captured INSIDE the closure;
/// an eager parameter would diverge — the class AVOIDED here) +
/// the shouldDisable = !read NEGATION + the items loop IN ORDER
/// (rename -> delete -> reset) + the «disabled» attribute with the
/// EMPTY-STRING value (setAttribute — NOT «true») vs the
/// removeAttribute BRANCH. No DONE-callee delegation (all the
/// callees are host-side DOM) — the CHAIN-WITNESS slot carries the
/// LAZY-read witness instead (probe H3). Probe b291_probe.js H1-H6
/// (8/8).
#[allow(clippy::too_many_arguments)]
pub fn on_name_text_click(
    event_target: u64,
    event_handle: u64,
    get_element_by_id: impl Fn(&str) -> u64,
    read_change_was_made: impl Fn() -> bool + 'static,
    set_attribute: impl Fn(u64, &str, &str) + 'static,
    remove_attribute: impl Fn(u64, &str) + 'static,
    add_event_listener: impl FnOnce(u64, &str, bool, Box<dyn FnOnce() + 'static>),
    open_popup: impl FnOnce(u64, &str, i32, i32, bool, bool, u64),
) {
    // JS: const renameBoost = this.doc.getElementById
    //     ("zen-boost-edit-rename"); const deleteBoost =
    //     this.doc.getElementById("zen-boost-edit-delete"); const
    //     resetBoost = this.doc.getElementById("zen-boost-edit-reset");
    // — the THREE literals VERBATIM port-side (the source ORDER).
    let rename_boost = get_element_by_id("zen-boost-edit-rename");
    let delete_boost = get_element_by_id("zen-boost-edit-delete");
    let reset_boost = get_element_by_id("zen-boost-edit-reset");
    // JS: const popup = this.doc.getElementById("zenBoostContextMenu");
    let popup = get_element_by_id("zenBoostContextMenu");
    // JS: popup.addEventListener("popupshown", () => { ... },
    //     { once: true }); — the callback body (the Box 'static —
    //     the B286 precedent) with the LAZY read seam + the items
    //     loop (the port doc).
    let callback = Box::new(move || {
        // JS: let shouldDisable = !this.currentBoostData.changeWasMade;
        // — the LAZY read (the fire-time member access — the port
        // doc) + the NEGATION.
        let should_disable = !read_change_was_made();
        // JS: const items = [renameBoost, deleteBoost, resetBoost];
        //     for (let item of items) { ... } — the loop IN ORDER
        //     (the capture-time handles — the JS consts are
        //     registration-time).
        for item in [rename_boost, delete_boost, reset_boost] {
            if should_disable {
                // JS: item.setAttribute("disabled", ""); — the
                //     EMPTY-STRING value VERBATIM (NOT «true»).
                set_attribute(item, "disabled", "");
            } else {
                // JS: item.removeAttribute("disabled");
                remove_attribute(item, "disabled");
            }
        }
    });
    add_event_listener(popup, "popupshown", true, callback);
    // JS: popup.openPopup(event.target, "bottomcenter topcenter", 0,
    //     0, true /* isContextMenu */, false /* attributesOverride */,
    //     event); — the literals VERBATIM port-side (the comment-
    //     flags are transcription-only; the sibling shape).
    open_popup(
        event_target,
        "bottomcenter topcenter",
        0,
        0,
        true,
        false,
        event_handle,
    );
}

// --- B293: the curated font-grid data (Q0463) + the font-selection
// --- UI initializer (Q0465) — the font-family hub of the editor_ops
// --- family: init_fonts wires the FOUR DONE siblings (resolve_font_slot
// --- Q0464 + fetch_font_list Q0466 + on_font_button_click Q0502 +
// --- on_font_dropdown_select Q0506) and consumes the Q0463 data
// --- through the seam (the B285 callee-seam convention).

/// Clean-room port: the curated font-grid data (`get commonFonts()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:356`, Q0463 — size 66, SYNC,
/// dom-flag NO): the TWENTY slots of the font grid (the doc :350-355
/// semantics — each slot lists the intended font FIRST, then the
/// look-alikes other platforms ship, then the GENERIC family tail so
/// the slot always renders in the intended style). PURE DATA (the
/// house data-port pattern): the getter returns a FRESH nested array
/// per call (the JS literal) — the port mirrors the shape (Vec of
/// Vec of static str); the slot LENGTHS are VERBATIM (1/5/5/5/5/5/5/
/// 4/4/5/5/5/5/5/5/5/3/5/5/4 — probe H1 pins the boundaries: slot
/// 1 = [system-ui] SINGLE, Courier = 4, Papyrus = 3, Wingdings = 4). The
/// GENERIC tails verbatim (sans-serif/monospace/serif/cursive/
/// fantasy — the GENERIC_FONT_LABELS keys domain). Pins from probe
/// b293_probe.js H1 (data) + H2-H9 (the init_fonts consumer).
#[must_use]
pub fn common_fonts() -> Vec<Vec<&'static str>> {
    vec![
        vec!["system-ui"],
        vec![
            "Helvetica Neue",
            "Segoe UI",
            "Noto Sans",
            "Liberation Sans",
            "sans-serif",
        ],
        vec![
            "Avenir",
            "Nunito",
            "Century Gothic",
            "URW Gothic",
            "sans-serif",
        ],
        vec![
            "Futura",
            "Jost",
            "Century Gothic",
            "Trebuchet MS",
            "sans-serif",
        ],
        vec![
            "DIN Alternate",
            "Bahnschrift",
            "Roboto Condensed",
            "Arial Narrow",
            "sans-serif",
        ],
        vec![
            "Arial Rounded MT Bold",
            "Varela Round",
            "Nunito",
            "Verdana",
            "sans-serif",
        ],
        vec![
            "PT Mono",
            "Consolas",
            "DejaVu Sans Mono",
            "Liberation Mono",
            "monospace",
        ],
        vec!["Courier", "Courier New", "Liberation Mono", "monospace"],
        vec!["Times New Roman", "Liberation Serif", "Tinos", "serif"],
        vec![
            "Charter",
            "Bitstream Charter",
            "Charis SIL",
            "Georgia",
            "serif",
        ],
        vec![
            "Baskerville",
            "Libre Baskerville",
            "Book Antiqua",
            "Georgia",
            "serif",
        ],
        vec![
            "Hoefler Text",
            "EB Garamond",
            "Garamond",
            "Cambria",
            "serif",
        ],
        vec![
            "Palatino",
            "Palatino Linotype",
            "Book Antiqua",
            "P052",
            "serif",
        ],
        vec![
            "Chalkboard",
            "Comic Neue",
            "Comic Sans MS",
            "Segoe Print",
            "cursive",
        ],
        vec![
            "SignPainter",
            "Segoe Script",
            "Brush Script MT",
            "URW Chancery L",
            "cursive",
        ],
        vec![
            "Snell Roundhand",
            "Edwardian Script ITC",
            "Monotype Corsiva",
            "Z003",
            "cursive",
        ],
        vec!["Papyrus", "Segoe Script", "cursive"],
        vec![
            "Apple Chancery",
            "Monotype Corsiva",
            "URW Chancery L",
            "Z003",
            "cursive",
        ],
        vec![
            "Luminari",
            "Algerian",
            "Old English Text MT",
            "Cinzel",
            "fantasy",
        ],
        vec!["Wingdings", "Dingbats", "Symbola", "fantasy"],
    ]
}

/// Clean-room port: the font-selection UI initializer (`initFonts()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:453`, Q0465 — size 49, SYNC,
/// dom-flag NO): the BUTTON loop (the TWENTY-slot cap `Math.min
/// (commonFonts.length, 20)` — the buttonCount literal 20 PORT-SIDE;
/// per slot: resolve_font_slot (the Q0464 DONE delegate — the seam
/// carries it) → createElement «button» → setAttribute «font-data»
/// (the `${font}` TEMPLATE form) → classList.add the TWO literals
/// «subviewbutton»+«no-squircles» → style.fontFamily the CONDITIONAL
/// (generic key → BARE font; else SINGLE-QUOTED `'${font}'` — probe
/// H3/H4) → innerHTML «Aa» → title the `??` LOOKUP (the generic VALUE
/// labels «System»/«Sans Serif»/«Serif»/«Monospace»/«Cursive»/
/// «Fantasy» — the value side of the GENERIC_FONT_LABELS static, the
/// same embedded-data precedent as the keys const; fallback = the
/// font itself — probe H3) → the «click» listener registration (the
/// Q0502 DONE body HOST-WIRED) → appendChild) + the PREFS gate
/// (`!Services.prefs.getBoolPref("zen.boosts.custom-fonts", false)` —
/// the literal + the default PORT-SIDE; the FALSE branch HIDES the
/// toolbar + the querySelector «#zen-boost-font-wrapper
/// .visible-separator» separator and EARLY-RETURNS — the buttons
/// survive, the options NEVER build) + the TRUE branch (the default
/// «option» value «» EMPTY + label «Default» + the «hr» element +
/// the per-font option loop — the fontFamily ALWAYS-QUOTED here (the
/// button-loop conditional has NO option twin — probe H7 quirk) +
/// value/label = the font + appendChild + the «change» listener LAST
/// — the Q0506 DONE body HOST-WIRED). The RAW fonts list (the
/// fetchFontList Q0466 DONE delegate — the seam carries the call);
/// the seam-per-callee convention (the B285 update_all_visuals
/// precedent — the CHAIN-WITNESS test wires the REAL common_fonts +
/// resolve_font_slot). The JS `undefined` coercions (the template
/// `${undefined}` → «undefined»; the `in`/`??` on undefined) mirror
/// via the Option carrier + the «undefined» fallback (the slots are
/// ALWAYS non-empty in the real data — the path is unreachable, the
/// SHAPE is mirrored; the quirks are recorded in FINDINGS, NOT
/// fixed). Pins from probe b293_probe.js H1-H9 (22/22).
#[allow(clippy::too_many_arguments)]
pub fn init_fonts(
    get_common_fonts: impl FnOnce() -> Vec<Vec<&'static str>>,
    fetch_fonts: impl FnOnce() -> Vec<String>,
    get_element_by_id: impl Fn(&str) -> u64,
    create_element: impl Fn(&str) -> u64,
    set_attribute: impl Fn(u64, &str, &str),
    class_list_add: impl Fn(u64, &str, &str),
    set_style_font_family: impl Fn(u64, &str),
    set_inner_html: impl Fn(u64, &str),
    set_title: impl Fn(u64, &str),
    add_event_listener: impl Fn(u64, &str),
    append_child: impl Fn(u64, u64),
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    set_hidden: impl Fn(u64, bool),
    query_selector: impl FnOnce(&str) -> u64,
    set_value: impl Fn(u64, &str),
    set_label: impl Fn(u64, &str),
    resolve_font_slot: impl Fn(&[&str], &[String]) -> Option<String>,
) {
    // JS: const commonFonts = this.commonFonts; — the Q0463 data
    //     through the seam (the CHAIN-WITNESS wires the REAL port).
    let common_fonts_data = get_common_fonts();
    // JS: const fonts = this.fetchFontList(); — the Q0466 DONE
    //     delegate through the seam.
    let fonts = fetch_fonts();
    // JS: const fontButtonGroup = this.doc.getElementById
    //     ("zen-boost-font-grid"); const fontList = this.doc
    //     .getElementById("zen-boost-font-select"); — the TWO
    //     literals VERBATIM PORT-SIDE (the source ORDER).
    let font_button_group = get_element_by_id("zen-boost-font-grid");
    let font_list = get_element_by_id("zen-boost-font-select");
    // JS: const buttonCount = 20; — the literal PORT-SIDE.
    let button_count = 20usize;
    // JS: for (let i = 0; i < Math.min(commonFonts.length,
    //     buttonCount); i++) { — the MIN cap (the iterator form —
    //     the index is used ONLY for the slot access; the order is
    //     identical — clippy needless_range_loop).
    let count = common_fonts_data.len().min(button_count);
    for slot in &common_fonts_data[..count] {
        // JS: const font = this.resolveFontSlot(commonFonts[i],
        //     fonts); — the Q0464 DONE delegate through the seam.
        let font = resolve_font_slot(slot, &fonts);
        // The JS string-coercion shape: `${undefined}` → «undefined»
        // (the slots are ALWAYS non-empty in the real data — the
        // path is unreachable, the SHAPE is mirrored; FINDINGS).
        let font_str = font.as_deref().unwrap_or("undefined");
        // JS: const fontButton = this.doc.createElement("button");
        let font_button = create_element("button");
        // JS: fontButton.setAttribute("font-data", `${font}`); —
        //     the TEMPLATE form (the bare string value).
        set_attribute(font_button, "font-data", font_str);
        // JS: fontButton.classList.add("subviewbutton",
        //     "no-squircles"); — the TWO literals VERBATIM.
        class_list_add(font_button, "subviewbutton", "no-squircles");
        // JS: fontButton.style.fontFamily = font in genericLabels
        //     ? font : `'${font}'`; — the CONDITIONAL family (the
        //     generic key → BARE; else SINGLE-QUOTED). The JS `in`
        //     includes the prototype chain — the port models the
        //     SIX-KEY membership (the data domain; the FINDINGS).
        let family = if GENERIC_FONT_LABELS.contains(&font_str) {
            font_str.to_string()
        } else {
            format!("'{}'", font_str)
        };
        set_style_font_family(font_button, &family);
        // JS: fontButton.innerHTML = "Aa"; — VERBATIM.
        set_inner_html(font_button, "Aa");
        // JS: fontButton.title = genericLabels[font] ?? font; —
        //     the `??` VALUE lookup (the value side of the static —
        //     the embedded-data precedent) with the font fallback.
        let title = match font_str {
            "system-ui" => "System",
            "sans-serif" => "Sans Serif",
            "serif" => "Serif",
            "monospace" => "Monospace",
            "cursive" => "Cursive",
            "fantasy" => "Fantasy",
            _ => font_str,
        };
        set_title(font_button, title);
        // JS: fontButton.addEventListener("click",
        //     this.onFontButtonClick.bind(this)); — the LISTENER
        //     BODY is HOST-WIRED (the Q0502 DONE delegate — the
        //     registration-only port).
        add_event_listener(font_button, "click");
        // JS: fontButtonGroup.appendChild(fontButton);
        append_child(font_button_group, font_button);
    }
    // JS: if (!Services.prefs.getBoolPref("zen.boosts.custom-fonts",
    //     false)) { — the literal + the default PORT-SIDE.
    if !get_bool_pref("zen.boosts.custom-fonts", false) {
        // JS: this.doc.getElementById("zen-boost-font-toolbar")
        //     .hidden = true;
        let toolbar = get_element_by_id("zen-boost-font-toolbar");
        set_hidden(toolbar, true);
        // JS: this.doc.querySelector("#zen-boost-font-wrapper
        //     .visible-separator").hidden = true; — the selector
        //     literal VERBATIM (the wrapper + the descendant).
        let separator = query_selector("#zen-boost-font-wrapper .visible-separator");
        set_hidden(separator, true);
        // JS: return; — the EARLY return (the buttons survive; the
        //     options NEVER build — probe H5).
        return;
    }
    // JS: const defaultOption = this.doc.createElement("option");
    //     defaultOption.value = ""; // Use default font of site
    //     defaultOption.label = "Default";
    let default_option = create_element("option");
    // The «» EMPTY value VERBATIM (the comment is transcription-only).
    set_value(default_option, "");
    set_label(default_option, "Default");
    // JS: fontList.appendChild(defaultOption);
    append_child(font_list, default_option);
    // JS: fontList.appendChild(this.doc.createElement("hr")); —
    //     the «hr» element literal (createElement is SILENT — the
    //     append leg carries the child).
    let hr = create_element("hr");
    append_child(font_list, hr);
    // JS: for (let j = 0; j < fonts.length; j++) { ... } — the
    //     per-font option loop (the ALWAYS-QUOTED family — the
    //     button-loop conditional has NO option twin — probe H7).
    for font in &fonts {
        let option = create_element("option");
        set_style_font_family(option, &format!("'{}'", font));
        // JS: option.value = font; option.label = font;
        set_value(option, font);
        set_label(option, font);
        // JS: fontList.appendChild(option);
        append_child(font_list, option);
    }
    // JS: fontList.addEventListener("change",
    //     this.onFontDropdownSelect.bind(this)); — the LAST leg;
    //     the BODY is HOST-WIRED (the Q0506 DONE delegate).
    add_event_listener(font_list, "change");
}

// --- B295: the editor uninitializer (Q0453) — the §9 seam #1 owner
// --- (handle_close's `uninit: impl FnOnce()` seam — CLOSED by this
// --- port) + its internal OBSERVERS.forEach (Q0454 — lambda-tail
// --- SKIP §8, covered by the parent port — the Q0608 precedent).

/// The OBSERVERS static (the `nsZenBoostEditor.OBSERVERS` class field —
/// `src/zen/boosts/ZenBoostsEditor.mjs:15-22`): the SIX observer topics
/// VERBATIM in source order (kill-editor FIRST, theme-change LAST —
/// probe H7). The port-side const (the GENERIC_FONT_LABELS/buttonCount
/// literal precedent — static data, not a host parameter); the SAME
/// array feeds the constructor registration (:55 — the Q0448 head —
/// still NS) and the uninit removal (:192 — this port).
const OBSERVERS: [&str; 6] = [
    "zen-boosts-kill-editor",
    "zap-list-update",
    "zap-state-update",
    "selector-picker-state-update",
    "zen-boosts-active-change",
    "zen-theme-change",
];

/// Clean-room port: the editor uninitializer (`uninit()` —
/// `src/zen/boosts/ZenBoostsEditor.mjs:188`, Q0453 — size 8, SYNC,
/// dom-flag NO): the teardown — the TWO DONE sisters in the SOURCE
/// order (uninitColorPicker Q0483 FIRST :189 + #removePickerObserver
/// Q0479 SECOND :190 — the leading-`#` convention dropped, B171) then
/// the OBSERVERS.forEach removal loop (:192 — the Q0454 lambda-tail
/// SKIP §8: the loop IS the body, the Q0608 precedent):
/// `Services.obs.removeObserver(this, observe)` per topic — the FFI
/// call-shape seam (the TWO-argument form mirrors the JS call + the
/// spaces_lifecycle.rs:141 precedent; the B171 capture-form alternative
/// — remove_observer(&str) with `this` host-captured — is recorded in
/// FINDINGS). The §9 seam #1 owner: handle_close's `uninit: impl
/// FnOnce()` seam (editor_ops.rs:1130) — the host bridge wires THIS
/// port into it (the canonical path zen::boosts::editor_ops::uninit —
/// NOT flat re-exported: the `uninit` canonical-name collision ×4 queue
/// rows (Q0453/Q1840/Q1945/Q2098) + the zen-glob chain — the B290 init
/// / B121 / B172 / B273 precedent chain). QUIRKS (probe b295_probe.js
/// 11/11 pins): (1) the sister order (:189 color-picker FIRST, :190
/// picker-observer SECOND — source order, probe H6); (2) the SIX topics
/// VERBATIM in the :16-21 order (probe H2); (3) the self-handle rides
/// ALL 6 removeObserver legs (probe H3); (4) the return is UNDEFINED
/// (no return statement — probe H8); (5) the OBSERVERS array is a
/// PORT-SIDE const (the static data literal — not a host parameter);
/// (6) the EXACTLY 8 legs (2 sisters + 6 observers — probe H4).
pub fn uninit(
    self_handle: u64,
    uninit_color_picker: impl FnOnce(),
    remove_picker_observer: impl FnOnce(),
    remove_observer: impl Fn(u64, &str),
) {
    // JS: this.uninitColorPicker(); — FIRST leg (the Q0483 DONE
    //     delegate through the seam — the CHAIN-WITNESS wires the REAL
    //     port: the FOUR removeListener legs + the FOUR null-writes).
    uninit_color_picker();
    // JS: this.#removePickerObserver(); — SECOND leg (the Q0479 DONE
    //     delegate through the seam — the mirror guard on the shared
    //     flag inside the REAL port).
    remove_picker_observer();
    // JS: nsZenBoostEditor.OBSERVERS.forEach(observe => {
    //     Services.obs.removeObserver(this, observe); }); — the Q0454
    //     lambda-tail SKIP (covered by the parent port): the loop IS
    //     the body; the TWO-argument FFI call-shape seam; the SIX
    //     topics in the const order.
    for observe in OBSERVERS {
        remove_observer(self_handle, observe);
    }
}
