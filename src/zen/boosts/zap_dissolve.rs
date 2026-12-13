// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `mix1` linear interpolation (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:61`
/// details: FUNCTIONS.md (mix1).
#[must_use]
pub fn mix1(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Clean-room `hash1` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:47` (Q0609)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash1(n: f64) -> f64 {
    let scaled = n.sin() * 100000.0;
    scaled - scaled.floor()
}

/// Clean-room `hash2` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:48` (Q0610)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash2(px: f64, py: f64) -> f64 {
    let dot = px * 12.9898 + py * 78.233;
    let scaled = dot.sin() * 43758.5453123;
    scaled - scaled.floor()
}

/// Clean-room `hash3` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:49-51` (Q0611)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash3(px: f64, py: f64, offset: f64) -> f64 {
    let dot = px * (12.9898 + offset) + py * (78.233 - offset);
    let scaled = dot.sin() * 43758.5453123;
    scaled - scaled.floor()
}

/// Opaque carrier for a WebGL uniform location — the clean-room stand-in for
/// the `WebGLUniformLocation` object produced by `getUniformLocation`. No
/// fields: the original location is an opaque host object and no part of it
/// is observed, so nothing is fabricated here — the type exists only to route
/// the value produced by the injected lookup into the injected setter
/// unchanged (unit-carrier precedent: `FontClickEvent`, `editor_ops.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UniformLocation;

/// Clean-room `setUniform1f(name, value)`. Original `src/zen/boosts/ZenZapDissolve.sys.mjs:451-454` (doc `:445-450` (Q0627)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn set_uniform1f(
    name: &str,
    value: f64,
    get_uniform_location: impl FnOnce(&str) -> UniformLocation,
    uniform_1f: impl FnOnce(UniformLocation, f64),
) {
    let loc = get_uniform_location(name);
    uniform_1f(loc, value);
}
