// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `_targetForDrop` (queue Q1394, original
//! `src/zen/library/ZenLibraryDragAndDrop.mjs:19-21`, size 19).
//!
//! Original observation: the legacy scaffold `ZenLibraryDragAndDrop`
//! in `drag_and_drop.rs` carries a MOCKED `target_for_drop` method
//! (the queue row stays NOT_STARTED — the «stub-body» R3 annotation;
//! the mock is LEFT UNTOUCHED — the `urlbar_close.rs` mock-precedent).
//! This free function is the real port, in its OWN module: the
//! scaffold's `section` member is host state (`Box<dyn
//! ZenLibrarySection>` — the `realElementFor` hop travels as the
//! injected seam). Probe b166_probe.js T1–T7, P-T.

/// Clean-room port: drop-target resolution (`_targetForDrop`,
/// `ZenLibraryDragAndDrop.mjs:19-21`, Q1394). The NULLISH
/// coalescing `this.#section.realElementFor(element) ?? element`:
/// the seam's answer WINS when present (`Some(x)` → x, probe T1);
/// the ABSENT answer (null/undefined → `None`) falls back to the
/// ELEMENT itself (probe T2). The `??` vs `||` PIN: ONLY the
/// nullish answers fall back — the falsy-but-present answer
/// (`Some(0)`) passes THROUGH (probe T6). The element forwards
/// VERBATIM to the seam (probe T3) and the seam is called EXACTLY
/// ONCE — the fallback path never retries (probe T4). Probe
/// b166_probe.js T1–T7, P-T.
#[must_use]
pub fn target_for_drop(element: u64, real_element_for: impl FnOnce(u64) -> Option<u64>) -> u64 {
    // JS: return this.#section.realElementFor(element) ?? element;
    real_element_for(element).unwrap_or(element)
}
