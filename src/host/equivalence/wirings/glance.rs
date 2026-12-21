// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The GLANCE family wirings — slices 1-17 of the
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
//! Slice 4: the link-click SETTER (Q1228 — the canonical name
//! lives in TWO modules, the B173/B169 audit contract) and the
//! FIRST lifecycle cluster (Q1204 / Q1217 / Q1218 / Q1223 /
//! Q1232). All six ports are VOID — the null result convention;
//! the setter carries NO seams (the mutation rides the
//! field_final wrapper — the shared spaces.rs helper).
//! Slice 5: the Q1278 lifecycle cluster (Q1258 / Q1268 /
//! Q1271 / Q1277 / Q1278) — five MORE void ports: the three
//! sequencers (seven / four / five legs in the fixed orders)
//! and the two event filters (the strict-equality guards;
//! the falsy-browser guard yields ZERO legs — the equality
//! never runs). Slice 6: the Q1295 lifecycle cluster
//! (Q1211 / Q1224 / Q1287 / Q1288 / Q1295) — the observer
//! setup, the overlay fill (the ONLY non-void port — the
//! three-field tuple), the IDENTICAL-BODY pinning pair (the
//! chain source: the FIELD vs the PARAMETER) and the
//! full-open preparation (nine legs in the fixed order).
//! Slice 7: the B221 lifecycle cluster (Q1210 / Q1222 /
//! Q1270 / Q1284 / Q1285) — five MORE void ports: the
//! lazy-pref setup, the new-tab configurator (the
//! conditional set behind the hasAttribute guard), the
//! glance-elements class sequencer, the tab-open delegation
//! (the None-url shape) and the opening finisher (seven
//! legs in the fixed order).
//! Slice 8: the B222 element-preview family (Q1238 /
//! Q1239 / Q1265 / Q1225 / Q1221) — five NON-void ports:
//! the preview factory (the PARENT handle), the guard pair
//! (the !elementData and the JS-truthiness variants — the
//! ZERO-leg witnesses; the pair difference: the map set),
//! the overlay cloner (the CONTAINER handle) and the
//! tab-options builder (the || empty-string fallback +
//! the eight-field tuple).
//! Slice 9: the B223 listener/event family (Q1205 / Q1219 /
//! Q1230 / Q1234 / Q1236) — the listener wiring, the
//! unload teardown guard (the 2/N cells), the load-allowance
//! guard (the BOOL result), the animation preparator and
//! the positioning setup (the f64 arithmetic pins).
//! Slice 10: the B224 open/delete lifecycle family (Q1260 /
//! Q1261 / Q1269 / Q1275 / Q1282) — the async converter
//! (the ORDERED await seam + the close-after-await quirk),
//! the deleter guard pair, the quick-opener flag pair (the
//! IMPORTANT order), the location opener (the optional
//! chain) and the predicate (the SIX-conjunct && chain
//! with the BOOL result).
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
    LinkClickDataInitial, LinkClickDataPayload,
};
use crate::zen::glance::manager_easing::{ease_out_cubic, spring_ease};
use crate::zen::glance::manager_lifecycle::{
    add_element_preview, animate_full_open, animate_glance_closing, animate_glance_opening,
    animate_overlay_buttons, animate_parent_background, animate_parent_background_close,
    animate_sidebar_buttons, close_glance, configure_glance_elements, configure_new_tab,
    create_browser_element, create_closing_data_from_original_position, create_detached_host,
    create_glance_data_from_bookmark, create_glance_preview_element, create_new_overlay_buttons,
    create_tab_options, delete_glance, fill_overlay, finalize_glance_closing,
    finalize_glance_opening, finish_opening_glance, get_element_preview_data,
    handle_confirmation_timeout, handle_element_preview, handle_zen_folder_pinning,
    handle_zen_folder_pinning_for_split, image_bitmap_to_object_url, init,
    insert_into_context_menu, is_activation_key_pressed, is_glance_load_allowed, manage_tab_close,
    observe, on_fullscreen_entered, on_location_change_open_glance, on_overlay_click, on_tab_close,
    on_unload, open_glance_for_bookmark, open_glance_for_search, open_glance_for_tab,
    prepare_glance_animation, prepare_glance_for_closing, prepare_tab_for_full_open,
    quick_close_glance, quick_open_glance, register_glance, reset_glance_state,
    reset_glance_states, set_animation_state, set_glance_states, setup_event_listeners,
    setup_glance_positioning, setup_observers, setup_preferences, should_open_tab_in_glance,
    split_glance, tab_domains_differ,
};
use crate::zen::glance::manager_link_click_set::last_link_click_data as set_last_link_click_data;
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

// ---------------------------------------------------------------- slice 4
// The link-click SETTER (Q1228) and the FIRST lifecycle cluster
// (Q1204 / Q1217 / Q1218 / Q1223 / Q1232). ALL SIX ports are
// VOID — the null result convention; the setter carries NO
// seams (its mutation rides the field_final wrapper — the
// shared spaces.rs helper).

/// Render a link-click payload (Initial — the camelCase pinned
/// zeros; Injected — the opaque identity tag — the slice-3
/// getter convention mirrored).
fn render_link_click_payload(payload: LinkClickDataPayload) -> Value {
    match payload {
        LinkClickDataPayload::Initial(data) => serde_json::json!({
            "clientX": json_f64(data.client_x),
            "clientY": json_f64(data.client_y),
            "height": json_f64(data.height),
            "width": json_f64(data.width),
        }),
        LinkClickDataPayload::Injected(identity) => serde_json::json!({"injected": identity}),
    }
}

/// Parse the payload carrier of the link-click setter trace
/// ("initial" marker — the pinned zeros; {"injected": N} —
/// the opaque tag; last-write-wins).
fn parse_link_click_payload(value: &Value) -> LinkClickDataPayload {
    if matches!(value, Value::String(marker) if marker == "initial") {
        LinkClickDataPayload::Initial(LinkClickDataInitial {
            client_x: 0.0,
            client_y: 0.0,
            height: 0.0,
            width: 0.0,
        })
    } else {
        let injected: u64 = serde_json::from_value(value["injected"].clone())
            .expect("the link-click setter trace carries the initial marker or an injected object");
        LinkClickDataPayload::Injected(injected)
    }
}

/// The Q1228 setter wiring — the single-slot host-state write
/// VERBATIM (probes S1/S2/S4/S5); the canonical name lives in
/// TWO modules (the B173/B169 audit contract) — the wire-
/// registry port field rides the MODULE-PREFIXED name. NO
/// seams — the mutation rides the field_final wrapper (the
/// shared spaces.rs helper). Void result.
pub(in crate::host::equivalence) fn wire_manager_link_click_set_last_link_click_data(
    spec: &TraceSpec,
) -> Verdict {
    let mut store = LastLinkClickDataStore::new();
    let data = parse_link_click_payload(&spec.call["data"]);
    set_last_link_click_data(&mut store, data);
    let actual = render_link_click_payload(store.value);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        field_final_delta(spec.expected.field_final.as_ref(), actual),
    ]))
}

