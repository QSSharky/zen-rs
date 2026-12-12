// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Element-separation getter of the theme modifier
//! (`src/zen/common/zenThemeModifier.js`, queue Q0805 `elementSeparation`).
//!
//! Original observation: `get elementSeparation() { return
//! Math.min(lazy.elementSeparation, kZenMaxElementSeparation); }` (`:200-202`).
//! Observed constant: `const kZenMaxElementSeparation = 12;` (`:34`).
//! `lazy.elementSeparation` is a lazy preference getter
//! (`XPCOMUtils.defineLazyPreferenceGetter(lazy, "elementSeparation",
//! "zen.theme.content-element-separation", 8)`, `:22-27`) — host state on
//! the `Services.prefs` side (FFI boundary), with observed default `8`; at
//! this position its numeric value is injected, never read or fabricated.
//! The pref's non-number value domain (what a corrupted pref could yield)
//! is unobserved at this position — recorded as unknown; the carrier is
//! `f64` and the `Math.min` coercion side is not modeled.
//!
//! Observed caller: `:158` (`let separation = this.elementSeparation;`) —
//! a separate position.
//!
//! JS `Math.min` fidelity (recorded): `Math.min(NaN, 12)` is `NaN`, while
//! Rust's `f64::min` returns the OTHER operand when one is NaN — an
//! explicit NaN branch models the JS side. `±Infinity` behave identically
//! in both (`min(Inf, 12) = 12`, `min(-Inf, 12) = -Inf`).

/// Observed cap on the content element separation
/// (`kZenMaxElementSeparation`, `zenThemeModifier.js:34`:
/// `const kZenMaxElementSeparation = 12;`).
pub const ZEN_MAX_ELEMENT_SEPARATION: f64 = 12.0;

/// Capped element separation (`elementSeparation`,
/// `zenThemeModifier.js:200-202`).
///
/// `Math.min(injected_value, 12.0)` with JS NaN semantics (the NaN branch
/// below); see module docs for the injection and the fidelity notes.
#[must_use]
pub fn element_separation(value: f64) -> f64 {
    if value.is_nan() {
        // Math.min(NaN, k) = NaN (Rust's f64::min would return k).
        value
    } else {
        value.min(ZEN_MAX_ELEMENT_SEPARATION)
    }
}
