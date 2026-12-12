// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pack a `contrast` + RGB `u32` color into an `nscolor`-style `u32`.
///
/// Clean-room equivalent of `accent(r,g,b,contrast)` in `ZenPGOTraining.sys.mjs`:
/// `(((contrast >>> 0) << 24) | (b << 16) | (g << 8) | r) >>> 0`.
/// Rust `u32` shifts discard overflowed bits, so no mask is needed; no
/// panic, raw blocks, FFI, or command execution.
#[must_use]
pub const fn accent(r: u32, g: u32, b: u32, contrast: u32) -> u32 {
    (contrast << 24) | (b << 16) | (g << 8) | r
}

/// PGO `BOOST_ACCENTS`, packed by [`accent`].
pub const BOOST_ACCENTS: [u32; 3] = [
    accent(80, 120, 200, 200),
    accent(200, 90, 60, 180),
    accent(60, 180, 120, 220),
];

/// The observed log prefix literal (`ZenPGOTraining.sys.mjs:11`).
pub const PGO_LOG_PREFIX: &str = "[ZenPGOTraining] ";

/// Log a message to the `dump` global (`log`, `ZenPGOTraining.sys.mjs:10-12`, Q0741).
///
/// Original observation: `function log(message) { dump(`[ZenPGOTraining] ${message}\n`); }`
/// — the message is interpolated between the pinned prefix literal and the
/// trailing newline. `dump` is a bare chrome global (the file has no import
/// lines — verified; `Services`/`Ci` are bare there too): its side effect is
/// host state, injected as the `FnOnce` target over the formatted string,
/// never fabricated. The observed call sites (`:83`, `:90`, `:101`, `:120`,
/// `:146`, `:153`, `:247`, `:276`) each pass a single template string.
/// Queue note: the canonical name `log` has three positions — Q0741 (this
/// unit), Q0809 (`ZenCompactMode.mjs:151`, a distinct body — `console.debug`
/// behind a `_canDebugLog` guard — covered by canonical-name match, body
/// pending under a deviation name), Q0255 (ambient `.d.ts` declaration,
/// scope decision pending). No DOM, no receiver.
pub fn log(message: &str, dump: impl FnOnce(String)) {
    dump(format!("{PGO_LOG_PREFIX}{message}\n"));
}

/// Clean-room `#page(i)` of `ZenPGOTraining`.
///
/// Original `src/zen/common/sys/ZenPGOTraining.sys.mjs:369-371`:
/// `#page(i) { return this.#pages[i % this.#pages.length]; }` — modulo
/// wrap-around indexing into the observed `#pages` field (declared `:129`,
/// assigned from the constructor parameter at `:138`; declared type UNKNOWN).
/// Observed call sites: `:358` (`gBrowser.addTrustedTab(this.#page(i))`) and
/// `:395` (`url: this.#page(1)`) — both consume the result as a URL-like
/// value; the `String` carrier is an inference from those observed call
/// sites, recorded, not fabricated.
///
/// JS `%` semantics: truncated remainder (sign follows the dividend) — the
/// same as Rust `%` on signed integers. Recorded divergences / edge rules:
/// - empty `pages`: JS `i % 0` is NaN and `pages[NaN]` is undefined →
///   modeled as `None` (guard first, so the Rust `%` never divides by zero);
/// - negative `i`: the JS remainder keeps the dividend sign → negative
///   index → undefined (arrays have no negative keys) → `None`;
/// - `i64::MIN` with even length: JS computes on f64 (`-2^63 % 2` is `-0`,
///   and `String(-0) === "0"`), Rust `i64::MIN % 2` is `0` — both resolve
///   to index `0` (pinned by tests);
/// - non-integer `i`: JS property-key coercion yields undefined; the model
///   domain is `i64` (both observed call sites pass integers) — out-of-domain
///   inputs are not representable.
///
/// No panic: the empty guard precedes the modulo, `len >= 1` makes
/// `i % len` overflow-free (`i64::MIN % -1` is the only overflow case and
/// `len` is never negative), and the index is in `0..len` before the cast.
/// No DOM, no FFI, no command execution. Queue note: canonical name `page`
/// covers 1 original position (Q0870).
#[must_use]
pub fn page(pages: &[String], i: i64) -> Option<&String> {
    if pages.is_empty() {
        return None;
    }
    let len = pages.len() as i64;
    let idx = i % len;
    if idx < 0 {
        return None;
    }
    Some(&pages[idx as usize])
}
