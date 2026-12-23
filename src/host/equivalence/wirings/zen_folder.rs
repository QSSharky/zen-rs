// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZEN-FOLDER family wirings — INTEGRATION-139 (the
//! ZenFolder.mjs element class nsZenFolder — the folder
//! ELEMENT, not the ZenFolders.mjs manager: the manager
//! family rides wirings/folders.rs). Slice 1
//! «traversal-getters»: icon Q1088 + group Q1089 +
//! isZenFolder Q1090 + activeGroups Q1091 +
//! childActiveGroups Q1092 + allItemsRecursive Q1096 +
//! allItems Q1097 — SEVEN DONE ports, the twenty-nine
//! trace cells.
//!
//! The mirror: src/zen/folders/zen_folder.rs carries the
//! ports (the carriers FolderElement / FolderGroup /
//! FolderIcon / ZenFolderHandle ride the same file).
//!
//! The legs of slice 1: icon rides
//! query_selector:{folder}:{selector} (the VERBATIM
//! selector «.tab-group-folder-icon»); group rides
//! is_tab_group:{identity|null} (the grandparent probe —
//! the MISSING chain levels ride «null», the optional
//! chain folds null/undefined); child_active_groups
//! rides query:{scope|null}:{selector} (the VERBATIM
//! selector «zen-folder[has-active]»; the scope is the
//! PARENT identity on the pins branch, the SELF identity
//! on the folder branch); all_items rides
//! class_contains:{child}:{literal} PER PROBE — the ||
//! SHORT-CIRCUIT observable: the start match SKIPS the
//! separator probe (the both-dropped cell pins it);
//! all_items_recursive rides the probe legs +
//! is_zen_folder:{item} + get_children_of:{item} in the
//! port order (the level probes FIRST — the sibling
//! all_items computes the whole filtered list before the
//! loop fires). is_zen_folder + active_groups ride NO
//! leg (the constant getter / the positional data table —
//! the space_element principle: the absence IS the
//! witness).
//!
//! The QUIRK class (recorded, NOT fixed): isZenFolder —
//! the constant true (:110-112 — the receiver member is
//! NEVER read; the ZenFolderHandle identity is the
//! model-level carrier, the B013 GlanceNode precedent);
//! activeGroups — the Rust port carries a VISITED guard
//! the JS lacks (the JS «while (currentGroup?.group)»
//! INFINITE-LOOPS on a parent CYCLE — the port BREAKS on
//! the revisit; the recorded domain is acyclic — the
//! cycle cell is NOT trace-representable); the port-side
//! index domain is TOTAL (a dangling parent index stops
//! the walk gracefully — the dangling-parent cell);
//! group — the MISSING parent vs the MISSING grandparent
//! are DIFFERENT chain depths but the SAME «null» probe
//! leg (the optional chain folds both); child_active_
//! groups — the pins branch with a NULL parentElement is
//! the JS TypeError (null.querySelectorAll) — the port
//! hands the seam a None scope; NO recorded cell
//! fabricates the answer (the None arm carries the empty
//! vec — unreachable in the recorded domain); the
//! tagName literal «zen-workspace-collapsible-pins» is
//! VERBATIM (:130); all_items — the TWO class literals
//! VERBATIM («zen-tab-group-start»,
//! «pinned-tabs-container-separator») + the !(A || B)
//! form; all_items_recursive — the folder item
//! contributes ITSELF FIRST then its own recursive items
//! (the push order pin); the recursion terminates on the
//! children map (the missing key -> the empty vec — the
//! leaf domain); the cyclic folder domain
//! (self-containment) is NOT trace-representable (the JS
//! RangeError vs the Rust stack overflow — both
//! non-terminating); the UNREAD carrier tag positions
//! carry the folder tag / the define literal «zen-folder»
//! (:331 — recorded, no folding observed).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::Value;

use crate::zen::folders::{
    active_groups, all_items, all_items_recursive, child_active_groups, group, icon, is_zen_folder,
    FolderElement, FolderGroup, FolderIcon, ZenFolderHandle,
};

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

/// The u64 fact read (the panic form — the trace carries it).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

/// The usize fact read (the u64 domain narrowed — the
/// positional index of the active_groups table).
fn f_usize(call: &Value, key: &str) -> usize {
    let value = f_u64(call, key);
    usize::try_from(value).unwrap_or_else(|_| panic!("the {key} fact fits the usize domain"))
}

