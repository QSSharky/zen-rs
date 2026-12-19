// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Open-state, item-selection and keyframe-shaping units of the media
//! preview (`src/zen/library/ZenLibraryMediaPreview.mjs`; queue Q1083
//! `isOpen`, Q1084 `item`, Q1399 `fadeOut`).
//!
//! Original observation: `isOpen` (`:58-60`) is a public getter folding
//! the optional-chain read of the root element's `isConnected` member
//! through `!!`; the root field is `null` at init (`:43`), assigned the
//! built root at `:155`, and reset to `null` at `:230`/`:246` — observed.
//! `item` (`:62-64`) is a private `#`-getter (queue position per the
//! audit; the family's `#`-line blanking quirk is recorded, FINDINGS B021
//! notes) indexing the injected items list at the injected index and
//! coalescing the miss to `null`. The index domain is observed as
//! integer: init `-1` (`:49`), `open` guards `index < 0` (`:175-177`) and
//! assigns (`:181-182`), and the step path keeps the index within
//! `0..length` (`:358-362`). Both units are pure reads of injected host
//! state — carriers, never fabricated or recomputed (value-injection
//! precedent, B005-B012).

use crate::zen::spaces::color_compositing::js_round;

/// Opaque handle for the preview's root element, carrying the observed
/// `isConnected` member (`:59`). The DOM node itself is not modeled here —
/// the handle is an opaque carrier (node-handle precedent, `GlanceNode`);
/// the member is a read-only DOM boolean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaPreviewRoot {
    /// Observed member `isConnected` (`:59`) — a read-only DOM boolean;
    /// the `!!` fold is exact over the `{true, false}` domain (recorded).
    pub is_connected: bool,
}

/// Clean-room port: Whether the preview is open (`get isOpen()`, `src/zen/library/ZenLibraryMediaPreview.mjs:58-60`, Q1411)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn is_open(root: Option<MediaPreviewRoot>) -> bool {
    root.is_some_and(|root| root.is_connected)
}

/// Opaque handle for a preview item (the grid cell the preview acts on).
///
/// The `identity` tag stands for JS reference identity of the underlying
/// item object (the `open` options' `items` list — "Everything the grid
/// is showing", JSDoc `:170`); no item member is read at these positions
/// (recorded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaPreviewItem {
    /// Model-level identity tag (not an observed member; recorded).
    pub identity: u64,
}

/// Clean-room port: The selected item (`get item()`, `src/zen/library/ZenLibraryMediaPreview.mjs:62-64`, Q1412)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn item(items: &[MediaPreviewItem], index: i64) -> Option<&MediaPreviewItem> {
    usize::try_from(index).ok().and_then(|idx| items.get(idx))
}

// --- Q1399: fadeOut (ZenLibraryMediaPreview.mjs:276) ---

/// `CHROME_OUT` (`src/zen/library/ZenLibraryMediaPreview.mjs:30`): "How
/// soon the dialog's surfaces are gone on the way back." — the only
/// constant dependency of `fadeOut`'s closing branch; ported verbatim
/// (0.25 is exactly representable as `f64`). The sibling constants of
/// the morph block (`MORPH_MS` `:24`, `MEDIA_RADIUS` `:27`, `HANDOVER`
/// `:29`, …) are not consumed by `fadeOut` and are not ported here
/// (recorded).
pub const CHROME_OUT: f64 = 0.25;

/// One Web Animations keyframe: a JS object of arbitrary properties,
/// plus the `offset` key that `fadeOut` writes. Modeled as a JSON object
/// map (observed values: numeric `opacity`, string `transform`/
/// `borderRadius` — `:284`, `:320`, `:335`); `serde_json` is already a
/// project dependency (sync/window_drag/boosts modules). The map models
/// the object-literal spread semantics: `{ ...frame, offset: X }` is a
/// copy of the frame's keys with `offset` overwritten (the literal key
/// follows the spread, so it wins).
pub type Keyframe = serde_json::Map<String, serde_json::Value>;

/// Spread-and-overwrite for one keyframe: copies `frame`'s keys, then
/// sets `offset` (the JS object-literal ordering — the later key wins).
/// Private to `fade_out`.
fn with_offset(frame: &Keyframe, offset: f64) -> Keyframe {
    let mut out = frame.clone();
    out.insert("offset".to_string(), serde_json::Value::from(offset));
    out
}

/// Clean-room port: The `fadeOut` keyframe shaper (`src/zen/library/ZenLibraryMediaPreview.mjs:276-283`, Q1426) — a
/// details: archive/FUNCTIONS_modules_B040.md.
#[must_use]
pub fn fade_out(arriving: &[Keyframe], opening: bool) -> Vec<Keyframe> {
    if opening {
        return arriving.to_vec();
    }
    let last = arriving.last().cloned().unwrap_or_default();
    let first = arriving.first().cloned().unwrap_or_default();
    vec![
        with_offset(&last, 0.0),
        with_offset(&first, CHROME_OUT),
        with_offset(&first, 1.0),
    ]
}

