// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B169: the ZenLittleWindow family wiring (little_window) ---
// --- (INTEGRATION-169 slice 1 — TEN pub free-function ports of
// --- src/zen/little_window/chrome.rs: windowSize Q1771 (:89) +
// --- stored Q1772 (:117) + rememberWindowSize Q1773 (:150) +
// --- positionAtCenter Q1776 (:337) + baseWindow Q1783 (:181) +
// --- failureText Q1789 (:232) + isUrlbarOnly Q1793 (:9) +
// --- userContextId Q1794 (:201) + onViewClose Q1800 (:15) +
// --- shortenSpaceName Q1817 (:276)). The family queue holds 12
// --- DONE rows: the TWO clamp rows (Q1770 sys :27 / Q1812 Chrome
// --- :597) point at the SAME physical port boosts selector_ops.rs
// --- :62 (Q0598 — ALREADY wired in the selector_ops family;
// --- RECORDED, NOT re-wired); the 43 NS rows stay layer 5,
// --- UNTOUCHED (the lib.rs struct carries the early-batch
// --- scaffolding mocks — kept untouched, the B178 note). NEW
// --- family file; the wires import the chrome module by FULL path
// --- (crate::zen::little_window::chrome::...) — the port names
// --- carry NO twin collision (the family prefix little_window_*
// --- is unique in the registry; the welcome_lock_window_size
// --- trace lives under its OWN name). The witness contract = the
// --- TEN port-phase bins (tests/zen_little_window_*_tests.rs —
// --- they ARE the contract table); the generator pins the replica
// --- against the bins (36 pins) and the emitted cells cross-check
// --- it (31). The wires call the REAL ports with the seam
// --- closures recording the leg sequences in the PORT's call
// --- order (the B223+ pattern).
// ---
// --- The leg conventions (the b102-b117 house style — colon-
// --- joined; EVERY seam call rides a leg): the xulStore seam
// --- legs carry the FULL forwarded argument set with pipes (the
// --- add_data_flavor / bindingFrom precedent — the P-T2 security
// --- witness rides the leg: the DASHED store id and the
// --- «chrome://browser/» URL are pinned mechanically — an
// --- underscore variant would DIVERGE): get_value:{url}|{store}|
// --- {name} and set_value:{url}|{store}|{name}|{value}. The
// --- base-window seam leg query_base_window:{window} (the window
// --- rides as DATA — the BW4/security pin). The download_string
// --- leg download_string:{id} (the VERBATIM l10n ids — the F10
// --- pin). The on_view_close delegation leg close_unless_navigating
// --- (no argument). The seam-less ports (the pure computeds and
// --- the identity getters) record NO legs (the b168 accent
// --- precedent — the EMPTY leg vector).
// ---
// --- The failure_text RESULT: the download_string closure answer
// --- is the wire-owned deterministic L({id}) form (the localized
// --- lookup is host-side; the id propagation rides BOTH the leg
// --- and the result — the F2/F10 contract); the blocked leg
// --- returns the host-precomputed blocked_text with ZERO closure
// --- calls (F1/F8). The base_window RESULT carries the seam's
// --- opaque answer VERBATIM (BW1 — the port neither inspects nor
// --- wraps it).
// ---
// --- The f64 discipline (the b168 now precedent): the
// --- user_context_id port forwards the f64 bits exactly — the
// --- json_f64 normalization aligns the integral lexicals (the
// --- trace carries the INTEGER form — the 0.0 cell rides 0). The
// --- JSON-representable domain only: NaN/Infinity are NOT
// --- JSON-representable (the trace format carries no NaN — the
// --- bin pins the Rust side; the cells carry 0 / -1.5 / f64::MAX).
// ---
// --- The QUIRKS (RECORDED, not fixed): (1) the stored reader's
// --- Number.isFinite gate reduces to parse-success (parseInt
// --- yields finite or NaN — never +/-Infinity — the port doc
// --- :106-110); (2) the parseInt PREFIX quirk (42abc -> 42 —
// --- S5); (3) the position -0.5 -> 0 leg (JS Math.round is
// --- floor(x + 0.5), NOT half-away-from-zero — C3; the i64
// --- carrier hides the signed zero); (4) the shorten passthrough
// --- returns the ORIGINAL string, NOT the join (S6). The
// --- STALE-Q-REFERENCE incident (RECORDED, not fixed — the
// --- early-batch files are FROZEN): the chrome.rs doc comments
// --- (:7/:13) and the two early-batch bins cite the
// --- PRE-REGENERATION queue numbers Q1762/Q1769; the CURRENT
// --- queue rows are Q1793/Q1800 (the queue is canonical,
// --- tool-managed; the trace js_origin cites the CURRENT numbers).
// ---
// --- The shorten RESULT carries the U+2026 ELLIPSIS (the
// --- port-owned escape — the JSON \u2026 escape keeps the trace
// --- PURE ASCII; the wire NEVER writes the literal — the port
// --- produces it).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::little_window::chrome::{
    base_window, failure_text, is_urlbar_only, on_view_close, position_at_center,
    remember_window_size, shorten_space_name, stored, user_context_id, window_size, ScreenAvail,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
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

