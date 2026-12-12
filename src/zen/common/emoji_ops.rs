// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed prefix of the selectable-icon URL template (observed constant).
const SELECTABLE_ICON_PREFIX: &str = "chrome://browser/skin/zen-icons/selectable/";

/// Clean-room `getSVGURL(icon)`.
///
/// Original `src/zen/common/emojis/ZenEmojiPicker.mjs:301-303`:
/// `` getSVGURL(icon) { return `chrome://browser/skin/zen-icons/selectable/${icon}`; } ``
/// — a pure template-string builder: a fixed `chrome://` prefix with the
/// `icon` argument interpolated. Observed call sites (not modeled here,
/// separate positions): `:79` `this.#selectEmoji(this.getSVGURL(...))` and
/// `:199` `` item.style.listStyleImage = `url(${this.getSVGURL(icon)})` ``.
/// The unit owns ONLY the string-construction contract: prefix constant +
/// interpolation. No sanitization is added (the original interpolates
/// verbatim — no fabricated validation); no DOM, no fetch, no navigation,
/// no FFI, no panic (pure `format!` over `&str`). Queue note: canonical
/// name `getSVGURL` covers 1 original position (Q0707). Unit name follows
/// the project canonical_name convention (TODO.md:778 `get_svgurl`): the
/// normalizer maps `getSVGURL` → `get_svgurl` (consecutive capitals are
/// not split), so the unit is named `get_svgurl` for name-based gates.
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

/// Clean-room `#clearEmojis()`.
///
/// Original `src/zen/common/emojis/ZenEmojiPicker.mjs:138-140`:
/// `#clearEmojis() { delete this._emojis; }` — the `delete` operator removes
/// the private `_emojis` property; after the call, reads of the field observe
/// absence (`undefined`). Model: out-of-place transition over the carrier
/// `EmojiPickerState` (B024 `on_download_batch_starting` precedent) — the
/// returned state has `emojis: None`; idempotent (clearing an already absent
/// field stays absent). No cache mutation beyond the field, no DOM, no FFI,
/// no panic (pure `Option` transition). Queue note: canonical name
/// `clearEmojis` covers 1 original position (Q0699).
#[must_use]
pub fn clear_emojis(state: EmojiPickerState) -> EmojiPickerState {
    let mut next = state;
    next.emojis = None;
    next
}

/// Clean-room `filter` (HOF callback capture, `filter`,
/// `ZenEmojiPicker.mjs:155-157`, Q0720 — head of the `filter`
/// family, rank 1 `sort`).
///
/// Original observation (inside `#onSearchInput(event)`, `:150-173`):
/// ```js
/// const filteredEmojis = this.#emojis
///   .filter(emoji => {
///     return emoji.tags.some(tag => tag.toLowerCase().includes(value));
///   })
///   .sort((a, b) => a.order - b.order);
/// ```
/// The position is the `.filter(callback)` call with an inline
/// block-bodied arrow callback (alt4 capture, §5 fix); the callback
/// body (`:156`) tests one member — `emoji.tags.some(tag =>
/// tag.toLowerCase().includes(value))` — against the search value
/// captured from the enclosing scope (`value`, `:152`). The element
/// shape (`emoji.tags: string[]`, `emoji.order`, `emoji.emoji`) is
/// host data — the `#emojis` getter (`:88-99`) lazily caches
/// `lazy.ZenEmojisData` (unported) — so the callback enters the
/// port as a seam (`impl Fn(&T) -> bool`, the `for_each`
/// `impl FnMut(usize)` precedent): the unit owns ONLY the
/// `.filter()` selection contract — an order-preserving subsequence
/// of the elements the predicate accepts. No element copying, no
/// sorting (the `.sort()` chain at `:158` is a separate position —
/// expression-bodied arrows are not alt4 captures), no DOM, no FFI,
/// no panic (pure iteration over a dense slice).
///
/// Quirks (recorded, not fixed): JS `.filter` passes `(element,
/// index, array)` and coerces truthiness — the port predicate takes
/// the element only and returns `bool` (the observed callback
/// returns a boolean from `.some`); JS sparse arrays skip holes —
/// the Rust input domain is a dense slice (no holes observable at
/// this position). Family ×13 (measured: 13 distinct positions,
/// rows in both queue tables): the head takes the canonical name;
/// sisters (ZenMods ×2, ZenSpaceManager ×2, ZenSiteDataPanel ×2,
/// ZenBoostsChild, ZenFolders, ZenSessionManager, ZenSettingsFilter,
/// RssLiveFolder, ZenLiveFoldersManager) are module-prefixed future
/// positions. Queue note: adding the canonical name flips all 13
/// family rows to DONE (audit: DONE = canonical-name match;
/// equivalence NOT verified — the `for_each` ×39 precedent).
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
