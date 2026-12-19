// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed prefix of the selectable-icon URL template (observed constant).
const SELECTABLE_ICON_PREFIX: &str = "chrome://browser/skin/zen-icons/selectable/";

/// Clean-room `getSVGURL(icon)`. Original `src/zen/common/emojis/ZenEmojiPicker.mjs:301-303` (Q0726)
/// details: archive/FINDINGS_batches_B033.md.
#[must_use]
pub fn get_svgurl(icon: &str) -> String {
    format!("{SELECTABLE_ICON_PREFIX}{icon}")
}

/// Carrier for the emoji picker's private emoji-cache field.
///
/// Original `src/zen/common/emojis/ZenEmojiPicker.mjs:138-140`:
/// `#clearEmojis() { delete this._emojis; }` — the private `_emojis`
/// property exists on the picker (host-side collection; its shape stays
/// with the host) and is removed by this unit. The carrier models the
/// field's presence as `Option<u64>`: `Some(handle)` = present (the handle
/// is opaque — the unit reads no members, `DownloadStringArgs` precedent),
/// `None` = absent (the post-`delete` observable state: reads yield
/// `undefined`). Derived `Copy` for test comparison.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmojiPickerState {
    pub emojis: Option<u64>,
}

/// Clean-room `clearEmojis()`. Original `src/zen/common/emojis/ZenEmojiPicker.mjs:138-140` (Q0717)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn clear_emojis(state: EmojiPickerState) -> EmojiPickerState {
    let mut next = state;
    next.emojis = None;
    next
}

/// Clean-room `filter` (HOF callback capture, `filter`, `ZenEmojiPicker.mjs:155-157`, Q0720 — head of the `filter`
/// details: archive/FUNCTIONS_modules_B048.md.
#[must_use]
pub fn filter<'a, T>(items: &'a [T], predicate: impl Fn(&T) -> bool) -> Vec<&'a T> {
    let mut selected = Vec::new();
    for item in items {
        if predicate(item) {
            selected.push(item);
        }
    }
    selected
}

// --- Q0713: emojiList (ZenEmojiPicker.mjs:102) ---

/// Clean-room port: the emoji-list element getter (`emojiList`,
/// `src/zen/common/emojis/ZenEmojiPicker.mjs:102-104`, Q0713). The
/// ZERO-INPUT pure lookup: `document.getElementById` with the
/// PORT-OWNED VERBATIM literal «PanelUI-zen-emojis-picker-list» —
/// the `document` global is host state, the hop travels as the
/// injected seam; the answer (element handle or ABSENT — null →
/// `None`) passes back VERBATIM (the port never fabricates an
/// element). Probe b168_probe.js L1/L5/L6, P-1.
#[must_use]
pub fn emoji_list(get_element_by_id: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: return document.getElementById("PanelUI-zen-emojis-picker-list");
    get_element_by_id("PanelUI-zen-emojis-picker-list")
}

// --- Q0714: svgList (ZenEmojiPicker.mjs:106) ---

/// Clean-room port: the svg-list element getter (`svgList`,
/// `src/zen/common/emojis/ZenEmojiPicker.mjs:106-108`, Q0714). The
/// sibling literal carries the «svgs» PLURAL suffix —
/// «PanelUI-zen-emojis-picker-svgs» port-owned VERBATIM (probe L2/L4
/// pin the pairwise-distinct suffixes). Same zero-input shape and
/// verbatim answer as Q0713. Probe b168_probe.js L2/L5, P-1.
#[must_use]
pub fn svg_list(get_element_by_id: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: return document.getElementById("PanelUI-zen-emojis-picker-svgs");
    get_element_by_id("PanelUI-zen-emojis-picker-svgs")
}

// --- Q0715: searchInput (ZenEmojiPicker.mjs:110) ---

/// Clean-room port: the search-input element getter (`searchInput`,
/// `src/zen/common/emojis/ZenEmojiPicker.mjs:110-112`, Q0715). The
/// «search» suffix literal — «PanelUI-zen-emojis-picker-search»
/// port-owned VERBATIM (probe L3/L4). Same zero-input shape and
/// verbatim answer as the siblings. Probe b168_probe.js L3/L5, P-1.
#[must_use]
pub fn search_input(get_element_by_id: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: return document.getElementById("PanelUI-zen-emojis-picker-search");
    get_element_by_id("PanelUI-zen-emojis-picker-search")
}
