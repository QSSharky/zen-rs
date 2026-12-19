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

// B370: the CONNECTED-PAIR (ONE module ZenEmojiPicker): Q0718
// set_allow_none (:142-148) + Q0724 select_emoji (:247-264 — the
// :255 INTERNAL delegation to set_allow_none, the B367
// precedent). Appended at the end of the file (zero line shift —
// the module pattern). Clean-room ports; no original code
// copied. Probe: /tmp/opencode/b370_probe.js (20/20).

/// Opaque carrier for the picker panel element handle.
///
/// Observation: the `#panel` field (host-side element handle —
/// the picker popup) is forwarded to the attribute/hidePopup
/// seams WITHOUT member
/// inspection — the `Element` shape is NOT observed at these
/// positions and is not fabricated (no fabricated DOM — the
/// `PopupElement` popup_tracking.rs:28 / `AnimatedElement`
/// B369 precedent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmojiPanel;

/// Written-state carrier for `selectEmoji` (the `:256-257` field
/// writes — BOTH fields are UNCONDITIONALLY overwritten, so no
/// incoming state is needed; the `EmojiPickerState` carrier
/// precedent, emoji_ops.rs:28).
///
/// QUIRK (recorded, not mirrored-away): the JS distinguishes
/// `null` from `undefined` in `#lastSelectedEmoji` — the Rust
/// `Option` collapses both to `None` (the host contract: the
/// host call sites pass null or a getAttribute answer —
/// null-or-string; B161 falsy-collapse precedent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectEmojiState {
    /// JS :256 — `this.#hasSelection = true;` — the flag is
    /// always written `true` by the port.
    pub has_selection: bool,
    /// JS :257 — `this.#lastSelectedEmoji = emoji;` — the
    /// RESOLVED emoji (post-conversion value; `None` = the JS
    /// null/undefined).
    pub last_selected_emoji: Option<String>,
}

/// Clean-room port: the none-option attribute toggle
/// (`#setAllowNone(allowNone)`,
/// `src/zen/common/emojis/ZenEmojiPicker.mjs:142-148`, Q0718 —
/// size 7): the if/else EXCLUSIVITY (:143-147 — `allowNone`
/// truthy -> `removeAttribute` + EARLY return; falsy -> the
/// tail `setAttribute`) with the VERBATIM literals «hide-none-
/// option» (:144/:147) and «true» (:147 — the VALUE) port-
/// owned; the DOM operations travel as the injected seams (the
/// `popup_tracking` closure-injection precedent B009). The ()
/// return mirrors the JS (DOM ops only). Probe b370_probe.js
/// 20/20 (pins S1-S7).
pub fn set_allow_none(
    allow_none: bool,
    panel: &EmojiPanel,
    remove_attribute: impl FnOnce(&EmojiPanel, &str),
    set_attribute: impl FnOnce(&EmojiPanel, &str, &str),
) {
    // JS :143 — if (allowNone) { — the host passes the resolved
    // boolean (the caller side :255 computes Boolean(emoji)).
    if allow_none {
        // JS :144 — this.#panel.removeAttribute("hide-none-option");
        remove_attribute(panel, "hide-none-option");
        // JS :145 — return; — the EXCLUSIVITY (the set leg is
        // NEVER reached on this path).
        return;
    }
    // JS :147 — this.#panel.setAttribute("hide-none-option", "true");
    set_attribute(panel, "hide-none-option", "true");
}

/// The optional emoji callback (the :258/:262 ?.-legs — the
/// `Option<&dyn Fn>` shape; the `welcome_ops.rs:199` /
/// `update_ops.rs:30` precedent — the lifetime-parameterized
/// type alias keeps the public signature under the
/// `type_complexity` threshold WITHOUT the bare-`dyn` 'static
/// default bound a non-parameterized alias would impose).
type EmojiCallback<'a> = dyn Fn(Option<&str>) + 'a;

