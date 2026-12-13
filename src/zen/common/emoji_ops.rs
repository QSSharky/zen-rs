// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed prefix of the selectable-icon URL template (observed constant).
const SELECTABLE_ICON_PREFIX: &str = "chrome://browser/skin/zen-icons/selectable/";

/// Clean-room `getSVGURL(icon)`. Original `src/zen/common/emojis/ZenEmojiPicker.mjs:301-303` (Q0707)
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

/// Clean-room `clearEmojis()`. Original `src/zen/common/emojis/ZenEmojiPicker.mjs:138-140` (Q0699)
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
