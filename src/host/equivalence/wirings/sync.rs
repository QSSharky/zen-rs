// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SYNC family wirings — slice 1 of the ZenSpacesSync
//! family (the canonical/digest cluster of
//! ZenSpacesSyncModel.sys.mjs: syncableIconUrl Q2942 +
//! sortedClone Q2943 + canonicalJSON Q2944 + recordDigest
//! Q2945). ALL FOUR ports are PURE — the zero-leg form (the
//! result-only comparison; the empty legs vec rides the
//! compare).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sync::model::{
    applied_stamp_now, builtin_id_for_guid, canonical_json, current_stamp, record_digest,
    sidebar_ready, sorted_clone, sync_log, syncable_icon_url, Identity, ProjectionContext,
    SidebarData, TabData, ZenSpacesSyncModel,
};
use std::collections::{HashMap, HashSet};

/// The Q2942 syncableIconUrl wiring — the falsy guard (the JS
/// `!icon || typeof icon !== "string"` — the typeof check is
/// HOST-RESOLVED, the Rust domain is &str) + the
/// moz-remote-image: branch (the simple split on «url=» — the
/// percent-decoding is NOT ported, the documented
/// simplification) + LOCAL_ICON_PROTOCOLS (data:, chrome:,
/// about:, resource:) VERBATIM. Result: the string (the empty
/// string = rejected).
pub(in crate::host::equivalence) fn wire_sync_model_syncable_icon_url(spec: &TraceSpec) -> Verdict {
    let icon: String = serde_json::from_value(spec.call["icon"].clone())
        .expect("the syncable_icon_url trace carries the icon");
    let answer = syncable_icon_url(&icon);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2943 sortedClone wiring — the Array branch keeps the
/// ORDER (probe C6) + the truthy-object branch sorts the keys +
/// recurses + the leaf passthrough (the undefined domain is
/// HOST-RESOLVED — Null rides, probe C5; the null guard
/// excludes null from the object branch — probe C4). Result:
/// the Value (the order-insensitive compare — the key order
/// becomes observable via canonical_json).
pub(in crate::host::equivalence) fn wire_sync_model_sorted_clone(spec: &TraceSpec) -> Verdict {
    let value: serde_json::Value = serde_json::from_value(spec.call["value"].clone())
        .expect("the sorted_clone trace carries the value");
    let answer = sorted_clone(&value);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2944 canonicalJSON wiring — JSON.stringify(sortedClone
/// (value)) — the deterministic serialization with the
/// recursively sorted keys; the STRING form makes the key
/// order OBSERVABLE; the serde_json::to_string compact form
/// matches for the ASCII/integer domains. QUIRK (note C14(4)
/// of the sortedClone docs): the integer-like keys — the Rust
/// BTreeMap sorts the BYTES lexicographic while the JS engine
/// renormalizes them to the NUMERIC order — recorded, NOT
/// fixed (the trace pins the RUST value).
pub(in crate::host::equivalence) fn wire_sync_model_canonical_json(spec: &TraceSpec) -> Verdict {
    let value: serde_json::Value = serde_json::from_value(spec.call["value"].clone())
        .expect("the canonical_json trace carries the value");
    let answer = canonical_json(&value);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2945 recordDigest wiring — the SHA-256 of
/// canonicalJSON({kind, data}) -> base64 (the JS rides
/// nsICryptoHash; the Rust rides sha2 + base64 STANDARD — the
/// same algorithm); the payload keys sort (data < kind).
pub(in crate::host::equivalence) fn wire_sync_model_record_digest(spec: &TraceSpec) -> Verdict {
    let kind: String = serde_json::from_value(spec.call["kind"].clone())
        .expect("the record_digest trace carries the kind");
    let data: serde_json::Value = serde_json::from_value(spec.call["data"].clone())
        .expect("the record_digest trace carries the data");
    let answer = record_digest(&kind, &data);
    let actual = serde_json::to_value(answer).expect("the String serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2941 syncLog wiring — the lazy.syncDebug FFI gate
/// (HOST-RESOLVED — the trace carries the resolved bool) +
/// the VERBATIM «ZenSpacesSync: » template prefix (the
/// format! placeholder consumes only the message; the
/// braces/quotes are literal payload); the ...args
/// rest-passthrough rides HOST-SIDE inside the log seam.
/// VOID port — the null result convention; the legs carry
/// the seam payload (the formatted string).
pub(in crate::host::equivalence) fn wire_sync_model_sync_log(spec: &TraceSpec) -> Verdict {
    let sync_debug: bool = serde_json::from_value(spec.call["sync_debug"].clone())
        .expect("the sync_log trace carries the sync_debug flag");
    let message: String = serde_json::from_value(spec.call["message"].clone())
        .expect("the sync_log trace carries the message");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    sync_log(sync_debug, &message, |text| legs.borrow_mut().push(text));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2946 currentStamp wiring — the
/// lazy.ZenSessionStore.getSidebarData()?.lastCollected || 0
/// read (the store chain is HOST-RESOLVED — the seam carries
/// the resolved Option<u64>; None = the sidebar data or the
/// field absent; the || 0 FALSY guard is port-side). The
/// resolve leg witnesses the EXACTLY-ONCE resolver firing
/// (S6/S7). Result: the u64 stamp.
pub(in crate::host::equivalence) fn wire_sync_model_current_stamp(spec: &TraceSpec) -> Verdict {
    let resolved: Option<u64> = serde_json::from_value(spec.call["sidebar_last_collected"].clone())
        .expect("the current_stamp trace carries the sidebar_last_collected fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = current_stamp(|| {
        legs.borrow_mut().push("resolve".to_string());
        resolved
    });
    let actual = serde_json::json!(answer);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2947 appliedStampNow wiring — the projection-generation
/// read with the skew-window reset (const stamp =
/// this.#currentStamp(); if (stamp !== this.#appliedStampGen)
/// { clear(); gen = stamp; } return stamp;). The stamp seam
/// carries the resolved stamp (the resolve leg); the clear
/// seam witnesses the Map clear (the clear leg); the gen
/// scalar is the caller-owned &mut state — the written-state
/// convention rides the gen:<value> leg (AFTER the clear leg —
/// the :176-177 order). Result: the u64 stamp.
pub(in crate::host::equivalence) fn wire_sync_model_applied_stamp_now(spec: &TraceSpec) -> Verdict {
    let stamp_seed: u64 = serde_json::from_value(spec.call["stamp"].clone())
        .expect("the applied_stamp_now trace carries the stamp fact");
    let mut gen: u64 = serde_json::from_value(spec.call["applied_stamp_gen"].clone())
        .expect("the applied_stamp_now trace carries the applied_stamp_gen state");
    let gen_initial = gen;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = applied_stamp_now(
        || {
            legs.borrow_mut().push("resolve".to_string());
            stamp_seed
        },
        &mut gen,
        || legs.borrow_mut().push("clear".to_string()),
    );
    // the written-state witness — the gen write (:177) rides
    // the leg AFTER the clear leg (the :176-177 order).
    if gen != gen_initial {
        legs.borrow_mut().push(format!("gen:{gen}"));
    }
    let actual = serde_json::json!(answer);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2977 sidebarReady wiring — the
/// !!lazy.ZenSessionStore.getSidebarData()?.spaces?.length
/// truthiness (the store chain is HOST-RESOLVED — the seam
/// carries the resolved Option<usize>; the !! truthiness is
/// port-side). The resolve leg witnesses the EXACTLY-ONCE
/// resolver firing (R5/R6). Result: the bool.
pub(in crate::host::equivalence) fn wire_sync_model_sidebar_ready(spec: &TraceSpec) -> Verdict {
    let resolved: Option<usize> = serde_json::from_value(spec.call["spaces_length"].clone())
        .expect("the sidebar_ready trace carries the spaces_length fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = sidebar_ready(|| {
        legs.borrow_mut().push("resolve".to_string());
        resolved
    });
    let actual = serde_json::json!(answer);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2951 builtinIdForGuid wiring — the FREE port mirror
/// (the &self method delegates to it): the prefix gate + the
/// parse + the >0 and <=BUILTIN_CONTAINER_MAX range (the
/// constants VERBATIM); the typeof-string guard is
/// TYPE-SYSTEM-side (the &str domain). PURE — the zero-leg
/// form; the null result convention.
pub(in crate::host::equivalence) fn wire_sync_model_builtin_id_for_guid(
    spec: &TraceSpec,
) -> Verdict {
    let guid: String = serde_json::from_value(spec.call["guid"].clone())
        .expect("the builtin_id_for_guid trace carries the guid");
    let answer = builtin_id_for_guid(&guid);
    let actual = match answer {
        Some(id) => serde_json::json!(id),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2956 isTabRecordMaterial wiring — the material gate
/// over the tab_data fact (the camel-native cells; the port
/// getters merge the dual forms — the matching-forms
/// accommodation, RECORDED). The model instance is
/// constructed over a NON-EXISTENT path (the data default —
/// the predicate reads no state beyond the tab_data
/// argument). PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_model_is_tab_record_material(
    spec: &TraceSpec,
) -> Verdict {
    let tab_data: TabData = serde_json::from_value(spec.call["tab_data"].clone())
        .expect("the is_tab_record_material trace carries the tab_data");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b94-trace.json");
    let answer = model.is_tab_record_material(&tab_data);
    let actual = serde_json::json!(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2957 isSyncableTab wiring — the material gate + the
/// pinned/essential/sync-normal-tabs disjunction. The
/// lazy.syncNormalTabs ambient is HOST-RESOLVED — the
/// sync_normal_tabs fact rides the pub model field. The
/// model instance is constructed over a NON-EXISTENT path
/// (the data default). PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_model_is_syncable_tab(spec: &TraceSpec) -> Verdict {
    let tab_data: TabData = serde_json::from_value(spec.call["tab_data"].clone())
        .expect("the is_syncable_tab trace carries the tab_data");
    let sync_normal_tabs: bool = serde_json::from_value(spec.call["sync_normal_tabs"].clone())
        .expect("the is_syncable_tab trace carries the sync_normal_tabs flag");
    let mut model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b94-trace.json");
    model.sync_normal_tabs = sync_normal_tabs;
    let answer = model.is_syncable_tab(&tab_data);
    let actual = serde_json::json!(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2958 tabIdentity wiring — the pinned/essential freeze
/// plus the entries fallback plus the icon chain (the
/// syncableIconUrl rides inside the port). The TabIdentity
/// struct has no serde derive — the JSON rides the manual
/// field form. The model instance is constructed over a
/// NON-EXISTENT path (the data default). PURE — the zero-leg
/// form; the null result convention.
pub(in crate::host::equivalence) fn wire_sync_model_tab_identity(spec: &TraceSpec) -> Verdict {
    let tab_data: TabData = serde_json::from_value(spec.call["tab_data"].clone())
        .expect("the tab_identity trace carries the tab_data");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b94-trace.json");
    let answer = model.tab_identity(&tab_data);
    let actual = match answer {
        Some(identity) => serde_json::json!({
            "url": identity.url,
            "title": identity.title,
            "icon": identity.icon,
        }),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2973 digestAll wiring — the projection machine over
/// the MOCK sidebar (empty Default — the containers ride the
/// injected identities ONLY; the machine paths are no-ops on
/// the empty facts — verified in the bodies). The identity
/// injection rides the pub identities field (the mock
/// service — the cells push directly; the Uuid branch is
/// avoided). The digests are computed port-side
/// (record_digest). PURE — the zero-leg form; the result map
/// (the BTreeMap order).
pub(in crate::host::equivalence) fn wire_sync_model_digest_all(spec: &TraceSpec) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the digest_all trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b95-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let answer = model.digest_all();
    let actual = serde_json::to_value(answer).expect("the digest map serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2974 getAllRecordIds wiring — the same projections
/// fact, the keys-only view ({guid: true}). The injection
/// rides the pub identities field. PURE — the zero-leg form;
/// the result map.
pub(in crate::host::equivalence) fn wire_sync_model_get_all_record_ids(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the get_all_record_ids trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b95-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let answer = model.get_all_record_ids();
    let actual = serde_json::to_value(answer).expect("the id map serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2975 itemExists wiring — the same projections fact,
/// the membership view. The injection rides the pub
/// identities field. PURE — the zero-leg form; the result
/// bool.
pub(in crate::host::equivalence) fn wire_sync_model_item_exists(spec: &TraceSpec) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the item_exists trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b95-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the item_exists trace carries the id");
    let answer = model.item_exists(&id);
    let actual = serde_json::json!(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2976 projectRecord wiring — the same projections
/// fact, the record view (the get ?? null). The kind rides
/// as_str ('container' — the serde variant name differs; the
/// wire renders the canonical form, RECORDED). The injection
/// rides the pub identities field. PURE — the zero-leg form;
/// the null result convention.
pub(in crate::host::equivalence) fn wire_sync_model_project_record(spec: &TraceSpec) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the project_record trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b95-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the project_record trace carries the id");
    let answer = model.project_record(&id);
    let actual = match answer {
        Some(projection) => serde_json::json!({
            "kind": projection.kind.as_str(),
            "data": projection.data,
        }),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The leg value form for the GUID-cluster witnesses (the
/// number or the null literal — the «name:value» leg shape).
fn guid_leg(value: Option<u64>) -> String {
    match value {
        Some(number) => number.to_string(),
        None => "null".to_string(),
    }
}

/// The Q2950 guidForContextId wiring — the id 0 gate; the
/// identity find (the cells carry the identity-present facts
/// — the mock fallback never None); the builtin branch
/// id <= BUILTIN_CONTAINER_MAX (constants VERBATIM); the
/// Uuid branch (id > max + create) is NON-deterministic —
/// avoided by the cells (RECORDED). The model instance lives
/// on a NON-EXISTENT path (the data default). PURE in-cell —
/// the zero-leg form; the result string|null.
pub(in crate::host::equivalence) fn wire_sync_model_guid_for_context_id(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the guid_for_context_id trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b96-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let user_context_id: u64 = serde_json::from_value(spec.call["user_context_id"].clone())
        .expect("the guid_for_context_id trace carries the user_context_id");
    let create: bool = serde_json::from_value(spec.call["create"].clone())
        .expect("the guid_for_context_id trace carries the create flag");
    let answer = model.guid_for_context_id(user_context_id, create);
    let actual = match answer {
        Some(guid) => serde_json::json!(guid),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2952 contextIdForGuid wiring — the empty-guid gate;
/// the containers scan (the map is empty — no file); the
/// builtin branch via builtin_id_for_guid (the suffix parse
/// — 'builtin-1x' parses on neither side); the deletion
/// branch unreachable in the mock (the fallback). The model
/// instance lives on a NON-EXISTENT path. PURE in-cell — the
/// zero-leg form; the result id|null.
pub(in crate::host::equivalence) fn wire_sync_model_context_id_for_guid(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the context_id_for_guid trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b96-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let guid: String = serde_json::from_value(spec.call["guid"].clone())
        .expect("the context_id_for_guid trace carries the guid");
    let answer = model.context_id_for_guid(&guid);
    let actual = match answer {
        Some(id) => serde_json::json!(id),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2953 ensureBuiltinContainer wiring — the early
/// context_id_for_guid hit for the builtin ids 1-4 (the
/// identity present); the non-builtin and out-of-range guids
/// resolve null before any create. The CREATE path (the
/// identity-absent state) is unreachable on the port side
/// (the mock fallback — RECORDED). The model instance lives
/// on a NON-EXISTENT path. PURE in-cell — the zero-leg form;
/// the result id|null.
pub(in crate::host::equivalence) fn wire_sync_model_ensure_builtin_container(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the ensure_builtin_container trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b96-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let guid: String = serde_json::from_value(spec.call["guid"].clone())
        .expect("the ensure_builtin_container trace carries the guid");
    let answer = model.ensure_builtin_container(&guid);
    let actual = match answer {
        Some(id) => serde_json::json!(id),
        None => serde_json::Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2954 registerContainerGuid wiring — VOID port: the
/// containers mutation + the silent no-op save (the bad path
/// — RECORDED); the witness rides the post-read
/// context_id_for_guid leg (the «after:» form — the map
/// lookup beats the builtin branch; the empty-guid gate
/// dominates). The model instance lives on a NON-EXISTENT
/// path; the result null + legs.
pub(in crate::host::equivalence) fn wire_sync_model_register_container_guid(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the register_container_guid trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b96-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let guid: String = serde_json::from_value(spec.call["guid"].clone())
        .expect("the register_container_guid trace carries the guid");
    let user_context_id: u64 = serde_json::from_value(spec.call["user_context_id"].clone())
        .expect("the register_container_guid trace carries the user_context_id");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    model.register_container_guid(&guid, user_context_id);
    let after = model.context_id_for_guid(&guid);
    legs.borrow_mut().push(format!("after:{}", guid_leg(after)));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2955 forgetContainerGuid wiring — VOID port: the
/// synthesized map is always empty (no file); the containers
/// scan with the first-match break; the changed-gated silent
/// save. The witness rides the before/after legs (the context
/// id read after each step); the REMOVES cell carries the
/// sibling pre-state (the call key pre_register_id — the new
/// wire form, RECORDED). The model instance lives on a
/// NON-EXISTENT path; the result null + legs.
pub(in crate::host::equivalence) fn wire_sync_model_forget_container_guid(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the forget_container_guid trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b96-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let guid: String = serde_json::from_value(spec.call["guid"].clone())
        .expect("the forget_container_guid trace carries the guid");
    let pre_register_id: Option<u64> = serde_json::from_value(spec.call["pre_register_id"].clone())
        .expect("the forget_container_guid trace carries the pre_register_id");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    if let Some(pre_id) = pre_register_id {
        model.register_container_guid(&guid, pre_id);
    }
    let before = model.context_id_for_guid(&guid);
    legs.borrow_mut()
        .push(format!("before:{}", guid_leg(before)));
    model.forget_container_guid(&guid);
    let after = model.context_id_for_guid(&guid);
    legs.borrow_mut().push(format!("after:{}", guid_leg(after)));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2978 computeChangedIDs wiring — the EARLY RETURN on
/// the MOCK sidebar (spaces empty — the empty Default;
/// is_sidebar_ready false): the result map is ALWAYS empty
/// in the mock domain; the diff path (the Date.now() / 1000
/// float vs u64 quirk — RECORDED) is unreachable. PURE
/// in-cell — the zero-leg form; the empty object.
pub(in crate::host::equivalence) fn wire_sync_model_compute_changed_ids(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the compute_changed_ids trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b97-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let answer = model.compute_changed_ids();
    let actual = serde_json::to_value(answer).expect("the changes map serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2979 hasPendingChanges wiring — the EARLY RETURN
/// false on the MOCK sidebar (spaces empty — the empty
/// Default); the diff path is unreachable. PURE in-cell —
/// the zero-leg form; the result bool.
pub(in crate::host::equivalence) fn wire_sync_model_has_pending_changes(
    spec: &TraceSpec,
) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the has_pending_changes trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b97-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let answer = model.has_pending_changes();
    let actual = serde_json::json!(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// The Q2980 markUploaded divergence RECORD (INTEGRATION-97):
// the port DEADLOCKS — mark_uploaded holds the data lock
// (model.rs :500) across digest_all, which re-locks data via
// project_containers :619 get_data (the std Mutex is not
// reentrant — the same-thread second lock hangs on the
// futex); the JS original is single-threaded (no analogue —
// ZenSpacesSyncModel.sys.mjs :896-913). RECORDED, not fixed
// (the lib is frozen — the canon); the cells are EXCLUDED
// (the harness cannot hang); the wire is removed with this
// record (the divergence is documented in EQUIVALENCE.md,
// INTEGRATION.md §4 and the journal).

/// The Q2981 noteApplied wiring — VOID port: the falsy
/// cleartext -> the uploaded delete (the tombstone path;
/// the JS !cleartext falsy check vs the Rust is_none() —
/// the non-object falsy values diverge, the type-domain
/// edge EXCLUDED from the cells, RECORDED); the Some
/// cleartext -> record_digest(kind, data) (the missing
/// kind: unwrap_or('tab') on the Rust side vs undefined
/// into the digest on the JS side — the digest INPUTS
/// diverge, the mutation unobservable, RECORDED); the
/// zero-leg Null form.
pub(in crate::host::equivalence) fn wire_sync_model_note_applied(spec: &TraceSpec) -> Verdict {
    // The port reads NO contextual identities (model.rs :514-533:
    // id + cleartext only) — the injection the mark_uploaded
    // wire needed (the digest over the identities) does not
    // belong here; the trace carries exactly id + cleartext.
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b97-trace.json");
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the note_applied trace carries the id");
    let cleartext: Option<serde_json::Value> =
        serde_json::from_value(spec.call["cleartext"].clone())
            .expect("the note_applied trace carries the cleartext");
    model.note_applied(&id, cleartext);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2962 projection_context wiring — the ten-field
/// semantic window over the filtered collections (the JS
/// original exports the ctx INSIDE #projectionContext;
/// the window mirrors the probe: ids / names / sorted
/// pairs — the full serde dump is dual-key noise, the
/// JS canonical shape is camel-only; RECORDED). PURE —
/// the zero-leg form; the ctx window map.
pub(in crate::host::equivalence) fn wire_sync_model_projection_context(
    spec: &TraceSpec,
) -> Verdict {
    let sidebar: SidebarData = serde_json::from_value(spec.call["sidebar"].clone())
        .expect("the projection_context trace carries the sidebar");
    let sync_normal_tabs: bool = serde_json::from_value(spec.call["sync_normal_tabs"].clone())
        .expect("the projection_context trace carries the sync_normal_tabs flag");
    let mut model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b98-trace.json");
    model.sync_normal_tabs = sync_normal_tabs;
    let ctx = model.projection_context(&sidebar);
    let mut folder_by_id: Vec<(String, String)> = ctx
        .folder_by_id
        .iter()
        .map(|(id, folder)| (id.clone(), folder.name.clone()))
        .collect();
    folder_by_id.sort();
    let mut split_parents: Vec<(String, Option<String>)> = ctx
        .split_parents
        .iter()
        .map(|(id, parent)| (id.clone(), parent.clone()))
        .collect();
    split_parents.sort();
    let mut split_ws: Vec<(String, Option<String>)> = ctx
        .split_ws
        .iter()
        .map(|(id, ws)| (id.clone(), ws.clone()))
        .collect();
    split_ws.sort();
    // the three sets are HashSets — the window sorts them
    // (the probe sorts; the serde Value comparison is
    // order-free for objects but the arrays need it)
    let mut syncable_tab_ids: Vec<String> = ctx.syncable_tab_ids.iter().cloned().collect();
    syncable_tab_ids.sort();
    let mut split_ids: Vec<String> = ctx.split_ids.iter().cloned().collect();
    split_ids.sort();
    let mut folder_ids: Vec<String> = ctx.folder_ids.iter().cloned().collect();
    folder_ids.sort();
    let window = serde_json::json!({
        "all_tabs": ctx.all_tabs.iter().map(|tab| tab.get_zen_sync_id()).collect::<Vec<Option<String>>>(),
        "tabs": ctx.tabs.iter().map(|tab| tab.get_zen_sync_id()).collect::<Vec<Option<String>>>(),
        "folders": ctx.folders.iter().map(|folder| folder.id.clone()).collect::<Vec<String>>(),
        "folder_by_id": folder_by_id,
        "syncable_tab_ids": syncable_tab_ids,
        "splits": ctx.splits.iter().map(|split| split.group_id.clone()).collect::<Vec<String>>(),
        "split_ids": split_ids,
        "split_parents": split_parents,
        "split_ws": split_ws,
        "folder_ids": folder_ids,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, window),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2963 folder_of wiring — the minimal ten-field
/// ProjectionContext literal (the three collections
/// folder_of READS come from the call; the other seven
/// stay default-empty — RECORDED). PURE — the zero-leg
/// form; the Option answer (the JS closure is inside
/// #projectionContext — :536-544; RECORDED).
pub(in crate::host::equivalence) fn wire_sync_model_folder_of(spec: &TraceSpec) -> Verdict {
    let group_id: String = serde_json::from_value(spec.call["group_id"].clone())
        .expect("the folder_of trace carries the group_id");
    let folder_ids: Vec<String> = serde_json::from_value(spec.call["folder_ids"].clone())
        .expect("the folder_of trace carries the folder_ids");
    let split_ids: Vec<String> = serde_json::from_value(spec.call["split_ids"].clone())
        .expect("the folder_of trace carries the split_ids");
    let split_parents_pairs: Vec<(String, Option<String>)> =
        serde_json::from_value(spec.call["split_parents"].clone())
            .expect("the folder_of trace carries the split_parents");
    let mut split_parents = HashMap::new();
    for (id, parent) in split_parents_pairs {
        split_parents.insert(id, parent);
    }
    let split_ids_set: HashSet<String> = split_ids.iter().cloned().collect();
    let folder_ids_set: HashSet<String> = folder_ids.iter().cloned().collect();
    let ctx = ProjectionContext {
        all_tabs: Vec::new(),
        tabs: Vec::new(),
        folders: Vec::new(),
        folder_by_id: HashMap::new(),
        syncable_tab_ids: HashSet::new(),
        splits: Vec::new(),
        split_ids: split_ids_set,
        split_parents,
        split_ws: HashMap::new(),
        folder_ids: folder_ids_set,
    };
    let answer = ctx.folder_of(&group_id);
    let actual = serde_json::to_value(answer).expect("the folder_of Option serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2965 projections wiring — the projection map over
/// the EMPTY mock sidebar (Default: the five sidebar
/// projectors iterate empty collections — provable
/// no-ops; the contributing chain is the container
/// projection — the b95 digest_all precedent). The
/// identities injection rides the pub field. PURE — the
/// zero-leg form; the map (the kind normalization via
/// as_str — the project_record precedent).
pub(in crate::host::equivalence) fn wire_sync_model_projections(spec: &TraceSpec) -> Verdict {
    let identities: Vec<Identity> = serde_json::from_value(spec.call["identities"].clone())
        .expect("the projections trace carries the identities");
    let model = ZenSpacesSyncModel::new("/nonexistent/sync-model-b98-trace.json");
    {
        let mut identities_field = model
            .contextual_identity_service
            .identities
            .lock()
            .expect("the identities lock is not poisoned");
        for identity in identities {
            identities_field.push(identity);
        }
    }
    let map = model.projections();
    let mut normalized = serde_json::Map::new();
    for (guid, projection) in map {
        let entry = serde_json::json!({
            "kind": projection.kind.as_str(),
            "data": projection.data,
        });
        normalized.insert(guid, entry);
    }
    let actual = serde_json::Value::Object(normalized);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}
