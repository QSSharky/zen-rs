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