/// The string fact read (the panic form — the trace carries it).
fn f_str(call: &Value, key: &str) -> String {
    call.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The bool fact read (the panic form — the trace carries it).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The optional u64 read (null OR absent -> None — the
/// identity carrier of the nullable chain levels).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The u64-array read (the panic form — the children /
/// folders / query-answer domains).
fn f_u64_vec(call: &Value, key: &str) -> Vec<u64> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the u64 array {key}"))
}

/// The class-map read (the child -> class-names table of
/// the all_items family; an ABSENT key converges to the
/// empty map — every probe answers false).
fn f_class_map(call: &Value, key: &str) -> BTreeMap<u64, Vec<String>> {
    match call.get(key) {
        None => BTreeMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the class map {key}")),
    }
}

/// The children-map read (the folder -> children table of
/// all_items_recursive; a MISSING folder key converges to
/// the empty vec — the leaf domain).
fn f_children_map(call: &Value, key: &str) -> BTreeMap<u64, Vec<u64>> {
    match call.get(key) {
        None => BTreeMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the children map {key}")),
    }
}

/// The positional groups-table read (the active_groups
/// domain: [[has_active, parent_index|null], ...] — the
/// index positions ARE the port domain).
fn f_group_table(call: &Value, key: &str) -> Vec<FolderGroup> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the groups table {key}"))
        .iter()
        .map(|row| {
            let row = row
                .as_array()
                .unwrap_or_else(|| panic!("the {key} row is the pair"));
            FolderGroup::new(
                row[0]
                    .as_bool()
                    .unwrap_or_else(|| panic!("the {key} row carries the has-active flag")),
                match &row[1] {
                    Value::Null => None,
                    v => {
                        let parent = v
                            .as_u64()
                            .unwrap_or_else(|| panic!("the {key} row carries the parent index"));
                        Some(usize::try_from(parent).unwrap_or_else(|_| {
                            panic!("the {key} parent index fits the usize domain")
                        }))
                    }
                },
            )
        })
        .collect()
}

