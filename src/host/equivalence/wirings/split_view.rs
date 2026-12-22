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
//!
//! INTEGRATION-124 EXTENDED the family (the slice 2 — the SURGERY
//! tier): the ELEVEN DONE ports addChild/removeNode/swapNodes/
//! splitIntoNode/splitTabs/addTabToSplit/calculateLayoutTree/
//! applyGridToTabs/applyGridLayout/serializeNode/createEmptySplit —
//! 52 trace cells (the surgery state builder build_splitter_full +
//! the arena/positions snapshot helpers; the serialize transport
//! store_data_for_session_store — Q2881 NOT_STARTED, the trace does
//! NOT flip the queue). The RECORDED divergence classes: D1
//! (splitTabs over-max — the Rust filter caps, the JS does NOT);
//! D2 (the root-size class — the Rust add_split 100.0 vs the JS
//! undefined); D3 (the f32 dust cells — the traces pin the f32).
//!
//! INTEGRATION-125 EXTENDED the family (the slice 3 — the LIFECYCLE
//! tier): the ELEVEN DONE ports handleTabClose/handleTabBrowserDiscarded/
//! onTabSelect/removeTabFromGroup/resetTabState/removeGroup/
//! onAfterWorkspaceSessionRestore/contextShareSplitView/updateSplitView/
//! deactivateCurrentSplitView/activateSplitView — 45 trace cells (the
//! lifecycle state builder build_lifecycle_state + the groups/
//! activation/deactivation/marked converters; the seam legs ride the
//! b123 string convention). The RECORDED divergence class: D4 (the
//! activateSplitView duplicate-groups cell — the JS indexOf is
//! reference identity; the Rust structural position matches the FIRST
//! equal group).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::split_view::nodes::{Node, ZenViewSplitterNodes};
use crate::zen::split_view::{
    activate_split_view, calculate_drop_side, calculate_hover_side, context_share_split_view,
    deactivate_current_split_view, dispatch_item_event, flush_style, opposite_side,
    reset_container_style, style_container, swap_field, update_split_view, SerializedGroup,
    SerializedNode, SplitData, SplitViewActivation, SplitViewDeactivation, SplitViewUpdate,
    ZenViewSplitter,
};
use serde_json::{json, Value};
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

// ================================================================
// the SURGERY tier (INTEGRATION-124 — the slice 2: the 11 DONE
// ports of the ZenViewSplitter.mjs family — addChild/removeNode/
// swapNodes/splitIntoNode/splitTabs/addTabToSplit/calculateLayoutTree/
// applyGridToTabs/applyGridLayout/serializeNode/createEmptySplit —
// 52 trace cells).
//
// The RECORDED divergence classes (the entry carries them; the
// traces PIN the Rust side):
// D1. splitTabs over-max: the JS checks the length AFTER the filter
//     (NO cap: 5 > MAX_TABS -> undefined); the Rust filter_split_tabs
//     CAPS at max_tabs -> the split rides the FIRST 4.
// D2. the root-size class (the calculateLayoutTree tree cells): the
//     JS `new nsSplitNode("row")` — sizeInParent UNDEFINED; the Rust
//     add_split("row", 100.0) — the trace pins the Rust 100.
// D3. the f32 CLASS (the b112/b123 precedent): the add_tab_to_split
//     n2 cell (reduce 2/3) + the apply_grid_layout hsep_3_dust cell
//     (the 100/3 leaf sizes) — the traces PIN the f32 value.
//
// The UNTRACEABLE classes (documented, NO cell rides them): the
// throw-vs-panic legs (removeNode WITHOUT a parent; splitIntoNode
// root WITHOUT an owner; applyGridToTabs WITHOUT linkedBrowser;
// applyGridLayout leaf WITHOUT the DOM); the removeNode size=100
// leg (Infinity/NaN — the trace format carries none); the
// existing-split merge branch of splitTabs (:1489-1531 — DOM-heavy);
// the DOM tails (activateSplitView/selectedTab/setTimeout, the
// dispatch/style/header legs — the port docs).
// ================================================================

/// The string-array fact reader (the tabs carrier convention).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
        .iter()
        .map(|t| {
            t.as_str()
                .unwrap_or_else(|| panic!("the {key} array carries strings"))
                .to_string()
        })
        .collect()
}

