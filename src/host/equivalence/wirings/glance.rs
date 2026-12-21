// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The GLANCE family wirings — slices 1-3 of the
//! ZenGlanceManager.mjs family (the largest uncovered family,
//! 86 DONE ports). Slice 1: the PURE animation-math cluster —
//! easeOutCubic Q1242 + springEase Q1243 (manager_easing) and
//! settling Q1247 + sampleAt Q1248 + calculateDistance Q1249
//! (manager_spring). Slice 2: the seam-heavy producers —
//! openingVisualDuration Q1244, openingSpring Q1245,
//! softenSettle Q1246. Slice 3: the manager_accessors cluster —
//! the state accessors and the command-set dispatcher (Q1206 /
//! Q1213 / Q1214 / Q1215 / Q1216 / Q1229 / Q1237 / Q1252 /
//! Q1254 / Q1255 / Q1273 / Q1281 / Q1293 / Q1297 / Q1300).
//! The PURE ports carry NO legs (the absence IS the witness);
//! the seam ports record the fired legs in order (the
//! name:value colon convention).
//!
//! FLOAT CONVENTION (the json_f64 house rule): integer-valued
//! f64 results ride as JSON INTEGERS; non-integer results ride
//! full-precision decimals (the IEEE double round-trip); NaN
//! results ride null (the serde_json From<f64> maps NaN to
//! Null). A NaN INPUT rides JSON null — the wire reads it as
//! Option<f64> and maps None to f64::NAN (the trace-side
//! convention of slice 1; the host state never fabricates
//! the spring samples — they ride the call).
//!
//! SLICE-3 CARRIER CONVENTIONS (recorded): the GlanceNode
//! identity tag renders {"identity": N}; null and undefined
//! fold into null (the carrier model draws no distinction).
//! The store_original_position ERR side rides the typed-error
//! tag {"error": "store_original_position"} — the JS TypeError
//! engine message is NOT observed in source and NOT fabricated.
//! The mutation side observes the FINAL record member via the
//! field_final wrapper (the spaces.rs precedent — the helper
//! is shared, visibility-only change).

use serde_json::Value;

use crate::zen::common::spring_ops::SpringProgressSample;
use crate::zen::glance::manager_accessors::{
    can_close_glance, check_permit_unload, clear_container_styles, current_browser,
    current_parent_tab, current_tab, detached_browser, get_focused_tab, get_tab_or_glance_child,
    handle_main_command_set, is_glance_enabled_for_search, is_valid_glance_url,
    last_link_click_data, remove_parent_background, store_original_position, DetachedGlanceHost,
    GlanceEntry, GlanceNode, GlanceOriginalPosition, GlancePositionRecord, LastLinkClickDataStore,
    LinkClickDataPayload,
};
use crate::zen::glance::manager_easing::{ease_out_cubic, spring_ease};
use crate::zen::glance::manager_spring::{
    calculate_distance, opening_spring, opening_visual_duration, sample_at, settling,
    soften_settle, SpringSample,
};

use super::spaces::field_final_delta;
use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};

/// The Q1242 ease_out_cubic wiring — the sixth-power ease-out:
/// `1 - Math.pow(1 - t, 6)` — the name says "Cubic" but the
/// OBSERVED exponent is 6 (recorded in the port docs; the name
/// is NOT "fixed"). Result: the float answer (json_f64).
pub(in crate::host::equivalence) fn wire_manager_easing_ease_out_cubic(
    spec: &TraceSpec,
) -> Verdict {
    let t: f64 = serde_json::from_value(spec.call["t"].clone())
        .expect("the ease_out_cubic trace carries the t operand");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(ease_out_cubic(t))),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1243 spring_ease wiring — the spring-sample lookup:
