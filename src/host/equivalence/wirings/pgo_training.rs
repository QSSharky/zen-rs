// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B168: the ZenPGOTraining.sys.mjs family wiring (pgo) ---
// --- (INTEGRATION-168 slice 1 — TWELVE pub free-function ports of
// --- src/zen/common/pgo_training.rs: log Q0876 (:26) + trainingPages
// --- Q0878 (:300) + accent Q0879 (:10) + now Q0887 (:53) + command
// --- Q0895 (:66) + page Q0897 (:33) + toggleCompactMode Q0898 (:88)
// --- + enterCompactMode Q0899 (:105) + leaveCompactMode Q0900 (:121)
// --- + topBrowsingContext Q0910 (:138) + boost Q0912 (:236) +
// --- clearBoost Q0913 (:188)). NEW family file; the family DONE
// --- tier is TWELVE — this slice CLOSES the tier (the 27 NS rows
// --- stay layer 5, UNTOUCHED). The wires import the common module
// --- by FULL path (crate::zen::common::...) — the twin-collision
// --- names log / page / command carry the B121/B172 precedent (the
// --- pinned_tab_manager.rs:77 note: the pgo `log` is NOT flat
// --- re-exported at the zen:: level). The witness contract = the
// --- ELEVEN port-phase bins (tests/zen_pgo_training_*_tests.rs x9 +
// --- tests/zen_common_log_tests.rs + tests/zen_common_training_
// --- pages_tests.rs — they ARE the contract table); the page port
// --- has NO bin (the port body + the JS citation carry its
// --- contract). The generator pins the replica against the bins
// --- (37 pins) and the emitted cells cross-check it (31). The
// --- wires call the REAL ports with the seam closures recording
// --- the leg sequences in the PORT's call order (the B223+
// --- pattern).
// ---
// --- The leg conventions (the b102-b117 house style — colon-
// --- joined; EVERY seam call rides a leg): the seam names (dump /
// --- performance_now / top_chain / get_element_by_id:{id} /
// --- do_command:{handle} / event:{topic} / toggle / settle:{ms} —
// --- the settle legs carry the VERBATIM 6, JS :513/:515). The
// --- boost/clear MIRROR observables ride the final-state token
// --- final:{data}:{rotation}:{inverted} (the library.rs
// --- keeping_final precedent — the post-call state snapshot; the
// --- guard cases record the UNTOUCHED mirror — probe B1/C1).
// ---
// --- The boost/clear RESULT carries the port's written-state
// --- return (the B361 step precedent — the transient values;
// --- None on the guard): the transient boost values are CLEARED
// --- by the :514 delegation before the final settle (probe B6 —
// --- RECORDED, not fixed: the final state is always the cleared
// --- one). The state JSON keys are the RUST struct field names
// --- (the harness compares the RUST observable — ZenBoostsState
// --- has no serde, the wire builds the json! by hand — the
// --- boosts_editor SetDotPosWritten precedent). The log RESULT
// --- carries the dumped template (the port's sole observable
// --- output — the prefix + message + trailing newline).
// ---
// --- The f64 discipline: the now port forwards the f64 bits
// --- exactly — the json_f64 normalization aligns the integral
// --- lexicals (the trace carries the INTEGER form — JSON.stringify
// --- convention; the 0.0 cell rides 0). The accent pack is u32
// --- honesty (the packed nscolor exceeds i32::MAX — probe C7).
// ---
// --- The training_pages QUIRK (probe T11 — the B342
// --- trim-divergence class — RECORDED in the bin, NOT traced): the
// --- JS trim set trims ZWNBSP (U+FEFF) but NOT NEL (U+0085); the
// --- Rust .trim() mirror is the OPPOSITE — the cells stay ASCII
// --- (the trace format carries no such literal). The page port's
// --- negative-index branch (idx < 0 -> None — the Rust/JS
// --- undefined agreement) rides its own cell.

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{
    accent, boost, clear_boost, command, enter_compact_mode, leave_compact_mode, log, now, page,
    toggle_compact_mode, top_browsing_context, training_pages, ZenBoostsState,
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

fn f_str_raw(v: &Value) -> String {
    v.as_str()
        .unwrap_or_else(|| panic!("the trace carries the string entry"))
        .to_string()
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

fn f_u32(call: &Value, key: &str) -> u32 {
    call[key]
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or_else(|| panic!("the trace carries the u32 fact {key}"))
}

fn f_u32_raw(v: &Value) -> u32 {
    v.as_u64()
        .and_then(|x| u32::try_from(x).ok())
        .unwrap_or_else(|| panic!("the trace carries the u32 entry"))
}

fn f_i32_at(v: &Value, key: &str) -> i32 {
    v[key]
        .as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .unwrap_or_else(|| panic!("the trace carries the i32 fact {key}"))
}

fn f_usize(call: &Value, key: &str) -> usize {
    call[key]
        .as_u64()
        .and_then(|x| usize::try_from(x).ok())
        .unwrap_or_else(|| panic!("the trace carries the usize fact {key}"))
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

/// The optional u64 handle fact (null OR absent → None — the
/// command element / the top-context handle).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the u64 handle")),
        ),
    }
}

