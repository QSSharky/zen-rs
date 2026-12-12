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
    /// The observed leaf `isDarkMode`. Type `bool` recorded as inference:
    /// naming convention plus the sibling canonical position Q1637
    /// (`ZenGradientGenerator.mjs:346`, distinct body, not modeled here)
    /// which returns `true`/`false` from its `isDarkMode` getter.
    pub is_dark_mode: bool,
}

/// Clean-room `get isDarkMode()` of the boosts editor.
///
/// Original `src/zen/boosts/ZenBoostsEditor.mjs:66-68`:
/// `get isDarkMode() { return this.openerWindow.gZenThemePicker.isDarkMode; }`
/// — the editor mirrors the opener window's theme-picker dark state; the
/// getter itself adds no transformation (observed: no `?.` guards, no
/// fallback — a missing chain would throw a `TypeError`; the carrier type
/// guarantees the chain level exists, recorded — no fabricated absence
/// semantics).
///
/// Queue caveat (recorded, not dropped): canonical name `isDarkMode` covers
/// 2 original positions — Q0441 here (size 3) and Q1637
/// `src/zen/spaces/ZenGradientGenerator.mjs:346` (size 13, distinct body
/// with `isPrivateWindow`/`windowSchemeType` branches); name-based matching
/// marks both DONE, only this mirror contract is modeled — Q1637 is a rework
/// candidate needing its own unit. No DOM, no FFI, no panic.
#[must_use]
pub fn is_dark_mode(opener_theme_picker: &OpenerThemePicker) -> bool {
    opener_theme_picker.is_dark_mode
}

/// Clean-room `onInspectorButtonPressed()`.
///
/// Original `src/zen/boosts/ZenBoostsEditor.mjs:641-643`:
/// `onInspectorButtonPressed() { this.zenBoostsParent.sendQuery(
/// "ZenBoost:OpenInspector"); }` — the boosts editor's inspector-button
/// handler. Observed contract: one button press performs exactly one
/// `"ZenBoost:OpenInspector"` query dispatch through `zenBoostsParent` (the
/// Boost JSActor parent, `:71-75` doc comment). The actor transport (FFI
/// boundary) and the button element (DOM) are outside the modeled domain —
/// the query dispatch is injected as `impl FnOnce()` (closure-injection
/// precedent: `observe`, `active_when_days`). No DOM, no FFI, no command
/// execution, no panic.
pub fn on_inspector_button_pressed(send_query: impl FnOnce()) {
    send_query();
}

/// Clean-room `onClosePressed()`.
///
/// Original `src/zen/boosts/ZenBoostsEditor.mjs:1573-1575`:
/// `onClosePressed() { this.editorWindow.close(); }` — doc comment
/// `:1570-1572`: "Handles the close button press by closing the editor
/// window." Observed contract: one close-button press performs exactly one
/// window-close dispatch. The window object (DOM/host boundary) is outside
/// the modeled domain — the close dispatch is injected as `impl FnOnce()`
/// (same precedent). Separate original position from
/// `on_inspector_button_pressed` (different dispatch target and message).
/// No DOM, no FFI, no command execution, no panic.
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

/// Clean-room `resolveFontSlot(slot, installed)`.
///
/// Original `src/zen/boosts/ZenBoostsEditor.mjs:431-439`:
/// `resolveFontSlot(slot, installed) { const genericLabels =
/// nsZenBoostEditor.GENERIC_FONT_LABELS; return (slot.find(candidate =>
/// candidate in genericLabels || installed.includes(candidate)) ??
/// slot.at(-1)); }` — doc `:425-429`: "Resolve the best font for a slot
/// candidate, or the slot's generic family." Observed contract: the first
/// candidate that is either a generic family label or an installed font;
/// if none matches, the slot's last entry (`at(-1)`).
///
/// `in`-operator boundary (recorded, inference): JavaScript `candidate in
/// genericLabels` also matches `Object.prototype` inherited members (e.g.
/// `"toString"`); the observed candidate domain — font-family names from
/// `commonFonts` (`:357-380`) and the installed-font list — does not
/// intersect those member names, so the divergence is out of domain and
/// recorded, not fabricated (no JS runtime modeled).
///
/// Empty-slot boundary (observed): `find` yields `undefined` and
/// `at(-1)` on an empty array is `undefined`, so the original returns
/// `undefined`; modeled as `Option::None`. The observed call sites
/// (`:463`, `:1682-1683`) pass non-empty `commonFonts` entries.
///
/// Return type recorded as owned `String` (JS strings are values — the
/// original has no borrowing semantics; `String` is the faithful
/// non-generic carrier). The non-generic form also keeps the unit
/// visible to the name-based audit/progress tools (`RS_FUNC_RE`
/// generic-blindness: `fn NAME<'a>(` is invisible to `fn NAME(` —
/// B004 `tool_generic_blindness` precedent; tool-fix decision pending
/// user).
///
/// No DOM, no font enumeration, no FFI, no panic. Queue note: canonical
/// name `resolveFontSlot` covers 1 original position (Q0461).
#[must_use]
pub fn resolve_font_slot(slot: &[&str], installed: &[&str]) -> Option<String> {
    for &candidate in slot {
        if GENERIC_FONT_LABELS.contains(&candidate) || installed.contains(&candidate) {
            return Some(candidate.to_string());
        }
    }
    slot.last().map(|last| last.to_string())
}

