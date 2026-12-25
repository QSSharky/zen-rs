// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The PROGRESS-BAR family wirings — INTEGRATION-194
//! (the TWO DONE queue rows over ZenProgressBar.sys.mjs:
//! onStateChange Q0931 :20-22 + onLocationChange Q0932 :24-26 —
//! progress_bar.rs :39/:45, the B005-B027 archive units; the TWO
//! dedicated witness bins zen_common_on_state_change_tests +
//! zen_common_on_location_change_tests, six tests each).
//!
//! Both cells are the PURE DELEGATION shape: the unit body is the
//! single call `this.#checkBrowserProgress(...)` — the carrier
//! (the opaque web-progress object, model-level identity tag)
//! rides to the seam VERBATIM, the call fires EXACTLY once per
//! invocation, and the unit returns nothing (the un-awaited
//! fire-and-forget shape — the checker's async completion is
//! host-side, recorded). The witness pair pins the receiver
//! selection per-argument; the extreme tags pin the untouched
//! passthrough over the u64 domain edges. Observation recorded
//! NOT fixed: the port's module header cites stale queue numbers
//! (Q0785/Q0786/Q0789 — those rows now belong to ZenUIManager.mjs);
//! the function-level docs and the queue carry Q0931/Q0932
//! (src/zen/ is outside the integration edits).
//! Witness: the TWO family bins (12 tests — the bins ARE the
//! contract table; the purity/matrix/security probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{on_location_change, on_state_change, WebProgress};
use serde_json::Value;
use std::cell::{Cell, RefCell};

/// The file-local u64 reader (the identity tag; the house f_*
/// pattern — a module-private DUPLICATE of the home name).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .expect("the progress-bar trace carries the u64 field")
}

// ================================================================
// The state-change cell (Q0931)
// ================================================================

/// The Q0931 on_state_change wiring — the pure delegation
/// (:20-22): the carrier rides to the checker leg VERBATIM; the
/// call-count and the received tag ride the result.
pub(in crate::host::equivalence) fn wire_progress_bar_on_state_change(spec: &TraceSpec) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let carrier = WebProgress { identity };
    let legs = RefCell::new(Vec::<String>::new());
    let seen = Cell::new(None);
    on_state_change(carrier, |received| {
        seen.set(Some(received.identity));
        legs.borrow_mut()
            .push(format!("pb:check-browser-progress:{}", received.identity));
    });
    let observed = legs.borrow().clone();
    let fired = observed.len() as u64;
    let result = serde_json::json!({
        "fired": fired,
        "received": seen.get(),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The location-change cell (Q0932)
// ================================================================

/// The Q0932 on_location_change wiring — the body mirrors the
/// state cell ONE-for-ONE (:24-26); the parameter-name quirk
/// (aWebProgress vs webProgress) never reaches runtime — both
/// units are pure passthrough.
pub(in crate::host::equivalence) fn wire_progress_bar_on_location_change(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let carrier = WebProgress { identity };
    let legs = RefCell::new(Vec::<String>::new());
    let seen = Cell::new(None);
    on_location_change(carrier, |received| {
        seen.set(Some(received.identity));
        legs.borrow_mut()
            .push(format!("pb:check-browser-progress:{}", received.identity));
    });
    let observed = legs.borrow().clone();
    let fired = observed.len() as u64;
    let result = serde_json::json!({
        "fired": fired,
        "received": seen.get(),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