/// The surgery state builder — the slice-1 build_splitter shape PLUS
/// the arena (call.arena — build_arena) + the groups with the
/// layout_tree/group_id/grid_type fields (the split_into_node
/// root-case + the serialize transport + the create_empty_split
/// domain) + the selected_tab/empty_tab field facts (the
/// create_empty_split ambient reads — the explicit facts; the
/// unwrap_or_default "" leg is the MISS domain, NOT traced). The
/// slice-1 build_splitter stays UNTOUCHED (the slice-1 traces carry
/// no arena/groups-with-layout).
fn build_splitter_full(call: &Value) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.can_split = call
        .get("can_split")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    s.max_tabs = call
        .get("max_tabs")
        .and_then(Value::as_u64)
        .map(|v| v as usize)
        .unwrap_or(4);
    if let Some(sel) = call.get("selected_tab").and_then(Value::as_str) {
        s.selected_tab = Some(sel.to_string());
    }
    if let Some(emp) = call.get("empty_tab").and_then(Value::as_str) {
        s.empty_tab = Some(emp.to_string());
    }
    if call.get("arena").is_some() {
        s.nodes = build_arena(call);
    }
    if let Some(groups) = call["groups"].as_array() {
        s.data = groups
            .iter()
            .map(|g| SplitData {
                group_id: g.get("group_id").and_then(Value::as_str).map(String::from),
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
                grid_type: g
                    .get("grid_type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                layout_tree: g
                    .get("layout_tree")
                    .and_then(Value::as_u64)
                    .map(|v| v as usize),
            })
            .collect();
    }
    s
}

/// The arena snapshot — the {i, type, size, parent, direction?,
/// children?|tab?} rows (the surgery result convention; the sizes
/// ride the json_f64 normalization — integral -> INTEGER lexical).
fn arena_snapshot(arena: &ZenViewSplitterNodes) -> Value {
    Value::Array(
        arena
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mut obj = serde_json::Map::new();
                obj.insert("i".to_string(), Value::from(i as u64));
                obj.insert("size".to_string(), json_f64(f64::from(n.size_in_parent())));
                obj.insert(
                    "parent".to_string(),
                    n.parent()
                        .map(|p| Value::from(p as u64))
                        .unwrap_or(Value::Null),
                );
                match n {
                    Node::Leaf(l) => {
                        obj.insert("type".to_string(), Value::String("leaf".to_string()));
                        obj.insert(
                            "tab".to_string(),
                            Value::String(l.tab.clone().unwrap_or_default()),
                        );
                    }
                    Node::Split(sp) => {
                        obj.insert("type".to_string(), Value::String("splitter".to_string()));
                        obj.insert("direction".to_string(), Value::String(sp.direction.clone()));
                        obj.insert(
                            "children".to_string(),
                            Value::Array(
                                sp.children.iter().map(|&c| Value::from(c as u64)).collect(),
                            ),
                        );
                    }
                }
                Value::Object(obj)
            })
            .collect(),
    )
}

/// The positions snapshot — the {i, top, right, bottom, left} rows
/// (the apply_grid_layout result convention; the f32 positions ride
/// the json_f64 normalization — the D3 dust class).
fn positions_snapshot(arena: &ZenViewSplitterNodes) -> Value {
    Value::Array(
        arena
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let p = n.position_to_root();
                json!({
                    "i": i as u64,
                    "top": json_f64(f64::from(p.top)),
                    "right": json_f64(f64::from(p.right)),
                    "bottom": json_f64(f64::from(p.bottom)),
                    "left": json_f64(f64::from(p.left)),
                })
            })
            .collect(),
    )
}

/// The SerializedNode -> Value manual assembly (the VERBATIM
/// camelCase keys; the f32 size rides the json_f64 normalization —
/// the serde serialization would carry the float lexical form).
fn serialized_node_to_value(node: &SerializedNode) -> Value {
    match node {
        SerializedNode::Leaf {
            tab_id,
            size_in_parent,
        } => json!({
            "type": "leaf",
            "tabId": tab_id,
            "sizeInParent": json_f64(f64::from(*size_in_parent)),
        }),
        SerializedNode::Splitter {
            direction,
            size_in_parent,
            children,
        } => json!({
            "type": "splitter",
            "direction": direction,
            "sizeInParent": json_f64(f64::from(*size_in_parent)),
            "children": children
                .iter()
                .map(serialized_node_to_value)
                .collect::<Vec<Value>>(),
        }),
    }
}

/// The SerializedGroup -> Value manual assembly — the groupId key
/// OMITS when None (the serde skip_serializing_if shape).
fn serialized_group_to_value(group: &SerializedGroup) -> Value {
    let mut obj = serde_json::Map::new();
    if let Some(gid) = &group.group_id {
        obj.insert("groupId".to_string(), Value::String(gid.clone()));
    }
    obj.insert(
        "gridType".to_string(),
        Value::String(group.grid_type.clone()),
    );
    obj.insert(
        "layoutTree".to_string(),
        serialized_node_to_value(&group.layout_tree),
    );
    obj.insert(
        "tabs".to_string(),
        Value::Array(
            group
                .tabs
                .iter()
                .map(|t| Value::String(t.clone()))
                .collect(),
        ),
    );
    Value::Object(obj)
}

