// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B164: the ZenKeyboardShortcuts slice-1 wiring family
// --- (INTEGRATION-164 slice 1 — FOURTEEN ports: normalizeModifiers
// --- Q1302 + bindingFrom Q1303 + bindingFromLegacy Q1304 +
// --- bindingFromAttributes Q1305 + sameBinding Q1306 +
// --- defaultBindingOf Q1307 + legacyFilePath Q1308 +
// --- conflictsEnabled Q1313 + getConflict Q1314 +
// --- getDefaultConflict Q1315 + setConflict Q1316 +
// --- applyDefaultConflicts Q1317 + addKeys Q1319 +
// --- getShortcut Q1321). NEW family file (the kbs module had NO
// --- wiring before). NO witness bins (the b156/b157/b160/b161/
// --- b162/b163 pattern): the oracle is the python REPLICA (the
// --- generator) + the PROBE CONTRACTS (the b182 BF/BL/CE/GS series,
// --- the b183 GC/SC/AD series + T0, the b184 NM/SB series, the
// --- b186 D-series) — transcribed from the port doc-comments; the
// --- generator pins the replica against the contract table (88
// --- checks) and the emitted cells cross-check it (51). The wires
// --- call the REAL ports with the seam closures recording the leg
// --- sequences in the PORT's call order (the B223+ pattern).
// --- The DELEGATE chains ride the structural sharing (the B178/B182/
// --- B183/B184 precedents): bindingFromAttributes and defaultBindingOf
// --- take a binding_from-shaped seam — the wire's seam closure
// --- DELEGATES to the REAL binding_from port (with its own normalize
// --- seam), so the legs witness the FULL chain.
// --- The table-lookup ports (getDefaultConflict/getConflict/
// --- setConflict) feed the conflict_of seam from the port-owned
// --- CONFLICT_DEFAULT_BY_ID table (the B181 KEPT-table precedent —
// --- the table is DATA the port owns, NOT a seam).
// --- NO determinism quirk in this family: normalize_modifiers sorts
// --- internally (the JS Set order is irrelevant — the sorted-unique
// --- values are identical either way); the BTreeMap key categories
// --- are SORTED by construction (deterministic); the conflict table
// --- is a fixed array (the insertion order IS the table order).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::kbs::{
    add_keys, apply_default_conflicts, binding_from, binding_from_attributes, binding_from_legacy,
    conflicts_enabled, default_binding_of, get_conflict, get_default_conflict, get_shortcut,
    legacy_file_path, normalize_modifiers, same_binding, set_conflict, CustomKeysBinding,
    CONFLICT_DEFAULT_BY_ID,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON — the
// b162/b163 precedent; the LOCAL-copy house pattern — the cp dedups
// the names, the Inventory does not grow from duplicates)
// ================================================================

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(f_str_raw(v)),
    }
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

fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    match call.get(key) {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
            .iter()
            .map(f_str_raw)
            .collect(),
    }
}

/// The opaque Value fact (null OR absent → None — the getShortcut
/// answer domain).
fn f_opt_value(call: &Value, key: &str) -> Option<Value> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.clone()),
    }
}

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

// ================================================================
// the projections (the Rust carriers → the JSON shapes)
// ================================================================

/// The CustomKeysBinding projection — the JS object shape: each
/// field present ONLY when set (the presence folding — the JS
/// `if (modifiers) binding.modifiers = ...` gates).
fn encode_binding(binding: &CustomKeysBinding) -> Value {
    let mut obj = serde_json::Map::new();
    if let Some(m) = &binding.modifiers {
        obj.insert("modifiers".to_string(), Value::String(m.clone()));
    }
    if let Some(k) = &binding.key {
        obj.insert("key".to_string(), Value::String(k.clone()));
    }
    if let Some(kc) = &binding.keycode {
        obj.insert("keycode".to_string(), Value::String(kc.clone()));
    }
    Value::Object(obj)
}

/// The binding fact read (the sameBinding carrier shape — the
/// JS {modifiers, key, keycode} object with null/absent = unset).
fn build_binding(v: &Value) -> CustomKeysBinding {
    CustomKeysBinding {
        modifiers: f_opt_str(v, "modifiers"),
        key: f_opt_str(v, "key"),
        keycode: f_opt_str(v, "keycode"),
    }
}

