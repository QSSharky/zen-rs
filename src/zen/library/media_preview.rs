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

/// Whether the preview is open (`get isOpen()`,
/// `src/zen/library/ZenLibraryMediaPreview.mjs:58-60`, Q1083).
///
/// Observed body: `return !!this.#root?.isConnected;` — the `?.` guard
/// short-circuits on a nullish root (the field is `null` at `:43`, the
/// built root at `:155`, reset at `:230`/`:246` — observed), otherwise the
/// `isConnected` member is read and `!!` folds it to a boolean. The
/// carrier folds `null`/`undefined` into `None` (the carrier model draws
/// no null-vs-undefined distinction — recorded); the member is a boolean,
/// so there is no over-fold. Observed consumers: `:188` (the media-ready
/// guard inside `open`), `:223`, `:384`. No DOM, no FFI, no panic.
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

/// The selected item (`get #item()`,
/// `src/zen/library/ZenLibraryMediaPreview.mjs:62-64`, Q1084).
///
/// Observed body: `return this.#items[this.#index] ?? null;` — the indexed
/// read of the items list at the index position, coalesced to `null`.
/// Observed domain: the index starts at `-1` (`:49`), `open` guards
/// `index < 0` (`:175-177`) and assigns the click index (`:181-182`), and
/// the step path keeps `0 <= index < length` (`:358-362`); the negative
/// and beyond-the-end positions yield `undefined` in JS, folded into
/// `None` with the `?? null` coalesce (no null-vs-undefined distinction —
/// recorded). The list is the injected slice (host state, precomputed at
/// injection — the carrier model never recomputes it); the index is the
/// `i64` fold of the observed integer domain (a non-integer index is not
/// observed — recorded). `slice::get` keeps the read bounds-checked — no
/// panic. Observed consumers: `:139` (the context-menu target), `:363`
/// (the origin thumb), `:406`, `:482`/`:493`/`:499` (default arguments),
/// `:520`. No DOM, no FFI, no panic.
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

/// The `fadeOut` keyframe shaper
/// (`src/zen/library/ZenLibraryMediaPreview.mjs:276-283`, Q1399) — a
/// closure inside the enclosing morph method (`:258`).
///
/// Original observation:
/// ```js
/// const fadeOut = arriving =>
///   opening
///     ? arriving
///     : [
///         { ...arriving.at(-1), offset: 0 },
///         { ...arriving[0], offset: CHROME_OUT },
///         { ...arriving[0], offset: 1 },
///       ];
/// ```
/// The `opening` branch passes the arriving keyframes through; the
/// closing branch replaces them with three keyframes that fade the
/// arriving surface out: the last frame at `offset: 0`, the first frame
/// at `offset: CHROME_OUT`, the first frame at `offset: 1`. `opening`
/// is the enclosing morph method's parameter (observed: `true` at
/// `:192`, `false` at `:227`) — the closure captures it from the
/// enclosing scope; it is carried as an explicit parameter (no state is
/// fabricated). JS edges kept verbatim: on an empty list
/// `arriving.at(-1)`/`arriving[0]` are `undefined` and spreading
/// `undefined` adds no keys — an empty input still yields three
/// offset-only keyframes. Aliasing quirk (recorded, not fixed): the
/// opening branch returns the same array object in JS; the port clones
/// it. Observed consumers: `:284`/`:290` (backdrop fade), `:335`
/// (header fade — input already carries `offset`; overwritten, other
/// keys kept). No DOM, no FFI at this position; no panic.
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