/// `spring[Math.round(x * (spring.length - 1))]` — the samples
/// are the INJECTED host state (they ride the call, never
/// fabricated); Math.round = floor(x + 0.5) (Math.round(-0.5) =
/// -0.0 — index-equivalent to 0); an out-of-range or NaN index
/// yields undefined — the port models None (null); the empty
/// spring gives length - 1 = -1 WITHOUT a usize underflow.
/// Result: the sample or null.
pub(in crate::host::equivalence) fn wire_manager_easing_spring_ease(spec: &TraceSpec) -> Verdict {
    let spring: Vec<f64> = serde_json::from_value(spec.call["spring"].clone())
        .expect("the spring_ease trace carries the spring samples");
    // The NaN x rides JSON null (the trace-side convention).
    let x: f64 = serde_json::from_value::<Option<f64>>(spec.call["x"].clone())
        .expect("the spring_ease trace carries the x operand (null = NaN)")
        .unwrap_or(f64::NAN);
    let answer_json = match spring_ease(&spring, x) {
        Some(sample) => json_f64(sample),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1247 settling wiring — the smoothstep settle-softening:
/// t^2(3 − 2t) over the ramp [arrival − blend, arrival + blend];
/// t = min(1, max(0, (position − (arrival − blend)) / (2 *
/// blend))) — the captured arrival/blend become parameters (the
/// in-file arrow-function model). JS Math.min/max PROPAGATE NaN
/// while Rust clamp would PANIC — the port's explicit NaN guard
/// keeps the JS semantics. A NaN position rides JSON null.
/// Result: the float answer (NaN rides null).
pub(in crate::host::equivalence) fn wire_manager_spring_settling(spec: &TraceSpec) -> Verdict {
    let position: f64 = serde_json::from_value::<Option<f64>>(spec.call["position"].clone())
        .expect("the settling trace carries the position (null = NaN)")
        .unwrap_or(f64::NAN);
    let arrival: f64 = serde_json::from_value(spec.call["arrival"].clone())
        .expect("the settling trace carries the arrival");
    let blend: f64 = serde_json::from_value(spec.call["blend"].clone())
        .expect("the settling trace carries the blend");
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json_f64(settling(position, arrival, blend)),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1248 sample_at wiring — the linear interpolation with
/// the JS indexing semantics: values[low] + (values[high] −
/// values[low]) * (index − low); low = floor(index); high =
/// min(length − 1, low + 1); an out-of-range or NaN index yields
/// undefined — the arithmetic consumer turns it into NaN (the
/// js_index guard). A NaN index rides JSON null. Result: the
/// float answer (NaN rides null).
pub(in crate::host::equivalence) fn wire_manager_spring_sample_at(spec: &TraceSpec) -> Verdict {
    let values: Vec<f64> = serde_json::from_value(spec.call["values"].clone())
        .expect("the sample_at trace carries the values table");
    let index: f64 = serde_json::from_value::<Option<f64>>(spec.call["index"].clone())
        .expect("the sample_at trace carries the index (null = NaN)")
        .unwrap_or(f64::NAN);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(sample_at(&values, index))),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1249 calculate_distance wiring — the Euclidean distance:
/// sqrt(dx^2 + dy^2); the position objects carry {x, y, width,
/// height} at the caller but ONLY .x/.y are read here (the
/// parameters decompose to scalars — the hash2/px-py
/// convention). Math.sqrt is correctly rounded per ECMA-262 —
/// the Rust sqrt matches bit-for-bit for the pinned domain.
/// Result: the float answer.
pub(in crate::host::equivalence) fn wire_manager_spring_calculate_distance(
    spec: &TraceSpec,
) -> Verdict {
    let start_x: f64 = serde_json::from_value(spec.call["start_x"].clone())
        .expect("the calculate_distance trace carries the start x");
    let start_y: f64 = serde_json::from_value(spec.call["start_y"].clone())
        .expect("the calculate_distance trace carries the start y");
    let end_x: f64 = serde_json::from_value(spec.call["end_x"].clone())
        .expect("the calculate_distance trace carries the end x");
    let end_y: f64 = serde_json::from_value(spec.call["end_y"].clone())
        .expect("the calculate_distance trace carries the end y");
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json_f64(calculate_distance(start_x, start_y, end_x, end_y)),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1244 opening_visual_duration wiring — the private
/// getter over the ALREADY ported springVisualDuration seam
/// (Q0791): the springProgress closure is called ONCE with
/// (1000, 0.2) — the VERBATIM GLANCE_OPEN_BOUNCE; the leg
/// records the call (name:duration:bounce — the Rust Display
/// float form); the result is the RATIO arithmetic
/// (duration / (sample duration / 1000) — the dyadic fixture
/// durations keep it EXACT). Legs: the seam call.
pub(in crate::host::equivalence) fn wire_manager_spring_opening_visual_duration(
    spec: &TraceSpec,
) -> Verdict {
    let glance_animation_duration: f64 =
        serde_json::from_value(spec.call["glance_animation_duration"].clone())
            .expect("the opening_visual_duration trace carries the animation duration");
    let sample_duration: f64 = serde_json::from_value(spec.call["sample_duration"].clone())
        .expect("the opening_visual_duration trace carries the sample duration");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = opening_visual_duration(glance_animation_duration, |d, b| {
        legs.borrow_mut().push(format!("spring_progress:{d}:{b}"));
        SpringProgressSample {
            duration: sample_duration,
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1245 opening_spring wiring — the private method over
/// the springProgress seam: the closure is called TWICE per
/// invocation (the P7a sequence — (1000, 0.2) FIRST inside
/// the openingVisualDuration getter, (ovd, 0.2) SECOND
/// direct); the legs record BOTH calls in order; the first
/// sample's progress is IGNORED (the duration-only adapter
/// consumes .duration); the result render carries the
/// softened progress + the passthrough duration.
pub(in crate::host::equivalence) fn wire_manager_spring_opening_spring(
    spec: &TraceSpec,
) -> Verdict {
    let glance_animation_duration: f64 =
        serde_json::from_value(spec.call["glance_animation_duration"].clone())
            .expect("the opening_spring trace carries the animation duration");
    let first_progress: Vec<f64> = serde_json::from_value(spec.call["first_progress"].clone())
        .expect("the opening_spring trace carries the first sample progress");
    let first_duration: f64 = serde_json::from_value(spec.call["first_duration"].clone())
        .expect("the opening_spring trace carries the first sample duration");
    let second_progress: Vec<f64> = serde_json::from_value(spec.call["second_progress"].clone())
        .expect("the opening_spring trace carries the second sample progress");
    let second_duration: f64 = serde_json::from_value(spec.call["second_duration"].clone())
        .expect("the opening_spring trace carries the second sample duration");
    let counter = std::cell::RefCell::new(0usize);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = opening_spring(glance_animation_duration, |d, b| {
        let idx = *counter.borrow();
        *counter.borrow_mut() += 1;
        legs.borrow_mut().push(format!("spring_progress:{d}:{b}"));
        let (progress, duration) = if idx == 0 {
            (&first_progress, first_duration)
        } else {
            (&second_progress, second_duration)
        };
        SpringSample {
            progress: progress.clone(),
            duration,
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = serde_json::json!({
        "progress": answer.progress.iter().map(|&v| json_f64(v)).collect::<Vec<Value>>(),
        "duration": json_f64(answer.duration),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1246 soften_settle wiring — the settle replay: PURE
/// (NO legs — the absence IS the witness); the samples ride
/// the call (injected host state); the expected side for the
/// full-run cells is the step-by-step mirror (lesson 39);
/// the result render: the json_f64 array (the last element
/// FORCED to 1).
pub(in crate::host::equivalence) fn wire_manager_spring_soften_settle(spec: &TraceSpec) -> Verdict {
    let progress: Vec<f64> = serde_json::from_value(spec.call["progress"].clone())
        .expect("the soften_settle trace carries the progress samples");
    let answer = soften_settle(progress);
    let rendered = Value::Array(answer.iter().map(|&v| json_f64(v)).collect::<Vec<Value>>());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// ---------------------------------------------------------------- slice 3
// The manager_accessors cluster — the state accessors and the
// command-set dispatcher. Carrier conventions (recorded in the
// header): the GlanceNode identity tag renders {"identity": N};
// null and undefined fold into null.

/// Parse one glance-node carrier member ({"identity": N}).
fn parse_glance_node(value: &Value) -> GlanceNode {
    GlanceNode {
        identity: serde_json::from_value(value["identity"].clone())
            .expect("the accessors trace carries the node identity"),
    }
}

/// Parse an OPTIONAL glance-node carrier (null = the absent cell).
fn parse_optional_glance_node(value: &Value) -> Option<GlanceNode> {
    if value.is_null() {
        None
    } else {
        Some(parse_glance_node(value))
    }
}

/// Render an OPTIONAL glance-node carrier ({"identity": N} or null).
fn render_optional_glance_node(node: Option<GlanceNode>) -> Value {
    match node {
        Some(node) => serde_json::json!({"identity": node.identity}),
        None => Value::Null,
    }
}

/// Parse the OPTIONAL glance-map entry carrier (the three observed
/// members — the construction site always assigns all three).
fn parse_optional_glance_entry(value: &Value) -> Option<GlanceEntry> {
    if value.is_null() {
        None
    } else {
        Some(GlanceEntry {
            browser: parse_glance_node(&value["browser"]),
            tab: parse_glance_node(&value["tab"]),
            parent_tab: parse_glance_node(&value["parent_tab"]),
        })
    }
}

/// Parse the OPTIONAL detached host carrier (only the browser
/// member is read by the modeled unit).
fn parse_optional_detached_host(value: &Value) -> Option<DetachedGlanceHost> {
    if value.is_null() {
        None
    } else {
        Some(DetachedGlanceHost {
            browser: parse_glance_node(&value["browser"]),
        })
    }
}

/// The Q1206 detached_browser wiring — the getter
/// `this.#detached?.browser ?? null`: the ?? tail FOLDS
/// undefined into null (the carrier model draws no
/// null-vs-undefined distinction — recorded). PURE — NO legs.
pub(in crate::host::equivalence) fn wire_manager_accessors_detached_browser(
    spec: &TraceSpec,
) -> Verdict {
    let host = parse_optional_detached_host(&spec.call["host"]);
    let answer = detached_browser(host);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1214 current_browser wiring — the map lookup
/// `#glances.get(#currentGlanceID)?.browser` with the optional
/// chaining; a MISS yields undefined — folded into null. PURE.
pub(in crate::host::equivalence) fn wire_manager_accessors_current_browser(
    spec: &TraceSpec,
) -> Verdict {
    let entry = parse_optional_glance_entry(&spec.call["entry"]);
    let answer = current_browser(entry);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1215 currentTab wiring — the same lookup reading the
/// `tab` member. PURE.
pub(in crate::host::equivalence) fn wire_manager_accessors_current_tab(
    spec: &TraceSpec,
) -> Verdict {
    let entry = parse_optional_glance_entry(&spec.call["entry"]);
    let answer = current_tab(entry);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1216 currentParentTab wiring — the same lookup reading
/// the `parentTab` member. PURE.
pub(in crate::host::equivalence) fn wire_manager_accessors_current_parent_tab(
    spec: &TraceSpec,
) -> Verdict {
    let entry = parse_optional_glance_entry(&spec.call["entry"]);
    let answer = current_parent_tab(entry);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1213 handle_main_command_set wiring — the commandHandlers
/// table over the TWO VERBATIM ids; the CLOSE id branches on the
/// detached truthiness (the closeDetached vs the closeGlance with
/// the VERBATIM {onTabClose: true} options — the leg records the
/// options witness); the UNKNOWN id SKIPS the call (the absence
/// of the leg IS the witness). Void result — the null convention.
pub(in crate::host::equivalence) fn wire_manager_accessors_handle_main_command_set(
    spec: &TraceSpec,
) -> Verdict {
    let command_id: String = serde_json::from_value(spec.call["command_id"].clone())
        .expect("the handle_main_command_set trace carries the command id");
    let detached = parse_optional_detached_host(&spec.call["detached"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    handle_main_command_set(
        &command_id,
        detached,
        || legs.borrow_mut().push("close_detached_glance".to_string()),
        |options| {
            legs.borrow_mut().push(format!(
                "close_glance:on_tab_close={}",
                options.on_tab_close
            ));
        },
        || legs.borrow_mut().push("split_glance".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1293 getFocusedTab wiring — `aDir < 0 ? parentTab :
/// tab`: the NEGATIVE direction reads the parent tab, EVERYTHING
/// ELSE (zero included — the boundary) reads the current tab.
/// PURE.
pub(in crate::host::equivalence) fn wire_manager_accessors_get_focused_tab(
    spec: &TraceSpec,
) -> Verdict {
    let entry = parse_optional_glance_entry(&spec.call["entry"]);
    let a_dir: f64 = serde_json::from_value(spec.call["a_dir"].clone())
        .expect("the get_focused_tab trace carries the direction");
    let answer = get_focused_tab(entry, a_dir);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1297 getTabOrGlanceChild wiring — `tab?.glanceTab ||
/// tab`: the optional chaining SHORT-CIRCUITS on a nullish tab
/// (the lookup seam NEVER runs — the absence of the leg IS the
/// witness); the || chain falls back to the tab when the glance
/// child is falsy.
pub(in crate::host::equivalence) fn wire_manager_accessors_get_tab_or_glance_child(
    spec: &TraceSpec,
) -> Verdict {
    let tab = parse_optional_glance_node(&spec.call["tab"]);
    let glance_tab = parse_optional_glance_node(&spec.call["glance_tab"]);
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = get_tab_or_glance_child(tab, |_node| {
        legs.borrow_mut().push("glance_tab_of".to_string());
        glance_tab
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_optional_glance_node(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1229 last_link_click_data wiring — the pure field read.
/// The Initial payload renders the pinned-shape object with the
/// JS camelCase member names; the Injected payload rides the
/// opaque identity tag (model-level — recorded). PURE — NO legs.
pub(in crate::host::equivalence) fn wire_manager_accessors_last_link_click_data(
    spec: &TraceSpec,
) -> Verdict {
    let store = if matches!(&spec.call["field"], Value::String(field) if field == "initial") {
        LastLinkClickDataStore::new()
    } else {
        let injected: u64 = serde_json::from_value(spec.call["field"]["injected"].clone()).expect(
            "the last_link_click_data trace carries the initial marker or an injected object",
        );
        LastLinkClickDataStore {
            value: LinkClickDataPayload::Injected(injected),
        }
    };
    let answer = last_link_click_data(&store);
    let rendered = match answer {
        LinkClickDataPayload::Initial(data) => serde_json::json!({
            "clientX": json_f64(data.client_x),
            "clientY": json_f64(data.client_y),
            "height": json_f64(data.height),
            "width": json_f64(data.width),
        }),
        LinkClickDataPayload::Injected(identity) => serde_json::json!({"injected": identity}),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1237 store_original_position wiring — the DIRECT
/// dereference side: the HIT assigns the whole object (the
/// mutation observed via the field_final wrapper — the FINAL
/// record member state); the MISS throws the TypeError — the
/// engine message NOT observed in source, the harness renders
/// the typed-error tag (the convention recorded in the trace
/// js_origin texts).
pub(in crate::host::equivalence) fn wire_manager_accessors_store_original_position(
    spec: &TraceSpec,
) -> Verdict {
    let entry_present = !spec.call["entry"].is_null();
    let mut record = entry_present.then(GlancePositionRecord::default);
    let position = GlanceOriginalPosition {
        identity: serde_json::from_value(spec.call["position"]["identity"].clone())
            .expect("the store_original_position trace carries the position identity"),
    };
    let outcome = store_original_position(record.as_mut(), position);
    let actual = match &record {
        Some(record) => match record.original_position {
            Some(position) => serde_json::json!({"identity": position.identity}),
            None => Value::Null,
        },
        None => Value::Null,
    };
    let observed_result = match outcome {
        Ok(()) => Value::Null,
        Err(_) => serde_json::json!({"error": "store_original_position"}),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed_result),
        field_final_delta(spec.expected.field_final.as_ref(), actual),
    ]))
}

/// The Q1254 can_close_glance wiring — the negation of the
/// blocked-legs || chain over FOUR manager fields (all host
/// inputs — no seams); the currentBrowser carrier is Option<u64>
/// — the value NEVER read, only the presence; the onTabClose
/// flag SKIPS the two animating legs. PURE.
pub(in crate::host::equivalence) fn wire_manager_accessors_can_close_glance(
    spec: &TraceSpec,
) -> Verdict {
    let animating: bool = serde_json::from_value(spec.call["animating"].clone())
        .expect("the can_close_glance trace carries the animating flag");
    let current_browser: Option<u64> = serde_json::from_value(spec.call["current_browser"].clone())
        .expect("the can_close_glance trace carries the browser carrier or null");
    let animating_open: bool = serde_json::from_value(spec.call["animating_open"].clone())
        .expect("the can_close_glance trace carries the animatingOpen flag");
    let during_opening: bool = serde_json::from_value(spec.call["during_opening"].clone())
        .expect("the can_close_glance trace carries the duringOpening flag");
    let on_tab_close: bool = serde_json::from_value(spec.call["on_tab_close"].clone())
        .expect("the can_close_glance trace carries the onTabClose flag");
    let answer = can_close_glance(
        animating,
        current_browser,
        animating_open,
        during_opening,
        on_tab_close,
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1255 check_permit_unload wiring — the documented
/// forwarding: the FFI call AND the destructuring resolve
/// host-side; the seam IS the resolved permitUnload field.
pub(in crate::host::equivalence) fn wire_manager_accessors_check_permit_unload(
    spec: &TraceSpec,
) -> Verdict {
    let permit: bool = serde_json::from_value(spec.call["permit"].clone())
        .expect("the check_permit_unload trace carries the resolved field");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = check_permit_unload(|| {
        legs.borrow_mut().push("permit_unload".to_string());
        permit
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1252 clear_container_styles wiring — the probe P3 ORDER
/// witness: read -> remove -> write; the VERBATIM attribute name
/// "style" (the removeAttribute leg); the inset RESTORED to the
/// read value (the same string flows back). Void result.
pub(in crate::host::equivalence) fn wire_manager_accessors_clear_container_styles(
    spec: &TraceSpec,
) -> Verdict {
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the clear_container_styles trace carries the container handle");
    let inset: String = serde_json::from_value(spec.call["inset"].clone())
        .expect("the clear_container_styles trace carries the inset string");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    clear_container_styles(
        container,
        |_container| {
            legs.borrow_mut().push("read_inset".to_string());
            inset.clone()
        },
        |_container, attr| {
            legs.borrow_mut().push(format!("remove_attribute:{attr}"));
        },
        |_container, value| {
            legs.borrow_mut().push(format!("write_inset:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1273 remove_parent_background wiring — the guard
/// SHORT-CIRCUITS (guard false — the classList seam NEVER runs,
/// the absence of the leg IS the witness); the VERBATIM class
/// name "zen-glance-background" (hyphenated). Void result.
pub(in crate::host::equivalence) fn wire_manager_accessors_remove_parent_background(
    spec: &TraceSpec,
) -> Verdict {
    let parent_has_browser: bool = serde_json::from_value(spec.call["parent_has_browser"].clone())
        .expect("the remove_parent_background trace carries the guard flag");
    let browser_container: u64 = serde_json::from_value(spec.call["browser_container"].clone())
        .expect("the remove_parent_background trace carries the container handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    remove_parent_background(
        parent_has_browser,
        browser_container,
        |_container, class| {
            legs.borrow_mut().push(format!("class_list_remove:{class}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1281 is_valid_glance_url wiring — the || chain with the
/// THREE VERBATIM scheme literals; the P5 quirk: "http" is a
/// PREFIX of "https" — the first leg already matches https URLs.
/// A pure string predicate — NO legs.
pub(in crate::host::equivalence) fn wire_manager_accessors_is_valid_glance_url(
    spec: &TraceSpec,
) -> Verdict {
    let url_spec: String = serde_json::from_value(spec.call["url_spec"].clone())
        .expect("the is_valid_glance_url trace carries the url spec");
    let answer = is_valid_glance_url(&url_spec);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q1300 is_glance_enabled_for_search wiring — the pref seam
/// receives the VERBATIM pref name AND the VERBATIM default true
/// (the leg records both — the P6 witness); the Services.prefs
/// resolution is host-side (the resolved value rides the result,
/// not the leg).
pub(in crate::host::equivalence) fn wire_manager_accessors_is_glance_enabled_for_search(
    spec: &TraceSpec,
) -> Verdict {
    let pref_value: bool = serde_json::from_value(spec.call["pref_value"].clone())
        .expect("the is_glance_enabled_for_search trace carries the resolved pref value");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = is_glance_enabled_for_search(|name, default| {
        legs.borrow_mut()
            .push(format!("get_bool_pref:{name}:{default}"));
        pref_value
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
