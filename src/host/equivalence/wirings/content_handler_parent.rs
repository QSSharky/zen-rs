// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The CONTENT-HANDLER PARENT family wirings — INTEGRATION-198
//! (the ONE wired queue row over ZenContentHandlerParent.sys.mjs:
//! linkData Q0708 :59-61 — content_handler.rs :26; the dedicated
//! witness bin zen_common_link_data_tests, five tests). The
//! sibling family is content_handler_child (ZenContentHandlerChild
//! .sys.mjs — INTEGRATION-174); the PARENT actor side stays its
//! own module.
//!
//! The cell is the PURE port shape: the opaque u64 handle pair
//! (url + triggering_principal — the unit reads NO members, the
//! shapes stay host-side, the DownloadStringArgs precedent) rides
//! in and the identical pair rides back out — the destructuring
//! repack is the identity; the wire has NO legs. OBSERVATION
//! recorded NOT fixed (port era, src/zen/ is outside the
//! integration edits): the JS destructuring tolerates a missing
//! field (undefined rides through); the port domain requires BOTH
//! handles.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{link_data, ContentHandlerLink};
use serde_json::Value;

/// The file-local u64 reader (the house f_* pattern — a
/// module-private DUPLICATE of the home name).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .expect("the content-handler-parent trace carries the u64 field")
}

// ================================================================
// The link-data cell (Q0708)
// ================================================================

/// The Q0708 link_data wiring — the parent actor repacks the
/// opaque handle pair (:59-61): the output fields EQUAL the input
/// fields; NO seam legs (the pure port).
pub(in crate::host::equivalence) fn wire_content_handler_parent_link_data(
    spec: &TraceSpec,
) -> Verdict {
    let input = ContentHandlerLink {
        url: f_u64(&spec.call, "url"),
        triggering_principal: f_u64(&spec.call, "triggering_principal"),
    };
    let output = link_data(input);
    let result = serde_json::json!({
        "url": output.url,
        "triggering_principal": output.triggering_principal,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
