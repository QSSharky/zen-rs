// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WINDOW-DRAG PARENT family wirings — INTEGRATION-197
//! (the ONE wired queue row over ZenWindowDragParent.sys.mjs:
//! isSnapped Q3213 :48-53 — parent.rs :36, the early
//! actor-era port; the witness is the port-INTERNAL
//! actor_tests pair — the integration batches create NO new
//! bins: the dedicated bins are port-era artifacts, B3xx
//! lineage).
//!
//! The cell is the PURE port shape: the windowState comparison
//! and the tiled attribute ride the HOST seam as fields (the
//! wire reads win_state + is_tiled, the port answers the
//! bool), so the wire has NO legs — the result carries the
//! snapped bool. OBSERVATION recorded NOT fixed (port era,
//! src/zen/ is outside the integration edits): the port's
//! receive_message comment labels win_state 1 as
//! STATE_FULLSCREEN while the internal is_snapped tests label
//! the same constant as the maximized leg — the labels
//! disagree, the runtime behaviour is the port's own (the
//! negative leg rides the trace only; the internal tests
//! carry the TWO positive legs).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::window_drag::actors::parent::ZenWindowDragParent;
use serde_json::Value;

/// The file-local bool reader (the house f_* pattern — a
/// module-private DUPLICATE of the home name).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the window-drag-parent trace carries the bool field")
}

/// The file-local i32 reader (serde deserialization with the
/// expect style — the folders / library precedent; NO cast;
/// the NAME is a module-private DUPLICATE of the home name —
/// welcome.rs lineage; the body follows the expect discipline).
fn f_i32(call: &Value, key: &str) -> i32 {
    serde_json::from_value(call[key].clone())
        .expect("the window-drag-parent trace carries the i32 field")
}

// ================================================================
// The is-snapped cell (Q3213)
// ================================================================

/// The Q3213 is_snapped wiring — the parent actor answers the
/// snapped bool (:48-53): win_state == 1 OR is_tiled; NO seam
/// legs (the pure port). The constructor field (the drag-region
/// height percentage) rides the internal tests' value —
/// is_snapped never reads it.
pub(in crate::host::equivalence) fn wire_window_drag_parent_is_snapped(
    spec: &TraceSpec,
) -> Verdict {
    let win_state = f_i32(&spec.call, "win_state");
    let is_tiled = f_bool(&spec.call, "is_tiled");
    let parent = ZenWindowDragParent::new(10.0);
    let snapped = parent.is_snapped(win_state, is_tiled);
    let result = serde_json::json!({
        "snapped": snapped,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
