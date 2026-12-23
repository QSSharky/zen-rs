// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B160: the ZenShareManager serialize-cluster wiring family
// --- (INTEGRATION-160 slice 1 — EIGHT ports: serializeSplitGroup
// --- Q2308 + serializeItems Q2313 + serializeFolder Q2314 +
// --- serializeTab Q2315 + serializeIcon Q2316 + serializeTheme
// --- Q2317 + serializeGradientColor Q2318 + parseCssColor
// --- Q2319). The family has NO witness bins (the b156/b157
// --- pattern): the oracle is the python REPLICA (the generator) +
// --- the PROBE CONTRACTS (b233 P1-P5 / b332 62/62 S+G-series /
// --- b235 P1-P2 + purity) transcribed from the port
// --- doc-comments; the generator pins the replica against the
// --- contract table and the emitted cells cross-check it. The
// --- wires call the REAL ports with the seam closures recording
// --- the leg sequences in the PORT's call order (the B223+
// --- pattern — the pinned_tab_manager/sync_ops precedent); the
// --- RESULTS encode the JS key shapes (type/url/label/image/
// --- isPinned — the conditional keys ride the JS presence; the
// --- ABSENT key = the Rust None member). The JS eager
// --- filter-then-map chain vs the port's interleaved loop: the
// --- call interleaving is NOT semantically significant (the
// --- results are identical — the generator's cell note records
// --- the JS detail). Carriers ride the snake_case Rust-struct
// --- keys (the b157/b158 precedent); the JS-shape answer domain
// --- (tab/folder/splitView/gradient-color answers) rides the
// --- trace's JS key order — serde_json Map equality is
// --- order-independent.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::share::{
    clear_host_tab_subtitle, enabled, ensure_styles, import_gradient_color, parse_css_color,
    serialize_folder, serialize_gradient_color, serialize_icon, serialize_items,
    serialize_split_group, serialize_tab, serialize_theme, set_host_tab_subtitle, share_folder,
    share_split_view, show_create_error, GradientColorC, GradientColorInput, GradientColorPosition,
    SerializeItemsInput, SerializedFolder, SerializedGradientColor, SerializedSplitGroup,
    SerializedTab, SerializedTheme, ShareItem, SplitGroupTab,
};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON —
// the child_ops precedent)
// ================================================================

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

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

/// The pinned-flag leg suffix (the VERBATIM «true»/«false» — the
/// B376 content-rider convention).
fn pinned_suffix(pinned: bool) -> &'static str {
    if pinned {
        "true"
    } else {
        "false"
    }
}

// ================================================================
// the carrier-map decoders (the u64-handle keys ride the JSON
// string keys — the wire parses them to the handle domain)
// ================================================================

fn decode_u64_bool_map(v: &Value) -> BTreeMap<u64, bool> {
    v.as_object()
        .unwrap_or_else(|| panic!("the trace carries the object map"))
        .iter()
        .map(|(k, val)| {
            (
                k.parse::<u64>()
                    .unwrap_or_else(|_| panic!("the map key is a handle")),
                val.as_bool()
                    .unwrap_or_else(|| panic!("the map value is a bool")),
            )
        })
        .collect()
}

/// The u64-keyed optional-Value map (the answer carriers — a JSON
/// null answer rides None).
fn decode_u64_opt_map(v: &Value) -> BTreeMap<u64, Option<Value>> {
    v.as_object()
        .unwrap_or_else(|| panic!("the trace carries the object map"))
        .iter()
        .map(|(k, val)| {
            (
                k.parse::<u64>()
                    .unwrap_or_else(|_| panic!("the map key is a handle")),
                if val.is_null() {
                    None
                } else {
                    Some(val.clone())
                },
            )
        })
        .collect()
}

/// The u64-keyed Value map (the folder answers — ALWAYS present,
/// the port type is non-Option).
fn decode_u64_map(v: &Value) -> BTreeMap<u64, Value> {
    v.as_object()
        .unwrap_or_else(|| panic!("the trace carries the object map"))
        .iter()
        .map(|(k, val)| {
            (
                k.parse::<u64>()
                    .unwrap_or_else(|_| panic!("the map key is a handle")),
                val.clone(),
            )
        })
        .collect()
}

