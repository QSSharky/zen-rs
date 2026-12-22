// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The MEDIA-CONTROLLER family wirings — INTEGRATION-117 (the
//! ZenMediaController family, slice 1 — the time formatter + the card
//! algebra: the SIX DONE ports of `zen::media` (lib.rs); 29 trace
//! cells).
//!
//! The leg conventions (the b102-b117 house style — colon-joined,
//! flattened; EVERY seam call rides a leg): the PREDICATE seams ride
//! the predicate-name legs is_hidden:{card} / is_sharing:{card} /
//! card_browser_id:{card} (the child_ops query_selector_match
//! precedent — the predicate name + the argument); the front-card
//! lookup reads the port ordered_cards (the #orderedCards reversal —
//! newest first); the has-visible test iterates the INSERTION order
//! (the asymmetry RECORDED, NOT fixed — both read the same #cards
//! Map); the sharing && SHORT-CIRCUIT pins the seam-call counters — a
//! NON-sharing card NEVER reaches the browser-id read.
//!
//! The f64 discipline: formatSecondsToTime carries the f64 operand —
//! the MARKER decode («nan» / «inf» / «-inf»; JSON cannot carry the
//! non-finite values — the f64_from_call convention); the -0 class
//! cannot ride a JSON call fact (JSON.stringify(-0) = «0») —
//! documented, NOT traced. The +inf DIVERGENCE («inf:NaN:NaN» — the
//! Rust Display form) against the JS «Infinity:NaN:NaN» — RECORDED,
//! NOT fixed (the «-0» / share_dialog zero_length precedent — the
//! trace pins the RUST observable).
//!
//! The leading-# convention (B171): #orderedCards / #hasVisibleCards
//! / #sharingCardForBrowser / #cardForBrowser -> the bare port names
//! (ordered_cards / has_visible_cards / ...).
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED (the 16
//! unique names — initListeners / setHidden / onTabSelect / ...).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::media::{
    card_for_browser, front_card, has_visible_cards, ordered_cards, sharing_card_for_browser,
    ZenMediaCard,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON)
// ================================================================

/// The f64 call-fact decoder — the trace carries the number OR the
/// MARKER string («nan» / «inf» / «-inf»; JSON cannot carry the
/// non-finite values; the -0 class cannot ride a JSON call fact
/// (JSON.stringify(-0) = «0») — documented, NOT traced).
fn f64_from_call(v: Value) -> f64 {
    if let Value::String(s) = &v {
        match s.as_str() {
            "nan" => return f64::NAN,
            "inf" => return f64::INFINITY,
            "-inf" => return f64::NEG_INFINITY,
            _ => {}
        }
    }
    serde_json::from_value(v).expect("the trace carries the f64 (number or marker string)")
}

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

/// The string-keyed fact map (absent key → the EMPTY map — the
/// mirror default model).
fn map_of<T: serde::de::DeserializeOwned>(call: &Value, key: &str) -> HashMap<String, T> {
    match call.get(key) {
        None => HashMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the fact map {key}")),
    }
}

// ================================================================
// the wire functions (the 6 ports — the trace-family order)
// ================================================================