/// The Q1090 isZenFolder wiring — the constant getter
/// (:110-112; the result true; NO leg — the receiver
/// member is NEVER read, the identity rides the call).
pub(in crate::host::equivalence) fn wire_zen_folder_is_zen_folder(spec: &TraceSpec) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let legs: Vec<String> = Vec::new();
    let answer = is_zen_folder(&ZenFolderHandle { identity });
    let result = serde_json::to_value(answer).expect("the bool serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1088 icon wiring — the querySelector constant
/// (:94-96; the leg carries the VERBATIM selector; the
/// result — the icon identity OR null).
pub(in crate::host::equivalence) fn wire_zen_folder_icon(spec: &TraceSpec) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let tag_name = f_str(&spec.call, "tag_name");
    let icon_answer = f_opt_u64(&spec.call, "icon_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = icon(
        &FolderElement {
            identity: folder_identity,
            tag_name,
            parent_element: None,
        },
        {
            let l = legs.clone();
            move |folder: &FolderElement, selector: &str| {
                l.borrow_mut()
                    .push(format!("query_selector:{}:{selector}", folder.identity));
                icon_answer.map(|identity| FolderIcon { identity })
            }
        },
    );
    let observed = legs.borrow().clone();
    let result = match answer {
        Some(answered) => serde_json::to_value(answered.identity).expect("the u64 serializes"),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1089 group wiring — the grandparent probe of the
/// optional chain (:103-108; the leg is_tab_group carries
/// the grandparent identity OR «null»; the result — the
/// group identity OR null). The UNREAD parent/grandparent
/// tag positions carry the folder tag (recorded).
pub(in crate::host::equivalence) fn wire_zen_folder_group(spec: &TraceSpec) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let tag_name = f_str(&spec.call, "tag_name");
    let parent_identity = f_opt_u64(&spec.call, "parent_identity");
    let grandparent_identity = f_opt_u64(&spec.call, "grandparent_identity");
    let tab_group_answer = f_bool(&spec.call, "is_tab_group_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let grandparent = grandparent_identity.map(|identity| FolderElement {
        identity,
        tag_name: tag_name.clone(),
        parent_element: None,
    });
    let parent = parent_identity.map(|identity| FolderElement {
        identity,
        tag_name: tag_name.clone(),
        parent_element: grandparent.map(Box::new),
    });
    let folder = FolderElement {
        identity: folder_identity,
        tag_name,
        parent_element: parent.map(Box::new),
    };
    let answer = group(&folder, {
        let l = legs.clone();
        move |grand: Option<&FolderElement>| {
            let desc = match grand {
                Some(answered) => answered.identity.to_string(),
                None => "null".to_string(),
            };
            l.borrow_mut().push(format!("is_tab_group:{desc}"));
            tab_group_answer
        }
    });
    let observed = legs.borrow().clone();
    let result = match answer {
        Some(answered) => serde_json::to_value(answered.identity).expect("the u64 serializes"),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1091 activeGroups wiring — the positional chain
/// walk (:114-127; NO leg — the groups table IS the
/// recorded domain, the space_element principle; the
/// result — the index array in the walk order).
pub(in crate::host::equivalence) fn wire_zen_folder_active_groups(spec: &TraceSpec) -> Verdict {
    let groups = f_group_table(&spec.call, "groups");
    let current_index = f_usize(&spec.call, "current_index");
    let legs: Vec<String> = Vec::new();
    let answer = active_groups(&groups, current_index);
    let result = serde_json::to_value(answer).expect("the usize vec serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1092 childActiveGroups wiring — the tagName
/// branch (:129-136; the leg query carries the SCOPE
/// identity (the PARENT on the pins branch, the SELF on
/// the folder branch) OR «null» + the VERBATIM selector;
/// the result — the answer identity array). The pins
/// branch with a NULL parent is the JS TypeError domain —
/// unreachable in the recorded cells; the None arm
/// carries the empty vec (recorded).
pub(in crate::host::equivalence) fn wire_zen_folder_child_active_groups(
    spec: &TraceSpec,
) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let tag_name = f_str(&spec.call, "tag_name");
    let parent_identity = f_opt_u64(&spec.call, "parent_identity");
    let parent_query = f_u64_vec(&spec.call, "parent_query");
    let self_query = f_u64_vec(&spec.call, "self_query");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let parent_element = parent_identity.map(|identity| {
        Box::new(FolderElement {
            identity,
            tag_name: "zen-folder".to_string(),
            parent_element: None,
        })
    });
    let folder = FolderElement {
        identity: folder_identity,
        tag_name,
        parent_element,
    };
    let answer = child_active_groups(&folder, {
        let l = legs.clone();
        let pid = parent_identity;
        let pq = parent_query;
        let sq = self_query;
        move |scope: Option<&FolderElement>, selector: &str| {
            let scope_id = scope.map(|element| element.identity);
            let desc = match scope_id {
                Some(identity) => identity.to_string(),
                None => "null".to_string(),
            };
            l.borrow_mut().push(format!("query:{desc}:{selector}"));
            let ids: Vec<u64> = match scope_id {
                Some(identity) if Some(identity) == pid => pq.clone(),
                Some(_) => sq.clone(),
                None => Vec::new(),
            };
            ids.into_iter()
                .map(|identity| FolderElement {
                    identity,
                    tag_name: "zen-folder".to_string(),
                    parent_element: None,
                })
                .collect()
        }
    });
    let observed = legs.borrow().clone();
    let ids: Vec<u64> = answer.iter().map(|element| element.identity).collect();
    let result = serde_json::to_value(ids).expect("the u64 vec serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1097 allItems wiring — the children filter
/// (:197-205; the leg class_contains rides PER PROBE in
/// the filter order — the || SHORT-CIRCUIT: the start
/// match skips the separator probe; the result — the kept
/// children array).
pub(in crate::host::equivalence) fn wire_zen_folder_all_items(spec: &TraceSpec) -> Verdict {
    let children = f_u64_vec(&spec.call, "children");
    let classes = f_class_map(&spec.call, "classes");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = all_items(&children, {
        let l = legs.clone();
        let cm = classes;
        move |child: u64, literal: &str| {
            l.borrow_mut()
                .push(format!("class_contains:{child}:{literal}"));
            cm.get(&child)
                .is_some_and(|names| names.iter().any(|name| name == literal))
        }
    });
    let observed = legs.borrow().clone();
    let result = serde_json::to_value(answer).expect("the u64 vec serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1096 allItemsRecursive wiring — the recursive
/// items walk (:185-195; the legs ride the port order —
/// the level probes FIRST (the sibling all_items computes
/// the whole filtered list), then per item:
/// is_zen_folder + get_children_of (the folder arm) with
/// the recursion nested; the result — the items array in
/// the push order: the folder item FIRST, then its own
/// recursive items).
pub(in crate::host::equivalence) fn wire_zen_folder_all_items_recursive(
    spec: &TraceSpec,
) -> Verdict {
    let children = f_u64_vec(&spec.call, "children");
    let classes = f_class_map(&spec.call, "classes");
    let folders = f_u64_vec(&spec.call, "folders");
    let children_map = f_children_map(&spec.call, "children_map");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let class_contains = {
        let l = legs.clone();
        let cm = classes;
        move |child: u64, literal: &str| {
            l.borrow_mut()
                .push(format!("class_contains:{child}:{literal}"));
            cm.get(&child)
                .is_some_and(|names| names.iter().any(|name| name == literal))
        }
    };
    let is_folder = {
        let l = legs.clone();
        let fs = folders;
        move |item: u64| {
            l.borrow_mut().push(format!("is_zen_folder:{item}"));
            fs.contains(&item)
        }
    };
    let get_children = {
        let l = legs.clone();
        let cmap = children_map;
        move |item: u64| {
            l.borrow_mut().push(format!("get_children_of:{item}"));
            cmap.get(&item).cloned().unwrap_or_default()
        }
    };
    let answer = all_items_recursive(&children, &class_contains, &is_folder, &get_children);
    let observed = legs.borrow().clone();
    let result = serde_json::to_value(answer).expect("the u64 vec serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
