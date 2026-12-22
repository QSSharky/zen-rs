// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPLIT-VIEW family wirings — INTEGRATION-123 (the
//! ZenViewSplitter.mjs family, slice 1 — the PURE geometry triad +
//! the tree reads + the state accessors + the seam ports: the
//! SIXTEEN DONE ports of the split-view domain — the nodes-arena
//! reads Q2808/Q2809/Q2868 + the geometry triad Q2820/Q2831/Q2832 +
//! the state accessors Q2842/Q2843/Q2844/Q2888/Q2894 + the seam
//! ports Q2835/Q2837/Q2869/Q2872/Q2889 — 55 trace cells).
//!
//! The f32 CLASS ARRIVES HERE (the FIRST family whose arena
//! carries f32): the split_view arena sizes are f32 (nodes.rs
//! nsSplitLeafNode.size_in_parent — the port-phase MODEL adaptation
//! of the JS float64 sizes). The b112 TRIG_PORTS precedent: the
//! traces PIN the f32/python value (the artifact side); the Node
//! probe is the STRUCTURAL cross-check; the delta is RECORDED in
//! the slice entry, NOT fixed. The EXACT sizes (the powers of two —
//! 50/75/100) keep f32==f64; ONE dust cell (height_in_parent
//! float_dust, size = 100/3) carries the recorded delta.
//!
//! The UNTRACEABLE class «throw-vs-total»: the JS no-guard legs
//! THROW TypeError (heightInParent/widthInParent WITHOUT a parent —
//! this.parent.direction on null; splitViewBrowsers at an
//! out-of-range currentView — undefined.tabs), the Rust ports are
//! TOTAL-by-contract (100.0 / [] — the port docs pin the contract).
//! The class is DOCUMENTED, NOT traced (the -0/astral precedent —
//! the entry records it; NO cell rides it).
//!
//! The leg conventions (the b102-b122 house style — colon-joined,
//! flattened; EVERY seam call rides a leg, and the leg carries what
//! the port ACTUALLY passed — the VERBATIM literal pin): the
//! ambient reads ride get_tabpanels:{handle} /
//! hides_tabs_toolbar:{bool} / get_computed_transition_property:
//! {string} (the seam VALUE rides the leg); the field swap rides
//! read_field:{obj}:{field}:{value} + write_field:{obj}:{field}:
//! {value} — the FOUR-step order (read1 -> read2 -> write1 ->
//! write2 — the swapped value flows read1 -> write2); the event
//! dispatch rides dispatch_event:{item}:{name}:true:false — the
//! trailing flag pair is the VERBATIM bubbles=true / cancelable=
//! false; the listener attach rides add_event_listener:
//! {container}:mousedown (the VERBATIM event name lives IN the
//! port); the style reset rides remove_attribute:{container}:
//! zen-split + class_list_remove:{container}:deck-selected (the
//! guard leg ONLY under the default-off flag); the browser map
//! rides linked_browser:{tab} (ONE per tab, order preserved). The
//! PURE ports (opposite_side / calculate_hover_side /
//! calculate_drop_side / split_view_active /
//! can_open_link_in_split_view + the tree reads) ride NO legs; the
//! void ports (swap_field / dispatch_item_event / style_container /
//! reset_container_style) ride the NULL result.

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::split_view::nodes::ZenViewSplitterNodes;
use crate::zen::split_view::{
    calculate_drop_side, calculate_hover_side, dispatch_item_event, flush_style, opposite_side,
    reset_container_style, style_container, swap_field, SplitData, ZenViewSplitter,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON)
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

