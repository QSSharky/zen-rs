// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZEN-BOOSTS-PARENT family wirings — INTEGRATION-116 (the
//! ZenBoosts cluster slice 5 — THE FINAL slice: the three DONE Rust
//! ports of `zen::boosts::parent_ops`, the chrome-side twin of the
//! child family; 12 trace cells).
//!
//! The leg conventions (the b102-b116 house style — colon-joined,
//! flattened; EVERY seam call rides a leg): the OBSERVER teardown
//! legs remove_observer:{handle}:{topic} — the TWO-argument FFI
//! shape (the boosts_editor uninit Q0453 precedent — the self-handle
//! rides ALL legs); the sibling dispatch seam set_zap_bar_visible
//! :{bool} — the B255 BARE convention (the dispatch ARG rides:
//! the teardown dispatch is STRICTLY false — the literal is
//! port-owned); the show-path legs remove_zap_bar:{bar} /
//! create_element:{tag} / assign_browser:{bar}:{browser} /
//! assign_actor:{bar}:{actor} / insert_adjacent_element:{browser}
//! :afterend:{bar} — the create tag rides (the selector_ops
//! create_element precedent); the GENERATED bar handle rides the
//! facts (generated_bar) and the downstream legs (the glance
//! generated-uuid precedent — the wire closure returns it); the
//! observe mappings ride send_async_message:{name} — the
//! SINGLE-argument actor seam (the full message name rides; the
//! subject is DEAD — it rides the facts but NEVER a leg, the B226
//! signature-fidelity precedent).
//!
//! The U1e REPEATABILITY quirk of did_destroy (a second call fires
//! another four legs — no once-guard) rides the DOCS as a recorded
//! quirk: the single-call wire format carries no repeat (the b304
//! port-phase probe U1e pinned it at the unit level; the json_f64 /
//! B241 docs-only precedents).
//!
//! The leading-# convention (B171): #setZapBarVisible ->
//! set_zap_bar_visible (the port dropped the private-method prefix;
//! the #zapBar field writes are HOST-side — the legs expose the
//! path exactly, the B251/B287 recorded convention).
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED: Q0691 /
//! Q0693 forEach (canonical-name-collision) + Q0696 receiveMessage
//! (the parent-side seam carrier — the child send legs ride it
//! HOST-side).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::parent_ops::{did_destroy, observe, set_zap_bar_visible};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON)
// ================================================================

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The Option<u64> read (null OR absent → None — the zap_bar /
/// browser #zapBar-field mirrors; the host supplies the facts).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

// ================================================================
// the wire functions (the 3 ports — the trace-family order)
// ================================================================

/// The Q0692 didDestroy wiring — the actor teardown (the OBSERVERS
/// removal loop — the self-handle rides EVERY leg in DECLARATION
/// order; the strictly-false sibling dispatch; REPEATABLE — the
/// single-call format witnesses ONE call, the repeat quirk rides
/// the docs).
pub(in crate::host::equivalence) fn wire_parent_ops_did_destroy(spec: &TraceSpec) -> Verdict {
    let observe_handle = f_u64(&spec.call, "observe_handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    did_destroy(
        observe_handle,
        {
            let l = legs.clone();
            move |handle: u64, topic: &str| {
                l.borrow_mut()
                    .push(format!("remove_observer:{}:{}", handle, topic));
            }
        },
        {
            let l = legs.clone();
            move |visible: bool| {
                l.borrow_mut()
                    .push(format!("set_zap_bar_visible:{}", visible));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0694 setZapBarVisible wiring — the zap-bar show/remove
/// state machine (the HIDE path removes ONLY WHEN a bar is present;
/// the SHOW guard — a bar present is a NO-OP; the !browser ||
/// parent short-circuit; the full show — FOUR legs, the generated
/// bar handle riding the facts).
pub(in crate::host::equivalence) fn wire_parent_ops_set_zap_bar_visible(
    spec: &TraceSpec,
) -> Verdict {
    let visible = f_bool(&spec.call, "visible");
    let zap_bar = f_opt_u64(&spec.call, "zap_bar");
    let browser = f_opt_u64(&spec.call, "browser");
    let parent_present = f_bool(&spec.call, "parent_present");
    let actor_handle = f_u64(&spec.call, "actor_handle");
    let generated_bar = f_u64(&spec.call, "generated_bar");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_zap_bar_visible(
        visible,
        zap_bar,
        browser,
        parent_present,
        actor_handle,
        {
            let l = legs.clone();
            move |bar: u64| {
                l.borrow_mut().push(format!("remove_zap_bar:{}", bar));
            }
        },
        {
            let l = legs.clone();
            move |tag: &str| -> u64 {
                l.borrow_mut().push(format!("create_element:{}", tag));
                generated_bar
            }
        },
        {
            let l = legs.clone();
            move |bar: u64, br: u64| {
                l.borrow_mut()
                    .push(format!("assign_browser:{}:{}", bar, br));
            }
        },
        {
            let l = legs.clone();
            move |bar: u64, actor: u64| {
                l.borrow_mut()
                    .push(format!("assign_actor:{}:{}", bar, actor));
            }
        },
        {
            let l = legs.clone();
            move |br: u64, pos: &str, bar: u64| {
                l.borrow_mut()
                    .push(format!("insert_adjacent_element:{}:{}:{}", br, pos, bar));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0695 observe wiring — the topic dispatcher (the THREE
/// VERBATIM mappings; the switch has NO default — the unknown topic
/// falls through with ZERO legs; the subject rides the facts but
/// NEVER a leg — DEAD in the JS body).
pub(in crate::host::equivalence) fn wire_parent_ops_observe(spec: &TraceSpec) -> Verdict {
    let subject = f_u64(&spec.call, "subject");
    let topic = f_str(&spec.call, "topic");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    observe(subject, &topic, {
        let l = legs.clone();
        move |name: &str| {
            l.borrow_mut().push(format!("send_async_message:{}", name));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