/// The addKeys key-category map builder (the JS object-of-arrays →
/// the BTreeMap carrier — the serde object order is the BTreeMap
/// sorted order, deterministic).
fn build_key_map(v: &Value) -> crate::zen::kbs::KeyCategoryMap {
    let mut map: crate::zen::kbs::KeyCategoryMap = crate::zen::kbs::KeyCategoryMap::new();
    if let Some(obj) = v.as_object() {
        for (label, entries) in obj {
            let mut vec = Vec::new();
            if let Some(arr) = entries.as_array() {
                for entry in arr {
                    vec.push(crate::zen::kbs::KeyData {
                        id: f_str_raw(&entry["id"]),
                        title: f_str_raw(&entry["title"]),
                    });
                }
            }
            map.insert(label.clone(), vec);
        }
    }
    map
}

/// The key-category map projection (the BTreeMap iteration is
/// SORTED — the deterministic carrier domain).
fn encode_key_map(map: &crate::zen::kbs::KeyCategoryMap) -> Value {
    let mut obj = serde_json::Map::new();
    for (label, entries) in map {
        obj.insert(
            label.clone(),
            Value::Array(
                entries
                    .iter()
                    .map(|e| {
                        let mut o = serde_json::Map::new();
                        o.insert("id".to_string(), Value::String(e.id.clone()));
                        o.insert("title".to_string(), Value::String(e.title.clone()));
                        Value::Object(o)
                    })
                    .collect(),
            ),
        );
    }
    Value::Object(obj)
}

/// The addKeys result projection (the three maps — zen_keys
/// mutated, keys original, output merged; all BTreeMap-sorted).
fn encode_add_result(result: &crate::zen::kbs::AddKeysResult) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("zen_keys".to_string(), encode_key_map(&result.zen_keys));
    obj.insert("keys".to_string(), encode_key_map(&result.keys));
    obj.insert("output".to_string(), encode_key_map(&result.output));
    Value::Object(obj)
}

/// The port-owned table lookup (the conflict_of seam answer — the
/// CONFLICT_DEFAULT_BY_ID iteration in the TABLE order; the B181
/// KEPT-table precedent — the table is DATA, not a seam).
fn table_conflict(id: &str) -> Option<String> {
    CONFLICT_DEFAULT_BY_ID
        .iter()
        .find(|(tid, _)| *tid == id)
        .map(|(_, value)| value.to_string())
}

/// The shared normalize seam closure (the bindingFrom chain — the
/// leg records the names VERBATIM joined; the answer rides the
/// normalized fact — the ALWAYS-STRING contract, probe BF5).
fn normalize_seam(legs: &Legs, normalized: &str) -> impl FnOnce(Vec<String>) -> String {
    let legs = legs.clone();
    let normalized = normalized.to_string();
    move |names: Vec<String>| {
        legs.borrow_mut()
            .push(format!("normalizeModifiers:{}", names.join(",")));
        normalized.clone()
    }
}

/// The shared binding_from DELEGATE seam closure (the
/// bindingFromAttributes/defaultBindingOf chain — the leg records
/// the pair VERBATIM (raw key/keycode — the gates live in
/// binding_from), then DELEGATES to the REAL binding_from port
/// with its own normalize seam — the FULL chain witnessed).
fn delegate_seam(
    legs: &Legs,
    normalized: &str,
) -> impl FnOnce(Vec<String>, Option<&str>, Option<&str>) -> CustomKeysBinding {
    let legs = legs.clone();
    let normalized = normalized.to_string();
    move |names: Vec<String>, key: Option<&str>, keycode: Option<&str>| {
        legs.borrow_mut().push(format!(
            "bindingFrom:{}|{}|{}",
            names.join(","),
            key.unwrap_or("<null>"),
            keycode.unwrap_or("<null>")
        ));
        binding_from(names, key, keycode, normalize_seam(&legs, &normalized))
    }
}
// ================================================================
// the fourteen wires
// ================================================================

