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
//! trace cells. Slice 2 «mutations» (INTEGRATION-140):
//! rename Q1093 + createSubfolder Q1094 + unpackTabs
//! Q1095 + addTabs Q1107 — FOUR DONE ports, the
//! seventeen trace cells. Slice 3 «pinned-пара +
//! UI-геттеры» (INTEGRATION-141): pinned Q1098,
//! set-pinned Q1099, iconURL Q1100, resetButton Q1103,
//! rootMostCollapsedFolder Q1109 — FIVE DONE ports,
//! the eighteen trace cells. Slice 4 «lifecycle-события»
//! (INTEGRATION-142): connectedCallback Q1087,
//! unloadAllTabs Q1104, unloadAllActiveTabs Q1105,
//! on_click Q1106 — FOUR DONE ports, the twelve trace
//! cells; the family CLOSES at 20/20.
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
//!
//! The legs of slice 2: rename rides
//! has_attribute:{literal} (the sidebar guard — document-
//! Element carries NO handle: the seam takes the VERBATIM
//! literal «zen-sidebar-expanded» alone) + start_renamer:
//! {label}:{explicit} (the options object as the TWO seam
//! arguments — the label identity + the VERBATIM true); the
//! GUARD FAILURE = ZERO further legs (the label is NEVER
//! read — the pin). create_subfolder rides
//! set_collapsed:{current}:false + group_of:{current} PER
//! WALK ITERATION (the do-WHILE body runs ONCE MINIMUM —
//! the first set_collapsed fires unconditionally) +
//! create_folder:[]:{rename_folder}:Subfolder:
//! {insert_after} (the FOUR seam arguments — the structural
//! empty slice, the renameFolder INVERSION, the VERBATIM
//! «Subfolder» label, the insertAfter handle); the testing /
//! last-child reads ride NO leg (their results ride the
//! create_folder leg). unpack_tabs rides set_collapsed:
//! {folder}:false FIRST + the sibling all_items filter legs
//! (class_contains — FORWARD order, the || short-circuit) +
//! PER ITEM IN REVERSE ORDER: group_of:{tab} +
//! has_attribute:{group}:split-view-group + has_attribute:
//! {mapped}:zen-empty-tab + remove_tab:{mapped} OR
//! ungroup_tab:{mapped}. add_tabs rides PER TAB:
//! has_attribute:{tab}:zen-essential + (the essential arm)
//! remove_essentials:{tab}:false + group_of:{tab}; then
//! super_add_tabs:{list} (the FULL tabs comma-joined — the
//! child-ops precedent; [] the empty form); then the guard
//! legs collapsed:{folder} + session_restoring (ambient —
//! no handle) + is_live_folder:{folder} (the && SHORT-
//! CIRCUIT: each leg fires ONLY when the previous condition
//! passed); then the outside arms set_attribute:{tab}:
//! folder-active:true IN ORDER + animate_collapse:{folder}
//! LAST. All four ports return NOTHING — the result
//! observable is JSON null (the compact-mode unit precedent).
//!
//! The slice 2 QUIRK class (recorded, NOT fixed): rename —
//! the guard attribute lives on documentElement (the AMBIENT
//! target — the seam signature carries the literal alone, no
//! handle); the failure path reads NO label (the ZERO-effect
//! pin); the explicit:true option VERBATIM (:144);
//! create_subfolder — the do-WHILE expansion has NO visited
//! guard (UNLIKE active_groups: a CYCLIC group chain
//! infinite-loops in BOTH the JS and the Rust — the cycle
//! domain is NOT trace-representable); the «Subfolder»
//! label VERBATIM (:157); the renameFolder INVERSION
//! (!testingEnabled — the false literal flips to the true
//! rename); the first createFolder argument is the
//! structural empty slice ([] — rides the leg as the
//! literal form); unpack_tabs — the REVERSED iteration (the
//! fresh filtered array reversed — the order pin); a MISSING
//! tab.group is the JS TypeError (null.hasAttribute) —
//! modeled as the MID-LOOP PREFIX (the processed items stay,
//! the offending one throws, the later items are NEVER
//! reached — the tabs_popup initTabsPopup precedent); the
//! split-view mapping moves the action to the GROUP
//! («split-view-group» literal VERBATIM :165); the
//! «zen-empty-tab» branch literal VERBATIM (:166); add_
//! Tabs — the TWO INDEPENDENT ifs per tab (the
//! «zen-essential» check FIRST with the FALSE-literal
//! removeEssentials(tab, false) VERBATIM :293; then the
//! group !== this check — a GROUP-LESS tab (null) !== this
//! → OUTSIDE); super.addTabs takes the FULL tabs (NOT the
//! outside subset); the 4-condition && guard SHORT-CIRCUITS
//! (collapsed FIRST; the _sessionRestoring read ONLY if
//! collapsed; isLiveFolder ONLY if collapsed &&
//! !sessionRestoring; the LENGTH check last — with NO leg
//! of its own: the forEach over an EMPTY outside set fires
//! nothing, so the animate_collapse LEG ABSENCE is the
//! length-check witness); the «folder-active» / «true»
//! literals VERBATIM (:307).
//!
//! The legs of slice 3: pinned rides NO leg (the receiver
//! member read IS the data — the result: the flag);
//! set_pinned rides NO leg (the intentional no-op reads
//! NOTHING — the result: the disposition «Ignored»);
//! icon_url rides query_selector:{icon}:image +
//! get_attribute:{image}:href (the OPTIONAL CHAINING: the
//! missing «image» SKIPS the attribute read; the VERBATIM
//! literals «image»/«href»; the result — the href OR the
//! "" fallback); reset_button rides parent_of:{label} +
//! query_selector:{parent}:.tab-reset-button (the label
//! read rides NO leg — its identity rides the parent_of
//! argument; the ABSENT parent SKIPS the query — the ?.
//! short-circuit; the VERBATIM selector);
//! root_most_collapsed_folder rides collapsed:{current} +
//! group_of:{current} PER WALK ITERATION (the do-WHILE
//! body ONCE MINIMUM; EVERY collapsed ancestor OVERWRITES
//! rootMost — the LAST write wins). The pinned getter /
//! setter ride the zen_folder_pinned.rs carrier
//! (ZenFolderPinned — the is_zen_folder flag).
//!
//! The slice 3 QUIRK class (recorded, NOT fixed): pinned —
//! the getter returns the is_zen_folder flag VERBATIM; in
//! the REAL JS the flag is the CONSTANT true (the Q1090
//! isZenFolder getter — the receiver member is NEVER
//! read), so the pinned getter is constant-true in the JS
//! original; the FALSE cell records the port-side TOTAL
//! domain (the flag rides verbatim — no folding; the B013
//! GlanceNode carrier precedent); set_pinned — the
//! INTENTIONAL no-op setter (:218 — the doc comment
//! :211-217: the pinned state is type-determined, the
//! external assignment CANNOT change it; the disposition
//! «Ignored» is the observable); icon_url — the OPTIONAL
//! CHAINING (the missing «image» → the "" fallback, the
//! attribute NEVER read); the attribute NULL → the ""
//! fallback; the EMPTY href → the "" fallback (the JS ||
//! on the falsy ""); the «image»/«href» literals VERBATIM
//! (:220-222); reset_button — the ?. short-circuit (the
//! ABSENT parent → the querySelector NEVER runs → null;
//! the querySelector NULL → the ?? null fallback — null
//! either way); the «.tab-reset-button» literal VERBATIM
//! (:254-259); root_most_collapsed_folder — the do-WHILE
//! body ONCE MINIMUM (the receiver is always truthy);
//! EVERY collapsed ancestor OVERWRITES rootMost (the LAST
//! write wins — the OUTERMOST collapsed folder); the chain
//! end (null) stops the walk; none collapsed → null; a
//! cyclic chain would loop forever (exactly as in the JS
//! original — the termination is the host model's
//! responsibility; the recorded domain is acyclic).
//!
//! The legs of slice 4: unload_all_tabs rides ONE leg —
//! unload_all_active_tabs:{folder}:{event}:true (the
//! noClose LITERAL true rides the forward — the inline
//! comment :262); unload_all_active_tabs rides
//! close_tab_shortcut:{event}:{tabs}:{no_close}:true:
//! {folder} (the options object as the seam arguments:
//! the noClose PARAM + the VERBATIM alwaysUnload true +
//! the folderToUnload handle; the tabs comma-joined,
//! the [] empty form) + set_active_tabs:{folder}:[]
//! (the EMPTY array verbatim) + set_collapsed:{folder}:
//! true LAST (after the await); on_click rides
//! reset_button_of:{folder} (the SIBLING read is
//! UNCONDITIONAL — the compare needs it even on the
//! mismatch) + stop_propagation:{event} + has_attribute:
//! {target}:live-folder-action (the VERBATIM literal) +
//! live_folder_handle_event:{event} OR unload_all_tabs:
//! {folder}:{event} + super_on_click:{event} (the
//! mismatch branch — stopPropagation NEVER runs there);
//! connected_callback rides super_connected_callback:
//! {folder} FIRST + set_pinned:{label}:true (BOTH
//! UNCONDITIONAL — the guard comes AFTER them) +
//! initialized:{folder} (the guard read) + (the full
//! path) set_initialized:{folder}:true + set_active_tabs:
//! {folder}:[] + clone_raw_icon:true (the DEEP flag
//! VERBATIM) + append_child:{icon}:{clone} +
//! set_attribute:{parent}:context:zenFolderActions (the
//! literals VERBATIM; the ABSENT parent SKIPS the write
//! — the if-let) + set_rename_finished:{label} (the
//! ASSIGNMENT — the closure BODY is host-composed, NOT
//! called) + collapsed:{folder} (the guard read) +
//! (collapsed) set_attribute:{container}:hidden:true
//! (the bool true → the «true» coercion, B153). The
//! label / icon / container reads ride NO leg (their
//! identities ride the arguments); the receiver / event
//! carriers are model-level (ZenFolderHandle /
//! FolderEvent — the B013 precedent); connected_callback
//! rides the MODULE-PATH import (the name collides with
//! the spaces flat re-export through the zen-glob). All
//! four ports — unit (the result null).
//!
//! The slice 4 QUIRK class (recorded, NOT fixed):
//! unload_all_tabs — the noClose LITERAL true with the
//! inline comment (:262 — /* noClose */ true);
//! unload_all_active_tabs — the options object
//! {noClose, alwaysUnload: true, folderToUnload: this}
//! as the seam arguments (the VERBATIM alwaysUnload
//! INDEPENDENT of noClose); AFTER the await — the EMPTY
//! activeTabs array verbatim + collapsed true; on_click
//! — the IDENTITY guard event.target === this.resetButton
//! (the STRICT compare; the resetButton read UNCONDITIONAL
//! — even the mismatch path compares against it); the
//! match branch — stopPropagation FIRST, then the
//! «live-folder-action» attribute branch (VERBATIM
//! literal: match → lazy.ZenLiveFoldersManager.handleEvent;
//! else → this.unloadAllTabs — the Q1104 sibling) +
//! return (the super NEVER runs there); the mismatch
//! branch — super.on_click (the stopPropagation NEVER
//! runs); connected_callback — the super + the pinned
//! write BOTH UNCONDITIONAL (the #initialized guard
//! comes AFTER them — even an already-initialized folder
//! still runs both); the guard — ALREADY-INITIALIZED →
//! RETURN (the rest of the effects ZERO); #initialized =
//! true written BEFORE the rest; _activeTabs = [] (the
//! EMPTY array); the icon append — cloneNode(true) (the
//! DEEP flag VERBATIM); the parent context attribute
//! («context» / «zenFolderActions» literals VERBATIM;
//! the port models parentElement as Option — the ABSENT
//! parent SKIPS the write); the onRenameFinished
//! ASSIGNMENT (the closure BODY — trim || "Folder" +
//! the «ZenFolderRenamed» CustomEvent {bubbles: true} +
//! dispatchEvent — is host-composed; here the seam only
//! ASSIGNS); collapsed → groupContainer setAttribute
//! ("hidden", true) — the boolean → «true» coercion
//! (the B153 precedent).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::Value;

