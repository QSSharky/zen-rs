// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZAP-BAR family wirings — slice 2 of the zap-cluster
//! (ZenZapBar.mjs :8-:124 / the port file zap_bar_ops.rs — the 6
//! wire-ports: the Q0615 onUnhover + the Q0614 onHover message
//! pair; the Q0611 willUpdate lifecycle hook; the Q0612
//! closeFindBar && -ladder; the Q0616 send actor-delivery with the
//! BY-DESIGN swallow; the Q0617 render interpolated template).
//!
//! The leg conventions (the b102-b112 house style — colon-joined,
//! flattened): the state-write ordering (the on_hover/on_unhover
//! state-before-send class) rides the docs (the port code-read), NOT
//! the legs — the observable side is the send leg (the state write
//! is INTERNAL to the port; the carrier rides the call); the
//! VERBATIM literals (the «entries» property name, the «empty»
//! attribute, the message names, the l10n ids) are port-owned and
//! ride the port code + the docs (the trace witnesses the observable
//! consequence — the toggle leg, the send leg, the carrier fields).
//!
//! The NON-TRACE class (the closeFindBar null getCachedFindBar
//! return — a host-side TypeError the port does not model, the B241
//! precedent) stays UNTRACEABLE (the trace format carries no panic —
//! the json_f64 precedent; the class rides the probe self-check +
//! the docs).
//!
//! The render carrier rides the full object result (the static
//! VERBATIM literals + the per-entry values + the helper l10n
//! ternary); the construction seams witness the handler-CLOSURE
//! order (the attribute order — hover, unhover, unzapper — THEN the
//! done disable exactly ONCE).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::zap_bar_ops::{
    close_find_bar, on_hover, on_unhover, render, send, will_update, ZapBarState,
};
use serde_json::{json, Value};
use std::cell::RefCell;

/// The null-or-handle reader (the Option<u64> facts — null rides
/// None; the B145 convention; the zap_dissolve sibling).
fn option_u64(v: &Value) -> Option<u64> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).expect("the trace carries the u64 handle or null"))
    }
}

