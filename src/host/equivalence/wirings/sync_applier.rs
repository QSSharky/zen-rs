// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SYNC-APPLIER family wirings — slice 9 of the
//! ZenSpacesSync applier cluster (ZenSpacesSyncApplier.sys.mjs
//! :46-65 / :71-197 / :878-894 / :905-961 — the batch
//! applier; the Rust ports live in applier.rs). The 4
//! wire-ports: resolveContainerId (the falsy guard + the
//! ensureBuiltinContainer seam + the VERBATIM throw
//! message — the Result form), applyBatch (the clean-room
//! CORE — the categorization guards; the failed list is
//! ALWAYS empty, the DOM/SessionStore side effects ride
//! host-side — the divergence RECORDED; the FIRST async
//! wiring rides a fresh tokio runtime — the slice decision),
//! applyRelativeOrder (the three host-extracted boolean
//! arrays + the pair algebra — the DOM move host-side) and
//! applyOrdering (the assemble 5-tuple — the folder
//! empty-tab start and the propagate side effect
//! host-side).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sync::applier::{
    apply_ordering_assemble, apply_relative_order_moves, Cleartext, Record, ZenSpacesSyncApplier,
};
use std::collections::HashMap;

/// The Q2917 resolveContainerId wiring — the falsy guard
/// (None and the empty string ride 0), the injected
/// guid-to-context-id seam and the VERBATIM throw message
/// (the JS throw maps to the error string). The Result
/// form: {ok} / {error}.
pub(in crate::host::equivalence) fn wire_sync_applier_resolve_container_id(
    spec: &TraceSpec,
) -> Verdict {
    let container_guid: Option<String> =
        serde_json::from_value(spec.call["container_guid"].clone())
            .expect("the resolve trace carries the container_guid");
    let mappings: HashMap<String, u64> = serde_json::from_value(spec.call["mappings"].clone())
        .expect("the resolve trace carries the mappings");
    let answer = ZenSpacesSyncApplier::resolve_container_id(container_guid.as_deref(), |guid| {
        mappings.get(guid).copied()
    });
    let actual = match answer {
        Ok(id) => serde_json::json!({ "ok": id }),
        Err(message) => serde_json::json!({ "error": message }),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2918 applyBatch wiring — the clean-room CORE: the
/// categorization guards run, the failed list is ALWAYS
/// empty (the DOM/SessionStore side effects ride
/// host-side — the divergence RECORDED). ASYNC — the wire
/// rides a fresh tokio runtime (the FIRST async wiring in
/// the harness — the slice decision). The Record fill
/// carries the FULL serde shape (id + deleted + cleartext —
/// the wire-local Deserialize helper).
pub(in crate::host::equivalence) fn wire_sync_applier_apply_batch(spec: &TraceSpec) -> Verdict {
    #[derive(serde::Deserialize)]
    struct WireCleartext {
        kind: String,
        data: serde_json::Value,
    }
    #[derive(serde::Deserialize)]
    struct WireRecord {
        id: String,
        deleted: bool,
        cleartext: Option<WireCleartext>,
    }
    let raw: Vec<WireRecord> = serde_json::from_value(spec.call["records"].clone())
        .expect("the apply_batch trace carries the records");
    let sync_normal_tabs: bool = serde_json::from_value(spec.call["sync_normal_tabs"].clone())
        .expect("the apply_batch trace carries the sync_normal_tabs flag");
    let records: Vec<Record> = raw
        .into_iter()
        .map(|r| Record {
            id: r.id,
            deleted: r.deleted,
            cleartext: r.cleartext.map(|c| Cleartext {
                kind: c.kind,
                data: c.data,
            }),
        })
        .collect();
    let applier = ZenSpacesSyncApplier { sync_normal_tabs };
    let runtime = tokio::runtime::Runtime::new().expect("the tokio runtime builds");
    let failed = runtime.block_on(applier.apply_batch(records));
    let actual = serde_json::to_value(failed).expect("the failed list serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2939 applyRelativeOrder wiring — the three
/// host-extracted boolean arrays (elements_present /
/// same_parent / preceding) + the pair algebra; the DOM
/// move (zenHandleTabMove) rides host-side. The pairs ride
/// as the JSON array of the (prev, cur) index pairs.
pub(in crate::host::equivalence) fn wire_sync_applier_apply_relative_order(
    spec: &TraceSpec,
) -> Verdict {
    let elements_present: Vec<bool> = serde_json::from_value(spec.call["elements_present"].clone())
        .expect("the relative_order trace carries the elements_present array");
    let same_parent: Vec<bool> = serde_json::from_value(spec.call["same_parent"].clone())
        .expect("the relative_order trace carries the same_parent array");
    let preceding: Vec<bool> = serde_json::from_value(spec.call["preceding"].clone())
        .expect("the relative_order trace carries the preceding array");
    let moves = apply_relative_order_moves(&elements_present, &same_parent, &preceding);
    let actual = serde_json::to_value(moves).expect("the move pairs serialize");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2940 applyOrdering wiring — the assemble
/// decomposition (the ordered_lists with the null start
/// anchor / the ordered_spaces / the essentials / the
/// changed flag / the propagate gate); the folder empty-tab
/// start and the propagate side effect ride host-side. The
/// essentials ride the BTreeMap key order (alphabetical).
pub(in crate::host::equivalence) fn wire_sync_applier_apply_ordering(spec: &TraceSpec) -> Verdict {
    let space_children: Vec<(String, serde_json::Value)> =
        serde_json::from_value(spec.call["space_children"].clone())
            .expect("the ordering trace carries the space_children list");
    let folder_children: Vec<(String, serde_json::Value)> =
        serde_json::from_value(spec.call["folder_children"].clone())
            .expect("the ordering trace carries the folder_children list");
    let layout_data: Option<serde_json::Value> =
        serde_json::from_value(spec.call["layout_data"].clone())
            .expect("the ordering trace carries the layout_data");
    let current_spaces: Vec<String> = serde_json::from_value(spec.call["current_spaces"].clone())
        .expect("the ordering trace carries the current_spaces");
    let (ordered_lists, ordered_spaces, essentials, changed, propagate) = apply_ordering_assemble(
        &space_children,
        &folder_children,
        layout_data.as_ref(),
        &current_spaces,
    );
    let actual = serde_json::json!({
        "ordered_lists": ordered_lists,
        "ordered_spaces": ordered_spaces,
        "essentials": essentials,
        "changed": changed,
        "propagate": propagate,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}
