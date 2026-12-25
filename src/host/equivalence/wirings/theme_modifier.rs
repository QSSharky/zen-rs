// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The THEME MODIFIER family wirings — INTEGRATION-199
//! (the ONE wired queue row over zenThemeModifier.js:
//! elementSeparation Q0953 :200-202 — theme_modifier.rs :41;
//! the dedicated witness bin zen_common_element_separation_tests,
//! six tests). The family name strips the Zen prefix (the
//! spaces_swipe / window_drag_parent lineage): zenThemeModifier
//! -> theme_modifier.
//!
//! The cell is the PURE port shape: the injected value rides in
//! (the lazy pref side is host state — the numeric value is
//! injected, never read or fabricated) and the capped value
//! rides out (Math.min(injected, 12) — the cap constant 12 is
//! the observed value, :34); the wire has NO legs. The NaN leg
//! stays WITNESS-ONLY: JSON cannot carry the non-finite result
//! (the json_f64 / format_time precedent) — the bin pins the
//! JS-fidelity branch (Math.min(NaN, 12) = NaN; Rust f64::min
//! would return the OTHER operand; the port models the JS side
//! with an explicit is_nan branch). OBSERVATION recorded NOT
//! fixed (port era, src/zen/ is outside the integration edits):
//! the port module header cites the stale queue number Q0805 —
//! that row now belongs to ZenUIManager.mjs (onPopupHidden);
//! the queue carries Q0953 (the b195 stale-citation precedent).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::element_separation;
use serde_json::Value;

/// The file-local f64 reader (the house f_* pattern — a
/// module-private DUPLICATE of the home name).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .expect("the theme-modifier trace carries the f64 field")
}

// ================================================================
// The element-separation cell (Q0953)
// ================================================================

/// The Q0953 element_separation wiring — the capped getter
/// (:200-202): the injected value in, the capped value out
/// (the bare f64 result — the json_f64 integer-lexical
/// discipline; the srgb_to_linear shape); NO seam legs (the
/// pure port).
pub(in crate::host::equivalence) fn wire_theme_modifier_element_separation(
    spec: &TraceSpec,
) -> Verdict {
    let value = f_f64(&spec.call, "value");
    let output = element_separation(value);
    let result = json_f64(output);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