/// The Q0615 onUnhover wiring — the state reset + the fixed message
/// «ZenBoost:ZapBarUnhover» (the state write is INTERNAL; the
/// observable side is the send leg).
pub(in crate::host::equivalence) fn wire_zap_bar_on_unhover(spec: &TraceSpec) -> Verdict {
    let hovered_index: i64 = serde_json::from_value(spec.call["hovered_index"].clone())
        .expect("the on_unhover trace carries the hovered_index");
    let mut state = ZapBarState { hovered_index };
    let legs = RefCell::new(Vec::<String>::new());
    on_unhover(&mut state, |msg| {
        legs.borrow_mut().push(format!("send:{msg}"))
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0614 onHover wiring — the state write FIRST, then the send
/// with the payload «ZenBoost:ZapBarHover» + the selector passthrough
/// (the empty string + the -1 index ride VERBATIM).
pub(in crate::host::equivalence) fn wire_zap_bar_on_hover(spec: &TraceSpec) -> Verdict {
    let index: i64 = serde_json::from_value(spec.call["index"].clone())
        .expect("the on_hover trace carries the index");
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the on_hover trace carries the selector");
    let hovered_index: i64 = serde_json::from_value(spec.call["hovered_index"].clone())
        .expect("the on_hover trace carries the hovered_index");
    let mut state = ZapBarState { hovered_index };
    let legs = RefCell::new(Vec::<String>::new());
    on_hover(&mut state, index, &selector, |msg, payload| {
        legs.borrow_mut()
            .push(format!("send:{msg}:{}", payload.selector));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0611 willUpdate wiring — the SINGLE guard (the «entries»
/// property name is a port-owned VERBATIM literal — the trace
/// witnesses the toggle consequence) + the fixed three-leg body
/// (the toggle FIRST, the reset, the tooltip update). The state
/// carrier rides the sentinel default (the port's write is -1
/// regardless; the observable side is the legs).
pub(in crate::host::equivalence) fn wire_zap_bar_will_update(spec: &TraceSpec) -> Verdict {
    let has_entries: bool = serde_json::from_value(spec.call["has_entries"].clone())
        .expect("the will_update trace carries the has_entries");
    let entries_len: usize = serde_json::from_value(spec.call["entries_len"].clone())
        .expect("the will_update trace carries the entries_len");
    let mut state = ZapBarState { hovered_index: -1 };
    let legs = RefCell::new(Vec::<String>::new());
    will_update(
        &mut state,
        |_prop| has_entries,
        entries_len,
        |attr, val| {
            legs.borrow_mut()
                .push(format!("toggle_attribute:{attr}:{val}"))
        },
        || legs.borrow_mut().push("update_tooltips".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0612 closeFindBar wiring — the && SHORT-CIRCUIT ladder (a
/// falsy browser NEVER calls getTabForBrowser; a null tab skips the
/// init check; an uninitialized find bar skips the close) + the
/// chain+terminal ONE seam (the B241 precedent — a null cached-bar
/// return is a host-side TypeError, recorded NOT modeled).
pub(in crate::host::equivalence) fn wire_zap_bar_close_find_bar(spec: &TraceSpec) -> Verdict {
    let browser = option_u64(&spec.call["browser"]);
    let tab_answer = option_u64(&spec.call["tab_answer"]);
    let init_answer: bool = serde_json::from_value(spec.call["init_answer"].clone())
        .expect("the close_find_bar trace carries the init_answer");
    let legs = RefCell::new(Vec::<String>::new());
    close_find_bar(
        browser,
        |b| {
            legs.borrow_mut().push(format!("get_tab_for_browser:{b}"));
            tab_answer
        },
        |t| {
            legs.borrow_mut()
                .push(format!("is_find_bar_initialized:{t}"));
            init_answer
        },
        |t| legs.borrow_mut().push(format!("close_cached_find_bar:{t}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0616 send wiring — the OPTIONAL-CHAINING delivery (a null
/// actor is a silent no-op) wrapped in the BY-DESIGN swallow (the
/// throwing send is NOT propagated — the error channel is
/// discarded; the leg still rides the delivery attempt).
pub(in crate::host::equivalence) fn wire_zap_bar_send(spec: &TraceSpec) -> Verdict {
    let has_actor: bool = serde_json::from_value(spec.call["has_actor"].clone())
        .expect("the send trace carries the has_actor");
    let message_name: String = serde_json::from_value(spec.call["message_name"].clone())
        .expect("the send trace carries the message_name");
    let data: Option<String> =
        serde_json::from_value(spec.call["data"].clone()).expect("the send trace carries the data");
    let throws: bool = serde_json::from_value(spec.call["throws"].clone())
        .expect("the send trace carries the throws");
    let legs = RefCell::new(Vec::<String>::new());
    send(
        has_actor.then_some(|msg: &str, d: Option<String>| {
            let data_form = match &d {
                None => "null".to_string(),
                Some(s) => format!("selector={s}"),
            };
            legs.borrow_mut().push(format!("deliver:{msg}:{data_form}"));
            if throws {
                Err("the actor was destroyed".to_string())
            } else {
                Ok(())
            }
        }),
        &message_name,
        data,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0617 render wiring — the interpolated-template port (the
/// FIRST of the mission). The result rides the full carrier (the
/// static VERBATIM literals + the per-entry values + the helper
/// l10n ternary); the construction seams witness the handler-CLOSURE
/// order (per entry: hover, unhover, unzapper — the attribute order
/// — THEN the done disable exactly ONCE). The label ternary (the
/// hovered «×» sign or the 1-based position) + the title «??»
/// fallback + the extra-tooltips-IGNORED quirk ride the carrier.
pub(in crate::host::equivalence) fn wire_zap_bar_render(spec: &TraceSpec) -> Verdict {
    let selectors: Vec<String> = serde_json::from_value(spec.call["selectors"].clone())
        .expect("the render trace carries the selectors");
    let tooltips: Vec<String> = serde_json::from_value(spec.call["tooltips"].clone())
        .expect("the render trace carries the tooltips");
    let hovered_index: i64 = serde_json::from_value(spec.call["hovered_index"].clone())
        .expect("the render trace carries the hovered_index");
    let state = ZapBarState { hovered_index };
    let sel_refs: Vec<&str> = selectors.iter().map(|s| s.as_str()).collect();
    let legs = RefCell::new(Vec::<String>::new());
    let result = render(
        &state,
        &sel_refs,
        &tooltips,
        |index, sel| {
            legs.borrow_mut()
                .push(format!("construct_hover:{index}:{sel}"))
        },
        || legs.borrow_mut().push("construct_unhover".to_string()),
        |sel| legs.borrow_mut().push(format!("construct_unzap:{sel}")),
        || legs.borrow_mut().push("construct_disable".to_string()),
    );
    let observed = legs.borrow().clone();
    let entries_json: Vec<Value> = result
        .entries
        .iter()
        .map(|e| {
            json!({
                "unzap_class": e.unzap_class,
                "title": e.title,
                "label": e.label,
            })
        })
        .collect();
    let actual = json!({
        "stylesheet_href": result.stylesheet_href,
        "list_class": result.list_class,
        "entries": entries_json,
        "helper_class": result.helper_class,
        "helper_l10n_id": result.helper_l10n_id,
        "done_class": result.done_class,
        "done_l10n_id": result.done_l10n_id,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
