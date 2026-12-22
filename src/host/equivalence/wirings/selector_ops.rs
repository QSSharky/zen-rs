// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZEN-SELECTOR family wirings — INTEGRATION-114 (the ZenBoosts
//! cluster slice 3: the ZenSelectorComponent family — the 24 Rust
//! ports of `zen::boosts::selector_ops` + the Q0606 build name-match
//! artifact; 103 trace cells).
//!
//! The leg conventions (the b102-b113 house style — colon-joined,
//! flattened): the SAME-module DONE ports ride as BARE seams (the
//! B255 convention — the composed seams carry NO internal legs); the
//! style-chain seams (get_style → assign_style) ride the identity
//! model (the get_style answer = the element handle); the f64 legs
//! format via the RUST f64 Display (the port-side format! — integral
//! floats lose the «.0»; the NaN renders «NaN» — the json_f64
//! sibling rule for the RESULT side).
//!
//! The TWO lambda-supply modes (the QUESTIONS.md:467 option (c) —
//! the host materialisation on the fact table):
//! (1) find_best_exact_selector — the SKIP-lambda seams (traverse /
//!     get_identification / is_valid_node) are SILENT host
//!     materialisations (NO entry legs — the internal DOM reads ride
//!     the fact table only); the VISIBLE legs are the per-site
//!     get_parent_node reads (the H6 call-count mirror — ×4 per
//!     valid-parent site, ×2 per invalid-parent site) + the
//!     query_selector_all:{doc}:{path} match counts (the falsy «»
//!     → 0 fires NO leg — the H2 pin).
//! (2) get_selection_path — the INLINE mode: the port materialises
//!     the SKIP cluster itself; the wire seams LOG every per-site
//!     read (get_tag_name / get_id / get_class_list / get_parent_node
//!     / get_children / css_escape / query_selector_all_count — the
//!     B306 per-site read model).
//!
//! The Q0606 build artifact: the reversed-join (`pathArray
//! .toReversed().join("")`) rides as the HOST seam closure (the
//! name-match artifact — the queue anchor check_duplicates.rs:636;
//! the INTEGRATION.md:126 precedent) — SILENT in both modes.
//!
//! The initialize_elements FIRE SPEC: the port-OWNED inline bodies
//! (the Box'd mousemove/mouseout listeners) are CAPTURED by the
//! add_event_listener seam and FIRED by the host per the
//! call.fire_mousemove / call.fire_mouseout records (the B159
//! listener-persistence model — the boxes fire REPEATEDLY; the mm
//! records fire FIRST, then the mo records — the mirror model). The
//! #relatedValueIndex field rides an Rc<RefCell<f64>> state cell (the
//! get_related_value_index read / the set_related_value_index write /
//! the mouseout out-seam write — the faithful field model).
//!
//! The update_path_text_field CHAIN-WITNESS: the get_selection seam
//! wires the REAL Q0599 port with ONE SHARED get_selection_path
//! closure (the U6 double-call quirk — the witness counts the TWO
//! total get_selection_path calls: the :578 inter + the :312 direct).
//!
//! The handle-0 adapter: the null-element reads (get_bounding_rect on
//! the null slot — the Q0584 S3 pin) ride NO leg (the handle-0 =
//! falsy/null convention — the port calls the seam; the adapter stays
//! silent and yields None).
//!
//! The NON-TRACE classes (the docs-only, recorded NOT fixed): (1) the
//! clamp NaN-result (the JS Math.min/max PROPAGATE NaN while the Rust
//! f64::min/max IGNORE it — the port doc divergence; the trace format
//! carries no NaN); (2) the get_selection_path tagName-undefined
//! TypeError (the ORIGINAL :607 unguarded read — the port doc
//! :1494-1498; unreachable in-domain). The initialize_elements
//! mousemove degenerate rect (width 0 → NaN) IS traceable — the NaN
//! rides the STRING legs («NaN%», «NaN» index — the M6 pin; the facts
//! stay finite).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::selector_ops::{
    cancel_select, clamp, find_best_exact_selector, get_element_by_id, get_selection,
    get_selection_path, handle_click, handle_event, handle_mouse_move, handle_page_change,
    handle_select, hide_hover_div, hide_selector_component, initialize, initialize_elements,
    remove_highlight, reset_hover_div, set_selector_component_position, set_state, show_highlight,
    show_hover_div, show_selector_component, update_highlight, update_path_text_field,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON)
// ================================================================

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

fn f_i64(call: &Value, key: &str) -> i64 {
    call[key]
        .as_i64()
        .unwrap_or_else(|| panic!("the trace carries the i64 fact {key}"))
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The Option<string> read (null OR absent → None).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the optional string {key}"))
                .to_string(),
        ),
    }
}

fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

fn f_u64_array(call: &Value, key: &str) -> Vec<u64> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the u64 array {key}"))
}

fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the string array {key}"))
}

