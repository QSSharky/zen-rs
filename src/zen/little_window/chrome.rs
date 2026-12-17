// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room port of the URL-bar-only getter (`:331-333`, Q1762): the original is a property getter returning the private state
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn is_urlbar_only(urlbar_only: bool) -> bool {
    urlbar_only
}

/// Clean-room port of the view-close hook (`:427-429`, Q1769): the original is a single delegation — the hook calls the private
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_view_close(close_unless_navigating: impl Fn()) {
    close_unless_navigating();
}

// --- B178: the xulStore size TRIO (Q1771+Q1772+Q1773 —
//     ZenLittleWindow.sys.mjs; the established home for this
//     file's real ports — the lib.rs struct carries the early-batch
//     scaffolding mocks, kept untouched).

/// The xulStore document URL the little-window size entries live
/// under — the original binds it via the `AppConstants` import
/// (`AppConstants.BROWSER_CHROME_URL`, a Gecko constant — the
/// import binding itself is FFI-side, the B173 precedent); the
/// VALUE is a port-owned literal (probe P-T2 pins it verbatim).
const STORE_URL: &str = "chrome://browser/";
/// The xulStore document id — the module-level literal
/// `LITTLE_WINDOW_STORE_ID = "zen-little-window"` (the DASHED form
/// — probe P-T2: the underscore variant addresses a DIFFERENT
/// store). SHARED by the reader (Q1772) and the writer (Q1773) —
/// the ONE source (the B173 PREF_NAME-sharing precedent).
const STORE_ID: &str = "zen-little-window";

/// The `parseInt(text, 10)` emulation — base-10 PREFIX semantics:
/// leading whitespace stripped, optional sign, longest digit run;
/// NO digits → None (the JS NaN — the reader's fallback path). The
/// prefix behaviour is reproduced ("42abc" → 42 — probe S5; the
/// quirk is recorded, not fixed). DOMAIN note (recorded): the i64
/// parse answers None on overflow → the fallback, while the JS
/// float domain would carry 1e20-class magnitudes — the observed
/// input domain (pixel sizes) never reaches it.
fn parse_int_10(text: &str) -> Option<i64> {
    let trimmed = text.trim_start();
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    let digits = &trimmed[start..i];
    let parsed: i64 = digits.parse().ok()?;
    Some(if negative { -parsed } else { parsed })
}

/// The `Math.round` emulation — half-up (toward +∞): `floor(v +
/// 0.5)` — 42.5→43 AND -2.5→-2 (the ASYMMETRY is the JS contract;
/// probe R2; -0.5 → 0.0 → String "0" matches the JS String(-0)).
fn js_math_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

// --- Q1771: windowSize (ZenLittleWindow.sys.mjs:34) ---

/// Clean-room port: the little-window size getter (`get
/// windowSize()`, `src/zen/little-window/ZenLittleWindow.sys.mjs:34`,
/// Q1771 — the exact own line): the size of the little window that
/// is showing a page — the one the user last left one at, if any.
/// The answer is the pair (width, height) — the object-literal key
/// order is preserved (width FIRST, probe W5). BOTH fields go
/// through the `stored` reader port (the Q1772 unit — SINGLE
/// SOURCE, structural sharing — the B173 precedent) with the
/// port-owned literals: width fallback 1200 / min 400, height
/// fallback 800 / min 300 (`LITTLE_WINDOW_WIDTH`/`_MIN_WIDTH`/
/// `_HEIGHT`/`_MIN_HEIGHT` — probe W1-W4). The nested-closure
/// declaration inside the getter IS the Q1772 queue unit (recorded;
/// the B178 cluster's defining observation).
#[must_use]
pub fn window_size(get_value: impl Fn(&str, &str, &str) -> Option<String>) -> (i64, i64) {
    // JS: return {
    //   width: stored("width", LITTLE_WINDOW_WIDTH, LITTLE_WINDOW_MIN_WIDTH),
    //   height: stored("height", LITTLE_WINDOW_HEIGHT, LITTLE_WINDOW_MIN_HEIGHT),
    // };
    let width = stored(&get_value, "width", 1200, 400);
    let height = stored(&get_value, "height", 800, 300);
    (width, height)
}

// --- Q1772: stored (ZenLittleWindow.sys.mjs:35) ---

/// Clean-room port: the stored-size reader (`stored`,
/// `src/zen/little-window/ZenLittleWindow.sys.mjs:35`, Q1772 —
/// the exact own line; the NESTED-CLOSURE unit the queue scans at
/// :35): `parseInt` (base 10) of the xulStore value, then
/// `Number.isFinite(value) ? Math.max(value, min) : fallback`
/// (probe S1-S6). QUIRK (recorded, not fixed): `Number.isFinite`
/// is ALWAYS true for a `parseInt` result (parseInt yields a
/// finite number or NaN — never ±Infinity), so the gate reduces to
/// parse-success; the port models it that way (parse success →
/// clamp up to min; parse failure → fallback). The xulStore
/// `getValue` hop is the host seam; the document URL + store id
/// are the port-owned literals (shared single source — see above).
/// The closure's captured free variables (URL, store id) are
/// port-owned constants; the PARAMETERS (name, fallback, min) are
/// the call-site's — forwarded verbatim (probe S1-S5).
#[must_use]
pub fn stored(
    get_value: impl FnOnce(&str, &str, &str) -> Option<String>,
    name: &str,
    fallback: i64,
    min: i64,
) -> i64 {
    // JS: const value = parseInt(
    //       Services.xulStore.getValue(AppConstants.BROWSER_CHROME_URL,
    //         LITTLE_WINDOW_STORE_ID, name), 10);
    //     return Number.isFinite(value) ? Math.max(value, min) : fallback;
    let raw = get_value(STORE_URL, STORE_ID, name);
    match raw.as_deref().and_then(parse_int_10) {
        Some(value) => value.max(min),
        None => fallback,
    }
}

// --- Q1773: rememberWindowSize (ZenLittleWindow.sys.mjs:56) ---

/// Clean-room port: the size rememberer (`rememberWindowSize({
/// width, height })`, `src/zen/little-window/ZenLittleWindow.sys.mjs:56`,
/// Q1773 — the exact own line): writes BOTH dimensions to the
/// xulStore — the loop order is width then height (probe R1); each
/// value goes through `String(Math.round(value))` — Math.round is
/// half-up (toward +∞: 42.5→43 AND -2.5→-2 — asymmetric, probe
/// R2), the String() of an integer-valued number carries no
/// decimal point. NO return value (the JS expression evaluates to
/// undefined → `()`). The `setValue` hop is the host seam; the
/// document URL + store id are the SAME port-owned literals as the
/// reader side (single source). The leading destructuring parameter
/// `{ width, height }` is modelled as two positional f64 arguments
/// (the JS number domain — the rounding contract needs the float
/// input; pixel values arrive integral).
pub fn remember_window_size(set_value: &dyn Fn(&str, &str, &str, &str), width: f64, height: f64) {
    // JS: for (const [name, value] of [
    //       ["width", width], ["height", height]]) {
    //       Services.xulStore.setValue(AppConstants.BROWSER_CHROME_URL,
    //         LITTLE_WINDOW_STORE_ID, name, String(Math.round(value)));
    //     }
    for (name, value) in [("width", width), ("height", height)] {
        set_value(STORE_URL, STORE_ID, name, &js_math_round(value).to_string());
    }
}