/// The Q1917 formatSecondsToTime wiring — the time formatter (the
/// falsy/NaN guard «0:00»; the Math.ceil + Math.max(0, ...)
/// normalisation; the hours branch h:mm:ss with PADDED minutes and
/// secs; the minutes-UNPADDED branch m:ss — the padStart asymmetry;
/// the +inf divergence rides the RUST observable — RECORDED, NOT
/// fixed). No legs — the port is PURE (the arithmetic).
pub(in crate::host::equivalence) fn wire_media_controller_format_seconds_to_time(
    spec: &TraceSpec,
) -> Verdict {
    let seconds = f64_from_call(spec.call["seconds"].clone());
    let card = ZenMediaCard::new();
    let answer = card.format_seconds_to_time(seconds);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1936 frontCard wiring — the newest-first visible-card
/// lookup (it reads the #orderedCards REVERSAL — the port ordered_
/// cards reuse; the find short-circuits at the first NON-hidden
/// card; the ?? null).
pub(in crate::host::equivalence) fn wire_media_controller_front_card(spec: &TraceSpec) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the front-card trace carries the cards array");
    let hidden_answers = map_of::<bool>(&spec.call, "hidden_answers");
    // The #orderedCards getter (the port reuse — newest first).
    let front_to_back = ordered_cards(&cards);
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = front_card(&front_to_back, {
        let l = legs.clone();
        move |card: u64| -> bool {
            l.borrow_mut().push(format!("is_hidden:{}", card));
            hidden_answers
                .get(&card.to_string())
                .copied()
                .unwrap_or(false)
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(card) => Value::from(card),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1937 orderedCards wiring — the newest-first stack order (the
/// REVERSED COPY of the Map insertion order — the Map itself
/// untouched). No legs — the port is PURE (the copy reversal).
pub(in crate::host::equivalence) fn wire_media_controller_ordered_cards(
    spec: &TraceSpec,
) -> Verdict {
    let oldest_first: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the ordered-cards trace carries the cards array");
    let ordered = ordered_cards(&oldest_first);
    let answer_json = Value::Array(ordered.into_iter().map(Value::from).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1938 hasVisibleCards wiring — the any-visible test (the some
/// over the INSERTION order — NOT the reversal: frontCard reverses
/// via #orderedCards, hasVisibleCards does NOT — the asymmetry
/// RECORDED, NOT fixed; the some short-circuits at the first
/// NON-hidden card).
pub(in crate::host::equivalence) fn wire_media_controller_has_visible_cards(
    spec: &TraceSpec,
) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the has-visible-cards trace carries the cards array");
    let hidden_answers = map_of::<bool>(&spec.call, "hidden_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = has_visible_cards(&cards, {
        let l = legs.clone();
        move |card: u64| -> bool {
            l.borrow_mut().push(format!("is_hidden:{}", card));
            hidden_answers
                .get(&card.to_string())
                .copied()
                .unwrap_or(false)
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1939 sharingCardForBrowser wiring — the first sharing card of
/// a browser (the && SHORT-CIRCUITS — a NON-sharing card NEVER
/// reaches the browser-id read — the seam-call counters pin it; the
/// ?? null).
pub(in crate::host::equivalence) fn wire_media_controller_sharing_card_for_browser(
    spec: &TraceSpec,
) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the sharing-card trace carries the cards array");
    let browser_id = f_u64(&spec.call, "browser_id");
    let sharing_answers = map_of::<bool>(&spec.call, "sharing_answers");
    let id_answers = map_of::<u64>(&spec.call, "browser_id_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = sharing_card_for_browser(
        &cards,
        browser_id,
        {
            let l = legs.clone();
            move |card: u64| -> bool {
                l.borrow_mut().push(format!("is_sharing:{}", card));
                sharing_answers
                    .get(&card.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |card: u64| -> u64 {
                l.borrow_mut().push(format!("card_browser_id:{}", card));
                id_answers.get(&card.to_string()).copied().unwrap_or(0)
            }
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(card) => Value::from(card),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1940 cardForBrowser wiring — the first card of a browser (the
/// sharing twin MINUS the isSharing predicate; the ?? null).
pub(in crate::host::equivalence) fn wire_media_controller_card_for_browser(
    spec: &TraceSpec,
) -> Verdict {
    let cards: Vec<u64> = serde_json::from_value(spec.call["cards"].clone())
        .expect("the card-for-browser trace carries the cards array");
    let browser_id = f_u64(&spec.call, "browser_id");
    let id_answers = map_of::<u64>(&spec.call, "browser_id_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = card_for_browser(&cards, browser_id, {
        let l = legs.clone();
        move |card: u64| -> u64 {
            l.borrow_mut().push(format!("card_browser_id:{}", card));
            id_answers.get(&card.to_string()).copied().unwrap_or(0)
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(card) => Value::from(card),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
