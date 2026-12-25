// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACES-SWIPE family wirings — INTEGRATION-195
//! (the ONE DONE queue row over ZenSpacesSwipe.mjs:
//! applySwipeThreshold Q2794 :62-71 — spaces_swipe.rs :56,
//! the B361 port; the dedicated witness bin
//! zen_spaces_swipe_apply_swipe_threshold_tests, nine tests).
//! The file's other THIRTEEN rows stay NOT_STARTED (the port
//! phase owns them — outside the equivalence scope).
//!
//! The cell is the PURE port shape: the addingSpace comparison
//! (:63-64) rides the HOST seam as the bool, so the wire has
//! NO legs — the result carries the two constant-pair numbers
//! (the add-space leg 0.8 + 0.0, the base leg 0.25 + 0.5; the
//! literals VERBATIM, exact binary fractions). QUIRK recorded
//! NOT fixed: the else leg covers EVERY non-add action (today
//! only LIBRARY, tomorrow any new action).
//! Witness: the dedicated bin (9 tests — the bin IS the
//! contract table; the purity/behavioral probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::spaces::spaces_swipe::apply_swipe_threshold;
use serde_json::Value;

/// The file-local bool reader (the host-seam answer; the house
/// f_* pattern — a module-private DUPLICATE of the home name).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the spaces-swipe trace carries the bool field")
}

// ================================================================
// The threshold cell (Q2794)
// ================================================================

/// The Q2794 apply_swipe_threshold wiring — the two-pair
/// constant selection (:62-71): the bool rides in, the carrier
/// pair rides out; NO seam legs (the pure port).
pub(in crate::host::equivalence) fn wire_spaces_swipe_apply_threshold(spec: &TraceSpec) -> Verdict {
    let action_is_add_space = f_bool(&spec.call, "action_is_add_space");
    let out = apply_swipe_threshold(action_is_add_space);
    let result = serde_json::json!({
        "threshold": out.threshold,
        "velocity_contribution": out.velocity_contribution,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
