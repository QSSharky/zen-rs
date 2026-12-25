// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ESSENTIALS-PROMO family wirings — INTEGRATION-193
//! (the FOUR DONE queue rows over ZenEssentialsPromo.mjs:
//! updatePinnedHeight Q2982 :9-11 + connectedCallback Q2983
//! :22-30 + remove Q2984 :32-39 + createZenEssentialsPromo
//! Q2985 :50-68 — essentials_promo.rs :22/:51/:96/:157, the
//! B166/B167 ports; the FOUR dedicated witness bins
//! zen_tabs_{update_pinned_height,connected_callback,remove,
//! create_zen_essentials_promo}_tests).
//!
//! The UPDATE cell: the ZERO-ARG pure delegation — the seam
//! receives NOTHING, the call-count rides the result (U1/U2).
//! The CALLBACK cell: the DOUBLE guard (the delay answer OR the
//! private field — the || left operand ALWAYS evaluates, the
//! guard path leaves the field UNCHANGED); the full path rides
//! the VERBATIM class literal "zen-drop-target". The REMOVE
//! cell: the parent TRUTHY guard (the delete receives the
//! SECTION handle, never the element); the unconditional tail
//! (super.remove + the FAMILY COMPOSE of the Q2982 delegation —
//! exactly one update per removal). The CREATE cell: the
//! default-container read fires ONLY on the absent path; the
//! SHORT-CIRCUIT shown guard (the absent section never reads
//! the promo); the children guard returns the JS FALSE value
//! (the MIXED return — QUIRK recorded NOT fixed: the JSDoc
//! says «exists» while the CODE says «shown»); the created tail
//! carries the VERBATIM TAG_NAME "zen-essentials-promo" and the
//! void offsetHeight FORCED-REFLOW read (the value DISCARDED);
//! the update fires ZERO times on every guard path (E10).
//! Witness: the FOUR family bins (36 tests — the bins ARE the
//! contract table; the purity/matrix/security probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::tabs::essentials_promo::{
    connected_callback, create_zen_essentials_promo, remove, update_pinned_height,
    PromoCreateOutcome,
};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local u64 reader (the handles; the house f_* pattern
/// — a module-private DUPLICATE of the home name).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .expect("the essentials-promo trace carries the u64 field")
}

/// The file-local bool reader (the guard answers; the house f_*
/// pattern — a module-private DUPLICATE of the home name).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the essentials-promo trace carries the bool field")
}

/// The file-local optional-u64 reader (null OR absent -> None —
/// the parent / container / section / promo slots; the house
/// f_* pattern — a module-private DUPLICATE of the home name).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .expect("the essentials-promo trace carries the u64 field"),
        ),
    }
}

// ================================================================
// The update cell (Q2982)
// ================================================================

