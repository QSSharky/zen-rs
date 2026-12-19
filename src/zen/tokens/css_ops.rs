// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B362: the CROSS-MODULE PAIR part 1 (Q3042 —
//     tokens.mjs; the css-operations file joins the
//     established tokens module — the B359 client_ops /
//     B360 links_ops / B361 window_ops precedent: the lib.rs
//     ZenTokens struct stays UNTOUCHED).

/// Carrier for the token value legs: the host performs the
/// `typeof token.value === "object"` check (:86) and passes
/// the tagged variant — `Theme` for the object values (the
/// light/dark color pairs), `Plain` for everything else (the
/// JS string/number side; the host stringifies on the seam —
/// QUESTIONS.md record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenValue<'a> {
    /// The non-object value — rides as-is (:89).
    Plain(&'a str),
    /// The object value — the light/dark pair of the
    /// light-dark() CSS function.
    Theme {
        /// The light-scheme leg.
        light: &'a str,
        /// The dark-scheme leg.
        dark: &'a str,
    },
}

/// Clean-room port: the token value as CSS (`cssValue`,
/// `src/zen/tokens/tokens.mjs:85-90`, Q3042 — size 6, JSDoc
/// `:79-84`): the object leg (:86-87) formats the VERBATIM
/// light-dark() template — "light-dark(" + light + ", " +
/// dark + ")" (the comma-SPACE separator; NO escaping — the
/// interpolation is raw, probe V6); the non-object leg (:89)
/// returns the value AS-IS. The `typeof` check rides the
/// HOST seam as the tagged `TokenValue` carrier (the port
/// never reads the token object — the host-extract convention
/// reduces the parameter token -> value: the original reads
/// ONLY `.value`). QUIRKS (recorded, NOT mirrored): `typeof
/// null === "object"` — the JS null value would take the
/// object leg into a TypeError (the port domain excludes
/// null — the carrier has no null variant); NUMBER values
/// (:89 returns the raw number) — the port seam stringifies
/// on the host. The static-export convention is DROPPED
/// (B171 — free fn). Probe b362_probe.js 18/18 (pins V1-V8).
#[must_use]
pub fn css_value(value: TokenValue<'_>) -> String {
    // JS :86-87 — if (typeof token.value === "object") {
    // return `light-dark(${token.value.light},
    // ${token.value.dark})`; } — the VERBATIM template (the
    // comma-SPACE separator; no escaping — probe V3/V6).
    match value {
        TokenValue::Theme { light, dark } => {
            format!("light-dark({light}, {dark})")
        }
        // JS :89 — return token.value; (the as-is leg).
        TokenValue::Plain(v) => v.to_string(),
    }
}