/// The Q1204 init wiring — the bootstrap sequencer: FOUR
/// private setup legs in the FIXED order (probe P1a); exactly
/// four legs per call (probe P1b — no guards). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_init(spec: &TraceSpec) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    init(
        || legs.borrow_mut().push("setup_event_listeners".to_string()),
        || legs.borrow_mut().push("setup_preferences".to_string()),
        || legs.borrow_mut().push("setup_observers".to_string()),
        || {
            legs.borrow_mut()
                .push("insert_into_context_menu".to_string())
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1217 onOverlayClick wiring — the TWO boolean reads
/// are caller-side event decompositions; the ASYMMETRY
/// recorded (the first read EQUALITY, the second INEQUALITY —
/// probe P2c); the && gates the close; the seam receives the
/// VERBATIM true. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_on_overlay_click(
    spec: &TraceSpec,
) -> Verdict {
    let is_overlay_click: bool = serde_json::from_value(spec.call["is_overlay_click"].clone())
        .expect("the on_overlay_click trace carries the overlay read");
    let is_not_content_click: bool =
        serde_json::from_value(spec.call["is_not_content_click"].clone())
            .expect("the on_overlay_click trace carries the content read");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_overlay_click(is_overlay_click, is_not_content_click, |flag| {
        legs.borrow_mut()
            .push(format!("close_glance:on_tab_close={flag}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1218 observe wiring — the STRICT === comparison
/// against the VERBATIM topic (probe P3d: case-sensitive);
/// the subject parameter is DEAD (the quirk recorded — the
/// modeled port carries no subject). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_observe(spec: &TraceSpec) -> Verdict {
    let topic: String = serde_json::from_value(spec.call["topic"].clone())
        .expect("the observe trace carries the topic");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    observe(&topic, || legs.borrow_mut().push("on_unload".to_string()));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1223 registerGlance wiring — the map entry legs pin
/// the full order: the linked-browser read of the NEW tab
/// (probe P4b), the map-set (glance, tab, parent, browser),
/// then the current-id write (probe P4c — the set PRECEDES
/// the write). The linked-browser resolution is host-side.
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_register_glance(
    spec: &TraceSpec,
) -> Verdict {
    let new_tab: u64 = serde_json::from_value(spec.call["new_tab"].clone())
        .expect("the register_glance trace carries the new tab");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the register_glance trace carries the current tab");
    let glance_id: u64 = serde_json::from_value(spec.call["glance_id"].clone())
        .expect("the register_glance trace carries the glance id");
    let browser: u64 = serde_json::from_value(spec.call["linked_browser"].clone())
        .expect("the register_glance trace carries the injected browser handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    register_glance(
        new_tab,
        current_tab,
        glance_id,
        |tab| {
            legs.borrow_mut().push(format!("linked_browser_of:{tab}"));
            browser
        },
        |gid, tab, parent, br| {
            legs.borrow_mut()
                .push(format!("map_set:{gid}:{tab}:{parent}:{br}"));
        },
        |gid| {
            legs.borrow_mut()
                .push(format!("set_current_glance_id:{gid}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1232 setAnimationState wiring — the dual animation-flag
/// write: BOTH seams receive the SAME value (probe P5c) in
/// the FIXED order [animatingOpen, _animating] (probe P5d).
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_set_animation_state(
    spec: &TraceSpec,
) -> Verdict {
    let is_animating: bool = serde_json::from_value(spec.call["is_animating"].clone())
        .expect("the set_animation_state trace carries the flag");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    set_animation_state(
        is_animating,
        |flag| legs.borrow_mut().push(format!("set_animating_open:{flag}")),
        |flag| legs.borrow_mut().push(format!("set_animating:{flag}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------- slice 5
// The Q1278 lifecycle cluster (Q1258 / Q1268 / Q1271 /
// Q1277 / Q1278). ALL FIVE ports are VOID — the null result
// convention; the sequencers record their fixed leg orders,
// the event filters witness the guards through the ABSENCE
// of legs.

/// The Q1271 setGlanceStates wiring — the SEVEN legs in the
/// FIXED order (probe P1): the TWO parent linkedBrowser
/// flags, the TWO browser flags, the «zen-glance-selected»
/// attr, the fillOverlay delegation, the _visuallySelected
/// leg on the parent. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_set_glance_states(
    spec: &TraceSpec,
) -> Verdict {
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the set_glance_states trace carries the parent tab");
    let browser: u64 = serde_json::from_value(spec.call["browser"].clone())
        .expect("the set_glance_states trace carries the browser");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    set_glance_states(
        parent_tab,
        browser,
        |tab, flag, value| {
            legs.borrow_mut()
                .push(format!("set_parent_flag:{tab}:{flag}:{value}"));
        },
        |tab, flag, value| {
            legs.borrow_mut()
                .push(format!("set_browser_flag:{tab}:{flag}:{value}"));
        },
        |tab, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{tab}:{attr}:{value}"));
        },
        |tab| legs.borrow_mut().push(format!("fill_overlay:{tab}")),
        |tab, value| {
            legs.borrow_mut()
                .push(format!("set_visually_selected:{tab}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1268 resetGlanceState wiring — the FOUR legs: the
/// «glance-id» attr removal, the deleteGlance of the OLD id,
/// the NEW-id store, the duringOpening clear (probe P2). The
/// SINGULAR form — the PLURAL #resetGlanceStates is a
/// SEPARATE queue row. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_reset_glance_state(
    spec: &TraceSpec,
) -> Verdict {
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the reset_glance_state trace carries the parent tab");
    let current_glance_id: u64 = serde_json::from_value(spec.call["current_glance_id"].clone())
        .expect("the reset_glance_state trace carries the current glance id");
    let set_new_id: u64 = serde_json::from_value(spec.call["set_new_id"].clone())
        .expect("the reset_glance_state trace carries the new id");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    reset_glance_state(
        parent_tab,
        current_glance_id,
        set_new_id,
        |tab, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{tab}:{attr}"));
        },
        |gid| legs.borrow_mut().push(format!("delete_glance:{gid}")),
        |gid| legs.borrow_mut().push(format!("set_glance_id:{gid}")),
        |flag| legs.borrow_mut().push(format!("set_during_opening:{flag}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1258 prepareGlanceForClosing wiring — the FIVE legs:
/// the display leg FIRST («Critical: This line must not be
/// touched» — the VERBATIM «none»), the «glance-closing» /
/// «fade-out» attrs, the pointerEvents style, the
/// quickCloseGlance delegation with the VERBATIM option pair
/// (probe P3). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_prepare_glance_for_closing(
    spec: &TraceSpec,
) -> Verdict {
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the prepare_glance_for_closing trace carries the current tab");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the prepare_glance_for_closing trace carries the overlay");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    prepare_glance_for_closing(
        current_tab,
        overlay,
        |tab, prop, value| {
            legs.borrow_mut()
                .push(format!("set_style:{tab}:{prop}:{value}"));
        },
        |tab, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{tab}:{attr}:{value}"));
        },
        |just_animate_parent, clear_id| {
            legs.borrow_mut().push(format!(
                "quick_close_glance:{just_animate_parent}:{clear_id}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1277 onTabClose wiring — the STRICT target reference
/// equality (probe P4); the gate opens the closeGlance
/// delegation with the VERBATIM {onTabClose: true} literal.
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_on_tab_close(
    spec: &TraceSpec,
) -> Verdict {
    let event_target: u64 = serde_json::from_value(spec.call["event_target"].clone())
        .expect("the on_tab_close trace carries the event target");
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the on_tab_close trace carries the parent tab");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_tab_close(event_target, parent_tab, |flag| {
        legs.borrow_mut().push(format!("close_glance:{flag}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1278 onFullscreenEntered wiring — the browser-FALSY
/// guard FIRST (None — ZERO legs, the equality NEVER runs),
/// then the STRICT target equality, then the fullyOpenGlance
/// delegation (probe P5). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_on_fullscreen_entered(
    spec: &TraceSpec,
) -> Verdict {
    let event_target: u64 = serde_json::from_value(spec.call["event_target"].clone())
        .expect("the on_fullscreen_entered trace carries the event target");
    let browser: Option<u64> = serde_json::from_value(spec.call["browser"].clone())
        .expect("the on_fullscreen_entered trace carries the browser handle or null");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_fullscreen_entered(event_target, browser, || {
        legs.borrow_mut().push("fully_open_glance".to_string());
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------- slice 6
// The Q1295 lifecycle cluster (Q1211 / Q1224 / Q1287 /
// Q1288 / Q1295). FOUR ports are VOID; ONE (fill_overlay)
// carries the THREE-field tuple result; the pinning pair
// witnesses the chain-source difference (the FIELD vs the
// PARAMETER) through identical leg shapes.

/// The Q1211 setupObservers wiring — the TWO legs in the
/// FIXED order (probe P1): the app-observer on the VERBATIM
/// topic + the unload listener with the VERBATIM once option.
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_setup_observers(
    spec: &TraceSpec,
) -> Verdict {
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    setup_observers(
        |topic| legs.borrow_mut().push(format!("add_observer:{topic}")),
        |event, once| {
            legs.borrow_mut()
                .push(format!("add_unload_listener:{event}:{once}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1224 fillOverlay wiring — the THREE closest legs with
/// the VERBATIM selectors (the port owns them); the
/// assignments are UNCONDITIONAL — the null answers ride the
/// legs AND the tuple (probe P2 null witness). The result is
/// the THREE-field tuple (the host-side field store).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_fill_overlay(
    spec: &TraceSpec,
) -> Verdict {
    let browser: u64 = serde_json::from_value(spec.call["browser"].clone())
        .expect("the fill_overlay trace carries the browser");
    let closest_results: std::collections::BTreeMap<String, Option<u64>> =
        serde_json::from_value(spec.call["closest_results"].clone())
            .expect("the fill_overlay trace carries the closest-results table");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let (overlay, browser_wrapper, content_wrapper) = fill_overlay(browser, |tab, selector| {
        legs.borrow_mut().push(format!("closest:{tab}:{selector}"));
        closest_results
            .get(selector)
            .cloned()
            .expect("the fill_overlay trace records every selector's answer")
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!([overlay, browser_wrapper, content_wrapper]),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1287 handleZenFolderPinning wiring — the FIELD chain
/// source (probe P3): the optional parent chain (None — the
/// seam NEVER called), the pref leg, the && left-to-right
/// short-circuit, the pin of the CURRENT tab (NOT the parent —
/// the pair invariant). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_handle_zen_folder_pinning(
    spec: &TraceSpec,
) -> Verdict {
    let current_parent_tab: Option<u64> =
        serde_json::from_value(spec.call["current_parent_tab"].clone())
            .expect("the handle_zen_folder_pinning trace carries the parent tab or null");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the handle_zen_folder_pinning trace carries the current tab");
    let is_zen_folder: bool = serde_json::from_value(spec.call["is_zen_folder"].clone())
        .expect("the handle_zen_folder_pinning trace carries the folder flag");
    let get_bool_pref: bool = serde_json::from_value(spec.call["get_bool_pref"].clone())
        .expect("the handle_zen_folder_pinning trace carries the pref answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    handle_zen_folder_pinning(
        current_parent_tab,
        current_tab,
        |tab| {
            legs.borrow_mut().push(format!("is_zen_folder:{tab}"));
            is_zen_folder
        },
        |pref| {
            legs.borrow_mut().push(format!("get_bool_pref:{pref}"));
            get_bool_pref
        },
        |tab| legs.borrow_mut().push(format!("pin_tab:{tab}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1288 prepareTabForFullOpen wiring — the NINE legs in
/// the FIXED order (probe P4): the «zen-glance-tab» removal +
/// the clearContainerStyles + the «glance-id» removals ×2 +
/// the selectedTab set + the sidebar closest + the class
/// removal + the _visuallySelected false + the TabStateFlusher
/// flush of the CURRENT tab's linkedBrowser. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_prepare_tab_for_full_open(
    spec: &TraceSpec,
) -> Verdict {
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the prepare_tab_for_full_open trace carries the current tab");
    let current_parent_tab: u64 = serde_json::from_value(spec.call["current_parent_tab"].clone())
        .expect("the prepare_tab_for_full_open trace carries the parent tab");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the prepare_tab_for_full_open trace carries the browser wrapper");
    let current_tab_linked_browser: u64 =
        serde_json::from_value(spec.call["current_tab_linked_browser"].clone())
            .expect("the prepare_tab_for_full_open trace carries the linked browser");
    let closest_sidebar_result: u64 =
        serde_json::from_value(spec.call["closest_sidebar_result"].clone())
            .expect("the prepare_tab_for_full_open trace carries the sidebar answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    prepare_tab_for_full_open(
        current_tab,
        current_parent_tab,
        browser_wrapper,
        current_tab_linked_browser,
        |tab, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{tab}:{attr}"));
        },
        |wrapper| {
            legs.borrow_mut()
                .push(format!("clear_container_styles:{wrapper}"));
        },
        |tab| legs.borrow_mut().push(format!("set_selected_tab:{tab}")),
        |tab, selector| {
            legs.borrow_mut()
                .push(format!("closest_sidebar:{tab}:{selector}"));
            closest_sidebar_result
        },
        |element, class| {
            legs.borrow_mut()
                .push(format!("remove_class:{element}:{class}"));
        },
        |tab, value| {
            legs.borrow_mut()
                .push(format!("set_visually_selected:{tab}:{value}"));
        },
        |browser| legs.borrow_mut().push(format!("flush_tab_state:{browser}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1295 handleZenFolderPinningForSplit wiring — the
/// PINNING PAIR sibling (probe P5): the IDENTICAL body with
/// the PARAMETER chain source (the pin target remains the
/// CURRENT tab — the pair invariant). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_handle_zen_folder_pinning_for_split(
    spec: &TraceSpec,
) -> Verdict {
    let parent_tab: Option<u64> = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the handle_zen_folder_pinning_for_split trace carries the parent tab or null");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the handle_zen_folder_pinning_for_split trace carries the current tab");
    let is_zen_folder: bool = serde_json::from_value(spec.call["is_zen_folder"].clone())
        .expect("the handle_zen_folder_pinning_for_split trace carries the folder flag");
    let get_bool_pref: bool = serde_json::from_value(spec.call["get_bool_pref"].clone())
        .expect("the handle_zen_folder_pinning_for_split trace carries the pref answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    handle_zen_folder_pinning_for_split(
        parent_tab,
        current_tab,
        |tab| {
            legs.borrow_mut().push(format!("is_zen_folder:{tab}"));
            is_zen_folder
        },
        |pref| {
            legs.borrow_mut().push(format!("get_bool_pref:{pref}"));
            get_bool_pref
        },
        |tab| legs.borrow_mut().push(format!("pin_tab:{tab}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------- slice 7
// The B221 lifecycle cluster (Q1210 / Q1222 / Q1270 /
// Q1284 / Q1285). ALL FIVE ports are VOID — the null result
// convention; the configureNewTab guard witnesses the
// ABSENCE of the conditional set (the guard-absent cell).

/// The Q1210 setupPreferences wiring — the ONE leg riding all
/// four seam arguments (probe P1): the THREE VERBATIM literals
/// (the constant name + the pref path + the false default —
/// the port owns them). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_setup_preferences(
    spec: &TraceSpec,
) -> Verdict {
    let lazy_pref: u64 = serde_json::from_value(spec.call["lazy_pref"].clone())
        .expect("the setup_preferences trace carries the lazy pref");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    setup_preferences(lazy_pref, |handle, name, path, default| {
        legs.borrow_mut().push(format!(
            "define_lazy_preference_getter:{handle}:{name}:{path}:{default}"
        ));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1222 configureNewTab wiring — the hasAttribute GUARD
/// first (the conditional set; probe P2 the two cells), then
/// the «.tab-content» query + the appendChild + the
/// setAttribute trio (the STRING values — «true» and the
/// decimal id). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_configure_new_tab(
    spec: &TraceSpec,
) -> Verdict {
    let new_tab: u64 = serde_json::from_value(spec.call["new_tab"].clone())
        .expect("the configure_new_tab trace carries the new tab");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the configure_new_tab trace carries the current tab");
    let glance_id: u64 = serde_json::from_value(spec.call["glance_id"].clone())
        .expect("the configure_new_tab trace carries the glance id");
    let has_zen_default: bool = serde_json::from_value(spec.call["has_zen_default"].clone())
        .expect("the configure_new_tab trace carries the guard answer");
    let query_content_result: u64 =
        serde_json::from_value(spec.call["query_content_result"].clone())
            .expect("the configure_new_tab trace carries the content answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    configure_new_tab(
        new_tab,
        current_tab,
        glance_id,
        |tab, attr| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab}:{attr}"));
            has_zen_default
        },
        |tab, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{tab}:{attr}:{value}"));
        },
        |tab, selector| {
            legs.borrow_mut()
                .push(format!("query_content:{tab}:{selector}"));
            query_content_result
        },
        |content, tab| {
            legs.borrow_mut()
                .push(format!("append_child:{content}:{tab}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1270 configureGlanceElements wiring — the SIX legs in
/// the FIXED order (probe P3): the closest chain + the class
/// add/remove sequencer (ALL VERBATIM classes). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_configure_glance_elements(
    spec: &TraceSpec,
) -> Verdict {
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the configure_glance_elements trace carries the parent tab");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the configure_glance_elements trace carries the overlay");
    let closest_sidebar_result: u64 =
        serde_json::from_value(spec.call["closest_sidebar_result"].clone())
            .expect("the configure_glance_elements trace carries the container answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    configure_glance_elements(
        parent_tab,
        overlay,
        |tab, selector| {
            legs.borrow_mut()
                .push(format!("closest_sidebar:{tab}:{selector}"));
            closest_sidebar_result
        },
        |element, class| {
            legs.borrow_mut()
                .push(format!("class_add:{element}:{class}"));
        },
        |element, class| {
            legs.borrow_mut()
                .push(format!("class_remove:{element}:{class}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1284 openGlanceForTab wiring — the ONE leg (probe
/// P4): the openGlance delegation with the VERBATIM None-url
/// shape (the port owns it; the null rides the leg text).
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_open_glance_for_tab(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the open_glance_for_tab trace carries the tab");
    let tab_owner: u64 = serde_json::from_value(spec.call["tab_owner"].clone())
        .expect("the open_glance_for_tab trace carries the tab owner");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    open_glance_for_tab(tab, tab_owner, |url, opened_tab, owner| {
        let url_field = match url {
            Some(handle) => handle.to_string(),
            None => "null".to_string(),
        };
        legs.borrow_mut()
            .push(format!("open_glance:{url_field}:{opened_tab}:{owner}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1285 finishOpeningGlance wiring — the SEVEN legs in
/// the FIXED order (probe P5): the cache invalidation + the
/// containers update + the class removal + the style clear +
/// the animatingFullOpen false + the closeGlance VERBATIM
/// pair + the deleteGlance of the CURRENT id. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_finish_opening_glance(
    spec: &TraceSpec,
) -> Verdict {
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the finish_opening_glance trace carries the overlay");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the finish_opening_glance trace carries the browser wrapper");
    let current_glance_id: u64 = serde_json::from_value(spec.call["current_glance_id"].clone())
        .expect("the finish_opening_glance trace carries the current glance id");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    finish_opening_glance(
        overlay,
        browser_wrapper,
        current_glance_id,
        || legs.borrow_mut().push("invalidate_cached_tabs".to_string()),
        || legs.borrow_mut().push("update_tabs_containers".to_string()),
        |element, class| {
            legs.borrow_mut()
                .push(format!("class_remove:{element}:{class}"));
        },
        |wrapper| {
            legs.borrow_mut()
                .push(format!("clear_container_styles:{wrapper}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("set_animating_full_open:{value}"));
        },
        |no_animation, skip_permit| {
            legs.borrow_mut()
                .push(format!("close_glance:{no_animation}:{skip_permit}"));
        },
        |gid| legs.borrow_mut().push(format!("delete_glance:{gid}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------- slice 8
// The B222 element-preview family (Q1238 / Q1239 / Q1265 /
// Q1225 / Q1221). ALL FIVE ports are NON-void — the handles
// ride the results; the guards witness the ZERO-leg corners
// (the !elementData and the JS-truthiness variants — the
// pair difference: the map set, FINDINGS).

/// The Q1238 createGlancePreviewElement wiring — the
/// FIVE legs in the FIXED order (probe P1): the XUL
/// «image» + the «src» attribute + the «div» parent + the
/// class + the appendChild (ALL VERBATIM); the result is
/// the PARENT handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_glance_preview_element(
    spec: &TraceSpec,
) -> Verdict {
    let src: u64 = serde_json::from_value(spec.call["src"].clone())
        .expect("the create_glance_preview_element trace carries the src");
    let xul_image: u64 = serde_json::from_value(spec.call["xul_image"].clone())
        .expect("the create_glance_preview_element trace carries the XUL image");
    let div_parent: u64 = serde_json::from_value(spec.call["div_parent"].clone())
        .expect("the create_glance_preview_element trace carries the div parent");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let parent = create_glance_preview_element(
        src,
        |tag| {
            legs.borrow_mut().push(format!("create_xul_element:{tag}"));
            xul_image
        },
        |element, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{element}:{attr}:{value}"));
        },
        |tag| {
            legs.borrow_mut().push(format!("create_element:{tag}"));
            div_parent
        },
        |element, class| {
            legs.borrow_mut()
                .push(format!("class_add:{element}:{class}"));
        },
        |parent_element, child| {
            legs.borrow_mut()
                .push(format!("append_child:{parent_element}:{child}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(parent)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1239 handleElementPreview wiring — the
/// !elementData GUARD first (the absent cell — ZERO legs +
/// null; probe P2 the two cells), then the factory
/// delegation + the prepend + the map set — THREE legs on
/// the present path; the result is the IMAGE handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_handle_element_preview(
    spec: &TraceSpec,
) -> Verdict {
    let element_data: Option<u64> = serde_json::from_value(spec.call["element_data"].clone())
        .expect("the handle_element_preview trace carries the element data or null");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the handle_element_preview trace carries the browser wrapper");
    let current_glance_id: u64 = serde_json::from_value(spec.call["current_glance_id"].clone())
        .expect("the handle_element_preview trace carries the current glance id");
    // The factory answer rides ONLY the present cell (the
    // guard-absent cell never calls the seam).
    let create_preview_result: Option<u64> = match spec.call.get("create_preview_result") {
        Some(value) => serde_json::from_value(value.clone())
            .expect("the handle_element_preview trace carries the factory answer"),
        None => None,
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = handle_element_preview(
        element_data,
        browser_wrapper,
        current_glance_id,
        |data| {
            legs.borrow_mut().push(format!("create_preview:{data}"));
            create_preview_result.expect("the present cell carries the factory answer")
        },
        |wrapper, image| {
            legs.borrow_mut().push(format!("prepend:{wrapper}:{image}"));
        },
        |gid, data| {
            legs.borrow_mut()
                .push(format!("set_element_image_data:{gid}:{data}"));
        },
    );
    let answer_json = match answer {
        Some(image) => serde_json::json!(image),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1265 addElementPreview wiring — the JS-TRUTHINESS
/// guard (the falsy cell — ZERO legs + null; probe P3 the
/// two cells), then the factory delegation + the prepend —
/// TWO legs on the truthy path; NO map set (the PAIR
/// difference vs handleElementPreview — FINDINGS); the
/// result is the IMAGE handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_add_element_preview(
    spec: &TraceSpec,
) -> Verdict {
    let element_image_data: Option<u64> =
        serde_json::from_value(spec.call["element_image_data"].clone())
            .expect("the add_element_preview trace carries the image data or null");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the add_element_preview trace carries the browser wrapper");
    // The factory answer rides ONLY the truthy cell.
    let create_preview_result: Option<u64> = match spec.call.get("create_preview_result") {
        Some(value) => serde_json::from_value(value.clone())
            .expect("the add_element_preview trace carries the factory answer"),
        None => None,
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = add_element_preview(
        element_image_data,
        browser_wrapper,
        |data| {
            legs.borrow_mut().push(format!("create_preview:{data}"));
            create_preview_result.expect("the truthy cell carries the factory answer")
        },
        |wrapper, image| {
            legs.borrow_mut().push(format!("prepend:{wrapper}:{image}"));
        },
    );
    let answer_json = match answer {
        Some(image) => serde_json::json!(image),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1225 createNewOverlayButtons wiring — the FOUR
/// legs in the FIXED order (probe P4): the getElementById
/// on the VERBATIM template id + the querySelector on the
/// VERBATIM selector + the importNode deep=true + the
/// style.opacity 0 (the f64 0 renders as «0»); the result
/// is the CONTAINER handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_new_overlay_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let template: u64 = serde_json::from_value(spec.call["template"].clone())
        .expect("the create_new_overlay_buttons trace carries the template");
    let content: u64 = serde_json::from_value(spec.call["content"].clone())
        .expect("the create_new_overlay_buttons trace carries the content");
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the create_new_overlay_buttons trace carries the container");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = create_new_overlay_buttons(
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            template
        },
        |element, selector| {
            legs.borrow_mut()
                .push(format!("query_selector:{element}:{selector}"));
            content
        },
        |node, deep| {
            legs.borrow_mut().push(format!("import_node:{node}:{deep}"));
            container
        },
        |element, opacity| {
            legs.borrow_mut()
                .push(format!("set_opacity:{element}:{opacity}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1221 createTabOptions wiring — the ONE leg (probe
/// P5): the getAttribute «usercontextid» + the || ""
/// fallback (the port owns the literal; null rides the
/// trace as the absent answer) + the EIGHT-field options
/// tuple in the JS field order (the literals port-owned).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_tab_options(
    spec: &TraceSpec,
) -> Verdict {
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the create_tab_options trace carries the current tab");
    let triggering_principal: u64 =
        serde_json::from_value(spec.call["triggering_principal"].clone())
            .expect("the create_tab_options trace carries the triggering principal");
    let user_context_id: Option<String> =
        serde_json::from_value(spec.call["user_context_id"].clone())
            .expect("the create_tab_options trace carries the attribute answer or null");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let (
        head,
        skip_background_notify,
        insert_tab,
        skip_load,
        skip_animation,
        owner_tab,
        principal,
        skip_route,
    ) = create_tab_options(current_tab, triggering_principal, |tab, attr| {
        legs.borrow_mut()
            .push(format!("get_attribute:{tab}:{attr}"));
        user_context_id.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            serde_json::json!([
                head,
                skip_background_notify,
                insert_tab,
                skip_load,
                skip_animation,
                owner_tab,
                principal,
                skip_route
            ]),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ---------------------------------------------------------------- slice 9
// The B223 listener/event family (Q1205 / Q1219 / Q1230 /
// Q1234 / Q1236). The guards witness the ZERO-leg corners
// (the unload empty cell; the load guard cells); the BOOL
// result rides the load-allowance guard.

/// The Q1205 setupEventListeners wiring — the FIVE legs in
/// the FIXED order (probe P1): the THREE window listeners
/// (VERBATIM events incl. the colon) + the getElementById +
/// the «click» document listener. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_setup_event_listeners(
    spec: &TraceSpec,
) -> Verdict {
    let panels: u64 = serde_json::from_value(spec.call["panels"].clone())
        .expect("the setup_event_listeners trace carries the panels");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    setup_event_listeners(
        |event| {
            legs.borrow_mut()
                .push(format!("add_window_listener:{event}"));
        },
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            panels
        },
        |element, event| {
            legs.borrow_mut()
                .push(format!("add_document_listener:{element}:{event}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1219 onUnload wiring — the event-type OPTIONAL-chain
/// GUARD (the unload pair / the removeTab loop / the
/// empty-glances zero legs — probe P2 the three cells; the
/// None event maps to the ELSE branch). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_on_unload(spec: &TraceSpec) -> Verdict {
    let event_type: Option<String> = serde_json::from_value(spec.call["event_type"].clone())
        .expect("the on_unload trace carries the event type or null");
    let glance_tabs: Vec<u64> = serde_json::from_value(spec.call["glance_tabs"].clone())
        .expect("the on_unload trace carries the ordered tab list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_unload(
        event_type.as_deref(),
        &glance_tabs,
        |topic| {
            legs.borrow_mut().push(format!("remove_observer:{topic}"));
        },
        || {
            legs.borrow_mut().push("clear_glances".to_string());
        },
        |tab, animate| {
            legs.borrow_mut()
                .push(format!("remove_tab:{tab}:{animate}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1230 isGlanceLoadAllowed wiring — the url/principal
/// GUARD (ZERO legs on the guard cells) + the check seam
/// (Err → false; Ok → true; probe P3 the three cells). The
/// result is the BOOL.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_is_glance_load_allowed(
    spec: &TraceSpec,
) -> Verdict {
    let url: Option<String> = serde_json::from_value(spec.call["url"].clone())
        .expect("the is_glance_load_allowed trace carries the url or null");
    let triggering_principal: u64 =
        serde_json::from_value(spec.call["triggering_principal"].clone())
            .expect("the is_glance_load_allowed trace carries the principal");
    let check_ok: bool = serde_json::from_value(spec.call["check_ok"].clone())
        .expect("the is_glance_load_allowed trace carries the check answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = is_glance_load_allowed(url.as_deref(), triggering_principal, |principal, uri| {
        legs.borrow_mut()
            .push(format!("check_load_uri:{principal}:{uri}"));
        if check_ok {
            Ok(())
        } else {
            Err(())
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1234 prepareGlanceAnimation wiring — the FIVE legs
/// in the FIXED order (probe P4): the quickOpenGlance + the
/// factory delegation + the appendChild + the animate + the
/// positioning sibling. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_prepare_glance_animation(
    spec: &TraceSpec,
) -> Verdict {
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the prepare_glance_animation trace carries the browser wrapper");
    let create_buttons_result: u64 =
        serde_json::from_value(spec.call["create_buttons_result"].clone())
            .expect("the prepare_glance_animation trace carries the factory answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    prepare_glance_animation(
        browser_wrapper,
        || {
            legs.borrow_mut().push("quick_open_glance".to_string());
        },
        || {
            legs.borrow_mut().push(format!(
                "create_new_overlay_buttons:{create_buttons_result}"
            ));
            create_buttons_result
        },
        |wrapper, buttons| {
            legs.borrow_mut()
                .push(format!("append_child:{wrapper}:{buttons}"));
        },
        |buttons| {
            legs.borrow_mut()
                .push(format!("animate_overlay_buttons:{buttons}"));
        },
        || {
            legs.borrow_mut()
                .push("setup_glance_positioning".to_string());
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1236 setupGlancePositioning wiring — the FOUR legs
/// in the FIXED order (probe P5): the f64 arithmetic (top /
/// left computed; the raw dims ride the leg text) + the
/// «fade-out» removal + the «animate» set + the overflow
/// «visible». Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_setup_glance_positioning(
    spec: &TraceSpec,
) -> Verdict {
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the setup_glance_positioning trace carries the client X");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the setup_glance_positioning trace carries the client Y");
    let width: f64 = serde_json::from_value(spec.call["width"].clone())
        .expect("the setup_glance_positioning trace carries the width");
    let height: f64 = serde_json::from_value(spec.call["height"].clone())
        .expect("the setup_glance_positioning trace carries the height");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the setup_glance_positioning trace carries the overlay");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the setup_glance_positioning trace carries the browser wrapper");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    setup_glance_positioning(
        client_x,
        client_y,
        width,
        height,
        overlay,
        browser_wrapper,
        |element, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{element}:{attr}"));
        },
        |element, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{element}:{attr}:{value}"));
        },
        |top, left, raw_width, raw_height| {
            legs.borrow_mut().push(format!(
                "store_original_position:{top}:{left}:{raw_width}:{raw_height}"
            ));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_overflow:{element}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --------------------------------------------------------------- slice 10
// The B224 open/delete lifecycle family (Q1260 / Q1261 /
// Q1269 / Q1275 / Q1282). The guards witness the ZERO-leg
// corners; the predicate rides the BOOL result with the
// && short-circuit.

/// The Q1260 imageBitmapToObjectURL wiring — the SIX legs
/// in the FIXED order (probe P1): the OffscreenCanvas +
/// the getContext «2d» + the drawImage VERBATIM pair +
/// the ORDERED await convertToBlob seam + the close
/// AFTER the await (the order quirk) + the
/// createObjectURL; the result is the URL handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_image_bitmap_to_object_url(
    spec: &TraceSpec,
) -> Verdict {
    let image_bitmap: u64 = serde_json::from_value(spec.call["image_bitmap"].clone())
        .expect("the image_bitmap_to_object_url trace carries the bitmap");
    let width: u64 = serde_json::from_value(spec.call["width"].clone())
        .expect("the image_bitmap_to_object_url trace carries the width");
    let height: u64 = serde_json::from_value(spec.call["height"].clone())
        .expect("the image_bitmap_to_object_url trace carries the height");
    let canvas: u64 = serde_json::from_value(spec.call["canvas"].clone())
        .expect("the image_bitmap_to_object_url trace carries the canvas");
    let ctx_handle: u64 = serde_json::from_value(spec.call["ctx"].clone())
        .expect("the image_bitmap_to_object_url trace carries the context");
    let blob: u64 = serde_json::from_value(spec.call["blob"].clone())
        .expect("the image_bitmap_to_object_url trace carries the blob");
    let url: u64 = serde_json::from_value(spec.call["url"].clone())
        .expect("the image_bitmap_to_object_url trace carries the url");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result_url = image_bitmap_to_object_url(
        image_bitmap,
        width,
        height,
        |raw_width, raw_height| {
            legs.borrow_mut()
                .push(format!("create_offscreen_canvas:{raw_width}:{raw_height}"));
            canvas
        },
        |canvas_handle, context_type| {
            legs.borrow_mut()
                .push(format!("get_context:{canvas_handle}:{context_type}"));
            ctx_handle
        },
        |context, bitmap, x, y| {
            legs.borrow_mut()
                .push(format!("draw_image:{context}:{bitmap}:{x}:{y}"));
        },
        |canvas_handle, mime| {
            legs.borrow_mut()
                .push(format!("convert_to_blob:{canvas_handle}:{mime}"));
            blob
        },
        |bitmap| {
            legs.borrow_mut()
                .push(format!("close_image_bitmap:{bitmap}"));
        },
        |blob_handle| {
            legs.borrow_mut()
                .push(format!("create_object_url:{blob_handle}"));
            url
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result_url)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1261 deleteGlance wiring — the !entry GUARD first
/// (the absent cell — ZERO legs + null; probe P2), then
/// the glances delete + the ??-chain string guard + the
/// revokeObjectURL (the one-leg corner recorded in the
/// js_origin). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_delete_glance(
    spec: &TraceSpec,
) -> Verdict {
    let glance_id: u64 = serde_json::from_value(spec.call["glance_id"].clone())
        .expect("the delete_glance trace carries the glance id");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the delete_glance trace carries the entry answer");
    let resolved_url: Option<u64> = serde_json::from_value(spec.call["resolved_url"].clone())
        .expect("the delete_glance trace carries the resolved url or null");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    delete_glance(
        glance_id,
        entry_present,
        resolved_url,
        |gid| {
            legs.borrow_mut().push(format!("delete_glance_entry:{gid}"));
        },
        |url| {
            legs.borrow_mut().push(format!("revoke_object_url:{url}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1269 quickOpenGlance wiring — the guard (the
/// browser None OR during-opening — ZERO legs; probe P3),
/// then the flag pair with the IMPORTANT order (the
/// states BEFORE the configure — the comment quirk
/// paraphrased), then the flag reset — 4 legs on the
/// pass path. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_quick_open_glance(
    spec: &TraceSpec,
) -> Verdict {
    let current_browser: Option<u64> = serde_json::from_value(spec.call["current_browser"].clone())
        .expect("the quick_open_glance trace carries the browser or null");
    let during_opening: bool = serde_json::from_value(spec.call["during_opening"].clone())
        .expect("the quick_open_glance trace carries the opening flag");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    quick_open_glance(
        current_browser,
        during_opening,
        |value| {
            legs.borrow_mut()
                .push(format!("set_during_opening:{value}"));
        },
        || {
            legs.borrow_mut().push("set_glance_states".to_string());
        },
        || {
            legs.borrow_mut()
                .push("configure_glance_elements".to_string());
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1275 onLocationChangeOpenGlance wiring — the
/// !animatingOpen GUARD (ZERO legs; probe P4) + the
/// quickOpenGlance delegation + the prevTab OPTIONAL chain
/// (the one-leg corner recorded in the js_origin) + the
/// inner legs (the docShellIsActive false + the closest
/// chain + the «deck-selected» removal). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_on_location_change_open_glance(
    spec: &TraceSpec,
) -> Verdict {
    let animating_open: bool = serde_json::from_value(spec.call["animating_open"].clone())
        .expect("the on_location_change_open_glance trace carries the animating flag");
    let prev_tab: Option<u64> = serde_json::from_value(spec.call["prev_tab"].clone())
        .expect("the on_location_change_open_glance trace carries the prev tab or null");
    // the b82 precedent: the container answer is OPTIONAL — the guard
    // cell (animating) carries NO such key (the closest() leg only
    // fires inside the prevTab chain).
    let closest_sidebar_result: Option<u64> =
        spec.call.get("closest_sidebar_result").map(|value| {
            serde_json::from_value(value.clone())
                .expect("the on_location_change_open_glance trace carries the container answer")
        });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    on_location_change_open_glance(
        animating_open,
        prev_tab,
        || {
            legs.borrow_mut().push("quick_open_glance".to_string());
        },
        |tab, value| {
            legs.borrow_mut()
                .push(format!("set_doc_shell_is_active:{tab}:{value}"));
        },
        |tab, selector| {
            legs.borrow_mut()
                .push(format!("closest_sidebar:{tab}:{selector}"));
            closest_sidebar_result.expect("the closest callback only fires in the present cell")
        },
        |element, class| {
            legs.borrow_mut()
                .push(format!("class_remove:{element}:{class}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1282 shouldOpenTabInGlance wiring — the SIX-conjunct
/// && chain (probe P5 the four cells): the leading truthy
/// checks are host value flow (NO legs); the «glance-id»
/// hasAttribute leg + the tabDomainsDiffer leg ride the
/// short-circuit; the result IS the last conjunct (BOOL).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_should_open_tab_in_glance(
    spec: &TraceSpec,
) -> Verdict {
    let owner: u64 = serde_json::from_value(spec.call["owner"].clone())
        .expect("the should_open_tab_in_glance trace carries the owner");
    let uri: u64 = serde_json::from_value(spec.call["uri"].clone())
        .expect("the should_open_tab_in_glance trace carries the uri");
    let owner_present: bool = serde_json::from_value(spec.call["owner_present"].clone())
        .expect("the should_open_tab_in_glance trace carries the owner answer");
    let owner_pinned: bool = serde_json::from_value(spec.call["owner_pinned"].clone())
        .expect("the should_open_tab_in_glance trace carries the pinned answer");
    let lazy_pref_enabled: bool = serde_json::from_value(spec.call["lazy_pref_enabled"].clone())
        .expect("the should_open_tab_in_glance trace carries the lazy-pref value");
    let is_app_tab: Option<bool> = serde_json::from_value(spec.call["is_app_tab"].clone())
        .expect("the should_open_tab_in_glance trace carries the app-tab chain or null");
    let has_attribute_result: bool =
        serde_json::from_value(spec.call["has_attribute_result"].clone())
            .expect("the should_open_tab_in_glance trace carries the attribute answer");
    let domains_differ: bool = serde_json::from_value(spec.call["domains_differ"].clone())
        .expect("the should_open_tab_in_glance trace carries the domains answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = should_open_tab_in_glance(
        owner,
        uri,
        owner_present,
        owner_pinned,
        lazy_pref_enabled,
        is_app_tab,
        |element, attr| {
            legs.borrow_mut()
                .push(format!("has_attribute:{element}:{attr}"));
            has_attribute_result
        },
        |owner_tab, owner_uri| {
            legs.borrow_mut()
                .push(format!("tab_domains_differ:{owner_tab}:{owner_uri}"));
            domains_differ
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1207 createDetachedHost wiring — the VERBATIM XUL
/// template leg (the port-owned constant — the leg carries the
/// literal — the welcome precedent), the backdrop query, the
/// «click» registration (the closeDetachedGlance lambda body is
/// host-wired — B224 sibling), the wrapper query and the host
/// append — 5 legs (probe P1); the result IS the host handle.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_detached_host(
    spec: &TraceSpec,
) -> Verdict {
    let detached_host: u64 = serde_json::from_value(spec.call["detached_host"].clone())
        .expect("the create_detached_host trace carries the host handle");
    let parse_answer: u64 = serde_json::from_value(spec.call["parse_answer"].clone())
        .expect("the create_detached_host trace carries the fragment answer");
    let backdrop: u64 = serde_json::from_value(spec.call["backdrop"].clone())
        .expect("the create_detached_host trace carries the backdrop handle");
    let wrapper: u64 = serde_json::from_value(spec.call["wrapper"].clone())
        .expect("the create_detached_host trace carries the wrapper handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let host = create_detached_host(
        detached_host,
        |xul| {
            legs.borrow_mut()
                .push(format!("parse_xul_to_fragment:{xul}"));
            parse_answer
        },
        |query_host, selector| {
            legs.borrow_mut()
                .push(format!("query_selector:{query_host}:{selector}"));
            backdrop
        },
        |element, event| {
            legs.borrow_mut()
                .push(format!("add_event_listener:{element}:{event}"));
        },
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            wrapper
        },
        |parent, child| {
            legs.borrow_mut()
                .push(format!("append_child:{parent}:{child}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(host)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1220 createBrowserElement wiring — the ??-branch
/// witness (probe P2 the two cells): the existing tab
/// short-circuits BOTH the newURI and the addTab legs (6 legs
/// on the reuse cell — the absence IS the witness); the
/// new-tab cell rides 8 legs with the injected uri and tab
/// handles. The result IS the currentBrowser field read
/// (host-injected).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_browser_element(
    spec: &TraceSpec,
) -> Verdict {
    let url: String = serde_json::from_value(spec.call["url"].clone())
        .expect("the create_browser_element trace carries the url");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the create_browser_element trace carries the current tab");
    let data: u64 = serde_json::from_value(spec.call["data"].clone())
        .expect("the create_browser_element trace carries the data handle");
    let existing_tab: Option<u64> = serde_json::from_value(spec.call["existing_tab"].clone())
        .expect("the create_browser_element trace carries the existing tab or null");
    let current_browser: u64 = serde_json::from_value(spec.call["current_browser"].clone())
        .expect("the create_browser_element trace carries the current browser");
    let tab_options: u64 = serde_json::from_value(spec.call["tab_options"].clone())
        .expect("the create_browser_element trace carries the tab options handle");
    let generated_uuid: u64 = serde_json::from_value(spec.call["generated_uuid"].clone())
        .expect("the create_browser_element trace carries the generated uuid");
    // the b84 precedent: the reuse cell carries NO uri/add answers —
    // the ??-branch short-circuits BOTH legs (the absence IS the witness).
    let resolved_uri: Option<u64> = spec.call.get("resolved_uri").map(|value| {
        serde_json::from_value(value.clone())
            .expect("the create_browser_element trace carries the resolved uri")
    });
    let added_tab: Option<u64> = spec.call.get("added_tab").map(|value| {
        serde_json::from_value(value.clone())
            .expect("the create_browser_element trace carries the added tab")
    });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let browser = create_browser_element(
        &url,
        current_tab,
        data,
        existing_tab,
        current_browser,
        |current, data_handle| {
            legs.borrow_mut()
                .push(format!("create_tab_options:{current}:{data_handle}"));
            tab_options
        },
        || {
            legs.borrow_mut()
                .push(format!("generate_uuid:{generated_uuid}"));
            generated_uuid
        },
        |current, selected| {
            legs.borrow_mut()
                .push(format!("set_tab_selected:{current}:{selected}"));
        },
        |new_uri| {
            legs.borrow_mut().push(format!("new_uri:{new_uri}"));
            resolved_uri.expect("the new_uri callback only fires in the present cell")
        },
        |uri, options| {
            legs.borrow_mut().push(format!("add_tab:{uri}:{options}"));
            added_tab.expect("the add_tab callback only fires in the present cell")
        },
        |new_tab, current, uuid| {
            legs.borrow_mut()
                .push(format!("configure_new_tab:{new_tab}:{current}:{uuid}"));
        },
        |new_tab, current, uuid| {
            legs.borrow_mut()
                .push(format!("register_glance:{new_tab}:{current}:{uuid}"));
        },
        |new_tab| {
            legs.borrow_mut().push(format!("select_tab:{new_tab}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(browser)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1259 animateSidebarButtons wiring — the TRUTHINESS
/// guard (None → ZERO legs — the B218 lesson; probe P3 the two
/// cells), the «none» pointer-events write, the animateSpring
/// VERBATIM quintuple and the then-registration (the remove()
/// body is host-wired async — FINDINGS quirk). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_sidebar_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let sidebar_buttons: Option<u64> = serde_json::from_value(spec.call["sidebar_buttons"].clone())
        .expect("the animate_sidebar_buttons trace carries the buttons or null");
    // the b84 precedent: the guard cell carries NO promise answer —
    // the promise leg only fires on the pass cell.
    let spring_promise: Option<u64> = spec.call.get("spring_promise").map(|value| {
        serde_json::from_value(value.clone())
            .expect("the animate_sidebar_buttons trace carries the spring promise")
    });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_sidebar_buttons(
        sidebar_buttons,
        |buttons, value| {
            legs.borrow_mut()
                .push(format!("set_pointer_events:{buttons}:{value}"));
        },
        |buttons, from, to, duration, bounce, fill| {
            legs.borrow_mut().push(format!(
                "animate_spring:{buttons}:{from}:{to}:{duration}:{bounce}:{fill}"
            ));
            spring_promise.expect("the animate_spring callback only fires in the present cell")
        },
        |promise| {
            legs.borrow_mut().push(format!("promise_then:{promise}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1264 createClosingDataFromOriginalPosition wiring —
/// PURE f64 (ZERO legs — probe P4 the two cells): the pass cell
/// pins the JS field order (the clientX/clientY tuple); the
/// zero cell witnesses the || 0 TRUTHINESS mirror (the NaN
/// corner stays host-side — FINDINGS note). The result IS the
/// tuple 4-pack.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_closing_data_from_original_position(
    spec: &TraceSpec,
) -> Verdict {
    let top: f64 = serde_json::from_value(spec.call["top"].clone())
        .expect("the create_closing_data trace carries the top value");
    let left: f64 = serde_json::from_value(spec.call["left"].clone())
        .expect("the create_closing_data trace carries the left value");
    let width: f64 = serde_json::from_value(spec.call["width"].clone())
        .expect("the create_closing_data trace carries the width value");
    let height: f64 = serde_json::from_value(spec.call["height"].clone())
        .expect("the create_closing_data trace carries the height value");
    let answer = create_closing_data_from_original_position(top, left, width, height);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1291 isActivationKeyPressed wiring — PURE bool (ZERO
/// legs — probe P5 the four cells): the macosx/linux accel
/// substitution, the validation corner (the illegal key →
/// false), the trim/case/dedup chain and the every-match. The
/// result IS the predicate answer.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_is_activation_key_pressed(
    spec: &TraceSpec,
) -> Verdict {
    let platform: String = serde_json::from_value(spec.call["platform"].clone())
        .expect("the is_activation_key_pressed trace carries the platform");
    let activation_method: String = serde_json::from_value(spec.call["activation_method"].clone())
        .expect("the is_activation_key_pressed trace carries the activation method");
    let ctrl: bool = serde_json::from_value(spec.call["ctrl"].clone())
        .expect("the is_activation_key_pressed trace carries the ctrl flag");
    let alt: bool = serde_json::from_value(spec.call["alt"].clone())
        .expect("the is_activation_key_pressed trace carries the alt flag");
    let shift: bool = serde_json::from_value(spec.call["shift"].clone())
        .expect("the is_activation_key_pressed trace carries the shift flag");
    let meta: bool = serde_json::from_value(spec.call["meta"].clone())
        .expect("the is_activation_key_pressed trace carries the meta flag");
    let answer = is_activation_key_pressed(&platform, &activation_method, ctrl, alt, shift, meta);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1212 insertIntoContextMenu wiring — the
/// createXULElement «menuitem» leg + the THREE setAttribute
/// pairs VERBATIM + the «command» registration (the
/// openGlance lambda body is host-wired) + the
/// «context-sep-open» query + the «beforebegin» insert — 7
/// legs (probe P1). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_insert_into_context_menu(
    spec: &TraceSpec,
) -> Verdict {
    let menu_item: u64 = serde_json::from_value(spec.call["menu_item"].clone())
        .expect("the insert_into_context_menu trace carries the menu item handle");
    let separator: u64 = serde_json::from_value(spec.call["separator"].clone())
        .expect("the insert_into_context_menu trace carries the separator handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    insert_into_context_menu(
        |tag| {
            legs.borrow_mut().push(format!("create_xul_element:{tag}"));
            menu_item
        },
        |item, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{item}:{attr}:{value}"));
        },
        |item, event| {
            legs.borrow_mut()
                .push(format!("add_event_listener:{item}:{event}"));
        },
        |id| {
            legs.borrow_mut().push(format!("get_element_by_id:{id}"));
            separator
        },
        |sep, position, item| {
            legs.borrow_mut()
                .push(format!("insert_adjacent_element:{sep}:{position}:{item}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1251 finalizeGlanceOpening wiring — the imageData
/// TRUTHINESS guard (None → the remove leg SKIPPED; probe
/// P2 the two cells — 9/10 legs) + the style/attribute
/// BATCH (the comment quirk — FINDINGS) + the cached-tabs
/// invalidation + the B223 setAnimationState(false)
/// delegation + the «GlanceOpen» dispatch with the bubbles
/// true + the resolve. The browserElement parameter is DEAD
/// (the quirk — FINDINGS). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_finalize_glance_opening(
    spec: &TraceSpec,
) -> Verdict {
    let image_data_element: Option<u64> =
        serde_json::from_value(spec.call["image_data_element"].clone())
            .expect("the finalize_glance_opening trace carries the image data or null");
    let browser_element: u64 = serde_json::from_value(spec.call["browser_element"].clone())
        .expect("the finalize_glance_opening trace carries the dead browser element");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the finalize_glance_opening trace carries the wrapper handle");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the finalize_glance_opening trace carries the overlay handle");
    let tab_container: u64 = serde_json::from_value(spec.call["tab_container"].clone())
        .expect("the finalize_glance_opening trace carries the tab container handle");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the finalize_glance_opening trace carries the current tab");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    finalize_glance_opening(
        image_data_element,
        browser_element,
        browser_wrapper,
        overlay,
        tab_container,
        current_tab,
        |element| {
            legs.borrow_mut().push(format!("remove_element:{element}"));
        },
        |wrapper, value| {
            legs.borrow_mut()
                .push(format!("set_style_height:{wrapper}:{value}"));
        },
        |wrapper, value| {
            legs.borrow_mut()
                .push(format!("set_style_width:{wrapper}:{value}"));
        },
        |wrapper, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{wrapper}:{attr}"));
        },
        |wrapper, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{wrapper}:{attr}:{value}"));
        },
        |overlay, prop| {
            legs.borrow_mut()
                .push(format!("remove_style_property:{overlay}:{prop}"));
        },
        |container| {
            legs.borrow_mut()
                .push(format!("invalidate_cached_tabs:{container}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("set_animation_state:{value}"));
        },
        |tab, event, bubbles| {
            legs.borrow_mut()
                .push(format!("dispatch_event:{tab}:{event}:{bubbles}"));
        },
        |tab| {
            legs.borrow_mut().push(format!("resolve_promise:{tab}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1256 handleConfirmationTimeout wiring — the
/// 4-condition guard (ANY false → ZERO legs + false — probe
/// P3 the three cells: the guard, the existing-timeout
/// corner, the pass) + the «.zen-glance-sidebar-close»
/// query + the «waitconfirmation» true write + the 3000
/// timeout seam (the lambda body is host-wired async —
/// FINDINGS quirk). The result IS the bool.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_handle_confirmation_timeout(
    spec: &TraceSpec,
) -> Verdict {
    let on_tab_close: bool = serde_json::from_value(spec.call["on_tab_close"].clone())
        .expect("the handle_confirmation_timeout trace carries the tab-close flag");
    let has_focused: bool = serde_json::from_value(spec.call["has_focused"].clone())
        .expect("the handle_confirmation_timeout trace carries the focus flag");
    let has_confirmation_timeout: bool =
        serde_json::from_value(spec.call["has_confirmation_timeout"].clone())
            .expect("the handle_confirmation_timeout trace carries the timeout flag");
    let sidebar_buttons: Option<u64> = serde_json::from_value(spec.call["sidebar_buttons"].clone())
        .expect("the handle_confirmation_timeout trace carries the buttons or null");
    // the b84 precedent: the guard cells carry NO cancel answer —
    // the query leg only fires on the pass cell.
    let cancel_button: Option<u64> = spec.call.get("cancel_button").map(|value| {
        serde_json::from_value(value.clone())
            .expect("the handle_confirmation_timeout trace carries the cancel handle")
    });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = handle_confirmation_timeout(
        on_tab_close,
        has_focused,
        has_confirmation_timeout,
        sidebar_buttons,
        |buttons, selector| {
            legs.borrow_mut()
                .push(format!("query_selector:{buttons}:{selector}"));
            cancel_button.expect("the query_selector callback only fires in the present cell")
        },
        |button, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{button}:{attr}:{value}"));
        },
        |delay| {
            legs.borrow_mut().push(format!("set_timeout:{delay}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1290 openGlanceForBookmark wiring — the
/// getStringPref VERBATIM pair + the B225
/// isActivationKeyPressed DELEGATION guard (false → 2
/// legs with the early return; probe P4 the two cells) +
/// the preventDefault / stopPropagation pair + the B226
/// data delegate + the NS-sibling open delegate — 2/6
/// legs. Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_open_glance_for_bookmark(
    spec: &TraceSpec,
) -> Verdict {
    let event: u64 = serde_json::from_value(spec.call["event"].clone())
        .expect("the open_glance_for_bookmark trace carries the event handle");
    let pref_value: String = serde_json::from_value(spec.call["pref_value"].clone())
        .expect("the open_glance_for_bookmark trace carries the pref value");
    let guard_answer: bool = serde_json::from_value(spec.call["guard_answer"].clone())
        .expect("the open_glance_for_bookmark trace carries the guard answer");
    // the b84 precedent: the guard cell carries NO data handle —
    // the data delegate only fires on the pass cell.
    let glance_data: Option<u64> = spec.call.get("glance_data").map(|value| {
        serde_json::from_value(value.clone())
            .expect("the open_glance_for_bookmark trace carries the glance data")
    });
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    open_glance_for_bookmark(
        event,
        |name, default| {
            legs.borrow_mut()
                .push(format!("get_string_pref:{name}:{default}"));
            pref_value.clone()
        },
        |method| {
            legs.borrow_mut()
                .push(format!("is_activation_key_pressed:{method}"));
            guard_answer
        },
        |target| {
            legs.borrow_mut().push(format!("prevent_default:{target}"));
        },
        |target| {
            legs.borrow_mut().push(format!("stop_propagation:{target}"));
        },
        |target| {
            legs.borrow_mut()
                .push(format!("create_glance_data:{target}"));
            glance_data.expect("the create_glance_data callback only fires in the present cell")
        },
        |data| {
            legs.borrow_mut().push(format!("open_glance:{data}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1292 createGlanceDataFromBookmark wiring — the
/// getBoundsWithoutFlushing pair (the seam returns the
/// quadruples in the JS call order — target first, the
/// tabpanels second) + the NEGATIVE-NUMBER arithmetic (the
/// comment quirk — FINDINGS) + the system principal leg — 3
/// legs (probe P5); the result IS the 6-field tuple (the JS
/// field order).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_create_glance_data_from_bookmark(
    spec: &TraceSpec,
) -> Verdict {
    let target: u64 = serde_json::from_value(spec.call["target"].clone())
        .expect("the create_glance_data trace carries the target handle");
    let tabpanels: u64 = serde_json::from_value(spec.call["tabpanels"].clone())
        .expect("the create_glance_data trace carries the tabpanels handle");
    let url: u64 = serde_json::from_value(spec.call["url"].clone())
        .expect("the create_glance_data trace carries the url handle");
    let rect_bounds: (f64, f64, f64, f64) =
        serde_json::from_value(spec.call["rect_bounds"].clone())
            .expect("the create_glance_data trace carries the rect quadruple");
    let panel_bounds: (f64, f64, f64, f64) =
        serde_json::from_value(spec.call["panel_bounds"].clone())
            .expect("the create_glance_data trace carries the panel quadruple");
    let principal: u64 = serde_json::from_value(spec.call["principal"].clone())
        .expect("the create_glance_data trace carries the principal handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    // the two bounds answers ride in the JS call order (the port
    // calls the seam twice — target first, the tabpanels second).
    let bounds_answers = std::cell::RefCell::new(vec![rect_bounds, panel_bounds]);
    let bounds_index = std::cell::Cell::new(0usize);
    let answer = create_glance_data_from_bookmark(
        target,
        tabpanels,
        url,
        |element| {
            let index = bounds_index.get();
            bounds_index.set(index + 1);
            legs.borrow_mut().push(format!("get_bounds:{element}"));
            bounds_answers.borrow()[index]
        },
        || {
            legs.borrow_mut().push("get_system_principal".to_string());
            principal
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1226 animateOverlayButtons wiring — the xOffset
/// platform-тернар (+20 / -20 VERBATIM — probe P1 the two
/// cells) + the animateSpring quadruple (the keyframe pairs
/// {opacity: [0, 1]} + {x: [xOffset, 0]} + the options
/// {duration: 200, delay: field - 200} — the seam carries
/// the literals as args) + the promise_then registration
/// (the opacity-reset body is host-wired async — FINDINGS
/// quirk). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_overlay_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let container: u64 = serde_json::from_value(spec.call["container"].clone())
        .expect("the animate_overlay_buttons trace carries the container handle");
    let prefs_right_side: bool = serde_json::from_value(spec.call["prefs_right_side"].clone())
        .expect("the animate_overlay_buttons trace carries the platform flag");
    let animation_duration: f64 = serde_json::from_value(spec.call["animation_duration"].clone())
        .expect("the animate_overlay_buttons trace carries the duration");
    let promise_handle: u64 = serde_json::from_value(spec.call["promise_handle"].clone())
        .expect("the animate_overlay_buttons trace carries the promise handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_overlay_buttons(
        container,
        prefs_right_side,
        animation_duration,
        |element, from, to, x_from, x_to, duration, delay| {
            legs.borrow_mut().push(format!(
                "animate_spring:{element}:{from}:{to}:{x_from}:{x_to}:{duration}:{delay}"
            ));
            promise_handle
        },
        |promise| {
            legs.borrow_mut().push(format!("promise_then:{promise}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1235 animateParentBackground wiring — the closest
/// «.browserSidebarContainer» (VERBATIM class) + the
/// transform scale-template (the port-owned constant 0.97
/// — the «scale(0.97)» string) + the opacity 0.3 + the
/// animateSpring THREE-pair spring (probe P2 witnesses).
/// Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_parent_background(
    spec: &TraceSpec,
) -> Verdict {
    let linked_browser: u64 = serde_json::from_value(spec.call["linked_browser"].clone())
        .expect("the animate_parent_background trace carries the linked browser");
    let opening_visual_duration: f64 =
        serde_json::from_value(spec.call["opening_visual_duration"].clone())
            .expect("the animate_parent_background trace carries the duration");
    let container_handle: u64 = serde_json::from_value(spec.call["container_handle"].clone())
        .expect("the animate_parent_background trace carries the container handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_parent_background(
        linked_browser,
        opening_visual_duration,
        |browser, class| {
            legs.borrow_mut().push(format!("closest:{browser}:{class}"));
            container_handle
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_transform:{element}:{value}"));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_opacity:{element}:{value}"));
        },
        |element, sx_from, sx_to, sy_from, sy_to, op_from, op_to, duration, bounce| {
            legs.borrow_mut().push(format!(
                "animate_spring:{element}:{sx_from}:{sx_to}:{sy_from}:{sy_to}:{op_from}:{op_to}:{duration}:{bounce}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1257 animateGlanceClosing wiring — the
/// closingGlance GUARD (true → ZERO legs + null) + the
/// TWO field writes + the moveTabAfter + the openTab
/// BRANCH (onTabClose && tabs.length === 1 — STRICT — → 4
/// legs + null) + the THREE delegations + the
/// executeClosingAnimation RETURN (probe P3 the three
/// cells: 0/4/7 legs). The result IS the Option<u64>
/// (None → null).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_glance_closing(
    spec: &TraceSpec,
) -> Verdict {
    let closing_glance: bool = serde_json::from_value(spec.call["closing_glance"].clone())
        .expect("the animate_glance_closing trace carries the guard flag");
    let on_tab_close: bool = serde_json::from_value(spec.call["on_tab_close"].clone())
        .expect("the animate_glance_closing trace carries the tab-close flag");
    let tabs_length: usize = serde_json::from_value(spec.call["tabs_length"].clone())
        .expect("the animate_glance_closing trace carries the tabs length");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the animate_glance_closing trace carries the current tab");
    let current_parent_tab: u64 = serde_json::from_value(spec.call["current_parent_tab"].clone())
        .expect("the animate_glance_closing trace carries the parent tab");
    let browser_sidebar_container: u64 =
        serde_json::from_value(spec.call["browser_sidebar_container"].clone())
            .expect("the animate_glance_closing trace carries the sidebar container");
    let sidebar_buttons: u64 = serde_json::from_value(spec.call["sidebar_buttons"].clone())
        .expect("the animate_glance_closing trace carries the sidebar buttons");
    let set_new_id: String = serde_json::from_value(spec.call["set_new_id"].clone())
        .expect("the animate_glance_closing trace carries the new id");
    let promise_handle: u64 = serde_json::from_value(spec.call["promise_handle"].clone())
        .expect("the animate_glance_closing trace carries the promise handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = animate_glance_closing(
        closing_glance,
        on_tab_close,
        tabs_length,
        current_tab,
        current_parent_tab,
        browser_sidebar_container,
        sidebar_buttons,
        &set_new_id,
        |value| {
            legs.borrow_mut()
                .push(format!("set_closing_glance:{value}"));
        },
        |value| {
            legs.borrow_mut().push(format!("set_animating:{value}"));
        },
        |tab, parent| {
            legs.borrow_mut()
                .push(format!("move_tab_after:{tab}:{parent}"));
        },
        || {
            legs.borrow_mut().push("open_tab".to_string());
        },
        || {
            legs.borrow_mut()
                .push("prepare_glance_for_closing".to_string());
        },
        |buttons| {
            legs.borrow_mut()
                .push(format!("animate_sidebar_buttons:{buttons}"));
        },
        |container| {
            legs.borrow_mut()
                .push(format!("animate_parent_background_close:{container}"));
        },
        |new_id, close_flag| {
            legs.borrow_mut()
                .push(format!("execute_closing_animation:{new_id}:{close_flag}"));
            promise_handle
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1262 animateParentBackgroundClose wiring — the
/// animateSpring REVERSED pairs (0.97 → 1) + the division
/// by 1.5 (in-port, IEEE 754) + the promise_then + the
/// LAST synchronous opacity write (the quirk: it runs
/// BEFORE the then-callback — FINDINGS). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_parent_background_close(
    spec: &TraceSpec,
) -> Verdict {
    let browser_sidebar_container: u64 =
        serde_json::from_value(spec.call["browser_sidebar_container"].clone())
            .expect("the animate_parent_background_close trace carries the container");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the animate_parent_background_close trace carries the wrapper");
    let animation_duration: f64 = serde_json::from_value(spec.call["animation_duration"].clone())
        .expect("the animate_parent_background_close trace carries the duration");
    let promise_handle: u64 = serde_json::from_value(spec.call["promise_handle"].clone())
        .expect("the animate_parent_background_close trace carries the promise handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_parent_background_close(
        browser_sidebar_container,
        browser_wrapper,
        animation_duration,
        |element, sx_from, sx_to, sy_from, sy_to, op_from, op_to, duration| {
            legs.borrow_mut().push(format!(
                "animate_spring:{element}:{sx_from}:{sx_to}:{sy_from}:{sy_to}:{op_from}:{op_to}:{duration}"
            ));
            promise_handle
        },
        |promise| {
            legs.borrow_mut().push(format!("promise_then:{promise}"));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_opacity:{element}:{value}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1272 quickCloseGlance wiring — the closest
/// «.browserSidebarContainer» (VERBATIM class) + the
/// UNCONDITIONAL removeParentBackground delegation (the guard
/// is INSIDE the B225 DONE port — the parentHasBrowser bool
/// rides as the leg arg) + the TWO-condition guard
/// (!justAnimateParent && overlay TRUTHINESS →
/// resetGlanceStates 4-arg delegation) + the conditional
/// currentGlanceID-null write — 2/3/4 legs (probe P1
/// witnesses). Void result. The JS destructuring DEFAULTS
/// (true/true/false/true) are host-resolved — the port takes
/// the resolved bools.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_quick_close_glance(
    spec: &TraceSpec,
) -> Verdict {
    let close_current_tab: bool = serde_json::from_value(spec.call["close_current_tab"].clone())
        .expect("the quick_close_glance trace carries the close-current-tab flag");
    let close_parent_tab: bool = serde_json::from_value(spec.call["close_parent_tab"].clone())
        .expect("the quick_close_glance trace carries the close-parent-tab flag");
    let just_animate_parent: bool =
        serde_json::from_value(spec.call["just_animate_parent"].clone())
            .expect("the quick_close_glance trace carries the just-animate flag");
    let clear_id: bool = serde_json::from_value(spec.call["clear_id"].clone())
        .expect("the quick_close_glance trace carries the clear-id flag");
    let parent_has_browser: bool = serde_json::from_value(spec.call["parent_has_browser"].clone())
        .expect("the quick_close_glance trace carries the parent-browser flag");
    let linked_browser: u64 = serde_json::from_value(spec.call["linked_browser"].clone())
        .expect("the quick_close_glance trace carries the linked browser");
    let overlay: Option<u64> = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the quick_close_glance trace carries the overlay cell");
    let container_handle: u64 = serde_json::from_value(spec.call["container_handle"].clone())
        .expect("the quick_close_glance trace carries the container handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    quick_close_glance(
        close_current_tab,
        close_parent_tab,
        just_animate_parent,
        clear_id,
        parent_has_browser,
        linked_browser,
        overlay,
        |browser, class| {
            legs.borrow_mut().push(format!("closest:{browser}:{class}"));
            container_handle
        },
        |has_browser, container| {
            legs.borrow_mut().push(format!(
                "remove_parent_background:{has_browser}:{container}"
            ));
        },
        |current_tab, parent_tab, has_browser, container| {
            legs.borrow_mut().push(format!(
                "reset_glance_states:{current_tab}:{parent_tab}:{has_browser}:{container}"
            ));
        },
        || {
            legs.borrow_mut()
                .push("set_current_glance_id_null".to_string());
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1279 manageTabClose wiring — the «glance-id»
/// ATTRIBUTE guard (absent → 1 leg + false) + the
/// getAttribute leg + the currentGlanceID field write + the
/// STRICT !== comparison + the ignoreClose guard (set + the
/// RESET write + false) + the closeGlance VERBATIM delegation
/// (the onTabClose true literal; the ternary in-port —
/// Some(old) when different, None when same) + the
/// !isDifferent return — 1/4/4 legs + the bool return (probe
/// P2 witnesses).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_manage_tab_close(
    spec: &TraceSpec,
) -> Verdict {
    let tab: u64 = serde_json::from_value(spec.call["tab"].clone())
        .expect("the manage_tab_close trace carries the tab");
    let current_glance_id: String = serde_json::from_value(spec.call["current_glance_id"].clone())
        .expect("the manage_tab_close trace carries the current glance id");
    let ignore_close: bool = serde_json::from_value(spec.call["ignore_close"].clone())
        .expect("the manage_tab_close trace carries the ignore-close flag");
    let has_glance_id: bool = serde_json::from_value(spec.call["has_glance_id"].clone())
        .expect("the manage_tab_close trace carries the attribute answer");
    let glance_id_attr: String = serde_json::from_value(spec.call["glance_id_attr"].clone())
        .expect("the manage_tab_close trace carries the attribute value");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = manage_tab_close(
        tab,
        &current_glance_id,
        ignore_close,
        |tab_handle, attr| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab_handle}:{attr}"));
            has_glance_id
        },
        |tab_handle, attr| {
            legs.borrow_mut().push(format!(
                "get_attribute:{tab_handle}:{attr}:{glance_id_attr}"
            ));
            glance_id_attr
        },
        |value| {
            legs.borrow_mut()
                .push(format!("set_current_glance_id:{value}"));
        },
        || {
            legs.borrow_mut().push("set_ignore_close_false".to_string());
        },
        |on_tab_close, set_new_id| {
            let rendered = match set_new_id {
                Some(value) => value.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut()
                .push(format!("close_glance:{on_tab_close}:{rendered}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1280 tabDomainsDiffer wiring — the !tab1 TRUTHINESS
/// guard (→ true, 0 legs) + the «about:» startsWith prefix (→
/// true, 0 legs — pure in-port) + the isValidGlanceUrl
/// B225-queued-sibling DELEGATION guard (→ false, 1 leg) +
/// the Services.io.newURI(url1).host leg + the STRICT !==
/// host comparison — 0/1/2 legs + the bool return (probe P3
/// witnesses). The try/catch → true mapping is host-wired
/// (the Rust port cannot observe throws — FINDINGS quirk).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_tab_domains_differ(
    spec: &TraceSpec,
) -> Verdict {
    let tab1_present: bool = serde_json::from_value(spec.call["tab1_present"].clone())
        .expect("the tab_domains_differ trace carries the tab presence");
    let url1_spec: String = serde_json::from_value(spec.call["url1_spec"].clone())
        .expect("the tab_domains_differ trace carries the url1 spec");
    let url2_spec: String = serde_json::from_value(spec.call["url2_spec"].clone())
        .expect("the tab_domains_differ trace carries the url2 spec");
    let url2_host: String = serde_json::from_value(spec.call["url2_host"].clone())
        .expect("the tab_domains_differ trace carries the url2 host");
    let is_valid_glance_url: bool =
        serde_json::from_value(spec.call["is_valid_glance_url"].clone())
            .expect("the tab_domains_differ trace carries the validity answer");
    let parsed_host: String = serde_json::from_value(spec.call["parsed_host"].clone())
        .expect("the tab_domains_differ trace carries the parsed host");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = tab_domains_differ(
        tab1_present,
        &url1_spec,
        &url2_spec,
        &url2_host,
        |url2| {
            legs.borrow_mut()
                .push(format!("is_valid_glance_url:{url2}"));
            is_valid_glance_url
        },
        |url1| {
            legs.borrow_mut().push(format!("new_uri_host:{url1}"));
            parsed_host
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1289 animateFullOpen wiring — the TWO EARLY style
/// writes (width «100%» + height «100%» — the
/// flickering-avoidance comment quirk) + the elementAnimate
/// ORDERED seam (the port-owned VERBATIM scale triple
/// [1, 1.005, 1] + the options pair {duration: 250, easing:
/// «ease-in-out»} — the seam carries the literals as args) +
/// the FOUR style resets (the empty-string form) + the
/// deactivateCurrentSplitView {removeDeckSelected: true}
/// delegation — 8 legs (probe P4 witnesses). Void result;
/// the async promise wrapper is host-side.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_full_open(
    spec: &TraceSpec,
) -> Verdict {
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the animate_full_open trace carries the browser wrapper");
    let parent_element: u64 = serde_json::from_value(spec.call["parent_element"].clone())
        .expect("the animate_full_open trace carries the parent element");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_full_open(
        browser_wrapper,
        parent_element,
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_width:{element}:{value}"));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_height:{element}:{value}"));
        },
        |element, sx, sy, third, duration, easing| {
            legs.borrow_mut().push(format!(
                "element_animate:{element}:{sx}:{sy}:{third}:{duration}:{easing}"
            ));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_scale:{element}:{value}"));
        },
        |element, value| {
            legs.borrow_mut()
                .push(format!("set_style_opacity:{element}:{value}"));
        },
        |remove_deck| {
            legs.borrow_mut()
                .push(format!("deactivate_current_split_view:{remove_deck}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1233 animateGlanceOpening wiring — the prepareGlanceAnimation
/// leg ДО промиса (sync) + the async executor body (the
/// host навешивает реальный async-Promise executor — the
/// FIXME(cheffy) comment quirk) + onLocationChange
/// (gZenViewSplitter делегация — pinned-tabs comment quirk) +
/// the NUMERIC TRUTHINESS guard (data.width && data.height
/// — 0 falsy, NaN TRUTHY — the f64 != 0.0 mirror) with the
/// contentWrapper opacity = 0 write + the getElementPreviewData
/// ORDERED await швом + the Map-get (#glances.get(#currentGlanceID))
/// and the elementData field write + the executeGlanceAnimation
/// delegation with the resolve handle — 5/7 legs (probe P1
/// witnesses). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_animate_glance_opening(
    spec: &TraceSpec,
) -> Verdict {
    let data: u64 = serde_json::from_value(spec.call["data"].clone())
        .expect("the animate_glance_opening trace carries the data handle");
    let browser_element: u64 = serde_json::from_value(spec.call["browser_element"].clone())
        .expect("the animate_glance_opening trace carries the browser element");
    let current_glance_id: u64 = serde_json::from_value(spec.call["current_glance_id"].clone())
        .expect("the animate_glance_opening trace carries the glance id");
    let content_wrapper: u64 = serde_json::from_value(spec.call["content_wrapper"].clone())
        .expect("the animate_glance_opening trace carries the content wrapper");
    let data_width: f64 = serde_json::from_value(spec.call["data_width"].clone())
        .expect("the animate_glance_opening trace carries the data width");
    let data_height: f64 = serde_json::from_value(spec.call["data_height"].clone())
        .expect("the animate_glance_opening trace carries the data height");
    let data_element_data: u64 = serde_json::from_value(spec.call["data_element_data"].clone())
        .expect("the animate_glance_opening trace carries the element data");
    let resolve: u64 = serde_json::from_value(spec.call["resolve"].clone())
        .expect("the animate_glance_opening trace carries the resolve handle");
    let preview_data_handle: u64 = serde_json::from_value(spec.call["preview_data_handle"].clone())
        .expect("the animate_glance_opening trace carries the preview data handle");
    let glances_entry: u64 = serde_json::from_value(spec.call["glances_entry"].clone())
        .expect("the animate_glance_opening trace carries the glances entry");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    animate_glance_opening(
        data,
        browser_element,
        current_glance_id,
        content_wrapper,
        data_width,
        data_height,
        data_element_data,
        resolve,
        |value| {
            legs.borrow_mut()
                .push(format!("prepare_glance_animation:{value}"));
        },
        |element| {
            legs.borrow_mut()
                .push(format!("on_location_change:{element}"));
        },
        |wrapper, value| {
            legs.borrow_mut()
                .push(format!("set_opacity:{wrapper}:{value}"));
        },
        |value| {
            legs.borrow_mut()
                .push(format!("get_element_preview_data:{value}"));
            preview_data_handle
        },
        |id| {
            legs.borrow_mut().push(format!("glances_get:{id}"));
            glances_entry
        },
        |entry, element_data| {
            legs.borrow_mut()
                .push(format!("set_entry_element_data:{entry}:{element_data}"));
        },
        |value, element, handle| {
            legs.borrow_mut().push(format!(
                "execute_glance_animation:{value}:{element}:{handle}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1227 getElementPreviewData wiring — the getBoundingClientRect
/// leg (the gBrowser.tabpanels chain — the tabpanels-relative
/// rect comment quirk) + the in-port IEEE 754 arithmetic
/// (clientX / zoomLevel + rect.left; clientY / zoomLevel +
/// rect.top; width / zoomLevel; height / zoomLevel) + the
/// DOMRect constructor seam + the scale product (zoomLevel *
/// devicePixelRatio — the «|| 1» fallback host-side) + the
/// drawSnapshot FIRST ORDERED await (the «transparent»
/// VERBATIM; the undefined 4th argument host-side) + the
/// imageBitmapToObjectURL SECOND ORDERED await (the B224
/// DONE-sibling delegation) + the return URL handle — 4 legs
/// (probe P2 witnesses).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_get_element_preview_data(
    spec: &TraceSpec,
) -> Verdict {
    let client_x: f64 = serde_json::from_value(spec.call["client_x"].clone())
        .expect("the get_element_preview_data trace carries the client x");
    let client_y: f64 = serde_json::from_value(spec.call["client_y"].clone())
        .expect("the get_element_preview_data trace carries the client y");
    let width: f64 = serde_json::from_value(spec.call["width"].clone())
        .expect("the get_element_preview_data trace carries the width");
    let height: f64 = serde_json::from_value(spec.call["height"].clone())
        .expect("the get_element_preview_data trace carries the height");
    let zoom_level: f64 = serde_json::from_value(spec.call["zoom_level"].clone())
        .expect("the get_element_preview_data trace carries the zoom level");
    let device_pixel_ratio: f64 = serde_json::from_value(spec.call["device_pixel_ratio"].clone())
        .expect("the get_element_preview_data trace carries the device pixel ratio");
    let rect_left: f64 = serde_json::from_value(spec.call["rect_left"].clone())
        .expect("the get_element_preview_data trace carries the rect left");
    let rect_top: f64 = serde_json::from_value(spec.call["rect_top"].clone())
        .expect("the get_element_preview_data trace carries the rect top");
    let rect_handle: u64 = serde_json::from_value(spec.call["rect_handle"].clone())
        .expect("the get_element_preview_data trace carries the rect handle");
    let bitmap_handle: u64 = serde_json::from_value(spec.call["bitmap_handle"].clone())
        .expect("the get_element_preview_data trace carries the bitmap handle");
    let url_handle: u64 = serde_json::from_value(spec.call["url_handle"].clone())
        .expect("the get_element_preview_data trace carries the url handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = get_element_preview_data(
        client_x,
        client_y,
        width,
        height,
        zoom_level,
        device_pixel_ratio,
        || {
            legs.borrow_mut().push("get_tab_panels_rect".to_string());
            (rect_left, rect_top)
        },
        |x, y, w, h| {
            legs.borrow_mut()
                .push(format!("new_dom_rect:{x}:{y}:{w}:{h}"));
            rect_handle
        },
        |rect, scale, format_arg| {
            legs.borrow_mut()
                .push(format!("draw_snapshot:{rect}:{scale}:{format_arg}"));
            bitmap_handle
        },
        |bitmap| {
            legs.borrow_mut()
                .push(format!("image_bitmap_to_object_url:{bitmap}"));
            url_handle
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1266 finalizeGlanceClosing wiring — the FIRST «animate»
/// removal + the GUARD corner (the absent parent tab: the
/// closingGlance=false write + the early return — 2 legs) + the
/// quickCloseGlance {clearID: false} VERBATIM delegation (the
/// B228 sibling) + the overlay display «none» + the «fade-out»
/// removal + the DUPLICATE «animate» removal QUIRK (the leg
/// string rides TWICE — NOT fixed) + the cleanupGlanceElements
/// Q1267 delegation + the resetGlanceState B213 delegation + the
/// setAnimationState B225 delegation + the closingGlance=false
/// write + the quickOpenGlance STRING TRUTHINESS guard + the
/// resolve tail — 2/9/10/11 legs (probe P1 witnesses). Void
/// result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_finalize_glance_closing(
    spec: &TraceSpec,
) -> Verdict {
    let set_new_id: u64 = serde_json::from_value(spec.call["set_new_id"].clone())
        .expect("the finalize_glance_closing trace carries the set new id");
    let on_tab_close: bool = serde_json::from_value(spec.call["on_tab_close"].clone())
        .expect("the finalize_glance_closing trace carries the on tab close flag");
    let parent_tab_present: bool = serde_json::from_value(spec.call["parent_tab_present"].clone())
        .expect("the finalize_glance_closing trace carries the parent tab presence");
    let current_glance_id_present: bool =
        serde_json::from_value(spec.call["current_glance_id_present"].clone())
            .expect("the finalize_glance_closing trace carries the glance id presence");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the finalize_glance_closing trace carries the browser wrapper");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the finalize_glance_closing trace carries the overlay");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the finalize_glance_closing trace carries the current tab");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    finalize_glance_closing(
        set_new_id,
        on_tab_close,
        parent_tab_present,
        current_glance_id_present,
        browser_wrapper,
        overlay,
        current_tab,
        |handle, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{handle}:{attr}"));
        },
        || {
            legs.borrow_mut()
                .push("set_closing_glance_false".to_string());
        },
        |flag| {
            legs.borrow_mut().push(format!("quick_close_glance:{flag}"));
        },
        |handle, value| {
            legs.borrow_mut()
                .push(format!("set_display:{handle}:{value}"));
        },
        |tab| {
            legs.borrow_mut()
                .push(format!("cleanup_glance_elements:{tab}"));
        },
        |id| {
            legs.borrow_mut().push(format!("reset_glance_state:{id}"));
        },
        |flag| {
            legs.borrow_mut()
                .push(format!("set_animation_state:{flag}"));
        },
        || {
            legs.borrow_mut().push("quick_open_glance".to_string());
        },
        || {
            legs.borrow_mut().push("resolve".to_string());
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1274 resetGlanceStates wiring — the SHORT-CIRCUIT guard 1
/// (the attr leg ONLY when parentHasBrowser — the «split-view»
/// VERBATIM) + the inner closeParentTab classList-remove + the
/// UNCONDITIONAL currentBrowser zenModeActive + the closeParent
/// && parentHasBrowser docShell + the closeCurrentTab THREE-write
/// block + the !visuallySelected && closeParentTab write + the
/// final «zen-glance-selected» removal — 2/5/6/8/10 legs (probe
/// P2 witnesses). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_reset_glance_states(
    spec: &TraceSpec,
) -> Verdict {
    let close_current_tab: bool = serde_json::from_value(spec.call["close_current_tab"].clone())
        .expect("the reset_glance_states trace carries the close current tab flag");
    let close_parent_tab: bool = serde_json::from_value(spec.call["close_parent_tab"].clone())
        .expect("the reset_glance_states trace carries the close parent tab flag");
    let parent_has_browser: bool = serde_json::from_value(spec.call["parent_has_browser"].clone())
        .expect("the reset_glance_states trace carries the parent browser presence");
    let visually_selected: bool = serde_json::from_value(spec.call["visually_selected"].clone())
        .expect("the reset_glance_states trace carries the visually selected flag");
    let split_view_present: bool = serde_json::from_value(spec.call["split_view_present"].clone())
        .expect("the reset_glance_states trace carries the split view presence");
    let browser_container: u64 = serde_json::from_value(spec.call["browser_container"].clone())
        .expect("the reset_glance_states trace carries the browser container");
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the reset_glance_states trace carries the parent tab");
    let parent_browser: u64 = serde_json::from_value(spec.call["parent_browser"].clone())
        .expect("the reset_glance_states trace carries the parent browser");
    let current_browser: u64 = serde_json::from_value(spec.call["current_browser"].clone())
        .expect("the reset_glance_states trace carries the current browser");
    let overlay: u64 = serde_json::from_value(spec.call["overlay"].clone())
        .expect("the reset_glance_states trace carries the overlay");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the reset_glance_states trace carries the current tab");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    reset_glance_states(
        close_current_tab,
        close_parent_tab,
        parent_has_browser,
        visually_selected,
        browser_container,
        parent_tab,
        parent_browser,
        current_browser,
        overlay,
        current_tab,
        |tab, attr| {
            legs.borrow_mut()
                .push(format!("has_attribute:{tab}:{attr}"));
            split_view_present
        },
        |handle, class| {
            legs.borrow_mut()
                .push(format!("class_list_remove:{handle}:{class}"));
        },
        |handle, flag| {
            legs.borrow_mut()
                .push(format!("set_zen_mode_active:{handle}:{flag}"));
        },
        |handle, flag| {
            legs.borrow_mut()
                .push(format!("set_doc_shell_active:{handle}:{flag}"));
        },
        |handle, flag| {
            legs.borrow_mut()
                .push(format!("set_tab_selected:{handle}:{flag}"));
        },
        |handle, flag| {
            legs.borrow_mut()
                .push(format!("set_visually_selected:{handle}:{flag}"));
        },
        |handle, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{handle}:{attr}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1294 splitGlance wiring — the STRING TRUTHINESS guard
/// (the EMPTY-STRING cell: «» falsy — the B218/B225 lesson; 0
/// legs + the early return) + the handleZenFolderPinningForSplit
/// B225 delegation + the AWAIT fullyOpenGlance {forSplit: true}
/// ORDERED seam (the B224 pattern — the port is sync, the host
/// wires the real await) + the splitTabs leg with the TWO
/// in-port ternaries (the tab order swap + the index 0/1 + the
/// VERBATIM «vsep») + the optional-chaining closest
/// «.browserSidebarContainer» + the !gReduceMotion && container
/// guard + animateBrowserDrop — 0/3/4/5 legs (probe P3
/// witnesses). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_split_glance(
    spec: &TraceSpec,
) -> Verdict {
    let current_glance_id: Option<String> =
        serde_json::from_value(spec.call["current_glance_id"].clone())
            .expect("the split_glance trace carries the glance id");
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the split_glance trace carries the current tab");
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the split_glance trace carries the parent tab");
    let is_right_sidebar: bool = serde_json::from_value(spec.call["is_right_sidebar"].clone())
        .expect("the split_glance trace carries the right sidebar flag");
    let reduce_motion: bool = serde_json::from_value(spec.call["reduce_motion"].clone())
        .expect("the split_glance trace carries the reduce motion flag");
    let linked_browser: Option<u64> = serde_json::from_value(spec.call["linked_browser"].clone())
        .expect("the split_glance trace carries the linked browser");
    let closest_result: Option<u64> = serde_json::from_value(spec.call["closest_result"].clone())
        .expect("the split_glance trace carries the closest result");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    split_glance(
        current_glance_id.as_deref(),
        current_tab,
        parent_tab,
        is_right_sidebar,
        reduce_motion,
        linked_browser,
        |tab| {
            legs.borrow_mut()
                .push(format!("handle_zen_folder_pinning_for_split:{tab}"));
        },
        |flag| {
            legs.borrow_mut().push(format!("fully_open_glance:{flag}"));
        },
        |first, second, sep, index| {
            legs.borrow_mut()
                .push(format!("split_tabs:{first}:{second}:{sep}:{index}"));
        },
        |browser, class| {
            legs.borrow_mut().push(format!("closest:{browser}:{class}"));
            closest_result
        },
        |handle| {
            legs.borrow_mut()
                .push(format!("animate_browser_drop:{handle}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1301 openGlanceForSearch wiring — the
/// getBoundsWithoutFlushing(gBrowser.tabbox) bounds leg (the
/// B226 quadruple convention — only width/height used) + the
/// IN-PORT fallback arithmetic (_lastClickPosition || the IEEE
/// 754 /2 pair — exact; the stored position flows verbatim) +
/// the openGlance delegation with the port-owned literals (url
/// undefined — the None «null» leg form; width 0; height 0 —
/// the FINDINGS quirk; the principal host-resolved) — 2 legs
/// (probe P4 witnesses). Void result.
pub(in crate::host::equivalence) fn wire_manager_lifecycle_open_glance_for_search(
    spec: &TraceSpec,
) -> Verdict {
    let current_tab: u64 = serde_json::from_value(spec.call["current_tab"].clone())
        .expect("the open_glance_for_search trace carries the current tab");
    let parent_tab: u64 = serde_json::from_value(spec.call["parent_tab"].clone())
        .expect("the open_glance_for_search trace carries the parent tab");
    let tabbox: u64 = serde_json::from_value(spec.call["tabbox"].clone())
        .expect("the open_glance_for_search trace carries the tabbox");
    let principal: u64 = serde_json::from_value(spec.call["principal"].clone())
        .expect("the open_glance_for_search trace carries the principal");
    let rect_top: f64 = serde_json::from_value(spec.call["rect_top"].clone())
        .expect("the open_glance_for_search trace carries the rect top");
    let rect_left: f64 = serde_json::from_value(spec.call["rect_left"].clone())
        .expect("the open_glance_for_search trace carries the rect left");
    let rect_width: f64 = serde_json::from_value(spec.call["rect_width"].clone())
        .expect("the open_glance_for_search trace carries the rect width");
    let rect_height: f64 = serde_json::from_value(spec.call["rect_height"].clone())
        .expect("the open_glance_for_search trace carries the rect height");
    let last_click_position: Option<(f64, f64)> =
        serde_json::from_value(spec.call["last_click"].clone())
            .expect("the open_glance_for_search trace carries the last click position");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    open_glance_for_search(
        current_tab,
        parent_tab,
        tabbox,
        principal,
        last_click_position,
        |tab| {
            legs.borrow_mut()
                .push(format!("get_bounds_without_flushing:{tab}"));
            (rect_top, rect_left, rect_width, rect_height)
        },
        |url, cx, cy, w, h, principal_arg, cur, par| {
            let url_field = match url {
                Some(handle) => handle.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut().push(format!(
                "open_glance:{url_field}:{cx}:{cy}:{w}:{h}:{principal_arg}:{cur}:{par}"
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1253 closeGlance wiring — the THREE-GUARD cascade
/// (canCloseGlance -> the skipPermitUnload-gated
/// checkPermitUnload -> handleConfirmationTimeout — ANY guard
/// short-circuits with the JS undefined BEFORE the
/// removeAttribute leg) + the HOST-RESOLVED OPTIONAL CHAIN
/// (the browserSidebarContainer parameter — the TWO ?.
/// levels are INDISTINGUISHABLE) + the querySelector
/// «.zen-glance-sidebar-container» VERBATIM + the
/// removeAttribute «has-finished-animation» + the
/// noAnimation IMMEDIATE branch (clearContainerStyles +
/// quickCloseGlance {closeCurrentTab: false} PORT-OWNED
/// literal; the null-container TypeError path — the FINDINGS
/// quirk, NOT fixed) + the setAttribute «animate» true + the
/// animateGlanceClosing delegation RETURN (the Option<u64>
/// promise handle — None = the JS undefined of the early
/// animator paths — probe H8) — 1/2/3/4/7 legs (probe cells
/// H2-H8).
pub(in crate::host::equivalence) fn wire_manager_lifecycle_close_glance(
    spec: &TraceSpec,
) -> Verdict {
    let no_animation: bool = serde_json::from_value(spec.call["no_animation"].clone())
        .expect("the close_glance trace carries the no animation flag");
    let on_tab_close: bool = serde_json::from_value(spec.call["on_tab_close"].clone())
        .expect("the close_glance trace carries the on tab close flag");
    let set_new_id: Option<String> = serde_json::from_value(spec.call["set_new_id"].clone())
        .expect("the close_glance trace carries the set new id");
    let has_focused: bool = serde_json::from_value(spec.call["has_focused"].clone())
        .expect("the close_glance trace carries the has focused flag");
    let skip_permit_unload: bool = serde_json::from_value(spec.call["skip_permit_unload"].clone())
        .expect("the close_glance trace carries the skip permit unload flag");
    let browser_wrapper: u64 = serde_json::from_value(spec.call["browser_wrapper"].clone())
        .expect("the close_glance trace carries the browser wrapper");
    let browser_sidebar_container: Option<u64> =
        serde_json::from_value(spec.call["browser_sidebar_container"].clone())
            .expect("the close_glance trace carries the sidebar container");
    let can_close_result: bool = serde_json::from_value(spec.call["can_close_result"].clone())
        .expect("the close_glance trace carries the can close result");
    let check_permit_result: bool =
        serde_json::from_value(spec.call["check_permit_result"].clone())
            .expect("the close_glance trace carries the check permit result");
    let sidebar_buttons: Option<u64> = serde_json::from_value(spec.call["sidebar_buttons"].clone())
        .expect("the close_glance trace carries the sidebar buttons");
    let confirmation_timeout: bool =
        serde_json::from_value(spec.call["confirmation_timeout"].clone())
            .expect("the close_glance trace carries the confirmation timeout");
    let animate_handle: Option<u64> = serde_json::from_value(spec.call["animate_handle"].clone())
        .expect("the close_glance trace carries the animate handle");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let answer = close_glance(
        no_animation,
        on_tab_close,
        set_new_id.as_deref(),
        has_focused,
        skip_permit_unload,
        browser_wrapper,
        browser_sidebar_container,
        |flag| {
            legs.borrow_mut().push(format!("can_close_glance:{flag}"));
            can_close_result
        },
        || {
            legs.borrow_mut().push("check_permit_unload".to_string());
            check_permit_result
        },
        |wrapper, class| {
            legs.borrow_mut()
                .push(format!("query_selector:{wrapper}:{class}"));
            sidebar_buttons
        },
        |ot, hf, sidebar| {
            let sidebar_field = match sidebar {
                Some(handle) => handle.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut().push(format!(
                "handle_confirmation_timeout:{ot}:{hf}:{sidebar_field}"
            ));
            confirmation_timeout
        },
        |wrapper, attr| {
            legs.borrow_mut()
                .push(format!("remove_attribute:{wrapper}:{attr}"));
        },
        |container| {
            let container_field = match container {
                Some(handle) => handle.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut()
                .push(format!("clear_container_styles:{container_field}"));
        },
        |flag| {
            legs.borrow_mut().push(format!("quick_close_glance:{flag}"));
        },
        |wrapper, attr, value| {
            legs.borrow_mut()
                .push(format!("set_attribute:{wrapper}:{attr}:{value}"));
        },
        |ot, container, sidebar, snewid| {
            let container_field = match container {
                Some(handle) => handle.to_string(),
                None => "null".to_string(),
            };
            let sidebar_field = match sidebar {
                Some(handle) => handle.to_string(),
                None => "null".to_string(),
            };
            let snewid_field = match snewid {
                Some(id) => id.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut().push(format!(
                "animate_glance_closing:{ot}:{container_field}:{sidebar_field}:{snewid_field}"
            ));
            animate_handle
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