// --- B364: Q1429 step (ZenLibraryMediaPreview.mjs:357) ---

/// Clean-room port: the media-preview index stepper
/// (`#step(delta)`, `src/zen/library/ZenLibraryMediaPreview.mjs:357-365`,
/// Q1429 — size 9): next = index + delta (:358); the bounds
/// gate next < 0 || next >= items_len (:359-360) REJECTS with
/// NO leg calls (the early return skips :362-364). The accept
/// path runs the thumb_for seam THEN the show seam (:363-364
/// order — probe S8) and answers the written index
/// (written-state return — the `this.#index = next` write at
/// :362, Some(next) / None — the B361 convention). QUIRKS:
/// the upper bound is >= length (next == len REJECTS — probe
/// S3; next == len-1 ACCEPTS — probe S5); delta 0 RE-ACCEPTS
/// the current index (no strict inequality — probe S7); the
/// empty list rejects every step (probe S6). The host
/// extracts index/items_len; the `#thumbFor(this.#item)` leg
/// (the private DOM measure — its result lands in `#origin`)
/// and `#show()` (the private render) ride as argument-less
/// seams (the host captures #item). Probe b364_probe.js 21/21
/// (pins S1-S10).
pub fn step(
    delta: i32,
    index: i32,
    items_len: usize,
    thumb_for: impl FnOnce(),
    show: impl FnOnce(),
) -> Option<i32> {
    // JS :358 — const next = this.#index + delta;
    let next = index + delta;
    // JS :359-361 — if (next < 0 || next >= this.#items.length) {
    // return; } — the REJECT skips both legs (probe S3/S4/S10).
    if next < 0 || next as usize >= items_len {
        return None;
    }
    // JS :363 — this.#origin = this.#thumbFor(this.#item); — the
    // seam performs the measure host-side (the #item capture).
    thumb_for();
    // JS :364 — this.#show();
    show();
    // JS :362 — this.#index = next; — the WRITTEN state answers
    // Some(next) (the written-state convention).
    Some(next)
}

// --- B379: Q1433 relativeDate (ZenLibraryMediaPreview.mjs:449) ---

/// Clean-room port: the relative day/week label
/// (`#relativeDate(modified)`, `src/zen/library/ZenLibraryMediaPreview.mjs:449-455`,
/// Q1433 — size 7): `days = Math.round((modified - Date.now()) /
/// MS_PER_DAY)` (:450); the `Math.abs(days) >= 7` gate (:451) switches
/// the unit — the WEEK leg rounds `days / 7` AGAIN before formatting
/// (:452), the DAY leg passes `days` straight through (:454). The
/// leading-`#` private convention is DROPPED by the port (the B171
/// precedent); the caller (:439) feeds `item.modified` — the host
/// extracts the epoch-ms number and `Date.now()` (host-extract
/// convention: the `now_ms` parameter — the `format_day` precedent
/// at `sections/history.rs`, same js_round + MS_PER_DAY + f64-seam
/// pattern). QUIRKS (recorded, NOT fixed): (1) the
/// `Math.round` at :450 reuses the house `js_round` (B086/B110 —
/// ties toward +INFINITY: `2.5` → `3` but `-2.5` → `-2`; Rust
/// `f64::round` would diverge at `-2.5` → `-3`; probe R8/R9); (2) the
/// seam carries `f64` so the `-0`/`+0` distinction survives —
/// `Math.round(-0.3)` = `-0` reaches the day leg as negative zero
/// (probe R12; the `format_day` F1/F8 precedent — `Intl` formatting of
/// `-0` is host-side); (3) the week leg rounds a SECOND time
/// (`Math.round(days / 7)` — `-10` days → `-1` week, `-11` → `-2`;
/// probe R10/R11); (4) the gate is `>= 7` on the ABSOLUTE value —
/// FUTURE dates beyond a week take the week leg too (probe R7);
/// (5) `MS_PER_DAY` is the ported `search::MS_PER_DAY` constant (f64 —
/// the original defines it at `ZenLibraryMediaPreview.mjs:23`); NOT
/// redefined here (the downloads/history reuse precedent). The
/// `"day"`/`"week"` unit literals are inline (B115 — the `RELATIVE_*_UNIT`
/// constants of `sections/history.rs` are private to that file).
/// Probe b379_probe.js 12/12 ALL PASS (pins R1-R12).
#[must_use]
pub fn relative_date(
    modified: i64,
    now_ms: i64,
    relative_day_format: &dyn Fn(f64, &str) -> String,
) -> String {
    // JS :450 — const days = Math.round((modified - Date.now()) / MS_PER_DAY);
    let days = js_round((modified as f64 - now_ms as f64) / super::sections::search::MS_PER_DAY);
    // JS :451 — if (Math.abs(days) >= 7) {
    if days.abs() >= 7.0 {
        // JS :452 — return lazy.relativeDayFormat.format(Math.round(days / 7), "week");
        return relative_day_format(js_round(days / 7.0), "week");
    }
    // JS :454 — return lazy.relativeDayFormat.format(days, "day");
    relative_day_format(days, "day")
}