use crate::zen::folders::zen_folder::connected_callback;
use crate::zen::folders::{
    active_groups, add_tabs, all_items, all_items_recursive, child_active_groups, create_subfolder,
    group, icon, icon_url, is_zen_folder, on_click, rename, reset_button,
    root_most_collapsed_folder, unload_all_active_tabs, unload_all_tabs, unpack_tabs,
    FolderElement, FolderEvent, FolderGroup, FolderIcon, PinnedSetterDisposition, ZenFolderHandle,
    ZenFolderPinned,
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

/// The attr-triples read (the hasAttribute answer table —
/// [handle, literal, answer] rows; an UNRECORDED pair
/// converges to false — the MISS domain, the AttrFact
/// convention).
fn f_attr_table(call: &Value, key: &str) -> BTreeMap<(u64, String), bool> {
    match call.get(key) {
        None => BTreeMap::new(),
        Some(v) => serde_json::from_value::<Vec<[Value; 3]>>(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the attr triples {key}"))
            .into_iter()
            .map(|row| {
                (
                    (
                        row[0]
                            .as_u64()
                            .unwrap_or_else(|| panic!("the {key} row carries the handle")),
                        row[1]
                            .as_str()
                            .unwrap_or_else(|| panic!("the {key} row carries the literal"))
                            .to_string(),
                    ),
                    row[2]
                        .as_bool()
                        .unwrap_or_else(|| panic!("the {key} row carries the answer")),
                )
            })
            .collect(),
    }
}

/// The .group lookup read (the identity -> parent|null table
/// of the create_subfolder walk + the tab.group
/// decompositions; a MISSING key converges to None — the
/// leaf / walk-end domain).
fn f_group_lookup(call: &Value, key: &str) -> BTreeMap<u64, Option<u64>> {
    match call.get(key) {
        None => BTreeMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the group lookup {key}")),
    }
}

/// The Option<String> read (null OR absent -> None — the
/// attribute-value carrier of the iconURL getter — the
/// file-local convention of the sibling wire modules).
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

/// The collapsed-answer pairs read (the per-handle collapsed
/// table of the rootMostCollapsedFolder walk — [handle,
/// answer] rows; an UNRECORDED handle converges to false —
/// the MISS domain, the attr-table convention; the walk
/// visits every recorded handle).
fn f_collapsed_table(call: &Value, key: &str) -> BTreeMap<u64, bool> {
    match call.get(key) {
        None => BTreeMap::new(),
        Some(v) => serde_json::from_value::<Vec<[Value; 2]>>(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the collapsed pairs {key}"))
            .into_iter()
            .map(|row| {
                (
                    row[0]
                        .as_u64()
                        .unwrap_or_else(|| panic!("the {key} row carries the handle")),
                    row[1]
                        .as_bool()
                        .unwrap_or_else(|| panic!("the {key} row carries the answer")),
                )
            })
            .collect(),
    }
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

/// The Q1093 rename wiring — the sidebar guard + the renamer
/// start (:138-146; the guard leg has_attribute carries the
/// VERBATIM literal — documentElement is the AMBIENT target
/// (no handle); the start leg carries the TWO seam arguments
/// (the label identity + the VERBATIM explicit true); the
/// guard failure = ZERO further legs — the label is NEVER
/// read; the result null (the port returns NOTHING)).
pub(in crate::host::equivalence) fn wire_zen_folder_rename(spec: &TraceSpec) -> Verdict {
    let sidebar_expanded_answer = f_bool(&spec.call, "sidebar_expanded_answer");
    let label_identity = f_u64(&spec.call, "label_identity");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    rename(
        {
            let l = legs.clone();
            move |literal: &str| {
                l.borrow_mut().push(format!("has_attribute:{literal}"));
                sidebar_expanded_answer
            }
        },
        move || label_identity,
        {
            let l = legs.clone();
            move |label: u64, explicit: bool| {
                l.borrow_mut()
                    .push(format!("start_renamer:{label}:{explicit}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1094 createSubfolder wiring — the do-WHILE parent
/// expansion + the createFolder call (:148-160; the walk legs
/// set_collapsed:{current}:false + group_of:{current} PER
/// ITERATION — the BODY runs ONCE MINIMUM (the do-while);
/// the create_folder leg carries the FOUR seam arguments
/// ([] the structural empty slice, the renameFolder
/// INVERSION, the VERBATIM «Subfolder» label, the
/// insertAfter handle); the testing / last-child reads ride
/// NO leg (their results ride the create_folder leg); the
/// result null).
pub(in crate::host::equivalence) fn wire_zen_folder_create_subfolder(spec: &TraceSpec) -> Verdict {
    let folder = f_u64(&spec.call, "folder");
    let groups = f_group_lookup(&spec.call, "groups");
    let testing_enabled = f_bool(&spec.call, "testing_enabled");
    let last_element_child = f_u64(&spec.call, "last_element_child");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    create_subfolder(
        folder,
        {
            let l = legs.clone();
            move |current: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_collapsed:{current}:{value}"));
            }
        },
        {
            let l = legs.clone();
            let g = groups;
            move |current: u64| {
                l.borrow_mut().push(format!("group_of:{current}"));
                g.get(&current).copied().flatten()
            }
        },
        move || testing_enabled,
        move |_current: u64| last_element_child,
        {
            let l = legs.clone();
            move |items: &[u64], rename_folder: bool, label: &str, insert_after: u64| {
                let list = if items.is_empty() {
                    "[]".to_string()
                } else {
                    items
                        .iter()
                        .map(|identity| identity.to_string())
                        .collect::<Vec<String>>()
                        .join(",")
                };
                l.borrow_mut().push(format!(
                    "create_folder:{list}:{rename_folder}:{label}:{insert_after}"
                ));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1095 unpackTabs wiring — the collapsed-first + the
/// REVERSED unpacking (:162-172; the set_collapsed leg
/// FIRST; then the sibling all_items filter legs (FORWARD
/// order, the || short-circuit); then PER ITEM IN REVERSE
/// ORDER: group_of:{tab} + has_attribute:
/// {group}:split-view-group + has_attribute:{mapped}:
/// zen-empty-tab + remove_tab OR ungroup_tab; a MISSING
/// tab.group = the JS TypeError — the port returns MID-LOOP
/// (the processed items stay, the later items NEVER
/// reached); the result null).
pub(in crate::host::equivalence) fn wire_zen_folder_unpack_tabs(spec: &TraceSpec) -> Verdict {
    let folder = f_u64(&spec.call, "folder");
    let children = f_u64_vec(&spec.call, "children");
    let classes = f_class_map(&spec.call, "classes");
    let groups = f_group_lookup(&spec.call, "groups");
    let attrs = f_attr_table(&spec.call, "attrs");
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
    unpack_tabs(
        folder,
        {
            let l = legs.clone();
            move |current: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_collapsed:{current}:{value}"));
            }
        },
        &children,
        class_contains,
        {
            let l = legs.clone();
            let g = groups;
            move |tab: u64| {
                l.borrow_mut().push(format!("group_of:{tab}"));
                g.get(&tab).copied().flatten()
            }
        },
        {
            let l = legs.clone();
            let at = attrs;
            move |handle: u64, literal: &str| {
                l.borrow_mut()
                    .push(format!("has_attribute:{handle}:{literal}"));
                at.get(&(handle, literal.to_string()))
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("remove_tab:{tab}"));
            }
        },
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("ungroup_tab:{tab}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1107 addTabs wiring — the tab intake (:289-311; the
/// PER-TAB legs: has_attribute:{tab}:zen-essential + (the
/// essential arm) remove_essentials:{tab}:false +
/// group_of:{tab}; then super_add_tabs:{list} — the FULL
/// tabs comma-joined ([] the empty form); then the guard
/// legs collapsed:{folder} + session_restoring +
/// is_live_folder:{folder} — the && SHORT-CIRCUIT (each leg
/// fires ONLY when the previous condition passed); then the
/// outside arms set_attribute:{tab}:folder-active:true IN
/// ORDER + animate_collapse:{folder} LAST; the result
/// null).
pub(in crate::host::equivalence) fn wire_zen_folder_add_tabs(spec: &TraceSpec) -> Verdict {
    let folder = f_u64(&spec.call, "folder");
    let tabs = f_u64_vec(&spec.call, "tabs");
    let groups = f_group_lookup(&spec.call, "groups");
    let attrs = f_attr_table(&spec.call, "attrs");
    let collapsed_answer = f_bool(&spec.call, "collapsed_answer");
    let session_restoring_answer = f_bool(&spec.call, "session_restoring_answer");
    let is_live_folder_answer = f_bool(&spec.call, "is_live_folder_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    add_tabs(
        folder,
        &tabs,
        {
            let l = legs.clone();
            let at = attrs;
            move |tab: u64, literal: &str| {
                l.borrow_mut()
                    .push(format!("has_attribute:{tab}:{literal}"));
                at.get(&(tab, literal.to_string()))
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |tab: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("remove_essentials:{tab}:{value}"));
            }
        },
        {
            let l = legs.clone();
            let g = groups;
            move |tab: u64| {
                l.borrow_mut().push(format!("group_of:{tab}"));
                g.get(&tab).copied().flatten()
            }
        },
        {
            let l = legs.clone();
            move |items: &[u64]| {
                let list = if items.is_empty() {
                    "[]".to_string()
                } else {
                    items
                        .iter()
                        .map(|identity| identity.to_string())
                        .collect::<Vec<String>>()
                        .join(",")
                };
                l.borrow_mut().push(format!("super_add_tabs:{list}"));
            }
        },
        {
            let l = legs.clone();
            move |current: u64| {
                l.borrow_mut().push(format!("collapsed:{current}"));
                collapsed_answer
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("session_restoring".to_string());
                session_restoring_answer
            }
        },
        {
            let l = legs.clone();
            move |current: u64| {
                l.borrow_mut().push(format!("is_live_folder:{current}"));
                is_live_folder_answer
            }
        },
        {
            let l = legs.clone();
            move |tab: u64, attr: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_attribute:{tab}:{attr}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |current: u64| {
                l.borrow_mut().push(format!("animate_collapse:{current}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1098 pinned wiring — the flag getter (:207-209; NO
/// leg — the receiver member read IS the data, the flag
/// rides the call; the result — the is_zen_folder flag
/// VERBATIM. In the REAL JS the flag is the CONSTANT true
/// (the Q1090 isZenFolder getter NEVER reads the receiver
/// member); the FALSE cell records the port-side TOTAL
/// domain — the flag rides verbatim, NO folding — the B013
/// GlanceNode carrier precedent).
pub(in crate::host::equivalence) fn wire_zen_folder_pinned(spec: &TraceSpec) -> Verdict {
    let is_zen_folder_answer = f_bool(&spec.call, "is_zen_folder_answer");
    let legs: Vec<String> = Vec::new();
    let answer = ZenFolderPinned {
        is_zen_folder: is_zen_folder_answer,
    }
    .pinned();
    let result = serde_json::to_value(answer).expect("the bool serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1099 set-pinned wiring — the intentional no-op
/// setter (:218 — the doc comment :211-217: the pinned
/// state is type-determined (isZenFolder), the external
/// assignment CANNOT change it; NO leg — the no-op reads
/// NOTHING; the result — the disposition «Ignored»
/// REGARDLESS of the attempted value; the carrier flag
/// rides true — the setter NEVER reads it).
pub(in crate::host::equivalence) fn wire_zen_folder_set_pinned(spec: &TraceSpec) -> Verdict {
    let attempted_value = f_bool(&spec.call, "attempted_value");
    let legs: Vec<String> = Vec::new();
    let disposition = ZenFolderPinned {
        is_zen_folder: true,
    }
    .set_pinned(attempted_value);
    let result = match disposition {
        PinnedSetterDisposition::Ignored => Value::String("Ignored".to_string()),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1100 iconURL wiring — the optional-chaining
/// attribute read (:220-222; the leg query_selector:{icon}:
/// image — the VERBATIM «image»; then ONLY when the image
/// EXISTS (the OPTIONAL CHAINING — the missing image SKIPS
/// the attribute read) get_attribute:{image}:href — the
/// VERBATIM «href»; the result — the href OR the ""
/// fallback: the attribute NULL -> the fallback; the EMPTY
/// href -> the fallback (the JS || on the falsy "")).
pub(in crate::host::equivalence) fn wire_zen_folder_icon_url(spec: &TraceSpec) -> Verdict {
    let icon_identity = f_u64(&spec.call, "icon_identity");
    let image_answer = f_opt_u64(&spec.call, "image_answer");
    let href_answer = f_opt_str(&spec.call, "href_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = icon_url(
        icon_identity,
        {
            let l = legs.clone();
            move |icon: u64, selector: &str| {
                l.borrow_mut()
                    .push(format!("query_selector:{icon}:{selector}"));
                image_answer
            }
        },
        {
            let l = legs.clone();
            move |image: u64, attribute: &str| {
                l.borrow_mut()
                    .push(format!("get_attribute:{image}:{attribute}"));
                href_answer
            }
        },
    );
    let observed = legs.borrow().clone();
    let result = Value::String(answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1103 resetButton wiring — the parent-chain probe
/// (:254-259; the leg parent_of:{label} — the label read
/// rides NO leg (its identity rides the argument); then
/// ONLY when the parent EXISTS (the ?. short-circuit — the
/// ABSENT parent SKIPS the query) query_selector:{parent}:
/// .tab-reset-button — the VERBATIM selector; the result —
/// the button identity OR null (the querySelector NULL ->
/// the ?? null fallback — null either way)).
pub(in crate::host::equivalence) fn wire_zen_folder_reset_button(spec: &TraceSpec) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let label_identity = f_u64(&spec.call, "label_identity");
    let parent_answer = f_opt_u64(&spec.call, "parent_answer");
    let button_answer = f_opt_u64(&spec.call, "button_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = reset_button(
        folder_identity,
        move |_folder: u64| label_identity,
        {
            let l = legs.clone();
            move |label: u64| {
                l.borrow_mut().push(format!("parent_of:{label}"));
                parent_answer
            }
        },
        {
            let l = legs.clone();
            move |parent: u64, selector: &str| {
                l.borrow_mut()
                    .push(format!("query_selector:{parent}:{selector}"));
                button_answer
            }
        },
    );
    let observed = legs.borrow().clone();
    let result = match answer {
        Some(answered) => serde_json::to_value(answered).expect("the u64 serializes"),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1109 rootMostCollapsedFolder wiring — the do-WHILE
/// collapsed-ancestor walk (:318-328; the legs collapsed:
/// {current} + group_of:{current} PER WALK ITERATION — the
/// BODY runs ONCE MINIMUM (the receiver is always truthy);
/// EVERY collapsed ancestor OVERWRITES rootMost — the LAST
/// write wins (the OUTERMOST collapsed folder); the chain
/// end (null) stops the walk; none collapsed -> null; the
/// result — the OUTERMOST collapsed folder identity OR
/// null).
pub(in crate::host::equivalence) fn wire_zen_folder_root_most_collapsed_folder(
    spec: &TraceSpec,
) -> Verdict {
    let folder = f_u64(&spec.call, "folder");
    let collapsed = f_collapsed_table(&spec.call, "collapsed");
    let groups = f_group_lookup(&spec.call, "groups");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = root_most_collapsed_folder(
        folder,
        {
            let l = legs.clone();
            let ct = collapsed;
            move |current: u64| {
                l.borrow_mut().push(format!("collapsed:{current}"));
                ct.get(&current).copied().unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            let g = groups;
            move |current: u64| {
                l.borrow_mut().push(format!("group_of:{current}"));
                g.get(&current).copied().flatten()
            }
        },
    );
    let observed = legs.borrow().clone();
    let result = match answer {
        Some(answered) => serde_json::to_value(answered).expect("the u64 serializes"),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1104 unloadAllTabs wiring — the forward (:261-263;
/// ONE leg — unload_all_active_tabs:{folder}:{event}:true
/// (the noClose LITERAL true rides the forward — the
/// inline comment :262); the receiver / event carriers
/// are model-level (ZenFolderHandle / FolderEvent — the
/// B013 precedent); the result null).
pub(in crate::host::equivalence) fn wire_zen_folder_unload_all_tabs(spec: &TraceSpec) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let event_identity = f_u64(&spec.call, "event_identity");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    unload_all_tabs(
        ZenFolderHandle {
            identity: folder_identity,
        },
        FolderEvent {
            identity: event_identity,
        },
        {
            let l = legs.clone();
            move |folder: ZenFolderHandle, event: FolderEvent, no_close: bool| {
                l.borrow_mut().push(format!(
                    "unload_all_active_tabs:{}:{}:{}",
                    folder.identity, event.identity, no_close
                ));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1105 unloadAllActiveTabs wiring — the unload
/// worker (:265-273; the leg close_tab_shortcut:{event}:
/// {tabs}:{no_close}:true:{folder} — the options object
/// as the seam arguments (the noClose PARAM + the
/// VERBATIM alwaysUnload true + the folderToUnload
/// handle; the tabs comma-joined, the [] empty form);
/// then set_active_tabs:{folder}:[] (the EMPTY array
/// verbatim) + set_collapsed:{folder}:true LAST (after
/// the await); the result null).
pub(in crate::host::equivalence) fn wire_zen_folder_unload_all_active_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let event_identity = f_u64(&spec.call, "event_identity");
    let no_close = f_bool(&spec.call, "no_close");
    let tabs = f_u64_vec(&spec.call, "tabs");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    unload_all_active_tabs(
        ZenFolderHandle {
            identity: folder_identity,
        },
        FolderEvent {
            identity: event_identity,
        },
        no_close,
        move |_folder: ZenFolderHandle| tabs,
        {
            let l = legs.clone();
            move |event: FolderEvent,
                  items: Vec<u64>,
                  no_close_arg: bool,
                  always_unload: bool,
                  folder: ZenFolderHandle| {
                let list = if items.is_empty() {
                    "[]".to_string()
                } else {
                    items
                        .iter()
                        .map(|identity| identity.to_string())
                        .collect::<Vec<String>>()
                        .join(",")
                };
                l.borrow_mut().push(format!(
                    "close_tab_shortcut:{}:{}:{}:{}:{}",
                    event.identity, list, no_close_arg, always_unload, folder.identity
                ));
            }
        },
        {
            let l = legs.clone();
            move |folder: ZenFolderHandle, items: Vec<u64>| {
                let list = if items.is_empty() {
                    "[]".to_string()
                } else {
                    items
                        .iter()
                        .map(|identity| identity.to_string())
                        .collect::<Vec<String>>()
                        .join(",")
                };
                l.borrow_mut()
                    .push(format!("set_active_tabs:{}:{}", folder.identity, list));
            }
        },
        {
            let l = legs.clone();
            move |folder: ZenFolderHandle, value: bool| {
                l.borrow_mut()
                    .push(format!("set_collapsed:{}:{}", folder.identity, value));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1106 on_click wiring — the click dispatcher
/// (:275-287; the leg reset_button_of:{folder} — the
/// SIBLING read UNCONDITIONAL (the compare needs it even
/// on the mismatch); the match branch: stop_propagation:
/// {event} FIRST + has_attribute:{target}:live-folder-
/// action (the VERBATIM literal) +
/// live_folder_handle_event:{event} OR unload_all_tabs:
/// {folder}:{event} + return; the mismatch branch:
/// super_on_click:{event} — the stopPropagation NEVER
/// runs there; the result null).
pub(in crate::host::equivalence) fn wire_zen_folder_on_click(spec: &TraceSpec) -> Verdict {
    let folder_identity = f_u64(&spec.call, "folder_identity");
    let event_identity = f_u64(&spec.call, "event_identity");
    let event_target = f_u64(&spec.call, "event_target");
    let reset_button_answer = f_u64(&spec.call, "reset_button_answer");
    let live_action_answer = f_bool(&spec.call, "live_action_answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_click(
        ZenFolderHandle {
            identity: folder_identity,
        },
        FolderEvent {
            identity: event_identity,
        },
        event_target,
        {
            let l = legs.clone();
            move |_folder: ZenFolderHandle| {
                l.borrow_mut()
                    .push(format!("reset_button_of:{}", folder_identity));
                reset_button_answer
            }
        },
        {
            let l = legs.clone();
            move |event: FolderEvent| {
                l.borrow_mut()
                    .push(format!("stop_propagation:{}", event.identity));
            }
        },
        {
            let l = legs.clone();
            move |target: u64, literal: &str| {
                l.borrow_mut()
                    .push(format!("has_attribute:{}:{}", target, literal));
                live_action_answer
            }
        },
        {
            let l = legs.clone();
            move |event: FolderEvent| {
                l.borrow_mut()
                    .push(format!("live_folder_handle_event:{}", event.identity));
            }
        },
        {
            let l = legs.clone();
            move |folder: ZenFolderHandle, event: FolderEvent| {
                l.borrow_mut().push(format!(
                    "unload_all_tabs:{}:{}",
                    folder.identity, event.identity
                ));
            }
        },
        {
            let l = legs.clone();
            move |event: FolderEvent| {
                l.borrow_mut()
                    .push(format!("super_on_click:{}", event.identity));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1087 connectedCallback wiring — the lifecycle
/// hook (:69-92; the legs super_connected_callback:
/// {folder} FIRST + set_pinned:{label}:true (BOTH
/// UNCONDITIONAL — the guard comes AFTER them) +
/// initialized:{folder} (the guard read); the FULL path:
/// set_initialized:{folder}:true + set_active_tabs:
/// {folder}:[] + clone_raw_icon:true (the DEEP flag
/// VERBATIM) + append_child:{icon}:{clone} +
/// set_attribute:{parent}:context:zenFolderActions (the
/// literals VERBATIM; the ABSENT parent SKIPS the write
/// — the if-let) + set_rename_finished:{label} (the
/// ASSIGNMENT — the closure BODY is host-composed) +
/// collapsed:{folder} (the guard read) + (collapsed)
/// set_attribute:{container}:hidden:true (the bool →
/// «true» coercion, B153); the label / icon / container
/// reads ride NO leg (their identities ride the
/// arguments); the result null).
pub(in crate::host::equivalence) fn wire_zen_folder_connected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let folder = f_u64(&spec.call, "folder_identity");
    let label = f_u64(&spec.call, "label_identity");
    let initialized_answer = f_bool(&spec.call, "initialized_answer");
    let collapsed_answer = f_bool(&spec.call, "collapsed_answer");
    let icon_identity = f_u64(&spec.call, "icon_identity");
    let raw_icon_clone = f_u64(&spec.call, "raw_icon_clone");
    let parent_answer = f_opt_u64(&spec.call, "parent_answer");
    let group_container = f_u64(&spec.call, "group_container_identity");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    connected_callback(
        folder,
        {
            let l = legs.clone();
            move |identity: u64| {
                l.borrow_mut()
                    .push(format!("super_connected_callback:{}", identity));
            }
        },
        move |_identity: u64| label,
        {
            let l = legs.clone();
            move |label_identity: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_pinned:{}:{}", label_identity, value));
            }
        },
        {
            let l = legs.clone();
            move |identity: u64| {
                l.borrow_mut().push(format!("initialized:{}", identity));
                initialized_answer
            }
        },
        {
            let l = legs.clone();
            move |identity: u64, value: bool| {
                l.borrow_mut()
                    .push(format!("set_initialized:{}:{}", identity, value));
            }
        },
        {
            let l = legs.clone();
            move |identity: u64, items: Vec<u64>| {
                let list = if items.is_empty() {
                    "[]".to_string()
                } else {
                    items
                        .iter()
                        .map(|item| item.to_string())
                        .collect::<Vec<String>>()
                        .join(",")
                };
                l.borrow_mut()
                    .push(format!("set_active_tabs:{}:{}", identity, list));
            }
        },
        move |_identity: u64| icon_identity,
        {
            let l = legs.clone();
            move |deep: bool| {
                l.borrow_mut().push(format!("clone_raw_icon:{}", deep));
                raw_icon_clone
            }
        },
        {
            let l = legs.clone();
            move |icon: u64, clone: u64| {
                l.borrow_mut()
                    .push(format!("append_child:{}:{}", icon, clone));
            }
        },
        move |_label_identity: u64| parent_answer,
        {
            let l = legs.clone();
            move |handle: u64, attr: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_attribute:{}:{}:{}", handle, attr, value));
            }
        },
        {
            let l = legs.clone();
            move |label_identity: u64| {
                l.borrow_mut()
                    .push(format!("set_rename_finished:{}", label_identity));
            }
        },
        {
            let l = legs.clone();
            move |identity: u64| {
                l.borrow_mut().push(format!("collapsed:{}", identity));
                collapsed_answer
            }
        },
        move |_identity: u64| group_container,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