/// The Q2982 update_pinned_height wiring — the ZERO-ARG pure
/// delegation (:9-11): the seam leg rides, the call-count rides
/// the result (the port has no data surface).
pub(in crate::host::equivalence) fn wire_essentials_promo_update_pinned_height(
    spec: &TraceSpec,
) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    update_pinned_height(|| {
        legs.borrow_mut()
            .push("ws:update-tabs-containers".to_string());
    });
    let observed = legs.borrow().clone();
    let fired = observed.len() as u64;
    let result = serde_json::json!({
        "fired": fired,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The callback cell (Q2983)
// ================================================================

/// The Q2983 connected_callback wiring — the DOUBLE guard
/// (:22-30): the guard path leaves the field UNCHANGED (the
/// result IS the input); the full path rides the four-leg order
/// with the VERBATIM class literal.
pub(in crate::host::equivalence) fn wire_essentials_promo_connected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let element = f_u64(&spec.call, "element");
    let has_connected = f_bool(&spec.call, "has_connected");
    let delay_answer = f_bool(&spec.call, "delay_answer");
    let fragment = f_u64(&spec.call, "fragment");
    let legs = RefCell::new(Vec::<String>::new());
    let out = connected_callback(
        element,
        has_connected,
        |el| {
            legs.borrow_mut()
                .push(format!("el:delay-connected-callback:{el}"));
            delay_answer
        },
        |el| {
            legs.borrow_mut().push(format!("el:fragment-read:{el}"));
            fragment
        },
        |el, frag| {
            legs.borrow_mut()
                .push(format!("el:append-child:{el}:{frag}"));
        },
        |_el, cls| {
            legs.borrow_mut().push(format!("el:class-list-add:{cls}"));
        },
    );
    let observed = legs.borrow().clone();
    let result = serde_json::json!({
        "has_connected": out,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The remove cell (Q2984)
// ================================================================

/// The Q2984 remove wiring — the parent TRUTHY guard (:32-39):
/// the delete receives the SECTION handle; the unconditional
/// tail fires the FAMILY COMPOSE exactly once per removal.
pub(in crate::host::equivalence) fn wire_essentials_promo_remove(spec: &TraceSpec) -> Verdict {
    let element = f_u64(&spec.call, "element");
    let parent = f_opt_u64(&spec.call, "parent");
    let legs = RefCell::new(Vec::<String>::new());
    remove(
        element,
        |el| {
            legs.borrow_mut().push(format!("el:parent-element:{el}"));
            parent
        },
        |sec| {
            legs.borrow_mut()
                .push(format!("sec:delete-essentials-promo:{sec}"));
        },
        |el| {
            legs.borrow_mut().push(format!("el:super-remove:{el}"));
        },
        || {
            legs.borrow_mut()
                .push("ws:update-tabs-containers".to_string());
        },
    );
    let observed = legs.borrow().clone();
    let fired = observed
        .iter()
        .filter(|t| *t == "ws:update-tabs-containers")
        .count() as u64;
    let result = serde_json::json!({
        "fired": fired,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The create cell (Q2985)
// ================================================================

/// The Q2985 create_zen_essentials_promo wiring — the factory
/// (:50-68): the default-container read fires ONLY on the
/// absent path; the guard paths ride their short legs (the
/// update fires ZERO times on them); the created tail carries
/// the VERBATIM TAG_NAME and the forced-reflow read. The
/// element answer (88) and the reflow answer (100) are wire
/// fixtures mirroring the bin (the answers are host-side).
pub(in crate::host::equivalence) fn wire_essentials_promo_create(spec: &TraceSpec) -> Verdict {
    let container = f_opt_u64(&spec.call, "container");
    let current = f_u64(&spec.call, "current");
    let section = f_opt_u64(&spec.call, "section");
    let promo = f_opt_u64(&spec.call, "promo");
    let children = f_u64(&spec.call, "children");
    let legs = RefCell::new(Vec::<String>::new());
    let outcome = create_zen_essentials_promo(
        container,
        || {
            legs.borrow_mut()
                .push("ws:get-current-space-container-id".to_string());
            current
        },
        |c| {
            legs.borrow_mut()
                .push(format!("ws:get-essentials-section:{c}"));
            section
        },
        |s| {
            legs.borrow_mut()
                .push(format!("sec:read-essentials-promo:{s}"));
            promo
        },
        |s| {
            legs.borrow_mut()
                .push(format!("sec:read-children-length:{s}"));
            children
        },
        |tag| {
            legs.borrow_mut()
                .push(format!("doc:create-xule-element:{tag}"));
            88
        },
        |s, e| {
            legs.borrow_mut().push(format!("sec:append-child:{s}:{e}"));
        },
        |s, e| {
            legs.borrow_mut()
                .push(format!("sec:set-essentials-promo:{s}:{e}"));
        },
        |s| {
            legs.borrow_mut()
                .push(format!("sec:offset-height-read:{s}"));
            100
        },
        || {
            legs.borrow_mut()
                .push("ws:update-tabs-containers".to_string());
        },
    );
    let observed = legs.borrow().clone();
    let outcome_json = match outcome {
        PromoCreateOutcome::Shown => serde_json::json!("shown"),
        PromoCreateOutcome::False => serde_json::json!(false),
        PromoCreateOutcome::Created => serde_json::json!("created"),
    };
    let result = serde_json::json!({
        "outcome": outcome_json,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
