// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Native-accent-colour family of `ZenGradientGenerator.mjs` (B093
//! cluster Q2498): the system accent resolver (`resolveSystemAccentColor`
//! :2332). The queued `getNativeAccentColor` (Q2499 :2340 — the
//! `#nativeAccentColorCache` + `Services.prefs.getStringPref` layer that
//! CONSUMES this resolver) joins this module later.

/// `resolveSystemAccentColor` (`ZenGradientGenerator.mjs:2332`, Q2498) —
/// the private `#resolveSystemAccentColor()`:
/// `const rgba = InspectorUtils.colorToRGBA("AccentColor", document);
/// if (!rgba) { return [0, 0, 0]; } return [rgba.r, rgba.g, rgba.b];`.
/// Probe pins (/tmp/opencode/b093_probe.js R1–R4): Some → the triple
/// passthrough ([10,20,30] — the seam receives the colour NAME
/// "AccentColor" verbatim); falsy (null/undefined — R2/R3) → [0,0,0]; a
/// TRUTHY zero-channel object {r:0,g:0,b:0} (R4) → [0,0,0] via the
/// object path (output-indistinguishable from the fallback — documented,
/// NOT a second branch). SEAM: `color_to_rgba` ←
/// `InspectorUtils.colorToRGBA` (the FFI — queue row dom=yes): takes the
/// colour NAME (the JS first argument, "AccentColor" verbatim) and
/// returns `Option<[f64; 3]>` — None ≡ the JS falsy null/undefined (the
/// `!rgba` check lives AT the seam boundary); the `document` argument is
/// ambient caller-side state (B082 getBrowserBg precedent). Channel type
/// [f64; 3] — the B092 `to_rgb` seam convention (the Q2462 colorToRGB
/// family). NO CLAMP (passthrough — any channel values round-trip
/// verbatim; the negative-channel pin lives in the tests).
pub fn resolve_system_accent_color(color_to_rgba: &dyn Fn(&str) -> Option<[f64; 3]>) -> [f64; 3] {
    // JS: const rgba = InspectorUtils.colorToRGBA("AccentColor", document);
    //     if (!rgba) { return [0, 0, 0]; }
    //     return [rgba.r, rgba.g, rgba.b];
    // The `!rgba` falsy check lives AT the seam boundary (None ≡
    // falsy null/undefined), so the mirror collapses to `unwrap_or`
    // (clippy manual_unwrap_or fix; the JS if/else shape is documented
    // above — `unwrap_or` is NOT the forbidden `unwrap`: total, no
    // panic path).
    color_to_rgba("AccentColor").unwrap_or([0.0, 0.0, 0.0])
}