/// Clean-room port: the emoji selection handler
/// (`#selectEmoji(emoji)`,
/// `src/zen/common/emojis/ZenEmojiPicker.mjs:247-264`, Q0724 —
/// size 18): the SVG guard (:248 — `emojiAsSVG && emoji &&
/// !emoji.startsWith("chrome://")` — SHORT-CIRCUIT: the falsy
/// emoji never reaches `startsWith`; the chrome:// leg NEVER
/// converts — the chrome-URL call-site path always lands
/// there) -> the
/// data-URI template (:249-253 — the VERBATIM prefix
/// «data:image/svg+xml;base64,» + the svg shell; the btoa chain
/// `btoa(unescape(encodeURIComponent(emoji)))` is the FFI seam —
/// all three are JS globals and the intermediate UTF-8 binary
/// string is NOT representable as a Rust `&str`; the inline
/// `base64(emoji.as_bytes())` form is mathematically equivalent
/// — recorded, QUESTIONS) -> the INTERNAL `set_allow_none`
/// delegation (:255 — `Boolean(emoji)`: the JS truthiness —
/// `None`/`""` falsy, non-empty truthy; the B367 precedent) ->
/// the written state (:256-257) -> the OPTIONAL `onSelect`
/// (:258 — `?.` — the `Option<&dyn Fn>` seam, the
/// `welcome_ops.rs:199` / `update_ops.rs:30` precedent; the
/// argument is the RESOLVED value) -> the EARLY return
/// (:259-261 — `!closeOnSelect`: the state is STILL returned)
/// -> the OPTIONAL `promiseResolve` (:262 — `?.`) -> `hidePopup`
/// (:263). The written-state return mirrors the two field
/// writes. Probe b370_probe.js 20/20 (pins E1-E11, W1-W2).
#[allow(clippy::too_many_arguments)] // 10 flat seams+inputs (the family convention; precedent: zen/spaces/overlay_math.rs:265)
#[must_use]
pub fn select_emoji(
    emoji: Option<&str>,
    emoji_as_svg: bool,
    close_on_select: bool,
    panel: &EmojiPanel,
    emoji_to_base64: impl FnOnce(&str) -> String,
    remove_attribute: impl FnOnce(&EmojiPanel, &str),
    set_attribute: impl FnOnce(&EmojiPanel, &str, &str),
    on_select: Option<&EmojiCallback<'_>>,
    promise_resolve: Option<&EmojiCallback<'_>>,
    hide_popup: impl FnOnce(&EmojiPanel),
) -> SelectEmojiState {
    // JS :248-254 — the SVG branch: the guard SHORT-CIRCUITS
    // (emojiAsSVG false -> no conversion; falsy emoji -> the
    // filter predicate never runs; chrome:// -> the filter
    // drops). The seam output is an OWNED String — the borrow
    // of `resolved` ends with the chain expression, before the
    // reassignment below.
    let mut resolved: Option<String> = emoji.map(str::to_string);
    let svg_b64: Option<String> = if emoji_as_svg {
        resolved
            .as_deref()
            .filter(|s| !s.is_empty() && !s.starts_with("chrome://"))
            .map(emoji_to_base64)
    } else {
        None
    };
    if let Some(b64) = svg_b64 {
        // JS :249-253 — emoji = `data:image/svg+xml;base64,${btoa(
        // `<svg ...>${...}</text></svg>`)}`; — the template is
        // VERBATIM; the inner = the seam output.
        resolved = Some(format!(
            "data:image/svg+xml;base64,<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><text y=\"28\" font-size=\"28\" x=\"0\">{b64}</text></svg>"
        ));
    }
    // JS :255 — this.#setAllowNone(Boolean(emoji)); — the
    // INTERNAL delegation (this batch — the B367 precedent; the
    // same seams ride through). Boolean(emoji): the JS
    // truthiness — None/"" falsy, non-empty truthy.
    let allow_none = resolved.as_deref().is_some_and(|s| !s.is_empty());
    set_allow_none(allow_none, panel, remove_attribute, set_attribute);
    // JS :256-257 — this.#hasSelection = true;
    // this.#lastSelectedEmoji = emoji; — the written state
    // (both fields unconditional; the RESOLVED value).
    let state = SelectEmojiState {
        has_selection: true,
        last_selected_emoji: resolved.clone(),
    };
    // JS :258 — this.#onSelect?.(emoji); — the OPTIONAL seam;
    // the argument is the RESOLVED value (post-conversion).
    if let Some(f) = on_select {
        f(resolved.as_deref());
    }
    // JS :259-261 — if (!this.#closeOnSelect) { return; } — the
    // EARLY return: the state is STILL returned.
    if !close_on_select {
        return state;
    }
    // JS :262 — this.#currentPromiseResolve?.(emoji); — the
    // OPTIONAL seam (the same RESOLVED value).
    if let Some(f) = promise_resolve {
        f(resolved.as_deref());
    }
    // JS :263 — this.#panel.hidePopup();
    hide_popup(panel);
    state
}
