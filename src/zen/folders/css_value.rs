// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// CSS property value for `toCssValue`; observed input domain: numbers and strings.
/// Booleans/objects/null are outside the modeled domain (recorded, not fabricated).
/// `f64` payload: `PartialEq` only, no `Eq` (NaN semantics).
#[derive(Clone, Debug, PartialEq)]
pub enum CssPropertyValue {
    Number(f64),
    Text(String),
}

/// Clean-room `toCssValue(prop, value)` inner helper of `#animateItem`.
///
/// Original `src/zen/folders/ZenFolders.mjs:1587-1590`:
/// `(prop, value) => typeof value === "number" && prop !== "opacity"
///   ? `${value}px` : String(value)`.
/// Numbers get the `px` suffix except `opacity` (unitless); non-numbers pass
/// through as `String(value)`. Rust `Display` approximates JS shortest
/// round-trip number formatting for finite values; `Infinity`/`-Infinity`
/// formatting diverges from JS (`inf` vs `Infinity`) and `-0.0` prints `-0`
/// vs JS `0` — recorded divergences, not fabricated. No DOM, no
/// `window.getComputedStyle`, no animation, no `requestAnimationFrame`.
#[must_use]
pub fn to_css_value(prop: &str, value: &CssPropertyValue) -> String {
    match value {
        CssPropertyValue::Number(n) if prop != "opacity" => format!("{n}px"),
        CssPropertyValue::Number(n) => format!("{n}"),
        CssPropertyValue::Text(text) => text.clone(),
    }
}
