// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZAP-OVERLAY family wirings — slice 2 of the zap-cluster
//! (ZenZapOverlayChild.sys.mjs :13-:255 / the port file
//! zap_overlay_ops.rs — the 12 wire-ports: the Q0646 mode getter;
//! the Q0649 handleSelectComponentSelect delegation + the Q0653
//! cancelZap constant; the Q0650 onZapUpdate + the Q0657
//! endZapPreview fixed-order twins; the Q0659 tearDown sequence +
//! the Q0661 handleEvent optional delegation; the Q0647 initialize
//! guard twin; the Q0648 getNextDissolveEffect lazy getter; the
//! Q0656 previewZap + the Q0654 updateZapList lifecycle pair; the
//! Q0658 unzap orchestrator).
//!
//! The leg conventions (the b102-b112 house style — colon-joined,
//! flattened): the composed ports (the unzap end_zap_preview +
//! cancel_zap + on_zap_update forwards) carry NO internal legs from
//! the composed seams (the in-family composition precedent — the
//! leaf seams log their own legs); the rAF deferred body RUNS (the
//! host model — the preview_zap seam logs and executes the boxed
//! body immediately); the selection vec rides the COMMA-JOINED form
//! (show_highlight:1,2); the zap-bar pairs (the update_zap_list
//! send) ride the selector:count form comma-joined.
//!
//! The f64 discipline: NO f64 facts ride this slice (every fact is a
//! string / bool / integer / string-array) — the json_f64 non-finite
//! class stays absent. The NON-TRACE class (the get_next_dissolve_
//! effect pool_size-0 modulo: the JS yields NaN, the Rust port
//! PANICS) stays UNTRACEABLE (the trace format carries no panic —
//! the json_f64 precedent; the class rides the probe self-check +
//! the docs as a recorded divergence).
//!
//! The state-write ordering (the on_hover/on_unhover class in the
//! zap-bar sibling file): the state write is INTERNAL to the port
//! (the carrier rides the call); the observable side is the leg
//! sequence — the ordering rides the docs (the port code-read).
//!
//! The slice remainder (the zap-cluster tail — the zap-bar 6 ports
//! ride the sibling zap_bar.rs file): the selector / child / parent
//! families follow (the INTEGRATION-114+ pointers).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::zap_overlay_ops::{
    cancel_zap, end_zap_preview, get_next_dissolve_effect, handle_event,
    handle_select_component_select, initialize, mode, on_zap_update, preview_zap, tear_down, unzap,
    update_zap_list, ZapOverlay,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q0646 mode wiring — the pure getter (the field rides
/// verbatim; no legs).
pub(in crate::host::equivalence) fn wire_zap_overlay_mode(spec: &TraceSpec) -> Verdict {
    let mode_fact: String =
        serde_json::from_value(spec.call["mode"].clone()).expect("the mode trace carries the mode");
    let state = ZapOverlay { mode: mode_fact };
    let observed = mode(&state);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(observed)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0649 handleSelectComponentSelect wiring — the delegation
/// with the mode (the single leg carries the selector + the mode).
pub(in crate::host::equivalence) fn wire_zap_overlay_handle_select_component_select(
    spec: &TraceSpec,
) -> Verdict {
    let css_selector: String = serde_json::from_value(spec.call["css_selector"].clone())
        .expect("the handle_select_component_select trace carries the css_selector");
    let mode_fact: String = serde_json::from_value(spec.call["mode"].clone())
        .expect("the handle_select_component_select trace carries the mode");
    let state = ZapOverlay { mode: mode_fact };
    let legs = RefCell::new(Vec::<String>::new());
    handle_select_component_select(&state, &css_selector, |sel, m| {
        legs.borrow_mut().push(format!("handle_zap:{sel}:{m}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0653 cancelZap wiring — the fixed STATE_SELECTING constant
/// «selecting» (the single leg).
pub(in crate::host::equivalence) fn wire_zap_overlay_cancel_zap(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    cancel_zap(|s| legs.borrow_mut().push(format!("set_state:{s}")));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0650 onZapUpdate wiring — the fixed order (updateZapList
/// THEN the private «zap-list-update» topic).
pub(in crate::host::equivalence) fn wire_zap_overlay_on_zap_update(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    on_zap_update(
        || legs.borrow_mut().push("update_zap_list".to_string()),
        |topic| legs.borrow_mut().push(format!("send_notify:{topic}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0657 endZapPreview wiring — the fixed two-leg order
/// (tempHide THEN removeHighlight).
pub(in crate::host::equivalence) fn wire_zap_overlay_end_zap_preview(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    end_zap_preview(
        || {
            legs.borrow_mut()
                .push("temp_hide_zapped_element".to_string())
        },
        || legs.borrow_mut().push("remove_highlight".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0659 tearDown wiring — the fixed six-leg sequence + the
/// pool loop (the pool length varies; the sequence runs
/// unconditionally — no branch, no guard).
pub(in crate::host::equivalence) fn wire_zap_overlay_tear_down(spec: &TraceSpec) -> Verdict {
    let pool_len: usize = serde_json::from_value(spec.call["pool_len"].clone())
        .expect("the tear_down trace carries the pool_len");
    let legs = RefCell::new(Vec::<String>::new());
    tear_down(
        |initialized| {
            legs.borrow_mut()
                .push(format!("set_initialized:{initialized}"))
        },
        || {
            legs.borrow_mut()
                .push("selector_component_tear_down".to_string())
        },
        || {
            legs.borrow_mut()
                .push("clear_selector_component".to_string())
        },
        pool_len,
        |index| {
            legs.borrow_mut()
                .push(format!("tear_down_pool_member:{index}"));
        },
        || legs.borrow_mut().push("clear_window".to_string()),
        || legs.borrow_mut().push("clear_document".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0661 handleEvent wiring — the optional-chaining delegation
/// (the null component is a silent no-op; the event rides as an
/// opaque string marker).
pub(in crate::host::equivalence) fn wire_zap_overlay_handle_event(spec: &TraceSpec) -> Verdict {
    let event: String = serde_json::from_value(spec.call["event"].clone())
        .expect("the handle_event trace carries the event");
    let prevent: bool = serde_json::from_value(spec.call["prevent"].clone())
        .expect("the handle_event trace carries the prevent");
    let has_component: bool = serde_json::from_value(spec.call["has_component"].clone())
        .expect("the handle_event trace carries the has_component");
    let legs = RefCell::new(Vec::<String>::new());
    handle_event(
        event,
        prevent,
        has_component.then_some(|e: String, p: bool| {
            legs.borrow_mut().push(format!("dispatch:{e}:{p}"));
        }),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0647 initialize wiring — the guard (the VERBATIM warn
/// literal rides the seam, then SILENT) + the full path (the
/// selector-component initialize, the flag write, the updateZapList
/// tail — the flag write PRECEDES the update).
pub(in crate::host::equivalence) fn wire_zap_overlay_initialize(spec: &TraceSpec) -> Verdict {
    let initialized: bool = serde_json::from_value(spec.call["initialized"].clone())
        .expect("the initialize trace carries the initialized");
    let legs = RefCell::new(Vec::<String>::new());
    initialize(
        initialized,
        |msg| legs.borrow_mut().push(format!("console_warn:{msg}")),
        || {
            legs.borrow_mut()
                .push("selector_component_initialize".to_string())
        },
        || legs.borrow_mut().push("mark_initialized".to_string()),
        || legs.borrow_mut().push("update_zap_list".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0648 getNextDissolveEffect wiring — the lazy ctor branch +
/// the capture-BEFORE-the-write quirk + the modulo rotation. The
/// wire fixture: the create seam yields document + 100 (the effect
/// handle); the pool_get seam yields 777 (the resolved effect). The
/// pool_size-0 class stays UNTRACEABLE (the Rust panic — recorded).
pub(in crate::host::equivalence) fn wire_zap_overlay_get_next_dissolve_effect(
    spec: &TraceSpec,
) -> Verdict {
    let document: u64 = serde_json::from_value(spec.call["document"].clone())
        .expect("the get_next_dissolve_effect trace carries the document");
    let current_dissolve_index: usize =
        serde_json::from_value(spec.call["current_dissolve_index"].clone())
            .expect("the get_next_dissolve_effect trace carries the current_dissolve_index");
    let pool_len: usize = serde_json::from_value(spec.call["pool_len"].clone())
        .expect("the get_next_dissolve_effect trace carries the pool_len");
    let pool_size: usize = serde_json::from_value(spec.call["pool_size"].clone())
        .expect("the get_next_dissolve_effect trace carries the pool_size");
    let legs = RefCell::new(Vec::<String>::new());
    let observed_effect = get_next_dissolve_effect(
        document,
        current_dissolve_index,
        pool_len,
        pool_size,
        |doc| {
            legs.borrow_mut()
                .push(format!("create_dissolve_effect:{doc}"));
            doc + 100
        },
        |effect| {
            legs.borrow_mut()
                .push(format!("initialize_dissolve_effect:{effect}"));
        },
        |effect| legs.borrow_mut().push(format!("pool_push:{effect}")),
        |idx| {
            legs.borrow_mut()
                .push(format!("set_current_dissolve_index:{idx}"));
        },
        |index| {
            legs.borrow_mut().push(format!("pool_get:{index}"));
            777
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(observed_effect)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0656 previewZap wiring — the fixed order (the reveal FIRST,
/// the rAF body, the cancelZap tail LAST) + the rAF host model (the
/// seam logs and RUNS the body immediately). The EAGER guard value
/// (the B268 divergence precedent — JS reads it inside the body, the
/// port reads it eagerly). The selection vec rides the
/// COMMA-JOINED leg form. The 'static seams ride the Rc handle (the
/// Box precedent).
pub(in crate::host::equivalence) fn wire_zap_overlay_preview_zap(spec: &TraceSpec) -> Verdict {
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the preview_zap trace carries the selector");
    let initialized: bool = serde_json::from_value(spec.call["initialized"].clone())
        .expect("the preview_zap trace carries the initialized");
    let selection: Vec<u64> = serde_json::from_value(spec.call["selection"].clone())
        .expect("the preview_zap trace carries the selection");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    preview_zap(
        selector.clone(),
        initialized,
        {
            let legs = legs_rc.clone();
            move |sel: &str| {
                legs.borrow_mut()
                    .push(format!("temp_show_zapped_element:{sel}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |boxed: Box<dyn FnOnce() + 'static>| {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                boxed();
            }
        },
        {
            let legs = legs_rc.clone();
            move |sel: &str| {
                legs.borrow_mut().push(format!("query_selector_all:{sel}"));
                selection.clone()
            }
        },
        {
            let legs = legs_rc.clone();
            move |sel_vec: Vec<u64>| {
                let joined = sel_vec
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                legs.borrow_mut().push(format!("show_highlight:{joined}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("cancel_zap".to_string());
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0654 updateZapList wiring — the seam BEFORE the guard (the
/// U1 quirk) + the compound guard + the per-element map (the falsy
/// selector queries NOTHING; the throw keeps 0 and the loop
/// CONTINUES) + the send LAST (the empty list sends anyway — the
/// guard does NOT check emptiness). The count_query seam answers
/// from the selector-keyed map (the trace carries the position-
/// parallel counts; the selectors are unique — the map is faithful).
pub(in crate::host::equivalence) fn wire_zap_overlay_update_zap_list(spec: &TraceSpec) -> Verdict {
    let initialized: bool = serde_json::from_value(spec.call["initialized"].clone())
        .expect("the update_zap_list trace carries the initialized");
    let selectors: Option<Vec<String>> = serde_json::from_value(spec.call["selectors"].clone())
        .expect("the update_zap_list trace carries the selectors");
    let counts: Vec<Option<usize>> = serde_json::from_value(spec.call["counts"].clone())
        .expect("the update_zap_list trace carries the counts");
    let legs = RefCell::new(Vec::<String>::new());
    let answers: std::collections::HashMap<&str, Option<usize>> = selectors
        .as_ref()
        .map(|sels| {
            sels.iter()
                .map(|s| s.as_str())
                .zip(counts.iter().copied())
                .collect()
        })
        .unwrap_or_default();
    update_zap_list(
        initialized,
        || {
            legs.borrow_mut().push("get_zap_selectors".to_string());
            selectors.clone()
        },
        |sel: &str| {
            legs.borrow_mut().push(format!("count_query:{sel}"));
            answers.get(sel).cloned().unwrap_or(None)
        },
        |entries| {
            let pairs = entries
                .iter()
                .map(|(s, c)| format!("{s}:{c}"))
                .collect::<Vec<_>>()
                .join(",");
            legs.borrow_mut()
                .push(format!("send_zap_bar_update:{pairs}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0658 unzap wiring — the fixed four-delegation sequence (the
/// composed end_zap_preview + cancel_zap + on_zap_update sisters
/// carry NO extra legs — the in-family composition precedent; the
/// leaf seams log their own legs; the removeZapSelector actor call
/// carries the selector).
pub(in crate::host::equivalence) fn wire_zap_overlay_unzap(spec: &TraceSpec) -> Verdict {
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the unzap trace carries the selector");
    let legs = RefCell::new(Vec::<String>::new());
    unzap(
        &selector,
        || {
            legs.borrow_mut()
                .push("temp_hide_zapped_element".to_string())
        },
        || legs.borrow_mut().push("remove_highlight".to_string()),
        |s| legs.borrow_mut().push(format!("set_state:{s}")),
        |s| legs.borrow_mut().push(format!("remove_zap_selector:{s}")),
        || legs.borrow_mut().push("update_zap_list".to_string()),
        |t| legs.borrow_mut().push(format!("send_notify:{t}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