fn f_i64(call: &Value, key: &str) -> i64 {
    call[key]
        .as_i64()
        .unwrap_or_else(|| panic!("the trace carries the i64 fact {key}"))
}

fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

fn f_f64_at(v: &Value, key: &str) -> f64 {
    v[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

/// The optional string fact (null OR absent → None — the stored
/// slot; the xulStore getValue hop answers None on a missing key).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
                .to_string(),
        ),
    }
}

/// The string array fact (the shorten units — the host-side
/// segmentation result; every entry rides as a string).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the string entry"))
                .to_string()
        })
        .collect()
}

/// The xulStore leg builder (the FULL forwarded argument set — the
/// P-T2 mechanical witness: the port-owned literals ride the leg
/// AS RECEIVED, so a wrong store id DIVERGES).
fn xul_leg(seam: &str, args: &[&str]) -> String {
    format!("{}:{}", seam, args.join("|"))
}

// ================================================================
// the Q1771 windowSize wiring — the pair read with the port-owned
// literals (1200/400 + 800/300); the seam fires TWICE (the leg
// order width -> height — W5); the RESULT carries the tuple as
// the JSON array (width FIRST — the object-literal key order).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_window_size(spec: &TraceSpec) -> Verdict {
    let mut store: HashMap<String, String> = HashMap::new();
    if let Some(obj) = spec.call.get("store").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            if let Some(s) = v.as_str() {
                store.insert(k.clone(), s.to_string());
            }
        }
    }
    let legs = new_legs();
    let out = window_size({
        let l = legs.clone();
        let s = store;
        move |u: &str, st: &str, n: &str| {
            l.borrow_mut().push(xul_leg("get_value", &[u, st, n]));
            s.get(n).cloned()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!([out.0, out.1])),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1772 stored wiring — the nested-closure reader as a FREE
// port (the call carries the slot + the call-site parameters
// name/fallback/min — forwarded VERBATIM; the name rides the leg
// as DATA — the security pin "a;b<%>" never evaluates); the
// RESULT carries the clamped/fallback answer.
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_stored(spec: &TraceSpec) -> Verdict {
    let slot = f_opt_str(&spec.call, "slot");
    let name = f_str(&spec.call, "name");
    let fallback = f_i64(&spec.call, "fallback");
    let min = f_i64(&spec.call, "min");
    let legs = new_legs();
    let out = stored(
        {
            let l = legs.clone();
            let v = slot;
            move |u: &str, st: &str, n: &str| {
                l.borrow_mut().push(xul_leg("get_value", &[u, st, n]));
                v.clone()
            }
        },
        &name,
        fallback,
        min,
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1773 rememberWindowSize wiring — the loop width THEN
// height (R1); each leg carries the FULL set_value quadruple (the
// P-T2 literals + the String(Math.round) value — the R2 edges
// ride the leg verbatim: 43 / -2 / 0 / 1); NO return value (R3 —
// the RESULT rides null).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_remember_window_size(
    spec: &TraceSpec,
) -> Verdict {
    let width = f_f64(&spec.call, "width");
    let height = f_f64(&spec.call, "height");
    let legs = new_legs();
    let recorder = {
        let l = legs.clone();
        move |u: &str, st: &str, n: &str, v: &str| {
            l.borrow_mut().push(xul_leg("set_value", &[u, st, n, v]));
        }
    };
    remember_window_size(&recorder, width, height);
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1776 positionAtCenter wiring — the pure computed (NO seam —
// the screen rides the call as the ScreenAvail carrier; the null
// screen rides the JS !screen leg — C5); the RESULT carries the
// rounded pair object (left/top — the i64 carrier hides the
// signed zero — the C3 quirk RECORDED, not fixed).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_position_at_center(
    spec: &TraceSpec,
) -> Verdict {
    let width = f_f64(&spec.call, "width");
    let height = f_f64(&spec.call, "height");
    let screen = match spec.call.get("screen") {
        None | Some(Value::Null) => None,
        Some(v) => Some(ScreenAvail {
            avail_left: f_f64_at(v, "avail_left"),
            avail_width: f_f64_at(v, "avail_width"),
            avail_top: f_f64_at(v, "avail_top"),
            avail_height: f_f64_at(v, "avail_height"),
        }),
    };
    let out = position_at_center(width, height, screen);
    let result = match out {
        Some(p) => serde_json::json!({ "left": p.left, "top": p.top }),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1783 baseWindow wiring — the XPCOM chain as the SINGLE
// seam call (the startup.rs:205 precedent); the window forwards
// VERBATIM (the leg carries it as DATA — the BW4/security pin);
// the RESULT carries the opaque answer VERBATIM (BW1 — the port
// neither inspects nor wraps it; the seam runs EXACTLY ONCE —
// BW3).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_base_window(spec: &TraceSpec) -> Verdict {
    let window = f_str(&spec.call, "window");
    let answer = f_str(&spec.call, "answer");
    let legs = new_legs();
    let out = base_window(window.as_str(), {
        let l = legs.clone();
        let a = answer;
        move |w: &str| {
            l.borrow_mut().push(format!("query_base_window:{}", w));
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
// the Q1789 failureText wiring — the selection TREE (blocked >
// parental > canceled/default — the F5/F6 order); the blocked leg
// returns the host-precomputed text with ZERO closure calls (F1/
// F8); the download_string leg carries the VERBATIM id (F10) and
// the closure answer rides the wire-owned L({id}) form (the
// localized lookup is host-side — the id propagation rides BOTH
// the leg and the result).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_failure_text(spec: &TraceSpec) -> Verdict {
    let is_blocked = f_bool(&spec.call, "is_blocked");
    let blocked_text = f_str(&spec.call, "blocked_text");
    let because_parental = f_bool(&spec.call, "because_parental");
    let canceled = f_bool(&spec.call, "canceled");
    let legs = new_legs();
    let out = failure_text(is_blocked, blocked_text, because_parental, canceled, {
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("download_string:{}", id));
            format!("L({})", id)
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1793 isUrlbarOnly wiring — the IDENTITY field read (both
// values; the domain is the full boolean state space — the bin's
// exhaustive pin). NO seam (the field read is port-side). The
// bin cites the STALE early-batch queue number (Q1762) — the
// CURRENT row is Q1793 (RECORDED, not fixed — the early-batch
// files are FROZEN).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_is_urlbar_only(spec: &TraceSpec) -> Verdict {
    let urlbar_only = f_bool(&spec.call, "urlbar_only");
    let out = is_urlbar_only(urlbar_only);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1794 userContextId wiring — the IDENTITY field read (the
// field is ALWAYS a JS number: init 0 + the typeof-guard — UC1/
// UC2; NO narrowing assumption). The json_f64 normalization
// aligns the integral lexicals (the b168 now precedent — the 0.0
// cell rides 0). The bin's lifecycle pins (UC3) ride the bin side
// (the host-state model); the trace carries the JSON-representable
// domain only.
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_user_context_id(
    spec: &TraceSpec,
) -> Verdict {
    let v = f_f64(&spec.call, "user_context_id");
    let out = user_context_id(v);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1800 onViewClose wiring — the single delegation (the hook
// calls the guarded close EXACTLY ONCE per invocation — no
// coalescing at this position; the deferral belongs to the seam
// target). NO return value (the RESULT rides null). The bin cites
// the STALE early-batch queue number (Q1769) — the CURRENT row is
// Q1800 (RECORDED, not fixed).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_on_view_close(spec: &TraceSpec) -> Verdict {
    let legs = new_legs();
    on_view_close({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("close_unless_navigating".to_string());
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q1817 shortenSpaceName wiring — the pure truncation (NO
// seam — the host-side segmentation result rides the call as the
// units array); the passthrough returns the ORIGINAL string (S6 —
// NOT the join); the RESULT carries the U+2026 ELLIPSIS (the
// port-owned escape — the wire NEVER writes the literal; the JSON
// \u2026 escape keeps the trace PURE ASCII — S5/W3).
// ================================================================

pub(in crate::host::equivalence) fn wire_little_window_shorten_space_name(
    spec: &TraceSpec,
) -> Verdict {
    let original = f_str(&spec.call, "original");
    let units = f_str_array(&spec.call, "units");
    let out = shorten_space_name(&original, &units);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
