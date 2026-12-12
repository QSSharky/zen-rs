// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `mix1` linear interpolation (GLSL shader helper).
///
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:61`:
/// `float mix1(float a, float b, float t) { return a + (b - a) * t; }`
/// — GLSL source embedded in JS for the zap-dissolve shader.
/// Pure f64 arithmetic; GLSL f32 rounding is NOT modeled (recorded divergence risk);
/// NaN/Infinity propagate through IEEE-754 arithmetic; no panic, no DOM, no FFI,
/// no shader compilation, no `Services`. `to_css_value` separate unit.
#[must_use]
pub fn mix1(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Clean-room `hash1` (GLSL shader helper).
///
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:47`:
/// `float hash1(float n) { return fract(sin(n) * 100000.0); }`
/// — GLSL source embedded in the `ZapDissolve` class `VERT` template string
/// (the vertex shader; recovered into the queue by the clean_text header
/// fix — previously swallowed by the license-header region). GLSL `fract(x)`
/// is `x - floor(x)` — the explicit floor form, NOT Rust `f64::fract`
/// (which differs for negatives); GLSL float32 rounding is NOT modeled
/// (recorded divergence risk, `mix1` precedent); the `100000.0` literal is
/// pinned as written; NaN/Infinity propagate through IEEE-754 arithmetic;
/// no panic, no DOM, no FFI, no shader compilation. Queue note: canonical
/// name `hash1` covers 1 original position (Q0609).
#[must_use]
pub fn hash1(n: f64) -> f64 {
    let scaled = n.sin() * 100000.0;
    scaled - scaled.floor()
}

/// Clean-room `hash2` (GLSL shader helper).
///
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:48`:
/// `float hash2(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453123); }`
/// — GLSL source in the `VERT` template string; `dot(p, k)` expands to
/// `px * 12.9898 + py * 78.233` (the `vec2` type is not representable as a
/// unit input — flat `f64` arguments); both constants pinned as written;
/// GLSL `fract(x)` = `x - floor(x)` (explicit floor form); GLSL float32
/// rounding NOT modeled (recorded divergence risk, `mix1` precedent);
/// NaN/Infinity propagate; no panic, no DOM, no FFI, no shader compilation.
/// Queue note: canonical name `hash2` covers 1 original position (Q0610).
#[must_use]
pub fn hash2(px: f64, py: f64) -> f64 {
    let dot = px * 12.9898 + py * 78.233;
    let scaled = dot.sin() * 43758.5453123;
    scaled - scaled.floor()
}

/// Clean-room `hash3` (GLSL shader helper).
///
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:49-51`:
/// `float hash3(vec2 p, float offset) {
///    return fract(sin(dot(p, vec2(12.9898 + offset, 78.233 - offset))) * 43758.5453123);
/// }`
/// — GLSL source in the `VERT` template string; the offset shifts the two
/// dot-product constants in opposite directions (`+offset` on the first,
/// `-offset` on the second); `dot(p, k)` expands to
/// `px * (12.9898 + offset) + py * (78.233 - offset)`; GLSL `fract(x)` =
/// `x - floor(x)` (explicit floor form); GLSL float32 rounding NOT modeled
/// (recorded divergence risk, `mix1` precedent); NaN/Infinity propagate;
/// no panic, no DOM, no FFI, no shader compilation. Queue note: canonical
/// name `hash3` covers 1 original position (Q0611).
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

/// Clean-room `#setUniform1f(name, value)`.
///
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:451-454` (doc `:445-450`:
/// "Helper function for setting a uniform in the WebGL context; @param
/// {string} name The property name; @param {*} value The property value"):
/// `#setUniform1f(name, value) { const loc =
/// this.#webglContext.getUniformLocation(this.#program, name);
/// this.#webglContext.uniform1f(loc, value); }` — two observed operations in
/// order: a location lookup for `name` against the class's program, then one
/// `uniform1f` dispatch with that location and `value` unchanged. No return
/// value, no guard, no null-check on `loc` observed.
///
/// `#webglContext`/`#program` are host state (a WebGL context created by the
/// class); `getUniformLocation`/`uniform1f` are WebGL API built-ins — neither
/// is a queue position. Both WebGL calls are injected: the lookup as `impl
/// FnOnce(&str) -> UniformLocation` (modeling `getUniformLocation(this.
/// #program, name)` — the program is captured by the injected closure) and
/// the dispatch as `impl FnOnce(UniformLocation, f64)`; closure-injection
/// precedent (`send_notify`). `value: f64` is an inference grounded in every
/// observed call site `:408-416` (all numeric: `this.#duration`,
/// `particleSize`, `window.innerWidth`/`innerHeight`, `textureWidth`/
/// `textureHeight`, `rect.left`/`rect.top`) although the doc types it `{*}`;
/// the WebGL `uniform1f` float32 conversion is NOT modeled (recorded
/// divergence risk, `mix1` precedent). No DOM, no FFI, no shader compilation,
/// no panic. Queue note: canonical name `setUniform1f` covers 1 original
/// position (Q0627); its canonical form is `set_uniform1f` (the digit `1`
/// produces no word boundary — verified against `canonical_name`).
pub fn set_uniform1f(
    name: &str,
    value: f64,
    get_uniform_location: impl FnOnce(&str) -> UniformLocation,
    uniform_1f: impl FnOnce(UniformLocation, f64),
) {
    let loc = get_uniform_location(name);
    uniform_1f(loc, value);
}
