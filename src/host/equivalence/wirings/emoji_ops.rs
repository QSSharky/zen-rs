// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B170: the ZenEmojiPicker family wiring (emoji_ops) ---
// --- (INTEGRATION-170 slice 1 — SEVEN pub free-function ports of
// --- src/zen/common/emoji_ops.rs: emojiList Q0713 (:65) + svgList
// --- Q0714 (:79) + searchInput Q0715 (:92) + clearEmojis Q0717
// --- (:35) + setAllowNone Q0718 (:148) + selectEmoji Q0724 (:202)
// --- + getSVGURL Q0726 (:13)). The family queue holds 7 DONE
// --- rows: this slice CLOSES the DONE-tier 7/7; the 10 NS rows
// --- (init/handleEvent/emojis/changePage/onSearchInput/filter/
// --- onPopupShowing/onPopupShown/onPopupHidden/open) stay layer 5,
// --- UNTOUCHED (the `filter` port Q0720 is NS — not wired). NEW
// --- family file; the wires import the emoji_ops module by FULL
// --- path (crate::zen::common::...) — the port names carry NO
// --- twin collision (the bare names emoji_list/svg_list/
// --- search_input/clear_emojis/set_allow_none/select_emoji/
// --- get_svgurl are unique in the registry; the trace prefix
// --- emoji_* is new). The witness contract = the FOUR port-phase
// --- bins (tests/zen_common_emoji_list_tests.rs covers ALL THREE
// --- element getters via the family-independence pin;
// --- zen_common_clear_emojis_tests.rs;
// --- zen_emoji_ops_set_allow_none_tests.rs;
// --- zen_emoji_ops_select_emoji_tests.rs — they ARE the contract
// --- table); get_svgurl has NO bin — the port body + the JS
// --- citation carry its contract (the b168 page precedent). The
// --- generator pins the replica against the contract (35 pins)
// --- and the emitted cells cross-check it (22 — the observables:
// --- result + leg order). The wires call the REAL ports with the
// --- seam closures recording the leg sequences in the PORT's call
// --- order (the B223+ pattern).
// ---
// --- The leg conventions (the b102-b117 house style — colon-
// --- joined; EVERY seam call rides a leg): the element-getter
// --- seam leg get_element_by_id:{id} (the b168 pgo precedent —
// --- the PORT-OWNED VERBATIM literals «PanelUI-zen-emojis-picker-
// --- list/-svgs/-search» ride the leg AS RECEIVED: the three
// --- suffixes are pairwise-distinct and pinned mechanically — a
// --- typo DIVERGES). The attribute seams: remove_attribute:{attr}
// --- and set_attribute:{attr}|{value} (the VERBATIM
// --- «hide-none-option» + the «true» VALUE — the S6 pin). The
// --- base64 seam emoji_to_base64:{input} (the pre-conversion
// --- emoji rides the leg). The optional callbacks on_select:
// --- {resolved} / promise_resolve:{resolved} (the RESOLVED
// --- post-conversion value — None renders null, the empty string
// --- renders as the EMPTY tail — the E2 edge). The hide_popup
// --- delegation leg hide_popup (no argument). The seam-less
// --- ports (the pure computeds and the state transition) record
// --- NO legs (the b168/b169 precedent — the EMPTY leg vector).
// ---
// --- The base64 stand-in: the wire-owned deterministic B64({input})
// --- form (the b169 L({id}) precedent — the btoa chain is a
// --- JS-global FFI: btoa/unescape/encodeURIComponent are all
// --- globals and the intermediate UTF-8 binary string is NOT
// --- representable as a Rust &str — the port doc :184-189; the
// --- data-URI template itself is the port's VERBATIM and rides
// --- the RESULT). The select_emoji RESULT carries the
// --- written-state carrier {has_selection, last_selected_emoji}
// --- — the RESOLVED value (the b168 written-state precedent).
// ---
// --- The get_svgurl RESULT: the VERBATIM prefix
// --- «chrome://browser/skin/zen-icons/selectable/» + the icon
// --- (the icon rides as DATA — the injection-shaped input is
// --- never evaluated — the BW4/security precedent). The
// --- clear_emojis RESULT: the post-`delete` state carrier
// --- {emojis: null} — the field is absent regardless of the
// --- prior opaque handle (0/1/u64::MAX all clear — the
// --- type-level inertness).
// ---
// --- The QUIRKS (RECORDED, not fixed): (1) select_emoji — the JS
// --- distinguishes null from undefined in #lastSelectedEmoji;
// --- the Rust Option collapses both to None (the B161
// --- falsy-collapse precedent — the port doc :121-125); (2) the
// --- empty-string input is falsy TOO (the JS truthiness
// --- collapse — the :255 Boolean(emoji) delegation routes it to
// --- the SET path) but the state KEEPS "" (NOT None — the E2
// --- pin); (3) the SVG guard SHORT-CIRCUITS (the falsy emoji
// --- never reaches startsWith — the chrome:// leg NEVER
// --- converts; the E6 pin).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{
    clear_emojis, emoji_list, get_svgurl, search_input, select_emoji, set_allow_none, svg_list,
    EmojiPanel, EmojiPickerState,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON — the
