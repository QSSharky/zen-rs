// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B162: the ZenDragAndDrop slice-1 wiring family
// --- (INTEGRATION-162 slice 1 — FIFTEEN ports: isTab Q1022 +
// --- isTabGroupLabel Q1023 + isEssentialsPromo Q1024 +
// --- greatestOverlap Q1036 + isMovingTab Q1038 + clearSpaceSwitchTimer
// --- Q1042 + _splitDropReady Q1051 + handle_windowDragEnter Q1055 +
// --- _placeOf Q1061 + landDragImage Q1062 + clearDragOverVisuals
// --- Q1073 + _moveTogetherSelectedTabs Q1075 + getDragImageOffset
// --- Q1077 + countEssentialColumns Q1078 + makeDragImageNonEssential
// --- Q1086). NEW family file (the hand-fixture drag_and_drop_*
// --- traces ride the library.rs wiring for OTHER ports). NO witness
// --- bins (the b156/b157/b160/b161 pattern): the oracle is the
// --- python REPLICA (the generator) + the PROBE CONTRACTS (b164
// --- C1-C10/P20/P22, b324 74/74 G/T/W/L/V/O/C-series, B014 fold,
// --- R2 empty-original-mirror, the drag_image.rs module docs)
// --- transcribed from the port doc-comments; the generator pins the
// --- replica against the contract table and the emitted cells
// --- cross-check it. The wires call the REAL ports with the seam
// --- closures recording the leg sequences in the PORT's call order
// --- (the B223+ pattern); the state ports carry the field_final
// --- observable (the spaces.rs field_final_delta precedent — the
// --- timer reset and the out-of-window flag). The isMovingTab
// --- carrier is the fn-pointer shape (no capture — the thread-scoped
// --- cell rides it; the library_sections.rs DL_FT_NAME precedent).
// --- The isTab wire rides the R2 empty-original-mirror stub (the
// --- recorded TRUE answer domain — base.rs:25).

use super::spaces::field_final_delta;
use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::browser::base::Browser;
use crate::zen::drag_and_drop::{
    clear_drag_over_visuals, clear_space_switch_timer, count_essential_columns,
    get_drag_image_offset, greatest_overlap, handle_window_drag_enter, is_essentials_promo,
    is_moving_tab, is_tab_group_label, land_drag_image, make_drag_image_non_essential,
    move_together_selected_tabs, place_of, split_drop_ready, DragCloneInput, DragCloneUpdate,
    DragOverSplit, DraggedElement, MakeDragImageInput, MakeDragImageUpdate, TabBrowserTabs,
};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON — the
// child_ops precedent; the LOCAL-copy house pattern — the cp
// dedups the names, the Inventory does not grow from duplicates)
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

fn f_f64(v: &Value) -> f64 {
    v.as_f64()
        .unwrap_or_else(|| panic!("the trace carries the float fact"))
}

/// The Option<u64> read (null OR absent → None — the timer/element
/// domains).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The Option<f64> read (null OR absent → None — the first-child
/// offsetTop domain).
fn f_opt_f64(call: &Value, key: &str) -> Option<f64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(f_f64(v)),
    }
}

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

// ================================================================
// the isMovingTab thread-scoped seam (the fn-pointer carrier
// shape forbids capture — the recorded answer + the leg log ride
// the thread cells; the library_sections.rs DL_FT_NAME precedent,
// cargo-test threads isolate; the wire clears the log before the
// call — the re-run hygiene)
// ================================================================