/// Clean-room `toXY` — the polar-to-cartesian local helper of
/// `updateArcFill`.
///
/// Original `src/zen/boosts/ZenBoostsEditor.mjs:1149-1152`:
/// `const toXY = (deg, ra) => { const rad = ((deg - 90) * Math.PI) / 180;
/// return [cx + ra * Math.cos(rad), cy + ra * Math.sin(rad)]; };` — a
/// local arrow closing over `cx`/`cy` (the `updateArcFill` parameters,
/// `:1132`). The closure capture is modeled as explicit parameters
/// (recorded: no fabricated state — `cx`/`cy` are the captured scope
/// values, half-width/half-height per the `:1126-1129` doc). `Math.PI`
/// is the language constant, bit-identical to `std::f64::consts::PI`.
/// Queue position Q0486 is the local arrow itself; the enclosing
/// `updateArcFill` (a DOM/SVG method) is a separate complex position,
/// not modeled here.
///
/// No DOM, no SVG, no FFI, no panic (IEEE arithmetic on `f64` traps on
/// no input).
#[must_use]
pub fn to_xy(deg: f64, ra: f64, cx: f64, cy: f64) -> (f64, f64) {
    let rad = ((deg - 90.0) * std::f64::consts::PI) / 180.0;
    (cx + ra * rad.cos(), cy + ra * rad.sin())
}

/// Observed query-message literal (`ZenBoostsEditor.mjs:617`).
pub const PICKER_MODE_TOGGLE_QUERY: &str = "ZenBoost:TogglePickerMode";

/// Clean-room `async onPickerButtonPressed()`
/// (`ZenBoostsEditor.mjs:616-619`, Q0469).
///
/// Original body: `this.zenBoostsParent.sendQuery("ZenBoost:TogglePickerMode");`
/// (`:617`) then `this.openerWindow.focus();` (`:618`). Declared `async`
/// with NO `await` — the observable body is synchronous; recorded, not
/// changed. Both dispatches are host state (the parent actor and the opener
/// window) → injected (B009/B026 precedent); the exact literal and the
/// dispatch order (query BEFORE focus) are pinned by tests. Sibling
/// `onZapButtonPressed` (`:608-614`) sends a different literal with
/// `{ mode: "focus" }` — a distinct position, not modeled here. Observed
/// call site `:156` (`click` listener, bound). No DOM, no FFI, no panic.
pub fn on_picker_button_pressed(send_query: impl FnOnce(&str), focus_opener_window: impl FnOnce()) {
    send_query(PICKER_MODE_TOGGLE_QUERY);
    focus_opener_window();
}

/// Opaque carrier of the observed click `event` argument
/// (`ZenBoostsEditor.mjs:1403`). The DOM event shape is not observed at
/// this position — opaque carrier (B026 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontClickEvent;

/// Clean-room `onFontButtonClick(event)` (`ZenBoostsEditor.mjs:1403-1406`,
/// Q0502; doc comment `:1398-1402`: "Handles font button clicks to change
/// the selected font family.").
///
/// Original body: `const font = event?.target?.getAttribute("font-data")
/// ?? ""; this.onFontChange(font);`. The observed optional chain collapses
/// under JS semantics: `?.` short-circuits to `undefined` (event absent OR
/// target absent) and `getAttribute` returns `null` for an absent
/// attribute; `??` maps BOTH `undefined` and `null` to `""`. The model
/// keeps exactly that collapse as `Option<String>`: `None` → `""`;
/// `Some(s)` → `s`, INCLUDING `Some("")` (an empty attribute value is
/// preserved — `??` does not fire on `""`). The accessor reproduces the
/// chain + `getAttribute` contract (None = short-circuit or absent).
/// `onFontChange` is host state → injected. Observed call site `:471`
/// (`click` listener, bound). No DOM, no FFI, no panic.
pub fn on_font_button_click(
    event: &FontClickEvent,
    get_font_data: impl FnOnce(&FontClickEvent) -> Option<String>,
    on_font_change: impl FnOnce(&str),
) {
    let font = get_font_data(event).unwrap_or_default();
    on_font_change(&font);
}