fn f_rect(call: &Value, key: &str) -> (f64, f64, f64, f64) {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the rect 4-tuple {key}"))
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

/// The Option<u64> leg form (None → «null» — the data leg).
fn fmt_opt_u64(d: Option<u64>) -> String {
    d.map(|x| x.to_string())
        .unwrap_or_else(|| "null".to_string())
}

/// The assign_style leg form (the ordered pairs joined — «k:v,k:v»).
fn fmt_pairs(pairs: &[(&str, String)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{k}:{v}"))
        .collect::<Vec<_>>()
        .join(",")
}

// ================================================================
// the initialize_elements fire-spec local types (the
// type_complexity hygiene — the fire records ride the aliases)
// ================================================================

type FireRect = (f64, f64, f64, f64);
type FireMmRecord = (u64, FireRect, f64);
type FireCtx = Rc<RefCell<(FireRect, f64)>>;
type ListenerBox = Box<dyn FnMut(u64) + 'static>;
type BoxStore = Rc<RefCell<Vec<(String, Rc<RefCell<ListenerBox>>)>>>;

// ================================================================
// the Q0606 build artifact — the reversed-join (the SILENT host
// seam closure in BOTH lambda modes; the name-match artifact —
// the queue anchor check_duplicates.rs:636)
// ================================================================

fn reverse_join(parts: &[String]) -> String {
    parts.iter().rev().cloned().collect::<Vec<_>>().join("")
}

// ================================================================
// the DOM fact table (the find_best SILENT materialisation — the
// QUESTIONS.md:467 option (c); the gsp INLINE mode does NOT need it
// — the port materialises the lambdas, the wire seams log)
// ================================================================

struct DomFacts {
    tag_names: HashMap<String, String>,
    ids: HashMap<String, String>,
    class_lists: HashMap<String, Vec<String>>,
    parents: HashMap<String, u64>,
    children: HashMap<String, Vec<u64>>,
    css_escapes: HashMap<String, String>,
    qsa_counts: HashMap<String, usize>,
}

impl DomFacts {
    fn from_call(call: &Value) -> Self {
        Self {
            tag_names: map_of(call, "tag_names"),
            ids: map_of(call, "ids"),
            class_lists: map_of(call, "class_lists"),
            parents: map_of(call, "parents"),
            children: map_of(call, "children"),
            css_escapes: map_of(call, "css_escapes"),
            qsa_counts: map_of(call, "qsa_counts"),
        }
    }
}

fn tag_of(f: &DomFacts, e: u64) -> String {
    f.tag_names.get(&e.to_string()).cloned().unwrap_or_default()
}

fn id_of(f: &DomFacts, e: u64) -> String {
    f.ids.get(&e.to_string()).cloned().unwrap_or_default()
}

fn class_list_of(f: &DomFacts, e: u64) -> Vec<String> {
    f.class_lists
        .get(&e.to_string())
        .cloned()
        .unwrap_or_default()
}

fn parent_of(f: &DomFacts, e: u64) -> u64 {
    f.parents.get(&e.to_string()).copied().unwrap_or(0)
}

fn children_of(f: &DomFacts, p: u64) -> Vec<u64> {
    f.children.get(&p.to_string()).cloned().unwrap_or_default()
}

fn css_escape_of(f: &DomFacts, s: &str) -> String {
    f.css_escapes
        .get(s)
        .cloned()
        .unwrap_or_else(|| s.to_string())
}

fn qsa_count_of(f: &DomFacts, path: &str) -> usize {
    f.qsa_counts.get(path).copied().unwrap_or(0)
}

// --- the SILENT materialisations (the SKIP §8 cluster — the port
// --- bodies :1517-1665 mirrored MINUS the legs; the literals
// --- VERBATIM PORT-SIDE — the wire restates them for the seam) ---

fn mat_is_valid_node(f: &DomFacts, e: u64) -> bool {
    // the handle-0 falsy adapter (:1519)
    if e == 0 {
        return false;
    }
    // the body short-circuit (:1524 — read 1)
    if tag_of(f, e).to_lowercase() == "body" {
        return false;
    }
    // the html check (:1528 — read 2)
    if tag_of(f, e).to_lowercase() == "html" {
        return false;
    }
    true
}

fn mat_nth_child(f: &DomFacts, e: u64) -> String {
    if e == 0 {
        return String::new();
    }
    // the per-site parent reads ×2 (:1540 + :1544)
    if parent_of(f, e) == 0 {
        return String::new();
    }
    let parent = parent_of(f, e);
    // the children reads ×2 (:1547 + :1559)
    let children = children_of(f, parent);
    let index = children
        .iter()
        .position(|c| *c == e)
        .map_or(0, |pos| pos + 1);
    if index == 1 {
        return ":first-child".to_string();
    }
    if index == children_of(f, parent).len() {
        return ":last-child".to_string();
    }
    format!(":nth-child({index})")
}

fn mat_get_identification(f: &DomFacts, e: u64, specifity: usize) -> String {
    if e == 0 {
        return String::new();
    }
    // the spec<2 id short-circuit (:1577 — the reads ×2)
    let id_seg = if specifity < 2 {
        let id = id_of(f, e);
        if !id.is_empty() {
            format!("#{}", css_escape_of(f, &id))
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    // the spec<1 class short-circuit (:1591 — the reads ×2 + the escape per class)
    let cls_seg = if specifity < 1 {
        let class_list = class_list_of(f, e);
        if !class_list.is_empty() {
            let class_list_spread = class_list_of(f, e);
            format!(
                ".{}",
                class_list_spread
                    .iter()
                    .map(|c| css_escape_of(f, c))
                    .collect::<Vec<_>>()
                    .join(".")
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    // the guarded tag read (:1612 — the reads ×2)
    let tag = if !tag_of(f, e).is_empty() {
        tag_of(f, e).to_lowercase()
    } else {
        String::new()
    };
    format!("{tag}{id_seg}{cls_seg}")
}

fn mat_traverse(f: &DomFacts, e: u64, specifity: usize, path: &mut Vec<String>) {
    let mut current = e;
    if !mat_is_valid_node(f, current) {
        return;
    }
    path.push(mat_nth_child(f, current));
    path.push(mat_get_identification(f, current, specifity));
    // the && short-circuit (:1636 — the parent read 1 only when current != 0)
    if current != 0 && parent_of(f, current) != 0 {
        path.push(" > ".to_string());
        path.push(mat_get_identification(f, parent_of(f, current), 0));
        // the CONST tempBuild (:1645 — the loop RE-QUERIES the same string)
        let temp_build = reverse_join(path);
        // the climb (:1650-1663 — the CONST query + the per-iteration reads)
        while !temp_build.is_empty()
            && qsa_count_of(f, &temp_build) > 1
            && mat_is_valid_node(f, parent_of(f, current))
        {
            current = parent_of(f, current);
            path.push(" > ".to_string());
            path.push(mat_nth_child(f, parent_of(f, current)));
            path.push(mat_get_identification(f, parent_of(f, current), 0));
        }
    }
}

// ================================================================
// the shared get_selection_path closure factories (the
// update_path_text_field CHAIN-WITNESS — the U6 double-call quirk)
// ================================================================

fn make_gsp_seam(
    legs: Rc<RefCell<Vec<String>>>,
    path: Rc<Option<String>>,
) -> impl Fn() -> Option<String> {
    move || {
        legs.borrow_mut().push("get_selection_path".to_string());
        (*path).clone()
    }
}

fn make_qsa_seam(legs: Rc<RefCell<Vec<String>>>, query: Rc<Vec<u64>>) -> impl Fn(&str) -> Vec<u64> {
    move |sel: &str| {
        legs.borrow_mut().push(format!("query_selector_all:{sel}"));
        (*query).clone()
    }
}

// ================================================================
// the wire functions (the 24 ports — the trace-family order)
// ================================================================

/// The Q0598 clamp wiring — the pure js_min(js_max) trio (the f64
/// result — the json_f64 normalisation; the degenerate min>max
/// resolves to MAX — the P4c quirk; the NaN-result class stays
/// UNTRACEABLE — the docs-only divergence).
pub(in crate::host::equivalence) fn wire_selector_ops_clamp(spec: &TraceSpec) -> Verdict {
    let x = f_f64(&spec.call, "x");
    let min = f_f64(&spec.call, "min");
    let max = f_f64(&spec.call, "max");
    let result = clamp(x, min, max);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0582 cancelSelect wiring — the constant STATE_SELECTING leg
/// (the ONE-arg set_state seam form — the cancel_zap sibling shape).
pub(in crate::host::equivalence) fn wire_selector_ops_cancel_select(spec: &TraceSpec) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    cancel_select({
        let l = legs.clone();
        move |s: &str| {
            l.borrow_mut().push(format!("set_state:{s}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0583 updateHighlight wiring — remove → get → show (the
/// argument BEFORE the show — the T2 pin); the generic <S>
/// instantiates to the Q0599 Vec<u64> carrier (the B266 convention).
pub(in crate::host::equivalence) fn wire_selector_ops_update_highlight(
    spec: &TraceSpec,
) -> Verdict {
    let selection: Vec<u64> = f_u64_array(&spec.call, "selection");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    update_highlight(
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_highlight".to_string());
            }
        },
        {
            let l = legs.clone();
            let sel = selection.clone();
            move || -> Vec<u64> {
                l.borrow_mut().push("get_selection".to_string());
                sel.clone()
            }
        },
        {
            let l = legs.clone();
            move |sel: Vec<u64>| {
                let joined = sel
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                l.borrow_mut().push(format!("show_highlight:{joined}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0588 hideHoverDiv wiring — the «none» literal (the P1a/P1b
/// pins).
pub(in crate::host::equivalence) fn wire_selector_ops_hide_hover_div(spec: &TraceSpec) -> Verdict {
    let hover_div = f_u64(&spec.call, "hover_div");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    hide_hover_div(hover_div, {
        let l = legs.clone();
        move |h: u64, v: String| {
            l.borrow_mut().push(format!("set_style_display:{h}:{v}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0589 showHoverDiv wiring — the QUIRK «initial» literal (NOT
/// «block»/«flex» — the P2b pin).
pub(in crate::host::equivalence) fn wire_selector_ops_show_hover_div(spec: &TraceSpec) -> Verdict {
    let hover_div = f_u64(&spec.call, "hover_div");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    show_hover_div(hover_div, {
        let l = legs.clone();
        move |h: u64, v: String| {
            l.borrow_mut().push(format!("set_style_display:{h}:{v}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0590 resetHoverDiv wiring — the getElementById → .style →
/// assign «0px» quartet (the identity style model).
pub(in crate::host::equivalence) fn wire_selector_ops_reset_hover_div(spec: &TraceSpec) -> Verdict {
    let elem_answer = f_u64(&spec.call, "elem_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    reset_hover_div(
        {
            let l = legs.clone();
            move |ident: &str| -> u64 {
                l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                elem_answer
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> u64 {
                l.borrow_mut().push(format!("get_style:{e}"));
                e
            }
        },
        {
            let l = legs.clone();
            move |h: u64, pairs: Vec<(&str, String)>| {
                l.borrow_mut()
                    .push(format!("assign_style:{h}:{}", fmt_pairs(&pairs)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0591 hideSelectorComponent wiring — the «hidden» visibility
/// literal.
pub(in crate::host::equivalence) fn wire_selector_ops_hide_selector_component(
    spec: &TraceSpec,
) -> Verdict {
    let selector_component = f_u64(&spec.call, "selector_component");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    hide_selector_component(selector_component, {
        let l = legs.clone();
        move |h: u64, v: String| {
            l.borrow_mut().push(format!("set_style_visibility:{h}:{v}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0592 showSelectorComponent wiring — the «visible» write
/// FIRST + the positioner LAST (the P5a/P5c pins).
pub(in crate::host::equivalence) fn wire_selector_ops_show_selector_component(
    spec: &TraceSpec,
) -> Verdict {
    let selector_component = f_u64(&spec.call, "selector_component");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    show_selector_component(
        selector_component,
        {
            let l = legs.clone();
            move |h: u64, v: String| {
                l.borrow_mut().push(format!("set_style_visibility:{h}:{v}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("set_selector_component_position".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0578 getElementById wiring — the content-root hop; the
/// answer VERBATIM (no ?? — the E2 Some(0) pin; None rides null).
pub(in crate::host::equivalence) fn wire_selector_ops_get_element_by_id(
    spec: &TraceSpec,
) -> Verdict {
    let id = f_str(&spec.call, "id");
    let answer = f_opt_u64(&spec.call, "answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = get_element_by_id(&id, {
        let l = legs.clone();
        move |qid: &str| -> Option<u64> {
            l.borrow_mut().push(format!("root_get_element_by_id:{qid}"));
            answer
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, Value::from),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0595 handlePageChange wiring — the strict !== «selected»
/// guard (case-sensitive — the H6 pin) + the two trailing legs.
pub(in crate::host::equivalence) fn wire_selector_ops_handle_page_change(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_page_change(
        &current_state,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("update_highlight".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("set_selector_component_position".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0574 initialize wiring — the guard (SILENT) + the full path;
/// mark_initialized LAST; the written-state return Some(content).
pub(in crate::host::equivalence) fn wire_selector_ops_initialize(spec: &TraceSpec) -> Verdict {
    let initialized = f_bool(&spec.call, "initialized");
    let doc = f_u64(&spec.call, "doc");
    let fragment = f_u64(&spec.call, "fragment");
    let content_answer = f_u64(&spec.call, "content_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = initialize(
        initialized,
        doc,
        fragment,
        {
            let l = legs.clone();
            move |d: u64| -> u64 {
                l.borrow_mut().push(format!("insert_anonymous_content:{d}"));
                content_answer
            }
        },
        {
            let l = legs.clone();
            move |content: u64, frag: u64| {
                l.borrow_mut()
                    .push(format!("append_child:{content}:{frag}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("initialize_elements".to_string());
            }
        },
        {
            let l = legs.clone();
            move |s: &str| {
                l.borrow_mut().push(format!("set_state:{s}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("mark_initialized".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, Value::from),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0585 removeHighlight wiring — the five legs: container →
/// display → innerHTML → shadow → display (the ids VERBATIM
/// PORT-SIDE).
pub(in crate::host::equivalence) fn wire_selector_ops_remove_highlight(
    spec: &TraceSpec,
) -> Verdict {
    let container = f_u64(&spec.call, "container");
    let shadow = f_u64(&spec.call, "shadow");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    remove_highlight(
        {
            let l = legs.clone();
            move |ident: &str| -> u64 {
                l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                if ident == "highlight-shadow" {
                    shadow
                } else {
                    container
                }
            }
        },
        {
            let l = legs.clone();
            move |h: u64, v: String| {
                l.borrow_mut().push(format!("set_style_display:{h}:{v}"));
            }
        },
        {
            let l = legs.clone();
            move |h: u64, html: String| {
                l.borrow_mut().push(format!("set_inner_html:{h}:{html}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0599 getSelection wiring — the falsy guard on the string
/// (None OR «» → the EMPTY list; «0» TRUTHY — the G2/G3/G4 pins);
/// the survivor flows VERBATIM (the G5 pin); getPath BEFORE query
/// (the G6 pin).
pub(in crate::host::equivalence) fn wire_selector_ops_get_selection(spec: &TraceSpec) -> Verdict {
    let path_answer = f_opt_str(&spec.call, "path_answer");
    let query_answer: Vec<u64> = f_u64_array(&spec.call, "query_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = get_selection(
        make_gsp_seam(legs.clone(), Rc::new(path_answer)),
        make_qsa_seam(legs.clone(), Rc::new(query_answer)),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(result.into_iter().map(Value::from).collect()),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0586 updatePathTextField wiring — the CHAIN-WITNESS: the
/// get_selection seam wires the REAL Q0599 port with the SHARED
/// get_selection_path closure (the U6 double-call quirk — the TWO
/// total get_selection_path calls ride the legs); the 64 constant
/// chars().take truncation (the U4 format).
pub(in crate::host::equivalence) fn wire_selector_ops_update_path_text_field(
    spec: &TraceSpec,
) -> Verdict {
    let path_rc = Rc::new(f_opt_str(&spec.call, "path_answer"));
    let query_rc = Rc::new(f_u64_array(&spec.call, "query_answer"));
    let preview_handle = f_u64(&spec.call, "preview_handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    update_path_text_field(
        {
            // the chain-witness: the REAL Q0599 get_selection port
            let l = legs.clone();
            let path_rc = path_rc.clone();
            let query_rc = query_rc.clone();
            move || -> Vec<u64> {
                l.borrow_mut().push("get_selection".to_string());
                get_selection(
                    make_gsp_seam(l.clone(), path_rc.clone()),
                    make_qsa_seam(l.clone(), query_rc.clone()),
                )
            }
        },
        // the DIRECT :312 leg — the SHARED closure (call #2)
        make_gsp_seam(legs.clone(), path_rc),
        {
            let l = legs.clone();
            move |ident: &str| -> u64 {
                l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                preview_handle
            }
        },
        {
            let l = legs.clone();
            move |h: u64, text: String| {
                l.borrow_mut().push(format!("set_html:{h}:{text}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0581 handleSelect wiring — getPath → remove → reset → rAF
/// (the deferred body RUNS — the host model — the L4 pin); inside the
/// rAF: set_state(selecting, None) UNCONDITIONAL (the L6 pin — the
/// TWO-arg seam form) + the cssPath falsy guard gating ONLY on_select
/// (the «0» TRUTHY — the L2/L3 pins).
pub(in crate::host::equivalence) fn wire_selector_ops_handle_select(spec: &TraceSpec) -> Verdict {
    let path = f_opt_str(&spec.call, "path");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_select(
        make_gsp_seam(legs.clone(), Rc::new(path)),
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_highlight".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("reset_hover_div".to_string());
            }
        },
        {
            let l = legs.clone();
            move |boxed: Box<dyn FnOnce() + 'static>| {
                l.borrow_mut().push("request_animation_frame".to_string());
                boxed();
            }
        },
        {
            let l = legs.clone();
            move |s: &str, data: Option<u64>| {
                l.borrow_mut()
                    .push(format!("set_state:{s}:{}", fmt_opt_u64(data)));
            }
        },
        {
            let l = legs.clone();
            move |p: &str| {
                l.borrow_mut().push(format!("on_select:{p}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0576 setState wiring — the #currentState write FIRST; NO
/// default (the third state = the write ONLY — the S3 pin); the
/// data-IGNORED selecting branch (the S2 quirk); the TWO-arg leg
/// forms (set_selected_element:null / set_state:selected:{handle}).
pub(in crate::host::equivalence) fn wire_selector_ops_set_state(spec: &TraceSpec) -> Verdict {
    let new_state = f_str(&spec.call, "new_state");
    let data = f_opt_u64(&spec.call, "data");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_state(
        &new_state,
        data,
        {
            let l = legs.clone();
            move |s: &str| {
                l.borrow_mut().push(format!("set_current_state:{s}"));
            }
        },
        {
            let l = legs.clone();
            move |d: Option<u64>| {
                l.borrow_mut()
                    .push(format!("set_selected_element:{}", fmt_opt_u64(d)));
            }
        },
        {
            let l = legs.clone();
            move |idx: u64| {
                l.borrow_mut()
                    .push(format!("set_related_value_index:{idx}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("hide_hover_div".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("show_selector_component".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("update_highlight".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("update_path_text_field".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("show_hover_div".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("hide_selector_component".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_highlight".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0597 handleClick wiring — the || short-circuit guard (the
/// identity match skips the contains leg — the H1 pin) + the
/// immediate/fallback split (the H6/H7 pins).
pub(in crate::host::equivalence) fn wire_selector_ops_handle_click(spec: &TraceSpec) -> Verdict {
    let target = f_u64(&spec.call, "target");
    let document_element = f_u64(&spec.call, "document_element");
    let body = f_u64(&spec.call, "body");
    let current_state = f_str(&spec.call, "current_state");
    let is_zen_content = f_bool(&spec.call, "is_zen_content");
    let immediate = f_bool(&spec.call, "immediate");
    let contains_answer = f_bool(&spec.call, "contains_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_click(
        target,
        document_element,
        body,
        &current_state,
        is_zen_content,
        immediate,
        {
            let l = legs.clone();
            move |de: u64, t: u64| -> bool {
                l.borrow_mut().push(format!("contains:{de}:{t}"));
                contains_answer
            }
        },
        {
            let l = legs.clone();
            move |d: Option<u64>| {
                l.borrow_mut()
                    .push(format!("set_selected_element:{}", fmt_opt_u64(d)));
            }
        },
        {
            let l = legs.clone();
            move |idx: u64| {
                l.borrow_mut()
                    .push(format!("set_related_value_index:{idx}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("handle_select".to_string());
            }
        },
        {
            let l = legs.clone();
            move |s: &str, d: Option<u64>| {
                l.borrow_mut()
                    .push(format!("set_state:{s}:{}", fmt_opt_u64(d)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0596 handleMouseMove wiring — the identity guard PRECEDES
/// the zen branch (the M8 pin); the zen leg writes NOTHING (the stale
/// field — the M4 quirk); the write+show run BEFORE guard 2 (the M6
/// pin); the geometry: the padding-5 four-key assign TOP-FIRST (the
/// M7 pin — the show_highlight LEFT-first contrast).
pub(in crate::host::equivalence) fn wire_selector_ops_handle_mouse_move(
    spec: &TraceSpec,
) -> Verdict {
    let event_target = f_u64(&spec.call, "event_target");
    let is_zen_content = f_bool(&spec.call, "is_zen_content");
    let last_over_element = f_u64(&spec.call, "last_over_element");
    let current_state = f_str(&spec.call, "current_state");
    let rect = f_rect(&spec.call, "rect");
    let hover_div_answer = f_u64(&spec.call, "hover_div_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_mouse_move(
        event_target,
        is_zen_content,
        last_over_element,
        &current_state,
        {
            let l = legs.clone();
            move |e: u64| {
                l.borrow_mut().push(format!("set_last_over_element:{e}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("show_hover_div".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("hide_hover_div".to_string());
            }
        },
        {
            let l = legs.clone();
            move |ident: &str| -> u64 {
                l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                hover_div_answer
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> u64 {
                l.borrow_mut().push(format!("get_style:{e}"));
                e
            }
        },
        {
            let l = legs.clone();
            move |h: u64, pairs: Vec<(&str, String)>| {
                l.borrow_mut()
                    .push(format!("assign_style:{h}:{}", fmt_pairs(&pairs)));
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> (f64, f64, f64, f64) {
                l.borrow_mut().push(format!("get_bounding_rect:{e}"));
                rect
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0584 showHighlight wiring — the 100-cap (the check BEFORE
/// the increment — the S2 pin); the null slot CONSUMED (the S3 pin —
/// the handle-0 rect read rides NO leg); the LEFT-first keys (the S4
/// pin); the container-first/shadow-last unconditional frame (the
/// S1/S7/S8 pins).
pub(in crate::host::equivalence) fn wire_selector_ops_show_highlight(spec: &TraceSpec) -> Verdict {
    let selection: Vec<u64> = f_u64_array(&spec.call, "selection");
    let container = f_u64(&spec.call, "container");
    let shadow = f_u64(&spec.call, "shadow");
    let rects: HashMap<String, Option<Vec<f64>>> = map_of(&spec.call, "rects");
    let div_handles: Vec<u64> = f_u64_array(&spec.call, "div_handles");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let div_cursor = Rc::new(RefCell::new(0usize));
    show_highlight(
        selection,
        {
            let l = legs.clone();
            move |ident: &str| -> u64 {
                l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                if ident == "highlight-shadow" {
                    shadow
                } else {
                    container
                }
            }
        },
        {
            let l = legs.clone();
            move |h: u64, v: String| {
                l.borrow_mut().push(format!("set_style_display:{h}:{v}"));
            }
        },
        {
            let l = legs.clone();
            let cursor = div_cursor.clone();
            let handles = div_handles.clone();
            move |tag: &str| -> u64 {
                l.borrow_mut().push(format!("create_element:{tag}"));
                let idx = *cursor.borrow();
                *cursor.borrow_mut() = idx + 1;
                handles[idx]
            }
        },
        {
            let l = legs.clone();
            move |h: u64, cls: &str| {
                l.borrow_mut().push(format!("class_list_add:{h}:{cls}"));
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> u64 {
                l.borrow_mut().push(format!("get_style:{e}"));
                e
            }
        },
        {
            let l = legs.clone();
            move |h: u64, pairs: Vec<(&str, String)>| {
                l.borrow_mut()
                    .push(format!("assign_style:{h}:{}", fmt_pairs(&pairs)));
            }
        },
        {
            let l = legs.clone();
            move |parent: u64, child: u64| {
                l.borrow_mut()
                    .push(format!("append_child:{parent}:{child}"));
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> Option<(f64, f64, f64, f64)> {
                // the handle-0 adapter: the null-slot rect read rides
                // NO leg (the S3 pin — the port calls the seam; the
                // adapter stays silent).
                if e == 0 {
                    return None;
                }
                l.borrow_mut().push(format!("get_bounding_rect:{e}"));
                match rects.get(&e.to_string()) {
                    None => None,
                    Some(None) => None,
                    Some(Some(r)) if r.len() == 4 => Some((r[0], r[1], r[2], r[3])),
                    Some(Some(r)) => {
                        panic!("the rects fact is a 4-tuple (got {})", r.len())
                    }
                }
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0594 handleEvent wiring — the isZenContent chain + the
/// stop-rides-OUTSIDE-if quirk (the H7/H8 pins — «contextmenu» /
/// «pointerdown» skip preventDefault but STILL stop); the scroll/
/// resize branch RETURNS (the tail never rides — the H3/H4 pins).
pub(in crate::host::equivalence) fn wire_selector_ops_handle_event(spec: &TraceSpec) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let prevent = f_bool(&spec.call, "prevent");
    let has_closest_answer = f_bool(&spec.call, "has_closest_answer");
    let closest_answer = f_opt_str(&spec.call, "closest_answer");
    let zen_ids: Vec<String> = f_str_array(&spec.call, "zen_ids");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_event(
        &event_type,
        prevent,
        {
            let l = legs.clone();
            move || -> bool {
                // the BARE leg (the answer gates the chain but does NOT
                // ride the witness — the H9 pin).
                l.borrow_mut()
                    .push("has_original_target_closest".to_string());
                has_closest_answer
            }
        },
        {
            let l = legs.clone();
            let answer = closest_answer.clone();
            move |sel: &str| -> Option<String> {
                l.borrow_mut().push(format!("closest_div_id:{sel}"));
                answer.clone()
            }
        },
        {
            let l = legs.clone();
            let ids = zen_ids.clone();
            move |id: &str| -> bool {
                l.borrow_mut()
                    .push(format!("zen_content_ids_contains:{id}"));
                ids.iter().any(|z| z == id)
            }
        },
        {
            let l = legs.clone();
            move |is_zen: bool| {
                l.borrow_mut().push(format!("handle_click_branch:{is_zen}"));
            }
        },
        {
            let l = legs.clone();
            move |is_zen: bool| {
                l.borrow_mut()
                    .push(format!("handle_mouse_move_branch:{is_zen}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("handle_page_change_branch".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("prevent_default".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("stop_immediate_propagation".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0593 setSelectorComponentPosition wiring — the bounds rect
/// read ONCE (the P8 pin); distance 8 + windowPadding 10 (the
/// port-side constants); the TOP-first assign (the P9 pin) + the
/// transformOrigin SEPARATE write (the P9b pin); the f64 legs via
/// the Rust Display (the fractional values — the P7 pin).
pub(in crate::host::equivalence) fn wire_selector_ops_set_selector_component_position(
    spec: &TraceSpec,
) -> Verdict {
    let selected_element = f_u64(&spec.call, "selected_element");
    let selector_component = f_u64(&spec.call, "selector_component");
    let safe_area_top = f_f64(&spec.call, "safe_area_top");
    let safe_area_bottom = f_f64(&spec.call, "safe_area_bottom");
    let safe_area_left = f_f64(&spec.call, "safe_area_left");
    let safe_area_right = f_f64(&spec.call, "safe_area_right");
    let inner_width = f_f64(&spec.call, "inner_width");
    let inner_height = f_f64(&spec.call, "inner_height");
    let selected_rect = f_rect(&spec.call, "selected_rect");
    let component_rect = f_rect(&spec.call, "component_rect");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_selector_component_position(
        selected_element,
        selector_component,
        safe_area_top,
        safe_area_bottom,
        safe_area_left,
        safe_area_right,
        inner_width,
        inner_height,
        {
            let l = legs.clone();
            move |e: u64| -> (f64, f64, f64, f64) {
                l.borrow_mut().push(format!("selected_element_rect:{e}"));
                selected_rect
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> (f64, f64, f64, f64) {
                l.borrow_mut().push(format!("selector_component_rect:{e}"));
                component_rect
            }
        },
        {
            let l = legs.clone();
            move |e: u64| -> u64 {
                l.borrow_mut().push(format!("get_style:{e}"));
                e
            }
        },
        {
            let l = legs.clone();
            move |h: u64, pairs: Vec<(&str, String)>| {
                l.borrow_mut()
                    .push(format!("assign_style:{h}:{}", fmt_pairs(&pairs)));
            }
        },
        {
            let l = legs.clone();
            move |h: u64, origin: String| {
                l.borrow_mut()
                    .push(format!("set_style_transform_origin:{h}:{origin}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0575 initializeElements wiring — the five lookups
/// INTERLEAVED with the five registrations (the M1/M2 pins); the
/// bind seam called TWICE (the TWO separate .bind() objects — the M3
/// pin); the FIRE SPEC: the port-OWNED inline boxes are captured +
/// fired per the fire records (the B159 persistence model — the mm
/// records FIRST, then the mo records); the #relatedValueIndex field
/// rides the state cell (the faithful field model).
pub(in crate::host::equivalence) fn wire_selector_ops_initialize_elements(
    spec: &TraceSpec,
) -> Verdict {
    let id_answers: HashMap<String, u64> = map_of(&spec.call, "id_answers");
    let bind_answers: Vec<u64> = f_u64_array(&spec.call, "bind_answers");
    let last_index = spec
        .call
        .get("last_index")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    // the fire records (the optional keys — the mirror .get model;
    // the JSON null rides Some(Value::Null) — the None arm)
    let fire_mm: Vec<FireMmRecord> = match spec.call.get("fire_mousemove") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the fire_mousemove records are an array"))
            .iter()
            .map(|r| {
                (
                    r["event"]
                        .as_u64()
                        .unwrap_or_else(|| panic!("the fire record carries the event")),
                    serde_json::from_value(r["rect"].clone())
                        .unwrap_or_else(|_| panic!("the fire record carries the rect")),
                    r["client_x"]
                        .as_f64()
                        .unwrap_or_else(|| panic!("the fire record carries the client_x")),
                )
            })
            .collect(),
    };
    let fire_mo: Vec<u64> = match spec.call.get("fire_mouseout") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the fire_mouseout records are an array"))
            .iter()
            .map(|r| {
                r["event"]
                    .as_u64()
                    .unwrap_or_else(|| panic!("the fire record carries the event"))
            })
            .collect(),
    };

    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let ids = Rc::new(id_answers);
    let binds = Rc::new(bind_answers);
    let cursor = Rc::new(RefCell::new(0usize));
    let state_cell = Rc::new(RefCell::new(last_index));
    // the fire context (the current record's rect + client_x)
    let fire_ctx: FireCtx = Rc::new(RefCell::new(((0.0, 0.0, 0.0, 0.0), 0.0)));
    // the captured listener boxes (the port-OWNED inline bodies)
    let boxes: BoxStore = Rc::new(RefCell::new(Vec::new()));

    let (hover_div, selector_component, cancel_button, select_this_button, select_related_slider) =
        initialize_elements(
            {
                let l = legs.clone();
                let ids = ids.clone();
                move |ident: &str| -> u64 {
                    l.borrow_mut().push(format!("get_element_by_id:{ident}"));
                    *ids.get(ident).unwrap_or(&0)
                }
            },
            {
                let l = legs.clone();
                let binds = binds.clone();
                let cursor = cursor.clone();
                move || -> u64 {
                    let h = {
                        let mut c = cursor.borrow_mut();
                        let h = binds[*c];
                        *c += 1;
                        h
                    };
                    l.borrow_mut().push(format!("bind_cancel_select:{h}"));
                    h
                }
            },
            {
                let l = legs.clone();
                let binds = binds.clone();
                let cursor = cursor.clone();
                move || -> u64 {
                    let h = {
                        let mut c = cursor.borrow_mut();
                        let h = binds[*c];
                        *c += 1;
                        h
                    };
                    l.borrow_mut().push(format!("bind_handle_select:{h}"));
                    h
                }
            },
            {
                let l = legs.clone();
                move |b: u64, ev: &str, bind: u64| {
                    l.borrow_mut().push(format!("add_listener:{b}:{ev}:{bind}"));
                }
            },
            {
                let l = legs.clone();
                let boxes = boxes.clone();
                move |h: u64, ev: &str, boxed: ListenerBox| {
                    l.borrow_mut().push(format!("add_event_listener:{h}:{ev}"));
                    boxes
                        .borrow_mut()
                        .push((ev.to_string(), Rc::new(RefCell::new(boxed))));
                }
            },
            {
                let l = legs.clone();
                let ctx = fire_ctx.clone();
                move |e: u64| -> (f64, f64, f64, f64) {
                    l.borrow_mut().push(format!("current_target_rect:{e}"));
                    ctx.borrow().0
                }
            },
            {
                let l = legs.clone();
                let ctx = fire_ctx.clone();
                move |e: u64| -> f64 {
                    l.borrow_mut().push(format!("client_x:{e}"));
                    ctx.borrow().1
                }
            },
            {
                let l = legs.clone();
                move |e: u64, style: String| {
                    l.borrow_mut().push(format!("set_target_style:{e}:{style}"));
                }
            },
            {
                let l = legs.clone();
                let cell = state_cell.clone();
                move || -> f64 {
                    l.borrow_mut().push("get_related_value_index".to_string());
                    *cell.borrow()
                }
            },
            {
                let l = legs.clone();
                let cell = state_cell.clone();
                move |v: f64| {
                    l.borrow_mut().push(format!("set_related_value_index:{v}"));
                    *cell.borrow_mut() = v;
                }
            },
            {
                let l = legs.clone();
                move || {
                    l.borrow_mut().push("update_highlight".to_string());
                }
            },
            {
                let l = legs.clone();
                move || {
                    l.borrow_mut().push("update_path_text_field".to_string());
                }
            },
            {
                let l = legs.clone();
                move |e: u64, prop: &str| {
                    l.borrow_mut()
                        .push(format!("remove_current_target_property:{e}:{prop}"));
                }
            },
            {
                let l = legs.clone();
                let cell = state_cell.clone();
                move |v: f64| {
                    l.borrow_mut()
                        .push(format!("set_related_value_index_out:{v}"));
                    *cell.borrow_mut() = v;
                }
            },
            {
                let l = legs.clone();
                move || {
                    l.borrow_mut().push("update_highlight_out".to_string());
                }
            },
            {
                let l = legs.clone();
                move || {
                    l.borrow_mut()
                        .push("update_path_text_field_out".to_string());
                }
            },
        );

    // the FIRE phase (the host model — the B159 persistence: the
    // boxes fire REPEATEDLY; the mm records FIRST, then the mo
    // records — the mirror model).
    for (event, rect, client_x) in &fire_mm {
        *fire_ctx.borrow_mut() = (*rect, *client_x);
        let mm_box = boxes
            .borrow()
            .iter()
            .find(|(e, _)| e == "mousemove")
            .map(|(_, b)| b.clone())
            .unwrap_or_else(|| panic!("the port registered the mousemove listener"));
        let mut b = mm_box.borrow_mut();
        b(*event);
    }
    for event in &fire_mo {
        let mo_box = boxes
            .borrow()
            .iter()
            .find(|(e, _)| e == "mouseout")
            .map(|(_, b)| b.clone())
            .unwrap_or_else(|| panic!("the port registered the mouseout listener"));
        let mut b = mo_box.borrow_mut();
        b(*event);
    }

    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(vec![
                Value::from(hover_div),
                Value::from(selector_component),
                Value::from(cancel_button),
                Value::from(select_this_button),
                Value::from(select_related_slider),
            ]),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0607 findBestExactSelector wiring — Design A (the thin
/// legs): the SKIP-lambda seams (traverse / get_identification /
/// is_valid_node) are the SILENT host materialisations on the fact
/// table (the QUESTIONS.md:467 option (c)); the VISIBLE legs are the
/// per-site get_parent_node reads (the H6 call-count mirror) + the
/// query_selector_all:{doc}:{path} match counts (the falsy «» → 0
/// fires NO leg — the H2 pin); the Q0606 build rides the SILENT
/// reversed-join seam.
pub(in crate::host::equivalence) fn wire_selector_ops_find_best_exact_selector(
    spec: &TraceSpec,
) -> Verdict {
    let element = f_u64(&spec.call, "element");
    let doc = f_u64(&spec.call, "document");
    let facts = Rc::new(DomFacts::from_call(&spec.call));
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = find_best_exact_selector(
        element,
        doc,
        {
            let f = facts.clone();
            move |e: u64, s: usize, p: &mut Vec<String>| {
                mat_traverse(&f, e, s, p);
            }
        },
        {
            let f = facts.clone();
            move |e: u64, s: usize| -> String { mat_get_identification(&f, e, s) }
        },
        {
            let f = facts.clone();
            move |e: u64| -> bool { mat_is_valid_node(&f, e) }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |e: u64| -> u64 {
                // the VISIBLE per-site read (the H6 call-count mirror)
                l.borrow_mut().push(format!("get_parent_node:{e}"));
                parent_of(&f, e)
            }
        },
        // the Q0606 build artifact — the SILENT reversed-join
        |parts: &[String]| -> String { reverse_join(parts) },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |d: u64, path: &str| -> usize {
                l.borrow_mut()
                    .push(format!("query_selector_all:{d}:{path}"));
                qsa_count_of(&f, path)
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            answer.map_or(Value::Null, Value::from),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0600 getSelectionPath wiring — the INLINE mode: the port
/// materialises the SKIP §8 cluster itself; the wire seams LOG every
/// per-site read (the B306 per-site read model — get_tag_name /
/// get_id / get_class_list / get_parent_node / get_children /
/// css_escape / query_selector_all_count); the default case rides
/// the find_best BARE seam (the 2-arg witness — the U2 pin); the
/// Q0606 build rides the SILENT reversed-join seam.
pub(in crate::host::equivalence) fn wire_selector_ops_get_selection_path(
    spec: &TraceSpec,
) -> Verdict {
    let document = f_u64(&spec.call, "document");
    let related_value_index = f_i64(&spec.call, "related_value_index");
    let selected_element = f_u64(&spec.call, "selected_element");
    let find_best_answer = f_opt_str(&spec.call, "find_best_answer");
    let facts = Rc::new(DomFacts::from_call(&spec.call));
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = get_selection_path(
        document,
        related_value_index,
        selected_element,
        {
            let f = facts.clone();
            let l = legs.clone();
            move |e: u64| -> String {
                l.borrow_mut().push(format!("get_tag_name:{e}"));
                tag_of(&f, e)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |e: u64| -> String {
                l.borrow_mut().push(format!("get_id:{e}"));
                id_of(&f, e)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |e: u64| -> Vec<String> {
                l.borrow_mut().push(format!("get_class_list:{e}"));
                class_list_of(&f, e)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |e: u64| -> u64 {
                l.borrow_mut().push(format!("get_parent_node:{e}"));
                parent_of(&f, e)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |p: u64| -> Vec<u64> {
                l.borrow_mut().push(format!("get_children:{p}"));
                children_of(&f, p)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |s: &str| -> String {
                l.borrow_mut().push(format!("css_escape:{s}"));
                css_escape_of(&f, s)
            }
        },
        {
            let f = facts.clone();
            let l = legs.clone();
            move |d: u64, path: &str| -> usize {
                l.borrow_mut()
                    .push(format!("query_selector_all_count:{d}:{path}"));
                qsa_count_of(&f, path)
            }
        },
        // the Q0606 build artifact — the SILENT reversed-join
        |parts: &[String]| -> String { reverse_join(parts) },
        {
            let l = legs.clone();
            let answer = find_best_answer.clone();
            move |sel: u64, d: u64| -> Option<String> {
                l.borrow_mut()
                    .push(format!("find_best_exact_selector:{sel}:{d}"));
                answer.clone()
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            answer.map_or(Value::Null, Value::from),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