/// The u64-keyed u64-array map (the group_tabs carrier).
fn decode_u64_u64_array_map(v: &Value) -> BTreeMap<u64, Vec<u64>> {
    v.as_object()
        .unwrap_or_else(|| panic!("the trace carries the object map"))
        .iter()
        .map(|(k, val)| {
            (
                k.parse::<u64>()
                    .unwrap_or_else(|_| panic!("the map key is a handle")),
                val.as_array()
                    .unwrap_or_else(|| panic!("the map value is a u64 array"))
                    .iter()
                    .map(|n| {
                        n.as_u64()
                            .unwrap_or_else(|| panic!("the array rides u64 handles"))
                    })
                    .collect(),
            )
        })
        .collect()
}

/// The u64-keyed nested-bool map (the items attrs carrier —
/// {handle: {attr-name: bool}}; the VERBATIM attribute literals
/// ride the wire data).
fn decode_u64_attr_map(v: &Value) -> BTreeMap<u64, BTreeMap<String, bool>> {
    v.as_object()
        .unwrap_or_else(|| panic!("the trace carries the object map"))
        .iter()
        .map(|(k, val)| {
            (
                k.parse::<u64>()
                    .unwrap_or_else(|_| panic!("the map key is a handle")),
                val.as_object()
                    .unwrap_or_else(|| panic!("the attr map value is an object"))
                    .iter()
                    .map(|(name, answer)| {
                        (
                            name.clone(),
                            answer
                                .as_bool()
                                .unwrap_or_else(|| panic!("the attr answer is a bool")),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

// ================================================================
// the JS-shape answer decoders (the trace's answer domain — the
// wire decodes it into the Rust structs the ports consume)
// ================================================================

/// The SerializedTab decoder — the JS key order (type, url,
/// label?, image?, isPinned?); the ABSENT key = the Rust None
/// member; isPinned ONLY as true.
fn decode_tab(v: &Value) -> Option<SerializedTab> {
    Some(SerializedTab {
        kind: "tab",
        url: f_str(v, "url"),
        label: f_opt_str(v, "label"),
        image: f_opt_str(v, "image"),
        is_pinned: v.get("isPinned").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn decode_folder(v: &Value) -> SerializedFolder {
    SerializedFolder {
        kind: "folder",
        name: f_str(v, "name"),
        items: v["items"]
            .as_array()
            .unwrap_or_else(|| panic!("the folder answer carries the items array"))
            .iter()
            .map(decode_share_item)
            .collect(),
    }
}

fn decode_share_item(v: &Value) -> ShareItem {
    match f_str(v, "type").as_str() {
        "tab" => ShareItem::Tab(decode_tab(v).expect("the tab answer decodes")),
        "folder" => ShareItem::Folder(decode_folder(v)),
        "splitView" => ShareItem::SplitView(decode_split(v)),
        _ => panic!("the share item carries a known type discriminator"),
    }
}

fn decode_split(v: &Value) -> SerializedSplitGroup {
    SerializedSplitGroup {
        kind: "splitView",
        tabs: v["tabs"]
            .as_array()
            .unwrap_or_else(|| panic!("the split answer carries the tabs array"))
            .iter()
            .map(|t| decode_tab(t).expect("the split member decodes"))
            .collect(),
    }
}

fn decode_gradient(v: &Value) -> SerializedGradientColor {
    SerializedGradientColor {
        c: [f_f64(&v["c"][0]), f_f64(&v["c"][1]), f_f64(&v["c"][2])],
        kind: f_str(v, "type"),
        is_custom: v.get("isCustom").and_then(Value::as_bool),
        is_primary: v.get("isPrimary").and_then(Value::as_bool),
        algorithm: f_opt_str(v, "algorithm"),
        lightness: f_opt_str(v, "lightness"),
        position: v.get("position").map(|p| GradientColorPosition {
            x: f_f64(&p["x"]),
            y: f_f64(&p["y"]),
        }),
    }
}

/// The GradientColorInput decoder — the carrier rides the
/// snake_case Rust-struct keys (the c domain discriminates via
/// «kind»: css / elements / other).
fn decode_gradient_input(v: &Value) -> GradientColorInput {
    let c = match f_str(&v["c"], "kind").as_str() {
        "css" => GradientColorC::Css(f_str(&v["c"], "value")),
        "elements" => GradientColorC::Elements(
            v["c"]["values"]
                .as_array()
                .unwrap_or_else(|| panic!("the elements carrier rides the values array"))
                .iter()
                .map(f_f64)
                .collect(),
        ),
        "other" => GradientColorC::Other,
        _ => panic!("the c carrier rides a known domain discriminator"),
    };
    GradientColorInput {
        c,
        kind: f_opt_str(v, "kind"),
        is_custom: v["is_custom"].as_bool(),
        is_primary: v["is_primary"].as_bool(),
        algorithm: f_opt_str(v, "algorithm"),
        lightness: v["lightness"].as_f64(),
        position: v["position"].as_array().map(|p| {
            [
                f_f64(p.first().expect("the position carrier rides x")),
                f_f64(p.get(1).expect("the position carrier rides y")),
            ]
        }),
    }
}

// ================================================================
// the JS-shape result encoders (the Rust structs → the JSON key
// shapes the traces expect — the conditional keys ride the JS
// presence)
// ================================================================

fn encode_tab(t: &SerializedTab) -> Value {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(t.kind.to_string()));
    obj.insert("url".to_string(), Value::String(t.url.clone()));
    if let Some(label) = &t.label {
        obj.insert("label".to_string(), Value::String(label.clone()));
    }
    if let Some(image) = &t.image {
        obj.insert("image".to_string(), Value::String(image.clone()));
    }
    if t.is_pinned {
        obj.insert("isPinned".to_string(), Value::Bool(true));
    }
    Value::Object(obj)
}

fn encode_tab_opt(t: &Option<SerializedTab>) -> Value {
    match t {
        Some(t) => encode_tab(t),
        None => Value::Null,
    }
}

fn encode_split(g: &SerializedSplitGroup) -> Value {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(g.kind.to_string()));
    obj.insert(
        "tabs".to_string(),
        Value::Array(g.tabs.iter().map(encode_tab).collect()),
    );
    Value::Object(obj)
}

fn encode_split_opt(g: &Option<SerializedSplitGroup>) -> Value {
    match g {
        Some(g) => encode_split(g),
        None => Value::Null,
    }
}

fn encode_folder(f: &SerializedFolder) -> Value {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(f.kind.to_string()));
    obj.insert("name".to_string(), Value::String(f.name.clone()));
    obj.insert(
        "items".to_string(),
        Value::Array(f.items.iter().map(encode_share_item).collect()),
    );
    Value::Object(obj)
}

fn encode_share_item(item: &ShareItem) -> Value {
    match item {
        ShareItem::Tab(t) => encode_tab(t),
        ShareItem::Folder(f) => encode_folder(f),
        ShareItem::SplitView(g) => encode_split(g),
    }
}

fn encode_gradient(g: &SerializedGradientColor) -> Value {
    let mut obj = Map::new();
    obj.insert(
        "c".to_string(),
        Value::Array(g.c.iter().map(|n| Value::from(*n)).collect()),
    );
    obj.insert("type".to_string(), Value::String(g.kind.clone()));
    if let Some(v) = g.is_custom {
        obj.insert("isCustom".to_string(), Value::Bool(v));
    }
    if let Some(v) = g.is_primary {
        obj.insert("isPrimary".to_string(), Value::Bool(v));
    }
    if let Some(v) = &g.algorithm {
        obj.insert("algorithm".to_string(), Value::String(v.clone()));
    }
    if let Some(v) = &g.lightness {
        obj.insert("lightness".to_string(), Value::String(v.clone()));
    }
    if let Some(p) = &g.position {
        let mut pobj = Map::new();
        pobj.insert("x".to_string(), Value::from(p.x));
        pobj.insert("y".to_string(), Value::from(p.y));
        obj.insert("position".to_string(), Value::Object(pobj));
    }
    Value::Object(obj)
}

fn encode_gradient_opt(g: &Option<SerializedGradientColor>) -> Value {
    match g {
        Some(g) => encode_gradient(g),
        None => Value::Null,
    }
}

fn encode_theme(t: &SerializedTheme) -> Value {
    let mut obj = Map::new();
    obj.insert("type".to_string(), Value::String(t.kind.to_string()));
    obj.insert(
        "gradientColors".to_string(),
        Value::Array(t.gradient_colors.iter().map(encode_gradient).collect()),
    );
    Value::Object(obj)
}

fn encode_theme_opt(t: &Option<SerializedTheme>) -> Value {
    match t {
        Some(t) => encode_theme(t),
        None => Value::Null,
    }
}

fn encode_rgb(rgb: &[f64; 3]) -> Value {
    Value::Array(rgb.iter().map(|n| Value::from(*n)).collect())
}

fn encode_rgb_opt(rgb: &Option<[f64; 3]>) -> Value {
    match rgb {
        Some(r) => encode_rgb(r),
        None => Value::Null,
    }
}
// ================================================================
// the wires (the B223+ seam pattern — the closures record the leg
// sequences in the PORT's call order; the results encode the
// JS key shapes)
// ================================================================

/// The Q2308 serializeSplitGroup wiring — the interleaved loop
/// (the has_attribute leg per tab, then the serialize_tab leg for
/// the survivors) + the >= 2 guard + the MAX_TABS take. The JS
/// eager filter-then-map chain and the port loop produce the SAME
/// result (the call interleaving is NOT semantically significant —
/// the generator's cell note records the JS detail).
pub(in crate::host::equivalence) fn wire_share_manager_split_group(spec: &TraceSpec) -> Verdict {
    let tabs: Vec<SplitGroupTab> = spec.call["tabs"]
        .as_array()
        .unwrap_or_else(|| panic!("the split_group trace carries the tabs array"))
        .iter()
        .map(|t| SplitGroupTab {
            handle: f_u64(t, "handle"),
            pinned: f_bool(t, "pinned"),
        })
        .collect();
    let max_tabs = f_u64(&spec.call, "max_tabs");
    let attrs = decode_u64_bool_map(&spec.call["attrs"]);
    let tab_answers = decode_u64_opt_map(&spec.call["tab_answers"]);
    let legs = new_legs();
    let result = serialize_split_group(
        tabs,
        max_tabs,
        {
            let l = legs.clone();
            move |handle: u64, name: &str| {
                l.borrow_mut().push(format!("hasAttribute:{handle}:{name}"));
                attrs.get(&handle).copied().unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |handle: u64, pinned: bool| {
                l.borrow_mut()
                    .push(format!("serializeTab:{handle}:{}", pinned_suffix(pinned)));
                tab_answers
                    .get(&handle)
                    .and_then(|answer| answer.as_ref())
                    .and_then(decode_tab)
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_split_opt(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2313 serializeItems wiring — the three-branch dispatch
/// (the child carrier discriminates via «kind»: tab / folder /
/// tab_group) + the skip-attribute chain + the split ternary +
/// the member-tab fallback. The legs record the PORT's call order
/// (the || short-circuit S5, the ternary short-circuit S10, the
/// continue-after-split S8 — the query-sequence witnesses).
pub(in crate::host::equivalence) fn wire_share_manager_items(spec: &TraceSpec) -> Verdict {
    let children: Vec<SerializeItemsInput> = spec.call["children"]
        .as_array()
        .unwrap_or_else(|| panic!("the items trace carries the children array"))
        .iter()
        .map(|ch| {
            let handle = f_u64(ch, "handle");
            match f_str(ch, "kind").as_str() {
                "tab" => SerializeItemsInput::Tab(handle),
                "folder" => SerializeItemsInput::Folder(handle),
                "tab_group" => SerializeItemsInput::TabGroup(handle),
                _ => panic!("the child carrier rides a known branch discriminator"),
            }
        })
        .collect();
    let pinned = f_bool(&spec.call, "pinned");
    let attrs = decode_u64_attr_map(&spec.call["attrs"]);
    let tab_answers = decode_u64_opt_map(&spec.call["tab_answers"]);
    let folder_answers = decode_u64_map(&spec.call["folder_answers"]);
    let split_answers = decode_u64_opt_map(&spec.call["split_answers"]);
    let group_tabs_map = decode_u64_u64_array_map(&spec.call["group_tabs"]);
    let legs = new_legs();
    let items = serialize_items(
        children,
        pinned,
        {
            let l = legs.clone();
            move |handle: u64, name: &str| {
                l.borrow_mut().push(format!("hasAttribute:{handle}:{name}"));
                attrs
                    .get(&handle)
                    .and_then(|m| m.get(name))
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |handle: u64, pinned: bool| {
                l.borrow_mut()
                    .push(format!("serializeTab:{handle}:{}", pinned_suffix(pinned)));
                tab_answers
                    .get(&handle)
                    .and_then(|answer| answer.as_ref())
                    .and_then(decode_tab)
            }
        },
        {
            let l = legs.clone();
            move |handle: u64| {
                l.borrow_mut().push(format!("serializeFolder:{handle}"));
                decode_folder(
                    folder_answers
                        .get(&handle)
                        .expect("the folder answer is present"),
                )
            }
        },
        {
            let l = legs.clone();
            move |handle: u64| {
                l.borrow_mut().push(format!("serializeSplitGroup:{handle}"));
                split_answers
                    .get(&handle)
                    .and_then(|answer| answer.as_ref())
                    .map(decode_split)
            }
        },
        {
            let l = legs.clone();
            move |handle: u64| {
                l.borrow_mut().push(format!("groupTabs:{handle}"));
                group_tabs_map.get(&handle).cloned().unwrap_or_default()
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            Value::Array(items.iter().map(encode_share_item).collect()),
        ),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2314 serializeFolder wiring — the VERBATIM «Folder»
/// fallback + the serializeItems delegation leg with the VERBATIM
/// false literal (the { pinned: false } content).
pub(in crate::host::equivalence) fn wire_share_manager_folder(spec: &TraceSpec) -> Verdict {
    let folder = f_u64(&spec.call, "folder");
    let folder_label = f_opt_str(&spec.call, "folder_label");
    let items_answer: Vec<ShareItem> = spec.call["items_answer"]
        .as_array()
        .unwrap_or_else(|| panic!("the folder trace carries the items answer array"))
        .iter()
        .map(decode_share_item)
        .collect();
    let legs = new_legs();
    let result = serialize_folder(folder, folder_label, {
        let l = legs.clone();
        move |handle: u64, pinned: bool| {
            l.borrow_mut()
                .push(format!("serializeItems:{handle}:{}", pinned_suffix(pinned)));
            items_answer.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_folder(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2315 serializeTab wiring — the url TRUTHINESS guard + the
/// regex + the conditional label/image/isPinned + the icon seam
/// AFTER the label (the leg order witness).
pub(in crate::host::equivalence) fn wire_share_manager_tab(spec: &TraceSpec) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let url = f_opt_str(&spec.call, "url");
    let label = f_opt_str(&spec.call, "label");
    let pinned = f_bool(&spec.call, "pinned");
    let icon_answer = f_str(&spec.call, "icon_answer");
    let legs = new_legs();
    let result = serialize_tab(tab, url, label, pinned, {
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut().push(format!("serializeIcon:{handle}"));
            icon_answer.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_tab_opt(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2316 serializeIcon wiring — the getAttribute leg (the
/// VERBATIM «image» name) + the moz-remote-image unwrap ladder
/// (the catch path rides the None answer).
pub(in crate::host::equivalence) fn wire_share_manager_icon(spec: &TraceSpec) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let attr_answer = f_opt_str(&spec.call, "attr_answer");
    let unwrap_answer = f_opt_str(&spec.call, "unwrap_answer");
    let legs = new_legs();
    let result = serialize_icon(
        tab,
        {
            let l = legs.clone();
            move |handle: u64, name: &str| {
                l.borrow_mut().push(format!("getAttribute:{handle}:{name}"));
                attr_answer.clone()
            }
        },
        {
            let l = legs.clone();
            move |icon: &str| {
                l.borrow_mut()
                    .push(format!("unwrapRemoteImageQuery:{icon}"));
                unwrap_answer.clone()
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2317 serializeTheme wiring — the type guard + the Array
/// guard + the map/filter chain + the empty guard.
pub(in crate::host::equivalence) fn wire_share_manager_theme(spec: &TraceSpec) -> Verdict {
    let theme_type = f_opt_str(&spec.call, "theme_type");
    let gradient_colors: Option<Vec<u64>> = spec.call["gradient_colors"].as_array().map(|arr| {
        arr.iter()
            .map(|n| n.as_u64().expect("the color carrier rides u64 handles"))
            .collect()
    });
    let color_answers = decode_u64_opt_map(&spec.call["color_answers"]);
    let legs = new_legs();
    let result = serialize_theme(theme_type, gradient_colors, {
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut()
                .push(format!("serializeGradientColor:{handle}"));
            color_answers
                .get(&handle)
                .and_then(|answer| answer.as_ref())
                .map(decode_gradient)
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_theme_opt(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2318 serializeGradientColor wiring — the c-resolution
/// chain (the css branch delegates to the parse seam EXACTLY ONCE
/// — the G2 leg witness) + the combined guard + the conditional
/// field copies. The carrier rides the snake_case Rust-struct
/// keys (the c domain discriminates via «kind»).
pub(in crate::host::equivalence) fn wire_share_manager_gradient_color(spec: &TraceSpec) -> Verdict {
    let color = decode_gradient_input(&spec.call["color"]);
    let parse_answer: Option<[f64; 3]> = spec.call["parse_answer"].as_array().map(|arr| {
        [
            f_f64(arr.first().expect("the parse answer rides three numbers")),
            f_f64(arr.get(1).expect("the parse answer rides three numbers")),
            f_f64(arr.get(2).expect("the parse answer rides three numbers")),
        ]
    });
    let legs = new_legs();
    let result = serialize_gradient_color(color, {
        let l = legs.clone();
        move |value: &str| {
            l.borrow_mut().push(format!("parseCssColor:{value}"));
            parse_answer
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_gradient_opt(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2319 parseCssColor wiring — PURE (the b235 witness: no
/// seams, no legs; the same input always yields the same answer).
pub(in crate::host::equivalence) fn wire_share_manager_parse_css_color(
    spec: &TraceSpec,
) -> Verdict {
    let value = f_str(&spec.call, "value");
    let result = parse_css_color(&value);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_rgb_opt(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// B161 — слайс 2 «share/style кластер» (ВОСЕМЬ портов —
// enabled / shareFolder / shareSplitView / showCreateError /
// ensureStyles / setHostTabSubtitle / clearHostTabSubtitle /
// importGradientColor). Форма: wire зовёт НАСТОЯЩИЕ порты со
// seam-колбэками, пишущими ноги в порядке вызова порта (B223+
// паттерн). Unit-порты (результат null) несут payload ног
// createAndCopyLink (прецедент about_copy_build_info).
// ================================================================

/// The Q2304 enabled wiring — PURE (the JS getter mirror — no
/// seams, no legs; the b235 purity precedent).
pub(in crate::host::equivalence) fn wire_share_manager_enabled(spec: &TraceSpec) -> Verdict {
    let private_window_or_disabled = f_bool(&spec.call, "private_window_or_disabled");
    let result = enabled(private_window_or_disabled);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2306 shareFolder wiring — the isZenFolder guard (the
/// optional chaining collapses HOST-SIDE: a null folder reads
/// as 0 + the false flag — the B374 precedent) + the
/// serialize_folder DELEGATION (the Q2314 DONE port — the
/// serializeItems leg with the VERBATIM false literal) + the
/// createAndCopyLink seam carrying the encoded folder payload
/// (the unit port — the result is null; the payload rides the
/// leg — the about_copy_build_info precedent; the sync order
/// is the statement order — the F6 witness).
pub(in crate::host::equivalence) fn wire_share_manager_share_folder(spec: &TraceSpec) -> Verdict {
    let folder = spec.call.get("folder").and_then(Value::as_u64).unwrap_or(0);
    let is_zen_folder = f_bool(&spec.call, "is_zen_folder");
    let folder_label = f_opt_str(&spec.call, "folder_label");
    let items_answer: Vec<ShareItem> = spec.call["items_answer"]
        .as_array()
        .unwrap_or_else(|| panic!("the share_folder trace carries the items answer array"))
        .iter()
        .map(decode_share_item)
        .collect();
    let legs = new_legs();
    share_folder(
        folder,
        is_zen_folder,
        folder_label,
        {
            let l = legs.clone();
            move |handle: u64, pinned: bool| {
                l.borrow_mut()
                    .push(format!("serializeItems:{handle}:{}", pinned_suffix(pinned)));
                items_answer
            }
        },
        {
            let l = legs.clone();
            move |item: SerializedFolder| {
                l.borrow_mut()
                    .push(format!("createAndCopyLink:{}", encode_folder(&item)));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2307 shareSplitView wiring — the optional-chain guard
/// (the null group short-circuits BEFORE the attribute read —
/// the B314 shape) + the serialize_split_group DELEGATION (the
/// Q2308 DONE port — ONE has_attribute seam serves the guard
/// AND the delegate filter, the B372 single-seam precedent) +
/// the !item error leg (the VERBATIM new_share_error("empty",
/// "nothing to share") + the Q2312 show_create_error
/// SAME-BATCH delegation — the B373 precedent — the console +
/// toast legs ride the REAL port) + the createAndCopyLink
/// payload leg. The interleaved port loop records the legs in
/// the PORT's call order (the JS eager filter-then-map — the
/// semantically immaterial interleaving, the b160 note).
pub(in crate::host::equivalence) fn wire_share_manager_share_split_view(
    spec: &TraceSpec,
) -> Verdict {
    let group = spec.call.get("group").and_then(Value::as_u64);
    let attrs = decode_u64_bool_map(&spec.call["attrs"]);
    let tabs: Vec<SplitGroupTab> = spec.call["tabs"]
        .as_array()
        .unwrap_or_else(|| panic!("the share_split_view trace carries the tabs array"))
        .iter()
        .map(|t| SplitGroupTab {
            handle: f_u64(t, "handle"),
            pinned: f_bool(t, "pinned"),
        })
        .collect();
    let max_tabs = f_u64(&spec.call, "max_tabs");
    let tab_answers = decode_u64_opt_map(&spec.call["tab_answers"]);
    let legs = new_legs();
    share_split_view(
        group,
        {
            let l = legs.clone();
            move |handle: u64, name: &str| {
                l.borrow_mut().push(format!("hasAttribute:{handle}:{name}"));
                attrs.get(&handle).copied().unwrap_or(false)
            }
        },
        tabs,
        max_tabs,
        {
            let l = legs.clone();
            move |handle: u64, pinned: bool| {
                l.borrow_mut()
                    .push(format!("serializeTab:{handle}:{}", pinned_suffix(pinned)));
                tab_answers
                    .get(&handle)
                    .and_then(|answer| answer.as_ref())
                    .and_then(decode_tab)
            }
        },
        {
            let l = legs.clone();
            move |g: SerializedSplitGroup| {
                l.borrow_mut()
                    .push(format!("createAndCopyLink:{}", encode_split(&g)));
            }
        },
        {
            let l = legs.clone();
            move |code: &str, message: &str| {
                l.borrow_mut()
                    .push(format!("newShareError:{code}:{message}"));
                code.to_string()
            }
        },
        {
            let l = legs.clone();
            move |error: String| {
                // the Q2312 delegation — the REAL
                // show_create_error port (the B373 precedent).
                show_create_error(
                    &error,
                    |e: &String| if e.is_empty() { None } else { Some(e.clone()) },
                    {
                        let l = l.clone();
                        move |prefix: &str, e: &String| {
                            let shown = if e.is_empty() {
                                "undefined"
                            } else {
                                e.as_str()
                            };
                            l.borrow_mut().push(format!("consoleError:{prefix}{shown}"));
                        }
                    },
                    {
                        let l = l.clone();
                        move |toast_id: &str, description_id: &str, timeout: i64| {
                            l.borrow_mut()
                                .push(format!("showToast:{toast_id}:{description_id}:{timeout}"));
                        }
                    },
                );
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2312 showCreateError wiring — the console.error prefix
/// FIRST (:177 — the E6 order witness) + the five-arm
/// descriptions map + the || fallback (a MISS or an undefined
/// code — both answer the VERBATIM server description, the E4
/// witness). The error code rides as the String carrier (the
/// empty string = the undefined-code sentinel — the JS
/// undefined collapses host-side).
pub(in crate::host::equivalence) fn wire_share_manager_show_create_error(
    spec: &TraceSpec,
) -> Verdict {
    let code = f_opt_str(&spec.call, "error_code");
    let error = code.unwrap_or_default();
    let legs = new_legs();
    show_create_error(
        &error,
        |e: &String| if e.is_empty() { None } else { Some(e.clone()) },
        {
            let l = legs.clone();
            move |prefix: &str, e: &String| {
                let shown = if e.is_empty() {
                    "undefined"
                } else {
                    e.as_str()
                };
                l.borrow_mut().push(format!("consoleError:{prefix}{shown}"));
            }
        },
        {
            let l = legs.clone();
            move |toast_id: &str, description_id: &str, timeout: i64| {
                l.borrow_mut()
                    .push(format!("showToast:{toast_id}:{description_id}:{timeout}"));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2320 ensureStyles wiring — the stylesLoaded guard +
/// the VERBATIM sheet URI leg (the state flip #stylesLoaded =
/// true is HOST-SIDE — the B234 Q3027 precedent; the second
/// argument windowUtils.AUTHOR_SHEET is an AMBIENT constant —
/// host-wired, the seam carries ONE argument).
pub(in crate::host::equivalence) fn wire_share_manager_ensure_styles(spec: &TraceSpec) -> Verdict {
    let styles_loaded = f_bool(&spec.call, "styles_loaded");
    let legs = new_legs();
    ensure_styles(styles_loaded, {
        let l = legs.clone();
        move |uri: &str| {
            l.borrow_mut().push(format!("loadSheet:{uri}"));
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2321 setHostTabSubtitle wiring — the 1/4 legs (the
/// !tab TRUTHINESS guard; the VERBATIM attribute + selector +
/// l10n key; the querySelector result flows into setArgs
/// WITHOUT a null check — the JS quirk kept, the None rides
/// the leg as «null»).
pub(in crate::host::equivalence) fn wire_share_manager_set_host_tab_subtitle(
    spec: &TraceSpec,
) -> Verdict {
    let browser = f_u64(&spec.call, "browser");
    let subtitle = f_str(&spec.call, "subtitle");
    let tab = spec.call.get("tab").and_then(Value::as_u64);
    let sublabel = spec.call.get("sublabel").and_then(Value::as_u64);
    let legs = new_legs();
    set_host_tab_subtitle(
        browser,
        &subtitle,
        {
            let l = legs.clone();
            move |b: u64| {
                l.borrow_mut().push(format!("getTabForBrowser:{b}"));
                tab
            }
        },
        {
            let l = legs.clone();
            move |t: u64, name: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("setAttribute:{t}:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |t: u64, selector: &str| {
                l.borrow_mut().push(format!("querySelector:{t}:{selector}"));
                sublabel
            }
        },
        {
            let l = legs.clone();
            move |sub: Option<u64>, key: &str, value: &str| {
                l.borrow_mut().push(format!(
                    "setArgs:{}:{key}:{value}",
                    sub.map(|s| s.to_string())
                        .unwrap_or_else(|| "null".to_string())
                ));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2322 clearHostTabSubtitle wiring — the 1/2/5 legs (the
/// optional-chain guard: the tab None short-circuits WITHOUT
/// the has_attribute leg; the attribute absent short-circuits
/// BEFORE the removeAttribute; the VERBATIM «zen-default-
/// pinned» l10n default).
pub(in crate::host::equivalence) fn wire_share_manager_clear_host_tab_subtitle(
    spec: &TraceSpec,
) -> Verdict {
    let browser = f_u64(&spec.call, "browser");
    let tab = spec.call.get("tab").and_then(Value::as_u64);
    let sublabel = spec.call.get("sublabel").and_then(Value::as_u64);
    let has_attr = f_bool(&spec.call, "has_attr");
    let legs = new_legs();
    clear_host_tab_subtitle(
        browser,
        {
            let l = legs.clone();
            move |b: u64| {
                l.borrow_mut().push(format!("getTabForBrowser:{b}"));
                tab
            }
        },
        {
            let l = legs.clone();
            move |t: u64, name: &str| {
                l.borrow_mut().push(format!("hasAttribute:{t}:{name}"));
                has_attr
            }
        },
        {
            let l = legs.clone();
            move |t: u64, name: &str| {
                l.borrow_mut().push(format!("removeAttribute:{t}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |t: u64, selector: &str| {
                l.borrow_mut().push(format!("querySelector:{t}:{selector}"));
                sublabel
            }
        },
        {
            let l = legs.clone();
            move |sub: Option<u64>, key: &str, value: &str| {
                l.borrow_mut().push(format!(
                    "setArgs:{}:{key}:{value}",
                    sub.map(|s| s.to_string())
                        .unwrap_or_else(|| "null".to_string())
                ));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The ${} template stringification mirror (the B376
/// host-side convention — the port doc-comment): strings ride
/// as-is; numbers stringify JS-style (the trace floats are
/// safe magnitudes — the -0/1e21 edges noted, NOT exercised);
/// JSON null -> «null»; booleans -> «true»/«false»; a missing
/// element destructures to undefined -> «undefined» (the G3
/// quirk — the wire answers it from the seam side).
fn js_stringify(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        _ => "[object Object]".to_string(),
    }
}

/// The Q2338 importGradientColor wiring — the isCustom branch
/// (the get_components seam answers [String; 3] — the ${}
/// stringification rides host-side, incl. the short-array
/// undefined -> «undefined» quirk) + the rebuild seam (the
/// {...color, c: ...} spread — the port does not know the
/// color's full field set; the old color moves in) + the
/// identity leg (get_components NEVER runs — the G1 witness).
/// The carrier rides the JSON Value (the color object passes
/// through untouched; the Map-equality is order-independent).
pub(in crate::host::equivalence) fn wire_share_manager_import_gradient_color(
    spec: &TraceSpec,
) -> Verdict {
    let color = spec.call["color"].clone();
    let is_custom = f_bool(&spec.call, "is_custom");
    let legs = new_legs();
    let result = import_gradient_color(
        color,
        is_custom,
        {
            let l = legs.clone();
            move |c: &Value| {
                l.borrow_mut().push("getComponents".to_string());
                let arr = c["c"].as_array();
                let mut out = [String::new(), String::new(), String::new()];
                for (i, slot) in out.iter_mut().enumerate() {
                    *slot = match arr.and_then(|a| a.get(i)) {
                        None => "undefined".to_string(),
                        Some(v) => js_stringify(v),
                    };
                }
                out
            }
        },
        {
            let l = legs.clone();
            move |c: Value, css: String| {
                l.borrow_mut().push("rebuild".to_string());
                match c {
                    Value::Object(mut map) => {
                        map.insert("c".to_string(), Value::String(css));
                        Value::Object(map)
                    }
                    other => other,
                }
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