/// The Rust-style bool rendering for the leg strings.
fn rb(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

/// The initial boost-mirror state from the call facts (the wire
/// owns the &mut mirror; the port writes it — probe B1/C1).
fn state_from_call(call: &Value) -> ZenBoostsState {
    let s = &call["state"];
    ZenBoostsState {
        zen_boosts_data: f_u32(s, "zen_boosts_data"),
        zen_boosts_complementary_rotation: f_i32_at(s, "zen_boosts_complementary_rotation"),
        is_zen_boosts_inverted: f_bool(s, "is_zen_boosts_inverted"),
    }
}

/// The written-state return as JSON (the RUST struct field names —
/// the json! build, no serde on the struct — the boosts_editor
/// SetDotPosWritten precedent).
fn state_value(s: &ZenBoostsState) -> Value {
    serde_json::json!({
        "zen_boosts_data": s.zen_boosts_data,
        "zen_boosts_complementary_rotation": s.zen_boosts_complementary_rotation,
        "is_zen_boosts_inverted": s.is_zen_boosts_inverted,
    })
}

/// The post-call mirror snapshot leg (the library.rs
/// keeping_final precedent — the guard cases record the UNTOUCHED
/// mirror, probe B1/C1).
fn final_leg(s: &ZenBoostsState) -> String {
    format!(
        "final:{}:{}:{}",
        s.zen_boosts_data,
        s.zen_boosts_complementary_rotation,
        rb(s.is_zen_boosts_inverted)
    )
}

// ================================================================
// the Q0876 log wiring — the template between the pinned prefix
// and the trailing newline rides the RESULT (the dump seam's
// argument — the port's sole observable output); the dump leg
// fires exactly once (probe: the prefix_and_suffix_pin contract).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_log(spec: &TraceSpec) -> Verdict {
    let message = f_str(&spec.call, "message");
    let legs = new_legs();
    let dumped = Rc::new(RefCell::new(String::new()));
    log(&message, {
        let l = legs.clone();
        let d = dumped.clone();
        move |dump_str: String| {
            *d.borrow_mut() = dump_str;
            l.borrow_mut().push("dump".to_string())
        }
    });
    let dumped_str = dumped.borrow().clone();
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(dumped_str)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0879 accent wiring — the nscolor pack as a PURE function
// (no seam): the RESULT carries the packed u32 (the single-triple
// form) OR the three BOOST_ACCENTS literals (the triples form —
// the unit_boost_accents_match_source_values contract).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_accent(spec: &TraceSpec) -> Verdict {
    let result = if let Some(triples) = spec.call.get("triples").and_then(|v| v.as_array()) {
        let mut packed = Vec::new();
        for t in triples {
            packed.push(Value::from(accent(
                f_u32_raw(&t[0]),
                f_u32_raw(&t[1]),
                f_u32_raw(&t[2]),
                f_u32_raw(&t[3]),
            )));
        }
        Value::Array(packed)
    } else {
        Value::from(accent(
            f_u32(&spec.call, "r"),
            f_u32(&spec.call, "g"),
            f_u32(&spec.call, "b"),
            f_u32(&spec.call, "contrast"),
        ))
    };
    let legs = new_legs();
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0878 trainingPages wiring — the split/trim/filter pipeline
// as a PURE function (the env read rides the HOST seam — the port
// owns the pipeline): the RESULT carries the URL array (the order
// and the duplicates kept — probe T10; the zero-truthy "0"
// SURVIVES — probe T9).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_training_pages(spec: &TraceSpec) -> Verdict {
    let raw = f_str(&spec.call, "raw");
    let urls = training_pages(&raw);
    let result = Value::Array(urls.into_iter().map(Value::String).collect());
    let legs = new_legs();
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0897 page wiring — the pages[i % len] selector as a PURE
// function (the leading-# convention DROPPED — B171): the RESULT
// carries the selected URL (None = the empty list OR the negative
// remainder — the idx < 0 branch; the JS undefined agreement).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_page(spec: &TraceSpec) -> Verdict {
    let pages: Vec<String> = spec.call["pages"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the pages array"))
        .iter()
        .map(f_str_raw)
        .collect();
    let i = f_i64(&spec.call, "i");
    let result = match page(&pages, i) {
        None => Value::Null,
        Some(s) => Value::String(s.clone()),
    };
    let legs = new_legs();
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0887 now wiring — the pure f64 forwarder (the window +
// performance resolution rides the HOST seam — probe P1): the
// clock read leg fires exactly once; the RESULT carries the
// forwarded value (the json_f64 normalization — the integral
// lexicals take the INTEGER form; the 0.0 cell rides 0).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_now(spec: &TraceSpec) -> Verdict {
    let value = f_f64(&spec.call, "value");
    let legs = new_legs();
    let out = now({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("performance_now".to_string());
            value
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(out)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0895 command wiring — the optional chain IS port-side
// logic (probe P2 witness): the get leg carries the id the PORT
// passed (the passthrough observable — probe unit_id_passthrough);
// the do_command leg runs ONLY when the element is present (the
// NULL element SKIPS it entirely); unit result.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_command(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let element = f_opt_u64(&spec.call, "element");
    let legs = new_legs();
    command(
        &id,
        {
            let l = legs.clone();
            move |seen_id: &str| {
                l.borrow_mut()
                    .push(format!("get_element_by_id:{}", seen_id));
                element
            }
        },
        {
            let l = legs.clone();
            move |h: u64| l.borrow_mut().push(format!("do_command:{}", h))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0898 toggleCompactMode wiring — the TWO-LEG order (probe
// P3 witness: the event leg FIRST — the VERBATIM topic
// "ZenCompactMode:Toggled" rides the leg — DISTINCT from the B202
// "ZenCompactMode:LayoutUpdate"; the toggle leg SECOND; the await
// is host-side); unit result.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_toggle_compact_mode(
    spec: &TraceSpec,
) -> Verdict {
    let legs = new_legs();
    toggle_compact_mode(
        {
            let l = legs.clone();
            move |t: &str| l.borrow_mut().push(format!("event:{}", t))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("toggle".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0899 enterCompactMode wiring — the NEGATION guard (probe
// E1/E2 — the mirror of Q0900): preference FALSE admits the
// toggle leg; TRUE holds it (the seam NEVER runs); unit result.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_enter_compact_mode(
    spec: &TraceSpec,
) -> Verdict {
    let preference = f_bool(&spec.call, "preference");
    let legs = new_legs();
    enter_compact_mode(preference, {
        let l = legs.clone();
        move || l.borrow_mut().push("toggle".to_string())
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0900 leaveCompactMode wiring — the POSITIVE guard (probe
// P5 — the mirror of Q0899): preference TRUE admits the toggle
// leg (leaving compact mode); FALSE holds it; unit result.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_leave_compact_mode(
    spec: &TraceSpec,
) -> Verdict {
    let preference = f_bool(&spec.call, "preference");
    let legs = new_legs();
    leave_compact_mode(preference, {
        let l = legs.clone();
        move || l.borrow_mut().push("toggle".to_string())
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0910 topBrowsingContext wiring — the chain + ?? null
// fallback resolve HOST-side (the seam IS the resolved Option —
// probe P6): the chain-read leg fires exactly once; the RESULT
// carries the handle (None = null; the handle 0 is SOME — no
// falsy quirk).
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_top_browsing_context(
    spec: &TraceSpec,
) -> Verdict {
    let top = f_opt_u64(&spec.call, "top");
    let legs = new_legs();
    let out = top_browsing_context({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("top_chain".to_string());
            top
        }
    });
    let legs = legs.borrow().clone();
    let result = match out {
        None => Value::Null,
        Some(h) => Value::from(h),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0912 boost wiring — the guard skips the writes AND both
// settle legs AND the delegation (probe B1 — the mirror stays
// UNTOUCHED); otherwise the three writes (:510-512 — the accent
// BOOST_ACCENTS[i % 3], the rotation (i * 37) % 360, the
// inversion i % 2 === 1 — VERBATIM 3/37/360/2), the written-state
// return (the transient values — the B361 step precedent), the
// settle(6) x2 (VERBATIM 6 — the :514 delegation runs BETWEEN
// them and CLEARS the mirror — probe B6, RECORDED not fixed); the
// final-state leg snapshots the mirror AFTER the call.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_boost(spec: &TraceSpec) -> Verdict {
    let i = f_usize(&spec.call, "i");
    let has_bc = f_bool(&spec.call, "has_browsing_context");
    let mut state = state_from_call(&spec.call);
    let legs = new_legs();
    let written = boost(i, has_bc, &mut state, {
        let l = legs.clone();
        move |ms: i32| l.borrow_mut().push(format!("settle:{}", ms))
    });
    legs.borrow_mut().push(final_leg(&state));
    let legs = legs.borrow().clone();
    let result = match written {
        None => Value::Null,
        Some(s) => state_value(&s),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the Q0913 clearBoost wiring — the guard skips ALL THREE writes
// (probe C1 — the dirty mirror stays UNTOUCHED, the return None);
// otherwise the three unconditional writes (0/0/false — probe
// C5: no partial write path exists) and the return mirrors the
// writes (probe C3); the final-state leg snapshots the mirror
// AFTER the call.
// ================================================================

pub(in crate::host::equivalence) fn wire_pgo_training_clear_boost(spec: &TraceSpec) -> Verdict {
    let has_bc = f_bool(&spec.call, "has_browsing_context");
    let mut state = state_from_call(&spec.call);
    let legs = new_legs();
    let written = clear_boost(has_bc, &mut state);
    legs.borrow_mut().push(final_leg(&state));
    let legs = legs.borrow().clone();
    let result = match written {
        None => Value::Null,
        Some(s) => state_value(&s),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