thread_local! {
    /// The recorded hasAttribute answer (None rides the false
    /// domain — the seam never fires absent the wire's set).
    static DND_FT_MOVING: RefCell<Option<bool>> = const { RefCell::new(None) };
    /// The ambient leg log (the RefCell precedent — thread-scoped).
    static DND_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The recorded hasAttribute seam — the VERBATIM name argument
/// witnesses the leg; the recorded answer rides back.
fn dnd_has_attribute(attr: &str) -> bool {
    DND_LOG.with(|log| log.borrow_mut().push(format!("hasAttribute:{attr}")));
    DND_FT_MOVING.with(|cell| cell.borrow().unwrap_or(false))
}

// ================================================================
// the fifteen wires
// ================================================================

/// The Q1022 isTab wiring — the R2 empty-original-mirror stub: the
/// host answers TRUE for every tab handle (base.rs:25 — the
/// RECORDED contract domain, not a fix).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_is_tab(spec: &TraceSpec) -> Verdict {
    let tab_id = f_u64(&spec.call, "tab_id") as usize;
    let browser = Browser {
        num_zen_essentials: 0,
        selected_tab: None,
        selected_tabs: Vec::new(),
        visible_tabs: Vec::new(),
    };
    let result = browser.is_tab(tab_id);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1023 isTabGroupLabel wiring — the pure delegation: the
/// browser probe seam records the VERBATIM handle leg and rides the
/// recorded answer UNCHANGED (no coercion — the {true,false}
/// domain).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_is_tab_group_label(
    spec: &TraceSpec,
) -> Verdict {
    let element = f_u64(&spec.call, "element");
    let answer = f_bool(&spec.call, "answer");
    let legs = new_legs();
    let result = is_tab_group_label(element, {
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut().push(format!("isTabGroupLabel:{handle}"));
            answer
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1024 isEssentialsPromo wiring — the optional-chaining tag
/// probe: the ABSENT element short-circuits to false WITHOUT the
/// seam (the `?.` domain); the present path records the getTagName
/// leg and rides the recorded tag name (the port uppercases it
/// against the VERBATIM literal).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_is_essentials_promo(
    spec: &TraceSpec,
) -> Verdict {
    let element = f_opt_u64(&spec.call, "element");
    let tag_name = f_str(&spec.call, "tag_name");
    let legs = new_legs();
    let result = is_essentials_promo(element, {
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut().push(format!("getTagName:{handle}"));
            tag_name.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1036 greatestOverlap wiring — the pure geometry: the four
/// f64 operands ride the call; the result normalizes through
/// json_f64 (the integral-lexical convention; the NaN/Infinity
/// cells are unrepresentable in the trace format — the generator
/// keeps them pin-side only).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_greatest_overlap(
    spec: &TraceSpec,
) -> Verdict {
    let p1 = f_f64(&spec.call["p1"]);
    let s1 = f_f64(&spec.call["s1"]);
    let p2 = f_f64(&spec.call["p2"]);
    let s2 = f_f64(&spec.call["s2"]);
    let result = greatest_overlap(p1, s1, p2, s2);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1038 isMovingTab wiring — the thread-scoped seam: the wire
/// sets the recorded answer, the fn-pointer carrier calls the
/// VERBATIM "movingtab" literal, the legs ride the thread log.
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_is_moving_tab(
    spec: &TraceSpec,
) -> Verdict {
    let answer = f_bool(&spec.call, "answer");
    DND_LOG.with(|log| log.borrow_mut().clear());
    DND_FT_MOVING.with(|cell| *cell.borrow_mut() = Some(answer));
    let result = is_moving_tab(TabBrowserTabs {
        has_attribute: dnd_has_attribute,
    });
    DND_FT_MOVING.with(|cell| *cell.borrow_mut() = None);
    let legs = DND_LOG.with(|log| log.borrow().clone());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1042 clearSpaceSwitchTimer wiring — the state port: the
/// timer state rides the `&mut Option<u64>` carrier (null = the
/// absent domain; 0 rides Some(0) — the JS truthiness skips BOTH
/// the clear AND the reset); the field_final observable records
/// the FINAL state (the spaces.rs precedent).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_clear_space_switch_timer(
    spec: &TraceSpec,
) -> Verdict {
    let mut state = f_opt_u64(&spec.call, "timer");
    let legs = new_legs();
    clear_space_switch_timer(&mut state, {
        let l = legs.clone();
        move |id: u64| {
            l.borrow_mut().push(format!("clearTimeout:{id}"));
        }
    });
    let legs = legs.borrow().clone();
    let actual_final = match state {
        None => Value::Null,
        Some(id) => Value::from(id),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

/// The Q1051 _splitDropReady wiring — the carrier projection: the
/// canDrop member rides the !!-projected bool (the B014 fold —
/// the observed domain maps straight through).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_split_drop_ready(
    spec: &TraceSpec,
) -> Verdict {
    let can_drop = f_bool(&spec.call, "can_drop");
    let result = split_drop_ready(&DragOverSplit { can_drop });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1055 handle_windowDragEnter wiring — the guard-then-reset
/// state port: the moving probe and the out-of-window flag gate
/// the state write; the extras ride the Option<Vec<u64>> carrier
/// (the nullish domain iterates NOTHING — the `?? []`); the
/// restores record in order, the update fires LAST; the
/// field_final observable records the FINAL flag.
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_handle_window_drag_enter(
    spec: &TraceSpec,
) -> Verdict {
    let is_moving = f_bool(&spec.call, "is_moving_tab");
    let mut is_out = f_bool(&spec.call, "is_out_of_window");
    let extras = match spec.call.get("extras") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_array()
                .expect("the trace carries the extras array")
                .iter()
                .map(|e| e.as_u64().expect("the extras entries are handles"))
                .collect(),
        ),
    };
    let legs = new_legs();
    handle_window_drag_enter(
        is_moving,
        &mut is_out,
        extras,
        {
            let l = legs.clone();
            move |extra: u64| {
                l.borrow_mut()
                    .push(format!("restoreExtraDragImage:{extra}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("updateDragImage"));
            }
        },
    );
    let legs = legs.borrow().clone();
    let actual_final = Value::Bool(is_out);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

/// The Q1061 _placeOf wiring — the template string of the DOM long
/// members: the i32 coordinates interpolate verbatim.
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_place_of(spec: &TraceSpec) -> Verdict {
    let screen_x = spec.call["screen_x"]
        .as_i64()
        .expect("the trace carries the screen_x long") as i32;
    let screen_y = spec.call["screen_y"]
        .as_i64()
        .expect("the trace carries the screen_y long") as i32;
    let result = place_of(&DraggedElement { screen_x, screen_y });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1062 landDragImage wiring — the landing wrapper: the
/// visuals-clear seam fires UNCONDITIONALLY (before the motion
/// guard); the elements delegate through the Vec<u64> seam (the
/// leg witnesses the firing — the JS `#draggedElements(event)`
/// private-method call); the land leg encodes the delegated pair —
/// the elements comma-joined inside the brackets, the places as
/// «handle:place» pairs joined with commas (the empty domains ride
/// the empty forms).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_land_drag_image(
    spec: &TraceSpec,
) -> Verdict {
    let reduce_motion = f_bool(&spec.call, "reduce_motion");
    let elements: Vec<u64> = spec.call["elements"]
        .as_array()
        .expect("the trace carries the elements array")
        .iter()
        .map(|e| e.as_u64().expect("the elements entries are handles"))
        .collect();
    let places: Vec<(u64, String)> = spec.call["places"]
        .as_array()
        .expect("the trace carries the places array")
        .iter()
        .map(|p| {
            (
                p[0].as_u64().expect("the places handles are u64"),
                p[1].as_str()
                    .expect("the places entries are strings")
                    .to_string(),
            )
        })
        .collect();
    let legs = new_legs();
    land_drag_image(
        reduce_motion,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("clearDragOverVisuals"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("draggedElements"));
                elements
            }
        },
        places,
        {
            let l = legs.clone();
            move |els: Vec<u64>, pl: Vec<(u64, String)>| {
                let elems = els
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let pl = pl
                    .iter()
                    .map(|(h, p)| format!("{h}:{p}"))
                    .collect::<Vec<_>>()
                    .join(",");
                l.borrow_mut()
                    .push(format!("landOnElements:[{elems}]|{pl}"));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1073 clearDragOverVisuals wiring — the three-leg cleanup:
/// the background and the pinned-class legs fire UNCONDITIONALLY;
/// the split leg fires only in the true domain (the gated member
/// rides the eager bool — the host-resolved default).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_clear_drag_over_visuals(
    spec: &TraceSpec,
) -> Verdict {
    let clear_split = f_bool(&spec.call, "clear_split_drop_indicator");
    let legs = new_legs();
    clear_drag_over_visuals(
        clear_split,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push(String::from("removeDragOverBackground"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("clearDragOverSplit"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push(String::from("removeTabContainersDragoverClass"));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1075 _moveTogetherSelectedTabs wiring — the EMPTY override:
/// the base behavior (moving the selected tabs together) is
/// intentionally suppressed; the JS answer is undefined — the wire
/// encodes NULL (the about_copy_build_info precedent).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_move_together_selected_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let _disposition = move_together_selected_tabs();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1077 getDragImageOffset wiring — the placement offset: the
/// length threshold is STRICT > 1 (the multi-tab domain returns
/// the FIXED literal pair, the rect NEVER read); the rect rides
/// the (left, top, width, height) tuple — width/height unused.
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_get_drag_image_offset(
    spec: &TraceSpec,
) -> Verdict {
    let dragging_tabs: Vec<u64> = spec.call["dragging_tabs"]
        .as_array()
        .expect("the trace carries the dragging_tabs array")
        .iter()
        .map(|t| t.as_u64().expect("the dragging tab handles are u64"))
        .collect();
    let client_x = f_f64(&spec.call["client_x"]);
    let client_y = f_f64(&spec.call["client_y"]);
    let rect_arr = spec.call["rect"]
        .as_array()
        .expect("the trace carries the rect array");
    let rect = (
        f_f64(&rect_arr[0]),
        f_f64(&rect_arr[1]),
        f_f64(&rect_arr[2]),
        f_f64(&rect_arr[3]),
    );
    let (offset_x, offset_y) = get_drag_image_offset(dragging_tabs, client_x, client_y, rect);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(vec![json_f64(offset_x), json_f64(offset_y)]),
        ),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1078 countEssentialColumns wiring — the grid-column count:
/// the first offsetTop rides the Option<f64> (the absent first
/// child folds to null); the children offsets ride the host-
/// extracted Vec<f64> in document order; the zero count folds to
/// null (the `columns || null` JS truthiness).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_count_essential_columns(
    spec: &TraceSpec,
) -> Verdict {
    let first_offset_top = f_opt_f64(&spec.call, "first_offset_top");
    let child_offsets: Vec<f64> = spec.call["child_offsets"]
        .as_array()
        .expect("the trace carries the child_offsets array")
        .iter()
        .map(f_f64)
        .collect();
    let result = count_essential_columns(first_offset_top, child_offsets);
    let actual = match result {
        None => Value::Null,
        Some(columns) => Value::from(columns),
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1086 makeDragImageNonEssential encoding — the
/// MakeDragImageUpdate JSON shape (the snake_case struct keys —
/// the b157/b158 carrier precedent; the optional truncation rides
/// the null member).
fn encode_clone_update(u: &DragCloneUpdate) -> Value {
    let mut obj = Map::new();
    obj.insert(
        "transition_disabled_important".to_string(),
        Value::Bool(u.transition_disabled_important),
    );
    obj.insert(
        "essential_attribute_removed".to_string(),
        Value::Bool(u.essential_attribute_removed),
    );
    obj.insert(
        "pinned_attribute_removed".to_string(),
        Value::Bool(u.pinned_attribute_removed),
    );
    obj.insert(
        "size_styles_reset".to_string(),
        Value::Bool(u.size_styles_reset),
    );
    obj.insert(
        "transform_reset".to_string(),
        Value::Bool(u.transform_reset),
    );
    obj.insert(
        "wrapper_width_px".to_string(),
        Value::String(u.wrapper_width_px.clone()),
    );
    obj.insert(
        "wrapper_height_px".to_string(),
        Value::String(u.wrapper_height_px.clone()),
    );
    obj.insert(
        "text_label_truncated_to".to_string(),
        match &u.text_label_truncated_to {
            None => Value::Null,
            Some(label) => Value::String(label.clone()),
        },
    );
    obj.insert(
        "transition_restored_by_timer".to_string(),
        Value::Bool(u.transition_restored_by_timer),
    );
    Value::Object(obj)
}

/// The MakeDragImageUpdate JSON encoding (the clone updates ride
/// the array; the counts ride the integer lexical form).
fn encode_make_drag_image_update(u: &MakeDragImageUpdate) -> Value {
    let mut obj = Map::new();
    obj.insert("early_returned".to_string(), Value::Bool(u.early_returned));
    obj.insert(
        "essential_flag_reset".to_string(),
        Value::Bool(u.essential_flag_reset),
    );
    obj.insert(
        "model_is_fallback_tab".to_string(),
        Value::Bool(u.model_is_fallback_tab),
    );
    obj.insert(
        "model_is_dragged_tab".to_string(),
        Value::Bool(u.model_is_dragged_tab),
    );
    obj.insert(
        "clones_processed".to_string(),
        Value::from(u.clones_processed as u64),
    );
    obj.insert(
        "clone_updates".to_string(),
        Value::Array(u.clone_updates.iter().map(encode_clone_update).collect()),
    );
    obj.insert(
        "drag_image_updated".to_string(),
        Value::Bool(u.drag_image_updated),
    );
    obj.insert(
        "original_args_len".to_string(),
        Value::from(u.original_args_len as u64),
    );
    Value::Object(obj)
}

/// The Q1086 makeDragImageNonEssential wiring — the pure data-in/
/// out model: the input rides the snake_case carrier keys; the
/// update encodes through encode_make_drag_image_update (the
/// leading guard, the model choice, the js_px sizes, the UTF-16
/// truncation and the always-firing 50 ms timer all ride the
/// REAL port).
pub(in crate::host::equivalence) fn wire_zen_drag_and_drop_make_drag_image_non_essential(
    spec: &TraceSpec,
) -> Verdict {
    let clones: Vec<DragCloneInput> = spec.call["clones"]
        .as_array()
        .expect("the trace carries the clones array")
        .iter()
        .map(|c| DragCloneInput {
            source_is_essential: f_bool(c, "source_is_essential"),
            tab_has_text_label: f_bool(c, "tab_has_text_label"),
            source_label: f_str(c, "source_label"),
        })
        .collect();
    let input = MakeDragImageInput {
        drag_image_essential: f_bool(&spec.call, "drag_image_essential"),
        dragged_tab_has_essential_attr: f_bool(&spec.call, "dragged_tab_has_essential_attr"),
        fallback_tab_found: f_bool(&spec.call, "fallback_tab_found"),
        bounds_width: f_f64(&spec.call["bounds_width"]),
        bounds_height: f_f64(&spec.call["bounds_height"]),
        clones,
        original_drag_image_args_len: spec.call["original_drag_image_args_len"]
            .as_u64()
            .expect("the trace carries the args length")
            as usize,
    };
    let update = make_drag_image_non_essential(&input);
    let actual = encode_make_drag_image_update(&update);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