// b162/b163 precedent; the LOCAL-copy house pattern — the cp
// dedups the names, the Inventory does not grow from duplicates)
// ================================================================

type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The optional u64 fact (null OR absent -> None — the element
/// getter's ABSENT answer; the cache field's absent state).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The optional-callback leg factory (the :258/:262 ?.-legs — the
/// RESOLVED argument renders: None -> «null», the empty string ->
/// the EMPTY tail, the value rides as DATA otherwise — the E1/E2
/// edge contract).
fn callback_leg(legs: Legs, seam: &'static str) -> impl Fn(Option<&str>) {
    move |v: Option<&str>| {
        let rendered = match v {
            None => "null".to_string(),
            Some(s) => s.to_string(),
        };
        legs.borrow_mut().push(format!("{seam}:{rendered}"));
    }
}

/// The optional-callback carrier (the port-side `EmojiCallback`
/// alias shape — emoji_ops.rs:173; the lifetime-parameterized
/// alias keeps the host signatures under the `type_complexity`
/// threshold WITHOUT the bare-`dyn` 'static default bound).
type EmojiCb<'a> = dyn Fn(Option<&str>) + 'a;

// ================================================================
// the Q0713 emojiList wiring — the zero-input element lookup; the
// seam leg carries the PORT-OWNED VERBATIM literal AS RECEIVED
// (the P-T2 mechanical witness — a typo DIVERGES); the answer
// (element handle or ABSENT) passes back VERBATIM (L5/L6 — the
// port NEVER fabricates an element).
// ================================================================

pub(in crate::host::equivalence) fn wire_emoji_list(spec: &TraceSpec) -> Verdict {
    let answer = f_opt_u64(&spec.call, "answer");
    let legs = new_legs();
    let out = emoji_list({
        let l = legs.clone();
        let a = answer;
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{id}"));
            a
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0714 svgList wiring — the sibling getter; the «svgs»
// PLURAL suffix literal rides the leg (the family-independence
// pin — the three suffixes pairwise-distinct).
// ================================================================

pub(in crate::host::equivalence) fn wire_svg_list(spec: &TraceSpec) -> Verdict {
    let answer = f_opt_u64(&spec.call, "answer");
    let legs = new_legs();
    let out = svg_list({
        let l = legs.clone();
        let a = answer;
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{id}"));
            a
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0715 searchInput wiring — the sibling getter; the «search»
// suffix literal rides the leg (the family-independence pin).
// ================================================================

pub(in crate::host::equivalence) fn wire_search_input(spec: &TraceSpec) -> Verdict {
    let answer = f_opt_u64(&spec.call, "answer");
    let legs = new_legs();
    let out = search_input({
        let l = legs.clone();
        let a = answer;
        move |id: &str| {
            l.borrow_mut().push(format!("get_element_by_id:{id}"));
            a
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0717 clearEmojis wiring — the `delete this._emojis`
// invalidation; NO seam (the pure state transition); the RESULT
// carries the post-`delete` carrier {emojis: null} — the field is
// absent regardless of the prior opaque handle (the type-level
// inertness — 0/1/u64::MAX all clear).
// ================================================================

pub(in crate::host::equivalence) fn wire_clear_emojis(spec: &TraceSpec) -> Verdict {
    let emojis = f_opt_u64(&spec.call, "emojis");
    let out = clear_emojis(EmojiPickerState { emojis });
    let result = serde_json::json!({ "emojis": out.emojis });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0718 setAllowNone wiring — the if/else EXCLUSIVITY (the
// truthy REMOVE path + the EARLY return; the falsy SET path with
// the «true» VALUE); the VERBATIM literals «hide-none-option» +
// «true» ride the legs AS RECEIVED (the S6 pin); NO return value
// (the DOM ops only — the RESULT rides null).
// ================================================================

pub(in crate::host::equivalence) fn wire_set_allow_none(spec: &TraceSpec) -> Verdict {
    let allow_none = f_bool(&spec.call, "allow_none");
    let legs = new_legs();
    let panel = EmojiPanel;
    set_allow_none(
        allow_none,
        &panel,
        {
            let l = legs.clone();
            move |_p: &EmojiPanel, a: &str| {
                l.borrow_mut().push(format!("remove_attribute:{a}"));
            }
        },
        {
            let l = legs.clone();
            move |_p: &EmojiPanel, a: &str, v: &str| {
                l.borrow_mut().push(format!("set_attribute:{a}|{v}"));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0724 selectEmoji wiring — the SVG guard (SHORT-CIRCUIT —
// the falsy emoji never reaches startsWith; the chrome:// leg
// NEVER converts) -> the data-URI template (the port VERBATIM;
// the b64 stand-in B64({input}) — the wire-owned deterministic
// form) -> the INTERNAL setAllowNone delegation (the :255
// Boolean(emoji) truthiness — the same attribute seams ride
// through) -> the written state -> the OPTIONAL onSelect -> the
// EARLY return (!closeOnSelect) -> the OPTIONAL promiseResolve ->
// hidePopup. The RESULT carries the written-state carrier
// {has_selection, last_selected_emoji} — the RESOLVED value.
// ================================================================

pub(in crate::host::equivalence) fn wire_select_emoji(spec: &TraceSpec) -> Verdict {
    let emoji = match spec.call.get("emoji") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the emoji string fact")),
        ),
    };
    let emoji_as_svg = f_bool(&spec.call, "emoji_as_svg");
    let close_on_select = f_bool(&spec.call, "close_on_select");
    let with_select = f_bool(&spec.call, "with_select");
    let with_resolve = f_bool(&spec.call, "with_resolve");
    let legs = new_legs();
    let panel = EmojiPanel;
    let on_select_cb = callback_leg(legs.clone(), "on_select");
    let promise_resolve_cb = callback_leg(legs.clone(), "promise_resolve");
    // the witness-bin pattern (zen_emoji_ops_select_emoji_tests.rs
    // :42-43): the EXPLICIT dyn annotation gives the coercion
    // context (the opaque closure -> &dyn Fn); the alias keeps
    // the shape under the type_complexity threshold.
    let on_select: Option<&EmojiCb<'_>> = if with_select {
        Some(&on_select_cb)
    } else {
        None
    };
    let promise_resolve: Option<&EmojiCb<'_>> = if with_resolve {
        Some(&promise_resolve_cb)
    } else {
        None
    };
    let out = select_emoji(
        emoji,
        emoji_as_svg,
        close_on_select,
        &panel,
        {
            let l = legs.clone();
            move |s: &str| {
                l.borrow_mut().push(format!("emoji_to_base64:{s}"));
                format!("B64({s})")
            }
        },
        {
            let l = legs.clone();
            move |_p: &EmojiPanel, a: &str| {
                l.borrow_mut().push(format!("remove_attribute:{a}"));
            }
        },
        {
            let l = legs.clone();
            move |_p: &EmojiPanel, a: &str, v: &str| {
                l.borrow_mut().push(format!("set_attribute:{a}|{v}"));
            }
        },
        on_select,
        promise_resolve,
        {
            let l = legs.clone();
            move |_p: &EmojiPanel| {
                l.borrow_mut().push("hide_popup".to_string());
            }
        },
    );
    let result = serde_json::json!({
        "has_selection": out.has_selection,
        "last_selected_emoji": out.last_selected_emoji,
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0726 getSVGURL wiring — the pure computed (NO seam); the
// RESULT carries the VERBATIM prefix + the icon (the icon rides
// as DATA — the injection-shaped input is never evaluated — the
// BW4/security precedent; the empty icon -> the bare prefix with
// the trailing slash).
// ================================================================

pub(in crate::host::equivalence) fn wire_get_svgurl(spec: &TraceSpec) -> Verdict {
    let icon = f_str(&spec.call, "icon");
    let out = get_svgurl(&icon);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