/// The Q1302 normalizeModifiers wiring — the pure platform-
/// conditional normalizer: the port sorts+dedups internally (the
/// JS Set order is irrelevant — NO determinism quirk); no seams.
pub(in crate::host::equivalence) fn wire_zen_kbs_normalize_modifiers(spec: &TraceSpec) -> Verdict {
    let names = f_str_array(&spec.call, "names");
    let platform = f_str(&spec.call, "platform");
    let names_ref: Vec<&str> = names.iter().map(String::as_str).collect();
    let result = normalize_modifiers(&names_ref, &platform);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1303 bindingFrom wiring — the builder: the normalize seam
/// records the names VERBATIM; the answer rides the normalized
/// fact (the ALWAYS-STRING contract); the result carries the
/// PRESENCE FOLDED binding (each field only when set).
pub(in crate::host::equivalence) fn wire_zen_kbs_binding_from(spec: &TraceSpec) -> Verdict {
    let modifier_names = f_str_array(&spec.call, "modifier_names");
    let key = f_opt_str(&spec.call, "key");
    let keycode = f_opt_str(&spec.call, "keycode");
    let normalized = f_str(&spec.call, "normalized");
    let legs = new_legs();
    let binding = binding_from(
        modifier_names,
        key.as_deref(),
        keycode.as_deref(),
        normalize_seam(&legs, &normalized),
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_binding(&binding)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1304 bindingFromLegacy wiring — the wrapper: the ?? {}
/// collapse (the fact null/absent → the empty slice); the port
/// filters the ACTIVE pairs PRESERVING the order, then DELEGATES
/// to binding_from (the structural sharing — the normalize leg
/// fires with the FILTERED names).
pub(in crate::host::equivalence) fn wire_zen_kbs_binding_from_legacy(spec: &TraceSpec) -> Verdict {
    let key = f_opt_str(&spec.call, "key");
    let keycode = f_opt_str(&spec.call, "keycode");
    let normalized = f_str(&spec.call, "normalized");
    let modifiers: Vec<(&str, bool)> = match spec.call.get("modifiers") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the modifier pair array"))
            .iter()
            .map(|pair| {
                let arr = pair
                    .as_array()
                    .unwrap_or_else(|| panic!("the modifier entries are pairs"));
                (
                    arr[0]
                        .as_str()
                        .unwrap_or_else(|| panic!("the modifier names are strings")),
                    arr[1]
                        .as_bool()
                        .unwrap_or_else(|| panic!("the modifier pairs carry a bool")),
                )
            })
            .collect(),
    };
    let legs = new_legs();
    let binding = binding_from_legacy(
        key.as_deref(),
        keycode.as_deref(),
        &modifiers,
        normalize_seam(&legs, &normalized),
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_binding(&binding)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1305 bindingFromAttributes wiring — the attribute wrapper:
/// the comma-split ("" falsy → the EMPTY slice — NOT [""]); the
/// binding_from DELEGATE seam records the raw pair, then the REAL
/// binding_from port runs (the FULL chain legs).
pub(in crate::host::equivalence) fn wire_zen_kbs_binding_from_attributes(
    spec: &TraceSpec,
) -> Verdict {
    let modifiers = f_opt_str(&spec.call, "modifiers");
    let key = f_opt_str(&spec.call, "key");
    let keycode = f_opt_str(&spec.call, "keycode");
    let normalized = f_str(&spec.call, "normalized");
    let legs = new_legs();
    let binding = binding_from_attributes(
        modifiers.as_deref(),
        key.as_deref(),
        keycode.as_deref(),
        delegate_seam(&legs, &normalized),
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_binding(&binding)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1306 sameBinding wiring — the pure three-way AND comparer:
/// the normalize runs INSIDE the port (one platform snapshot — NO
/// seams, NO legs).
pub(in crate::host::equivalence) fn wire_zen_kbs_same_binding(spec: &TraceSpec) -> Verdict {
    let a = build_binding(&spec.call["a"]);
    let b = build_binding(&spec.call["b"]);
    let platform = f_str(&spec.call, "platform");
    let result = same_binding(&a, &b, &platform);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1307 defaultBindingOf wiring — the l10n resolver: the
/// get_attribute seam records every read (key, keycode,
/// data-l10n-id, then modifiers LAST — D9); the formatMessages
/// seam is SYNC (the add_keys precedent — NO event loop
/// fabricated); the throw rides the console.error seam AS DATA
/// (never rethrown — D7); the final line DELEGATES through
/// binding_from_attributes (the B184 structural sharing — the
/// delegate + normalize legs fire).
pub(in crate::host::equivalence) fn wire_zen_kbs_default_binding_of(spec: &TraceSpec) -> Verdict {
    let attrs = spec.call["attrs"].clone();
    let format_attrs: Vec<(String, String)> = match spec.call.get("format_attrs") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the attribute pair array"))
            .iter()
            .map(|pair| {
                let arr = pair
                    .as_array()
                    .unwrap_or_else(|| panic!("the attribute entries are pairs"));
                (f_str_raw(&arr[0]), f_str_raw(&arr[1]))
            })
            .collect(),
    };
    let format_error = f_opt_str(&spec.call, "format_error");
    let normalized = f_str(&spec.call, "normalized");
    let legs = new_legs();
    let binding = default_binding_of(
        {
            let legs = legs.clone();
            move |name: &str| {
                legs.borrow_mut().push(format!("getAttribute:{}", name));
                match attrs.get(name) {
                    None | Some(Value::Null) => None,
                    Some(v) => Some(f_str_raw(v)),
                }
            }
        },
        {
            let legs = legs.clone();
            let format_attrs = format_attrs.clone();
            let format_error = format_error.clone();
            move |id: &str| {
                legs.borrow_mut().push(format!("formatMessages:{}", id));
                match &format_error {
                    Some(e) => Err(e.clone()),
                    None => Ok(format_attrs.clone()),
                }
            }
        },
        {
            let legs = legs.clone();
            move |prefix: &str, l10n_id: &str, e: String| {
                legs.borrow_mut()
                    .push(format!("consoleError:{}|{}|{}", prefix, l10n_id, e));
            }
        },
        delegate_seam(&legs, &normalized),
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_binding(&binding)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1308 legacyFilePath wiring — the PathUtils.join seam: the
/// leg records the pair VERBATIM (the LEGACY_FILE literal rides
/// the port); the result rides the seam answer (the host join
/// domain).
pub(in crate::host::equivalence) fn wire_zen_kbs_legacy_file_path(spec: &TraceSpec) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = legacy_file_path(&profile_dir, {
        let l = legs.clone();
        let join_result = join_result.clone();
        move |a: &str, b: &str| {
            l.borrow_mut().push(format!("join:{}|{}", a, b));
            join_result.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1313 conflictsEnabled wiring — the ONE-hop pref getter:
/// the leg records the DOTTED key + the DEFAULT true VERBATIM;
/// the answer passes back VERBATIM both ways.
pub(in crate::host::equivalence) fn wire_zen_kbs_conflicts_enabled(spec: &TraceSpec) -> Verdict {
    let pref_answer = f_bool(&spec.call, "pref_answer");
    let legs = new_legs();
    let result = conflicts_enabled({
        let l = legs.clone();
        move |key: &str, default: bool| {
            l.borrow_mut()
                .push(format!("getBoolPref:{}|{}", key, default));
            pref_answer
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1314 getConflict wiring — the conflict reader: the
/// getZenConflict leg fires ALWAYS; the membership check runs
/// BEFORE the table (a stored member passes VERBATIM — no table
/// leg); the fallback fires the conflictOf leg (the table answer).
pub(in crate::host::equivalence) fn wire_zen_kbs_get_conflict(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let stored = f_opt_str(&spec.call, "stored");
    let legs = new_legs();
    let result = get_conflict(
        &id,
        {
            let l = legs.clone();
            let stored = stored.clone();
            move |qid: &str| {
                l.borrow_mut().push(format!("getZenConflict:{}", qid));
                stored.clone()
            }
        },
        {
            let l = legs.clone();
            move |cid: &str| {
                l.borrow_mut().push(format!("conflictOf:{}", cid));
                table_conflict(cid)
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1315 getDefaultConflict wiring — the table reader: the
/// conflictOf leg records the lookup; the answer is the table
/// value or the CONFLICT_ASK fallback.
pub(in crate::host::equivalence) fn wire_zen_kbs_get_default_conflict(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let legs = new_legs();
    let result = get_default_conflict(&id, {
        let l = legs.clone();
        move |cid: &str| {
            l.borrow_mut().push(format!("conflictOf:{}", cid));
            table_conflict(cid)
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1316 setConflict wiring — the conflict writer: the
/// membership gate THROWS (the Err result rides the exact template
/// message; the throw path fires NO legs — SC2b); the equality
/// quark stores a value EQUAL TO THE DEFAULT as NULL (<null>
/// marker — SC3/SC5).
pub(in crate::host::equivalence) fn wire_zen_kbs_set_conflict(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let value = f_str(&spec.call, "value");
    let legs = new_legs();
    let result = set_conflict(
        &id,
        &value,
        {
            let l = legs.clone();
            move |cid: &str| {
                l.borrow_mut().push(format!("conflictOf:{}", cid));
                table_conflict(cid)
            }
        },
        {
            let l = legs.clone();
            move |sid: &str, stored: Option<&str>| {
                l.borrow_mut().push(format!(
                    "setZenConflict:{}|{}",
                    sid,
                    stored.unwrap_or("<null>")
                ));
            }
        },
    );
    let actual = match result {
        Ok(()) => Value::Null,
        Err(e) => Value::String(e),
    };
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1317 applyDefaultConflicts wiring — the marker loop: the
/// getElementById leg fires for EVERY table entry (44 — the
/// insertion order: the 17 zen FIRST, then the 27 website); the
/// setAttribute leg fires only for the PRESENT elements (the JS
/// ?. optional chaining — a missing element is SILENTLY SKIPPED);
/// the attribute literal is DASHES (zen-website-conflict-default).
pub(in crate::host::equivalence) fn wire_zen_kbs_apply_default_conflicts(
    spec: &TraceSpec,
) -> Verdict {
    let present: std::collections::HashSet<String> =
        f_str_array(&spec.call, "present").into_iter().collect();
    let legs = new_legs();
    apply_default_conflicts(
        &(),
        {
            let l = legs.clone();
            let present = present.clone();
            move |_window: &(), element_id: &str| {
                l.borrow_mut()
                    .push(format!("getElementById:{}", element_id));
                if present.contains(element_id) {
                    Some(element_id.to_string())
                } else {
                    None
                }
            }
        },
        {
            let l = legs.clone();
            move |element_id: &String, attr: &str, attr_value: &str| {
                l.borrow_mut().push(format!(
                    "setAttribute:{}|{}|{}",
                    element_id, attr, attr_value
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

/// The Q1319 addKeys wiring — the pure deterministic merge core:
/// the BTreeMap carriers are SORTED by construction (NO
/// determinism quirk); the result projects the three maps (zen
/// mutated, keys original, output merged). The DUPLICATE-id carrier
/// divergence (the Rust Vec extend keeps BOTH — the JS object
/// spread would be last-wins) rides the recorded quark.
pub(in crate::host::equivalence) fn wire_zen_kbs_add_keys(spec: &TraceSpec) -> Verdict {
    let keys = build_key_map(&spec.call["keys"]);
    let zen_keys = build_key_map(&spec.call["zen_keys"]);
    let result = add_keys(keys, zen_keys);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, encode_add_result(&result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1321 getShortcut wiring — the TWO-HOP delegation: the
/// customKeysFor leg + the getKeyData leg (exactly ONE call per
/// hop — GS3); the id forwards VERBATIM; the answer is the OPAQUE
/// carrier (the JSON fact passes through; null rides the null
/// contract — GS2).
pub(in crate::host::equivalence) fn wire_zen_kbs_get_shortcut(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let key_data = f_opt_value(&spec.call, "key_data");
    let legs = new_legs();
    let result = get_shortcut(
        &(),
        &id,
        {
            let l = legs.clone();
            move |_window: &()| {
                l.borrow_mut().push(String::from("customKeysFor"));
            }
        },
        {
            let l = legs.clone();
            let key_data = key_data.clone();
            move |_carrier: &(), sid: &str| {
                l.borrow_mut().push(format!("getKeyData:{}", sid));
                key_data.clone()
            }
        },
    );
    let actual = result.unwrap_or(Value::Null);
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