/// The Q2812 addChild wiring — child.parent = this; unshift/push by
/// the prepend flag (the DEFAULT true). The result: the parent
/// children order + the child parent link. The leaf-parent leg: the
/// parent link sets, the children list skips (the arena port shape —
/// the JS leaf parent THROWS, the throw-vs-total class documented).
pub(in crate::host::equivalence) fn wire_split_view_add_child(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let parent = f_u64(&spec.call, "parent_index") as usize;
    let child = f_u64(&spec.call, "child_index") as usize;
    let prepend = f_bool(&spec.call, "prepend");
    s.nodes.add_child(parent, child, prepend);
    let children: Vec<Value> = s
        .nodes
        .nodes
        .get(parent)
        .map(|n| n.children_indices())
        .unwrap_or_default()
        .iter()
        .map(|&c| Value::from(c as u64))
        .collect();
    let child_parent = s
        .nodes
        .nodes
        .get(child)
        .and_then(|n| n.parent())
        .map(|p| Value::from(p as u64))
        .unwrap_or(Value::Null);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "children": children, "child_parent": child_parent }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2824 removeNode wiring — the arena surgery (the scale /
/// leftover-root / promote diff-dir / promote same-dir branches).
/// The result: the updated index + the FULL arena snapshot (the
/// removed node's parent link NOT cleared — the stale-ref quirk;
/// the leftover takes parent.size; the same-dir grandchildren
/// splice and scale by parent.size/100). The viewData root branch:
/// the Rust arena port has NO data access (the result excludes
/// data — documented). The size=100 leg rides Infinity/NaN (the
/// trace format carries none — documented, NOT traced).
pub(in crate::host::equivalence) fn wire_split_view_remove_node(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let to_remove = f_u64(&spec.call, "to_remove") as usize;
    let updated = s.nodes.remove_node(to_remove);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "updated": updated.map(|i| Value::from(i as u64)).unwrap_or(Value::Null),
                "nodes": arena_snapshot(&s.nodes),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2833 swapNodes wiring — the sizes swap FIRST; BOTH indices
/// BEFORE any mutation; the sequential assignment (the same parent =
/// ONE vec); the parent swap LAST. The result: the arena snapshot.
pub(in crate::host::equivalence) fn wire_split_view_swap_nodes(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let node1 = f_u64(&spec.call, "node1") as usize;
    let node2 = f_u64(&spec.call, "node2") as usize;
    s.swap_nodes(node1, node2);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "nodes": arena_snapshot(&s.nodes) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2834 splitIntoNode wiring — the side legs (left/right -> row
/// ELSE column; left/top -> 0 ELSE 1 — an UNKNOWN side takes the
/// column/1 legs); the same-direction reuse; the new-split wrapper;
/// the root-owned viewData branch (the groups ride build_splitter_full).
/// The result: the arena snapshot + the layout_trees indices.
pub(in crate::host::equivalence) fn wire_split_view_split_into_node(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let node = f_u64(&spec.call, "node") as usize;
    let node_to_insert = f_u64(&spec.call, "node_to_insert") as usize;
    let side = f_str(&spec.call, "side");
    let size_of_inserted_node = f_f64(&spec.call, "size_of_inserted_node") as f32;
    s.split_into_node(node, node_to_insert, &side, size_of_inserted_node);
    let layout_trees: Vec<Value> = s
        .data
        .iter()
        .map(|g| {
            g.layout_tree
                .map(|i| Value::from(i as u64))
                .unwrap_or(Value::Null)
        })
        .collect();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "nodes": arena_snapshot(&s.nodes),
                "layout_trees": layout_trees,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2853 splitTabs wiring — the canSplit gate FIRST; the filter
/// WITH THE CAP (the D1 over-max class — the Rust filter_split_tabs
/// caps at max_tabs; the JS does NOT: the trace pins the Rust); the
/// len < 2 check; the gridType ??= "grid" (the None fold); the
/// layoutTree ALWAYS 0 (the root is the first created node on a
/// fresh arena — both sides). The result carries NO snapshot (the
/// tree rides the Q2858 cells). The existing-split merge branch
/// (:1489-1531 — DOM-heavy) is documented NOT traced.
pub(in crate::host::equivalence) fn wire_split_view_split_tabs(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let tabs = f_str_array(&spec.call, "tabs");
    let grid_type = spec
        .call
        .get("grid_type")
        .and_then(Value::as_str)
        .map(String::from);
    let initial_index = spec
        .call
        .get("initial_index")
        .and_then(Value::as_i64)
        .unwrap_or(0) as i32;
    let answer = s.split_tabs(tabs, grid_type, initial_index);
    let result = match answer {
        Some(d) => json!({
            "split": {
                "groupId": d.group_id.map(Value::String).unwrap_or(Value::Null),
                "tabs": d.tabs,
                "gridType": d.grid_type,
                "layoutTree": d.layout_tree.map(|i| Value::from(i as u64)).unwrap_or(Value::Null),
            }
        }),
        None => json!({ "split": null }),
    };
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2854 addTabToSplit wiring — reduce = n/(n+1) (f32); the
/// EXISTING children scale FIRST (the leaf comes after — NOT
/// scaled); the new leaf (1-reduce)*100; the addChild with the
/// prepend flag. The D3 dust cell: the f32 values are the trace
/// pins (the node f64 delta RECORDED).
pub(in crate::host::equivalence) fn wire_split_view_add_tab_to_split(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let tab = f_str(&spec.call, "tab");
    let split_node = f_u64(&spec.call, "split_node") as usize;
    let prepend = f_bool(&spec.call, "prepend");
    let leaf_idx = s.nodes.nodes.len();
    s.add_tab_to_split(tab.clone(), split_node, prepend);
    let children_indices = s.nodes.nodes[split_node].children_indices();
    let children: Vec<Value> = children_indices
        .iter()
        .map(|&c| Value::from(c as u64))
        .collect();
    let sizes: Vec<Value> = children_indices
        .iter()
        .map(|&c| json_f64(f64::from(s.nodes.nodes[c].size_in_parent())))
        .collect();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "children": children,
                "sizes": sizes,
                "new_leaf": {
                    "tab": tab,
                    "size": json_f64(f64::from(s.nodes.nodes[leaf_idx].size_in_parent())),
                },
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2858 calculateLayoutTree wiring — the tree builder on a
/// fresh arena (the root FIRST — index 0). The D2 root-size class:
/// the Rust add_split("row"/"column", 100.0) pins the 100 (the JS
/// root size is UNDEFINED — the delta RECORDED, NOT fixed). The
/// result: the root index + the snapshot WITH sizes.
pub(in crate::host::equivalence) fn wire_split_view_calculate_layout_tree(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let tabs = f_str_array(&spec.call, "tabs");
    let grid_type = f_str(&spec.call, "grid_type");
    let root = s.calculate_layout_tree(tabs, &grid_type);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "root": root.map(|i| Value::from(i as u64)).unwrap_or(Value::Null),
                "nodes": arena_snapshot(&s.nodes),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2859 applyGridToTabs wiring — the non-empty id into the
/// set (the empty-id MISS domain — the Rust core skips it; the JS
/// marks EVERY tab: the fixtures carry NON-EMPTY ids). The marked
/// array in the INPUT order (the DOM legs OMITTED — the port docs).
pub(in crate::host::equivalence) fn wire_split_view_apply_grid_to_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let tabs = f_str_array(&spec.call, "tabs");
    s.apply_grid_to_tabs(&tabs);
    let marked: Vec<Value> = tabs
        .iter()
        .map(|t| json!({ "tab": t, "marked": s.split_view_tabs.contains(t) }))
        .collect();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json!({ "marked": marked })),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2863 applyGridLayout wiring — the positionToRoot recursion
/// (the all-zero ensure — the observably-identical substitution; the
/// leaf return — the DOM leg OMITTED, the THROW class documented).
/// The result: the positions per node (the f32 chain — the D3 dust
/// class; the insets/splitters/maybeDisable DOM legs OMITTED).
pub(in crate::host::equivalence) fn wire_split_view_apply_grid_layout(spec: &TraceSpec) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let node_index = f_u64(&spec.call, "node_index") as usize;
    s.nodes.apply_grid_layout(node_index);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "positions": positions_snapshot(&s.nodes) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2882 serializeNode wiring — the wire transport
/// store_data_for_session_store (mod.rs:1063 pub — Q2881
/// NOT_STARTED: the trace does NOT flip the queue) with ONE group
/// (layout_tree = root). The VERBATIM camelCase keys via the manual
/// Value assembly (the f32 size rides the json_f64 normalization);
/// the groupId key OMITS when None (the serde skip shape).
pub(in crate::host::equivalence) fn wire_split_view_serialize_node(spec: &TraceSpec) -> Verdict {
    let s = build_splitter_full(&spec.call);
    let groups = s.store_data_for_session_store();
    let groups_value: Vec<Value> = groups.iter().map(serialized_group_to_value).collect();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json!({ "groups": groups_value })),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2892 createEmptySplit wiring — the canSplit gate; the side
/// legs (top/bottom -> hsep; topOrLeft order [empty, selected]); the
/// layoutTree ALWAYS 0 (the root first on a fresh arena). The result
/// carries the groups snapshot (the groupId null wire form — the
/// createEmptySplit groups carry NO groupId, :2616). The DOM tail
/// (activateSplitView/selectedTab/setTimeout cleanup) OMITTED (the
/// port comment mod.rs:90-91).
pub(in crate::host::equivalence) fn wire_split_view_create_empty_split(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_splitter_full(&spec.call);
    let side = f_str(&spec.call, "side");
    s.create_empty_split(&side);
    let groups: Vec<Value> = s
        .data
        .iter()
        .map(|g| {
            json!({
                "tabs": g.tabs,
                "gridType": g.grid_type,
                "layoutTree": g.layout_tree.map(|i| Value::from(i as u64)).unwrap_or(Value::Null),
                "groupId": g.group_id
                    .as_ref()
                    .map(|gid| Value::String(gid.clone()))
                    .unwrap_or(Value::Null),
            })
        })
        .collect();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json!({ "groups": groups })),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
// ================================================================
// the LIFECYCLE tier (INTEGRATION-125 — the slice 3: the ELEVEN
// DONE ports of the ZenViewSplitter.mjs family — handleTabClose/
// handleTabBrowserDiscarded/onTabSelect/removeTabFromGroup/
// resetTabState/removeGroup/onAfterWorkspaceSessionRestore/
// contextShareSplitView/updateSplitView/deactivateCurrentSplitView/
// activateSplitView — 45 trace cells).
//
// The lifecycle state builder (build_lifecycle_state) composes the
// surgery build_splitter_full (the arena + the full SplitData
// groups) with the lifecycle field facts (current_view/
// last_opened_tab/can_drop/split_view_tabs — the ABSENT facts
// converge to the port defaults: -1/None/false/empty — the probe
// default shape).
//
// The RECORDED divergence class (the entry carries it; the traces
// PIN the Rust side):
// D4. activateSplitView duplicate groups: the JS `_data.indexOf` is
//     REFERENCE identity — the second structurally-equal group
//     matches ITSELF (newView = 1); the Rust `position` is
//     STRUCTURAL equality — the FIRST equal group matches first
//     (newView = 0). The trace pins the Rust 0.
//
// The UNTRACEABLE classes (documented, NO cell rides them): the
// throw-vs-total legs (removeTabFromGroup out-of-range — the JS
// `undefined.tabs` THROWs, the Rust returns; applyGridLayout NULL —
// the JS throws on `null.positionToRoot`, the Rust skips); the
// splice(-1,1) quirk (the tab NOT in the group — the JS removes the
// LAST tab, the Rust is a TOTAL no-op — the caller-invariant pair
// documented); the DOM legs (resetTabState attribute/inset/header/
// style/listener; removeGroup ungroup/dispatch/resetTabState;
// removeTabFromGroup ungroup/dispatch/selection/cmd_zenNewEmptySplit;
// activateSplitView pendingTabs/setAttribute/dispatchEvent; the
// deactivateCurrentSplitView eight DOM legs — the flags carry them;
// onTabSelect DOM legs; the gZenShareManager internals — the share
// leg carries them).
// ================================================================

/// The lifecycle state builder — the surgery build_splitter_full
/// shape (the arena + the full SplitData groups) PLUS the lifecycle
/// field facts: current_view (ABSENT -> -1 — the port default),
/// last_opened_tab (ABSENT -> None), can_drop (ABSENT -> false —
/// the `_canDrop` NO-initializer collapse), split_view_tabs (ABSENT
/// -> the empty set — the trace carries the SORTED display).
fn build_lifecycle_state(call: &Value) -> ZenViewSplitter {
    let mut s = build_splitter_full(call);
    if let Some(cv) = call.get("current_view").and_then(Value::as_i64) {
        s.current_view = cv;
    }
    if let Some(lot) = call.get("last_opened_tab").and_then(Value::as_str) {
        s.last_opened_tab = Some(lot.to_string());
    }
    s.can_drop = call
        .get("can_drop")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if let Some(tabs) = call.get("split_view_tabs").and_then(Value::as_array) {
        s.split_view_tabs = tabs
            .iter()
            .map(|t| {
                t.as_str()
                    .unwrap_or_else(|| panic!("the split_view_tabs array carries strings"))
                    .to_string()
            })
            .collect();
    }
    s
}

/// The groups snapshot — the {group_id, tabs, grid_type, layout_tree}
/// rows (the snake_case field names — the Rust struct field shape;
/// the lifecycle-slice convention, NOT the serialize-transport
/// camelCase).
fn groups_to_value(data: &[SplitData]) -> Value {
    Value::Array(
        data.iter()
            .map(|g| {
                json!({
                    "group_id": g.group_id,
                    "tabs": g.tabs,
                    "grid_type": g.grid_type,
                    "layout_tree": g.layout_tree.map(|i| Value::from(i as u64)).unwrap_or(Value::Null),
                })
            })
            .collect(),
    )
}

/// The optional-string fact -> the Value (Some -> the string;
/// None -> NULL — the `_lastOpenedTab` null shape).
fn opt_str_to_value(v: &Option<String>) -> Value {
    match v {
        Some(s) => Value::String(s.clone()),
        None => Value::Null,
    }
}

/// The marked snapshot — the {tab, marked} rows over the given tabs
/// IN THE INPUT ORDER (the apply_grid_to_tabs effect display — the
/// set-membership read).
fn marked_to_value(s: &ZenViewSplitter, tabs: &[String]) -> Value {
    Value::Array(
        tabs.iter()
            .map(|t| {
                json!({
                    "tab": t.as_str(),
                    "marked": s.split_view_tabs.contains(t),
                })
            })
            .collect(),
    )
}

/// The SplitViewActivation -> Value manual assembly (the snake_case
/// field names; the i64 views ride the integer form).
fn activation_to_value(a: &SplitViewActivation) -> Value {
    json!({
        "old_view": a.old_view,
        "new_view": a.new_view,
        "reset": a.reset,
        "deactivate_current_split_view": a.deactivate_current_split_view,
        "remove_splitters": a.remove_splitters,
        "apply_grid_layout": a.apply_grid_layout,
        "set_tabs_doc_shell_state": a.set_tabs_doc_shell_state,
        "toggle_wrapper_display": a.toggle_wrapper_display,
        "split_view_activated": a.split_view_activated,
    })
}

/// The SplitViewDeactivation -> Value manual assembly (the snake_case
/// field names — the eight DOM-leg flags + the host-facing echo).
fn deactivation_to_value(d: &SplitViewDeactivation) -> Value {
    json!({
        "set_tabs_doc_shell_state": d.set_tabs_doc_shell_state,
        "reset_container_style": d.reset_container_style,
        "remove_splitters": d.remove_splitters,
        "remove_panel_attribute": d.remove_panel_attribute,
        "remove_tabbox_attribute": d.remove_tabbox_attribute,
        "toggle_wrapper_display": d.toggle_wrapper_display,
        "maybe_disable_opening_tab": d.maybe_disable_opening_tab,
        "split_view_deactivated": d.split_view_deactivated,
        "remove_deck_selected": d.remove_deck_selected,
    })
}

/// The SplitViewUpdate -> Value manual assembly (the deactivation/
/// activation Options ride NULL; the flag rides the boolean).
fn update_to_value(u: &SplitViewUpdate) -> Value {
    json!({
        "deactivation": u.deactivation.as_ref().map(deactivation_to_value).unwrap_or(Value::Null),
        "disabled_tab_rearrange_view": u.disabled_tab_rearrange_view,
        "activation": u.activation.as_ref().map(activation_to_value).unwrap_or(Value::Null),
    })
}

/// The Q2815 handleTabClose wiring — the CLEAR rides BEFORE the find
/// (the tab clears even when absent from the data — H3); the
/// findIndex miss -> return; the hit -> remove_tab_from_group (the
/// {forUnsplit: true} options object feeds the data core — the flag
/// rides the DOM-omitted resetTabState leg, Q2836). The result: the
/// post-state {last_opened_tab, groups}.
pub(in crate::host::equivalence) fn wire_split_view_handle_tab_close(spec: &TraceSpec) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let tab = f_str(&spec.call, "tab");
    s.handle_tab_close(&tab);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "last_opened_tab": opt_str_to_value(&s.last_opened_tab),
                "groups": groups_to_value(&s.data),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2816 handleTabBrowserDiscarded wiring — the guard collapses
/// the optional chaining host-side (absent group -> false); TRUE ->
/// the WHOLE-list unload + the per-glance single-element calls (the
/// 1+N pattern; the falsy glance skips); the async keyword carries
/// NO await — a plain fn. The seam calls ride as legs:
/// `explicit_unload_tabs:{tabs}`. The result: NULL.
pub(in crate::host::equivalence) fn wire_split_view_handle_tab_browser_discarded(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let has_split_view_group = f_bool(&spec.call, "has_split_view_group");
    let group_tabs = f_str_array(&spec.call, "group_tabs");
    let glance_map: HashMap<String, String> = map_of(&spec.call, "glance_map");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let push_leg = {
        let l = legs.clone();
        move |tabs: &[String]| {
            l.borrow_mut()
                .push(format!("explicit_unload_tabs:{{{}}}", tabs.join(",")))
        }
    };
    s.handle_tab_browser_discarded(
        has_split_view_group,
        &group_tabs,
        |t| glance_map.get(t).cloned(),
        push_leg,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2817 onTabSelect wiring — the early return needs BOTH
/// operands (previous === selected && can_drop — the `_canDrop` has
/// NO initializer: undefined collapses to false at every read); the
/// write guard truthy previous && NOT zen-empty-tab; the location
/// leg ALWAYS on the non-early path. The leg:
/// `on_location_change:{browser}`. The result: {last_opened_tab}.
pub(in crate::host::equivalence) fn wire_split_view_on_tab_select(spec: &TraceSpec) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let previous_tab = spec.call.get("previous_tab").and_then(Value::as_str);
    let selected_tab = f_str(&spec.call, "selected_tab");
    let zen_empty_tabs: Vec<String> = spec
        .call
        .get("zen_empty_tabs")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|t| {
                    t.as_str()
                        .unwrap_or_else(|| panic!("the zen_empty_tabs array carries strings"))
                        .to_string()
                })
                .collect()
        })
        .unwrap_or_default();
    let linked_browser = f_str(&spec.call, "linked_browser");
    let mut observed: Vec<String> = Vec::new();
    s.on_tab_select(
        previous_tab,
        &selected_tab,
        |tab, attr| attr == "zen-empty-tab" && zen_empty_tabs.iter().any(|e| e == tab),
        &linked_browser,
        |browser| observed.push(format!("on_location_change:{{{browser}}}")),
    );
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "last_opened_tab": opt_str_to_value(&s.last_opened_tab) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2818 removeTabFromGroup wiring — the data core: the index
/// resolves (explicit or findIndex — the miss returns); the guards
/// (out-of-range -> return TOTAL — the JS `undefined.tabs` THROWs;
/// tab-not-in-group -> return TOTAL — the JS splice(-1,1) quirk
/// removes the LAST tab — the caller-invariant pair); len < 3 -> the
/// whole group goes (remove_group); else the splice. The
/// resetTabState/ungroup/dispatch/removeNode-surgery/selection legs
/// OMITTED. The result: {groups}.
pub(in crate::host::equivalence) fn wire_split_view_remove_tab_from_group(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let tab = f_str(&spec.call, "tab");
    let group_index = spec
        .call
        .get("group_index")
        .and_then(Value::as_u64)
        .map(|v| v as usize);
    s.remove_tab_from_group(&tab, group_index);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "groups": groups_to_value(&s.data) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2836 resetTabState wiring — the core: splitView = false (the
/// set membership); the forUnsplit flag affects ONLY the
/// docShellIsActive leg (OMITTED) — the core is flag-invariant. The
/// attribute/inset/header/style/listener legs OMITTED. The result:
/// {split_view_tabs} — the SORTED display (the HashSet order is
/// nondeterministic; the probe sorts too).
pub(in crate::host::equivalence) fn wire_split_view_reset_tab_state(spec: &TraceSpec) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let tab = f_str(&spec.call, "tab");
    let for_unsplit = spec
        .call
        .get("for_unsplit")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    s.reset_tab_state(&tab, for_unsplit);
    let mut sorted: Vec<&str> = s.split_view_tabs.iter().map(|t| t.as_str()).collect();
    sorted.sort();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "split_view_tabs": sorted
                    .into_iter()
                    .map(|t| Value::String(t.to_string()))
                    .collect::<Vec<Value>>(),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2838 removeGroup wiring — the currentView adjustment (eq ->
/// -1; gt -> decrement); the group splice. The JS reverse() mutation
/// rides BEFORE the group removal — UNOBSERVABLE (the group goes
/// whole) — recorded, NOT traced. The ungroup/dispatch/resetTabState
/// legs OMITTED. The result: {groups, current_view}.
pub(in crate::host::equivalence) fn wire_split_view_remove_group(spec: &TraceSpec) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let group_index = f_u64(&spec.call, "group_index") as usize;
    s.remove_group(group_index);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "groups": groups_to_value(&s.data),
                "current_view": Value::from(s.current_view),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2886 onAfterWorkspaceSessionRestore wiring — the && guard
/// short-circuits per operand (group-attribute read AND !pinned —
/// both gBrowser globals host-extracted, the B372 anchor); TRUE ->
/// the UNCONDITIONAL currentView = -1 write (even when already -1 —
/// the R5 idempotence) + the location leg. The leg:
/// `on_location_change:{browser}`. The result: {current_view}.
pub(in crate::host::equivalence) fn wire_split_view_on_after_workspace_session_restore(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let has_split_view_group = f_bool(&spec.call, "has_split_view_group");
    let selected_tab_pinned = f_bool(&spec.call, "selected_tab_pinned");
    let linked_browser = f_str(&spec.call, "linked_browser");
    let mut observed: Vec<String> = Vec::new();
    s.on_after_workspace_session_restore(
        has_split_view_group,
        selected_tab_pinned,
        &linked_browser,
        |browser| observed.push(format!("on_location_change:{{{browser}}}")),
    );
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({ "current_view": Value::from(s.current_view) }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2847 contextShareSplitView wiring — the chain collapses
/// host-side (None = the context tab OR its group absent — BOTH legs
/// short-circuit); the group handle rides VERBATIM into the share
/// leg; AT MOST ONE call (no loop). The leg:
/// `share_split_view:{group}`. The result: NULL.
pub(in crate::host::equivalence) fn wire_split_view_context_share_split_view(
    spec: &TraceSpec,
) -> Verdict {
    let context_group = spec.call.get("context_group").and_then(Value::as_u64);
    let has_split_view_group = f_bool(&spec.call, "has_split_view_group");
    let mut observed: Vec<String> = Vec::new();
    context_share_split_view(
        context_group,
        |_group, _attr| has_split_view_group,
        |group| observed.push(format!("share_split_view:{{{group}}}")),
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2855 updateSplitView wiring — the three exits: branch1 (new
/// === old && old < 0 — the EMPTY no-op); branch2 (new < 0 &&
/// old >= 0 — the deactivation delegation, the NO-argument call:
/// removeDeckSelected defaults false); the FINAL
/// (disableTabRearrangeView + activateSplitView(_data[newView])
/// reset=false — the CLONE: position by structural equality — an
/// earlier equal group matches FIRST; the JS indexOf is reference
/// identity — recorded). The marked snapshot rides the target-group
/// tabs (the apply_grid_to_tabs effect). The result: {update,
/// current_view, marked}.
pub(in crate::host::equivalence) fn wire_split_view_update_split_view(spec: &TraceSpec) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let tab = f_str(&spec.call, "tab");
    let update = update_split_view(&mut s, &tab);
    let marked = match update.activation.as_ref() {
        Some(_) => {
            // the FINAL branch — the target group = the group
            // carrying the tab (newView >= 0 guaranteed).
            let target_tabs: Vec<String> = s
                .data
                .iter()
                .find(|g| g.tabs.contains(&tab))
                .map(|g| g.tabs.clone())
                .unwrap_or_default();
            marked_to_value(&s, &target_tabs)
        }
        None => Value::Array(Vec::new()),
    };
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "update": update_to_value(&update),
                "current_view": Value::from(s.current_view),
                "marked": marked,
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2856 deactivateCurrentSplitView wiring — the guard
/// currentView < 0 RETURNS with NO effects and NO write; otherwise
/// the eight DOM legs ride as effect flags 1:1 + the currentView =
/// -1 write. The < 0 boundary is STRICT — currentView 0 PASSES;
/// removeDeckSelected never gates the guard. The result:
/// {deactivation|null, current_view}.
pub(in crate::host::equivalence) fn wire_split_view_deactivate_current_split_view(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let remove_deck_selected = spec
        .call
        .get("remove_deck_selected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let deactivation = deactivate_current_split_view(&mut s, remove_deck_selected);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "deactivation": deactivation
                    .as_ref()
                    .map(deactivation_to_value)
                    .unwrap_or(Value::Null),
                "current_view": Value::from(s.current_view),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2857 activateSplitView wiring — the two call forms:
/// group_index -> the CLONE of data[gi] (the Rust clone —
/// structural); split_data -> the inline-built SplitData (the fresh
/// object). The position: STRUCTURAL equality (the D4 divergence —
/// an earlier equal group matches FIRST; the JS indexOf is
/// reference identity). The deactivate flag: old >= 0 && old !==
/// new (the intermediate -1 write overwritten); the
/// apply_grid_to_tabs marks the tabs (the empty-id MISS domain — the
/// fixtures non-empty); apply_grid_layout runs ONLY on a Some
/// layout_tree (the arena-index adaptation; the JS applyGridLayout
/// (null) THROWs — the throw-vs-total class documented, NOT
/// traced). The result: {activation, current_view, marked,
/// positions}.
pub(in crate::host::equivalence) fn wire_split_view_activate_split_view(
    spec: &TraceSpec,
) -> Verdict {
    let mut s = build_lifecycle_state(&spec.call);
    let reset = f_bool(&spec.call, "reset");
    let split_data = if let Some(gi) = spec.call.get("group_index").and_then(Value::as_u64) {
        s.data
            .get(gi as usize)
            .expect("the trace group_index is in range")
            .clone()
    } else {
        let sd = &spec.call["split_data"];
        SplitData {
            group_id: sd.get("group_id").and_then(Value::as_str).map(String::from),
            tabs: sd["tabs"]
                .as_array()
                .unwrap_or_else(|| panic!("the trace split_data carries the tabs array"))
                .iter()
                .map(|t| {
                    t.as_str()
                        .unwrap_or_else(|| panic!("the trace split_data tab is a string"))
                        .to_string()
                })
                .collect(),
            grid_type: sd
                .get("grid_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            layout_tree: sd
                .get("layout_tree")
                .and_then(Value::as_u64)
                .map(|v| v as usize),
        }
    };
    let activation = activate_split_view(&mut s, &split_data, reset);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            json!({
                "activation": activation_to_value(&activation),
                "current_view": Value::from(s.current_view),
                "marked": marked_to_value(&s, &split_data.tabs),
                "positions": positions_snapshot(&s.nodes),
            }),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