fn f_f64(call: &Value, key: &str) -> f64 {
    serde_json::from_value::<f64>(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the f64 fact {key}"))
}

/// The DOMRect 4-tuple read (left, top, width, height — the
/// calculate_hover_side/calculate_drop_side carrier convention; the
/// right/bottom bounds are DERIVED in the ports — the DOMRect
/// relation).
fn f_rect4(call: &Value, key: &str) -> (f64, f64, f64, f64) {
    let arr: [f64; 4] = serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the rect 4-tuple {key}"));
    (arr[0], arr[1], arr[2], arr[3])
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
// the state builders (the arena + the field facts)
// ================================================================

/// The trace arena spec -> the ZenViewSplitterNodes arena: the
/// FIRST pass creates the nodes in the insertion order (= the Rust
/// Vec indices — the trace convention); the SECOND pass runs the
/// children lists (the set_children — the parent refs, the JS
/// children setter `ZenViewSplitter.mjs:52-57` mirror). The sizes
/// ride the f32 conversion (the f32 CLASS — the trace literals are
/// f64; the arena fields are f32; the json_f64 normalization
/// aligns the result serialization with the JS record).
fn build_arena(call: &Value) -> ZenViewSplitterNodes {
    let mut arena = ZenViewSplitterNodes::new();
    let nodes = call["arena"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the arena nodes"));
    for spec in nodes {
        let size = spec["size"]
            .as_f64()
            .unwrap_or_else(|| panic!("the arena node carries the size")) as f32;
        match spec["type"].as_str() {
            Some("leaf") => {
                let tab = spec["tab"]
                    .as_str()
                    .unwrap_or_else(|| panic!("the arena leaf carries the tab"))
                    .to_string();
                arena.add_leaf(tab, size);
            }
            Some("splitter") => {
                let direction = spec["direction"]
                    .as_str()
                    .unwrap_or_else(|| panic!("the arena splitter carries the direction"))
                    .to_string();
                arena.add_split(&direction, size);
            }
            other => panic!("the arena node type is leaf or splitter: {other:?}"),
        }
    }
    for (i, spec) in nodes.iter().enumerate() {
        if let Some(children) = spec.get("children").and_then(Value::as_array) {
            let idxs: Vec<usize> = children
                .iter()
                .map(|c| c.as_u64().expect("the arena child index is a u64") as usize)
                .collect();
            arena.set_children(i, idxs);
        }
    }
    arena
}

/// The trace field-facts -> the ZenViewSplitter state (the
/// splitViewActive/canOpenLinkInSplitView/splitViewBrowsers domain):
/// EVERY port reads a SUBSET of the facts (the active port reads
/// current_view ONLY; the browsers port reads current_view +
/// groups; the can_open port reads all four) — the ABSENT facts
/// converge to the PORT defaults (can_split = true / max_tabs = 4 —
/// the ZenViewSplitter::new shape; the ports that do NOT read them
/// never observe the default). The groups ride the SplitData shape
/// — the grid_type/layout_tree/group_id fields are NOT read by the
/// traced ports (the host defaults; the observable touches .tabs
/// ONLY).
fn build_splitter(call: &Value) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.can_split = call
        .get("can_split")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    s.current_view = call["current_view"]
        .as_i64()
        .expect("the trace carries the current_view integer");
    s.max_tabs = call
        .get("max_tabs")
        .and_then(Value::as_u64)
        .map(|v| v as usize)
        .unwrap_or(4);
    if let Some(groups) = call["groups"].as_array() {
        s.data = groups
            .iter()
            .map(|g| SplitData {
                group_id: None,
                tabs: g["tabs"]
                    .as_array()
                    .unwrap_or_else(|| panic!("the trace group carries the tabs array"))
                    .iter()
                    .map(|t| {
                        t.as_str()
                            .unwrap_or_else(|| panic!("the trace group tab is a string"))
                            .to_string()
                    })
                    .collect(),
                grid_type: String::new(),
                layout_tree: None,
            })
            .collect();
    }
    s
}

// ================================================================
// the PURE geometry triad (Q2831/Q2832/Q2820)
// ================================================================

/// The Q2831 oppositeSide wiring — the PURE lookup over the
/// VERBATIM OPPOSITE_SIDES map (the Rust const array — the
/// observationally identical shape); the unknown side rides the
/// NULL result (the B258 loose-guard fold — undefined -> None);
/// the keys are CASE-SENSITIVE.
pub(in crate::host::equivalence) fn wire_split_view_opposite_side(spec: &TraceSpec) -> Verdict {
    let side = f_str(&spec.call, "side");
    let answer = opposite_side(&side);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match answer {
                Some(s) => Value::String(s.to_string()),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2832 calculateHoverSide wiring — the PURE band geometry
/// (the check ORDER left -> right -> top -> bottom -> center; the
/// <= vs > ASYMMETRY — left/top INCLUSIVE, right/bottom STRICT;
/// the "center" fallback — the port owns all of it; the rect is
/// the DOMRect 4-tuple carrier).
pub(in crate::host::equivalence) fn wire_split_view_calculate_hover_side(
    spec: &TraceSpec,
) -> Verdict {
    let x = f_f64(&spec.call, "x");
    let y = f_f64(&spec.call, "y");
    let rect = f_rect4(&spec.call, "element_rect");
    let edge = f_f64(&spec.call, "edge_hover_size");
    let answer = calculate_hover_side(x, y, rect, edge);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer.to_string())),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2820 calculateDropSide wiring — the PURE closest-edge walk
/// (the STRICT < on BOTH the quarter threshold AND the min-dist;
/// the array ORDER left/right/top/bottom is the tie-break; the
/// NEGATIVE distances PASS — the walk picks the MOST NEGATIVE =
/// the FURTHEST-OUTSIDE edge — the quirk the port owns).
pub(in crate::host::equivalence) fn wire_split_view_calculate_drop_side(
    spec: &TraceSpec,
) -> Verdict {
    let cx = f_f64(&spec.call, "client_x");
    let cy = f_f64(&spec.call, "client_y");
    let rect = f_rect4(&spec.call, "panels_rect");
    let answer = calculate_drop_side(cx, cy, rect);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match answer {
                Some(s) => Value::String(s.to_string()),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// the nodes-arena reads (Q2808/Q2809/Q2868 — the f32 CLASS)
// ================================================================

/// The Q2808 heightInParent wiring — the tree read (parent.
/// direction === "column" ? sizeInParent : 100). The f32 CLASS:
/// the arena sizes ride the f32 conversion (build_arena); the
/// result rides the json_f64 normalization (the wiring shape —
/// the integral values take the INTEGER lexical form).
pub(in crate::host::equivalence) fn wire_split_view_height_in_parent(spec: &TraceSpec) -> Verdict {
    let arena = build_arena(&spec.call);
    let idx = f_u64(&spec.call, "node_index") as usize;
    let answer = arena.height_in_parent(idx);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(f64::from(answer))),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2809 widthInParent wiring — the sibling tree read ("row" ?
/// sizeInParent : 100; the same f32 CLASS).
pub(in crate::host::equivalence) fn wire_split_view_width_in_parent(spec: &TraceSpec) -> Verdict {
    let arena = build_arena(&spec.call);
    let idx = f_u64(&spec.call, "node_index") as usize;
    let answer = arena.width_in_parent(idx);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(f64::from(answer))),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2868 getSplitNodeFromTab wiring — the model mirror of the
/// _tabToSplitNode WeakMap get (the Rust port shape — nodes.rs:169:
/// the FIRST leaf whose tab matches; a splitter NEVER matches; the
/// miss rides the NULL result).
pub(in crate::host::equivalence) fn wire_split_view_get_split_node_from_tab(
    spec: &TraceSpec,
) -> Verdict {
    let arena = build_arena(&spec.call);
    let tab = f_str(&spec.call, "tab");
    let answer = arena.get_split_node_from_tab(&tab);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            match answer {
                Some(i) => Value::from(i as u64),
                None => Value::Null,
            },
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// the state accessors (Q2843/Q2888/Q2842/Q2844/Q2894)
// ================================================================

/// The Q2843 splitViewActive wiring — currentView >= 0 (the
/// INCLUSIVE boundary — the port owns it; the pure field read, NO
/// seam).
pub(in crate::host::equivalence) fn wire_split_view_split_view_active(spec: &TraceSpec) -> Verdict {
    let s = build_splitter(&spec.call);
    let answer = s.split_view_active();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2888 canOpenLinkInSplitView wiring — the canSplit gate
/// FIRST (the FIELD — the host resolves the ambient getter before
/// the call); currentView < 0 -> true (NOT only -1); the
/// out-of-bounds group -> false; the length >= MAX_TABS -> false;
/// an EMPTY group PASSES. Pure field reads — NO legs.
pub(in crate::host::equivalence) fn wire_split_view_can_open_link_in_split_view(
    spec: &TraceSpec,
) -> Verdict {
    let s = build_splitter(&spec.call);
    let answer = s.can_open_link_in_split_view();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
/// The Q2842 tabBrowserPanel wiring — the ambient tab-panel element
/// passes VERBATIM through the seam (NO wrapping, NO falsy quirk —
/// handle 0 passes as-is; the leg carries the resolved handle).
pub(in crate::host::equivalence) fn wire_split_view_tab_browser_panel(spec: &TraceSpec) -> Verdict {
    let panel = f_u64(&spec.call, "seam_tabpanels");
    let s = ZenViewSplitter::new();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = s.tab_browser_panel({
        let l = legs.clone();
        move || {
            l.borrow_mut().push(format!("get_tabpanels:{panel}"));
            panel
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2844 canSplit wiring — the EXACT single negation of the
/// ambient hides-tabs-toolbar flag (the seam: host reads
/// gZenVerticalTabsManager; the leg carries the flag value).
pub(in crate::host::equivalence) fn wire_split_view_can_split(spec: &TraceSpec) -> Verdict {
    let hides = f_bool(&spec.call, "hides_tabs_toolbar");
    let s = ZenViewSplitter::new();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = s.can_split({
        let l = legs.clone();
        move || {
            l.borrow_mut().push(format!("hides_tabs_toolbar:{hides}"));
            hides
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2894 splitViewBrowsers wiring — the guard currentView < 0
/// returns EMPTY (the seam NEVER fires — the zero-leg cell);
/// otherwise one linked-browser leg PER TAB (the order preserved —
/// the port maps the group tabs through the FnMut seam).
pub(in crate::host::equivalence) fn wire_split_view_split_view_browsers(
    spec: &TraceSpec,
) -> Verdict {
    let s = build_splitter(&spec.call);
    let linked: HashMap<String, u64> = map_of(&spec.call, "linked_browsers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = s.split_view_browsers({
        let l = legs.clone();
        move |tab: &str| {
            l.borrow_mut().push(format!("linked_browser:{tab}"));
            *linked
                .get(tab)
                .unwrap_or_else(|| panic!("the trace carries the linked browser for {tab}"))
        }
    });
    let observed = legs.borrow().clone();
    let result = Value::Array(answer.iter().map(|h| Value::from(*h)).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// the seam ports (Q2835/Q2837/Q2869/Q2872/Q2889)
// ================================================================

/// The Q2835 swapField wiring — the FOUR-step order (read1(obj1) ->
/// read2(obj2) -> write1(obj1 := obj2's value) -> write2(obj2 :=
/// the value read FIRST — the swapped value flows read1 -> write2);
/// the read queue carries the trace values IN the seam order; both
/// seams run TWICE (the port is FnMut + mut — the B202/E0382
/// lesson).
pub(in crate::host::equivalence) fn wire_split_view_swap_field(spec: &TraceSpec) -> Verdict {
    let field = f_str(&spec.call, "field_name");
    let obj1 = f_u64(&spec.call, "obj1");
    let obj2 = f_u64(&spec.call, "obj2");
    let v1 = f_str(&spec.call, "obj1_value");
    let v2 = f_str(&spec.call, "obj2_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let read_queue: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![v1, v2]));
    swap_field(
        &field,
        obj1,
        obj2,
        {
            let l = legs.clone();
            let rq = read_queue.clone();
            move |obj: u64, name: &str| {
                let value = rq.borrow_mut().remove(0);
                l.borrow_mut()
                    .push(format!("read_field:{obj}:{name}:{value}"));
                value
            }
        },
        {
            let l = legs.clone();
            move |obj: u64, name: &str, value: String| {
                l.borrow_mut()
                    .push(format!("write_field:{obj}:{name}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2837 dispatchItemEvent wiring — the VERBATIM flag pair
/// (bubbles=true / cancelable=false — the port owns both literals;
/// the CustomEvent construction is host-side; the leg carries the
/// item + the event name + the flag pair).
pub(in crate::host::equivalence) fn wire_split_view_dispatch_item_event(
    spec: &TraceSpec,
) -> Verdict {
    let item = f_u64(&spec.call, "item");
    let name = f_str(&spec.call, "event_name");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    dispatch_item_event(item, &name, {
        let l = legs.clone();
        move |it: u64, ev: &str, bubbles: bool, cancelable: bool| {
            l.borrow_mut()
                .push(format!("dispatch_event:{it}:{ev}:{bubbles}:{cancelable}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2869 styleContainer wiring — the container mousedown-
/// listener attacher (the VERBATIM event name "mousedown" lives IN
/// the port — the leg carries what the port ACTUALLY passed; the
/// handleTabEvent method reference is host-resolved).
pub(in crate::host::equivalence) fn wire_split_view_style_container(spec: &TraceSpec) -> Verdict {
    let container = f_u64(&spec.call, "container");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    style_container(container, {
        let l = legs.clone();
        move |c: u64, event: &str| {
            l.borrow_mut()
                .push(format!("add_event_listener:{c}:{event}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2872 resetContainerStyle wiring — the attribute leg runs
/// UNCONDITIONALLY with the VERBATIM "zen-split" name; the class
/// leg ("deck-selected") is GUARDED by the default-off flag (the
/// guard leg rides ONLY under true).
pub(in crate::host::equivalence) fn wire_split_view_reset_container_style(
    spec: &TraceSpec,
) -> Verdict {
    let container = f_u64(&spec.call, "container");
    let flag = f_bool(&spec.call, "remove_deck_selected");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    reset_container_style(
        container,
        flag,
        {
            let l = legs.clone();
            move |c: u64, name: &str| {
                l.borrow_mut().push(format!("remove_attribute:{c}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |c: u64, name: &str| {
                l.borrow_mut().push(format!("class_list_remove:{c}:{name}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2889 flushStyle wiring — window.getComputedStyle(this.
/// tabBrowserPanel).transitionProperty: the resolution AND the
/// panel read are host-side (the seam IS the resolved
/// transitionProperty string — the B201 check_permit_unload
/// forwarding shape; the leg carries the value).
pub(in crate::host::equivalence) fn wire_split_view_flush_style(spec: &TraceSpec) -> Verdict {
    let tp = f_str(&spec.call, "transition_property");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = flush_style({
        let l = legs.clone();
        let tp = tp.clone();
        move || {
            l.borrow_mut()
                .push(format!("get_computed_transition_property:{tp}"));
            tp
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
