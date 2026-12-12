// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Easing helper of `ZenDownloadAnimation.mjs` (queue Q0854 `easeInOutQuad`).
//!
//! Original observation: `easeInOutQuad` is an in-file function declared
//! inside `#createArcAnimationSequence` (`src/zen/downloads/ZenDownloadAnimation.mjs:292-294`):
//! `function easeInOutQuad(t) { return t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t; }`.
//! It captures nothing from the enclosing scope (`t` is its own parameter),
//! so it is modeled as a free function. Observed caller: `:299`
//! (`const eased = easeInOutQuad(progress);` with `progress = i / steps`) —
//! a separate queue position; the `steps`/`CONFIG` side is host state, not
//! fabricated here.
//!
//! Inference: the parameter is a progress ratio; the original applies no
//! range guard, and none is added (the model is total on `f64`). NaN takes
//! the second branch in both languages (`NaN < 0.5` is false) and propagates.

/// Quadratic ease-in-out easing (`easeInOutQuad`,
/// `ZenDownloadAnimation.mjs:292-294`).
///
/// `t < 0.5` → `2 * t * t`, else `-1 + (4 - 2 * t) * t` — the branch shape
/// and operator order mirror the ternary observation. The branches agree at
/// `t = 0.5` (both give `0.5`), so the boundary is continuous (observation,
/// pinned by tests).
#[must_use]
pub fn ease_in_out_quad(t: f64) -> f64 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

/// Opaque carrier for the observed arc-animation `Element` parameter.
///
/// Observation: `#cleanArcAnimation(element)`
/// (`src/zen/downloads/ZenDownloadAnimation.mjs:356`) is called at `:270`
/// and `:276` with `arcAnimationElement` — a DOM element built for the arc
/// animation. The `Element` shape is NOT observed at these positions and is
/// not fabricated — an opaque type marker only (no fabricated DOM; the
/// `PopupElement` B009 precedent, `popup_tracking.rs:28`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcAnimationElement;

/// Clean-room `#cleanArcAnimation(element)`.
///
/// Original `src/zen/downloads/ZenDownloadAnimation.mjs:356-358`:
/// `#cleanArcAnimation(element) { element.remove(); }` — exactly one
/// `Element.remove()` dispatch on the argument, no return statement, no
/// guard, no doc comment on the method. Observed call sites: `:270` (after
/// `gZenUIManager.motion.animate(arcAnimationElement, ...)` resolves — the
/// success path of the try block) and `:276` (the `catch` path of the same
/// block), both passing `arcAnimationElement` — cleanup runs on both
/// outcomes. The DOM element and its `remove()` side effect are host state
/// — not fabricated; the removal is injected as `impl FnOnce` receiving the
/// same element (closure-injection precedent:
/// `remove_popup_tracking_attribute` B009). Observed contract: one call =
/// exactly one `remove` dispatch, no return value. Queue note: canonical
/// name `cleanArcAnimation` covers 1 original position (Q0984). No DOM, no
/// FFI, no command execution, no panic.
pub fn clean_arc_animation(
    element: &ArcAnimationElement,
    remove: impl FnOnce(&ArcAnimationElement),
) {
    remove(element);
}
