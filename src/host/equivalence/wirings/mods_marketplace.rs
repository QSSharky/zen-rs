// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The MODS-MARKETPLACE-ACTOR family wirings — INTEGRATION-187
//! (the FIVE DONE queue rows over the TWO actor port files:
//! ZenModsMarketplaceChild.sys.mjs actionButton Q2044 :43-45 +
//! actionButtonUninstall Q2045 :47-51 + addButtons Q2049
//! :106-133 — marketplace_child.rs action_button :29 +
//! action_button_uninstall :38 + add_buttons :57;
//! ZenModsMarketplaceParent.sys.mjs modsManager Q2052 :10-12 +
//! updateChildProcesses Q2054 :65-67 — marketplace_parent.rs
//! mods_manager :11 + update_child_processes :30).
//!
//! The CHILD side is the getElementById DOMAIN modelled as the
//! element-id list (the ActionButton carrier has a SINGLE field —
//! the id string IS the observable): the two getters are exact-id
//! finders (case-sensitive, NO trim — the literal ids
//! "install-theme" / "install-theme-uninstall" ride VERBATIM);
//! add_buttons composes the two getter lookups over the list
//! (the JS reads BOTH getters BEFORE the guard — the wire mirrors
//! the composition) and splits by the call field
//! «is_theme_installed»: the shown-flag MIRROR (installed — the
//! uninstall button shows; not-installed — the install button
//! shows) + the error-message hide + BOTH click-listener flags
//! (the DOM effects ride the AddButtonsOutcome flags — NO DOM
//! fabricated). The PARENT side: mods_manager resolves the
//! gZenMods carrier ONCE through the FnOnce seam (the carrier
//! rides back VERBATIM — the three fields unchanged);
//! update_child_processes dispatches the observed channel
//! literal "ZenModsMarketplace:ModChanged" with the
//! SINGLE-FIELD payload (the wire renders the JS camelCase
//! shape modId — the port field is mod_id). Witness: the five
//! family bins zen_mods_{action_button,
//! action_button_uninstall,add_buttons,mods_manager,
//! update_child_processes}_tests (36 tests — the bins ARE the
//! contract table; the empty-list / exact-case / empty-modId /
//! adversarial-id probes stay witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::mods::{
    action_button, action_button_uninstall, add_buttons, mods_manager, update_child_processes,
    ActionButton, ZenMods,
};
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;

/// The file-local element-list reader (the house f_* pattern):
/// the call field «elements» is the array of element ids; every
/// id maps to the single-field ActionButton carrier.
fn f_elements(spec: &TraceSpec) -> Vec<ActionButton> {
    let elements = spec.call["elements"]
        .as_array()
        .expect("the marketplace trace carries the elements array");
    elements
        .iter()
        .map(|element| {
            ActionButton::new(
                element
                    .as_str()
                    .expect("every marketplace element id is a string"),
            )
        })
        .collect()
}

/// The file-local string reader (the house f_* pattern).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the marketplace trace carries the string field")
        .to_string()
}

// ================================================================
// The child-side getter cells (Q2044 / Q2045 — exact-id finders)
// ================================================================

/// The Q2044 actionButton wiring — the exact-id finder over the
/// element list (:43-45): the literal "install-theme" rides
/// VERBATIM; the found element IS its id (the single-field
/// carrier); absent — None (the wire renders null); NO legs.
pub(in crate::host::equivalence) fn wire_marketplace_child_action_button(
    spec: &TraceSpec,
) -> Verdict {
    let elements = f_elements(spec);
    let found = action_button(&elements);
    let result = match found {
        Some(element) => Value::String(element.id.clone()),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2045 actionButtonUninstall wiring — the mirror finder
/// (:47-51): the literal "install-theme-uninstall" rides
/// VERBATIM; the EXACT-id match (the superstring "install-theme"
/// is NOT a match); NO legs.
pub(in crate::host::equivalence) fn wire_marketplace_child_action_button_uninstall(
    spec: &TraceSpec,
) -> Verdict {
    let elements = f_elements(spec);
    let found = action_button_uninstall(&elements);
    let result = match found {
        Some(element) => Value::String(element.id.clone()),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// The child-side composition cell (Q2049 — guard + shown-mirror)
// ================================================================

/// The Q2049 addButtons wiring — the getter-composition over the
/// element list (:106-133): the wire reads BOTH getter lookups
/// (the JS reads both getters BEFORE the guard); the guard fires
/// on EITHER missing button (None — the wire renders null); the
/// call field «is_theme_installed» splits the shown-flag MIRROR
/// (installed — uninstall shows; not-installed — install shows);
/// the error-message hide + BOTH click-listener flags ride the
/// outcome (NO DOM fabricated); NO legs.
pub(in crate::host::equivalence) fn wire_marketplace_child_add_buttons(
    spec: &TraceSpec,
) -> Verdict {
    let elements = f_elements(spec);
    let is_theme_installed: bool = serde_json::from_value(spec.call["is_theme_installed"].clone())
        .expect("the add_buttons trace carries the is_theme_installed flag");
    let result = match add_buttons(
        action_button(&elements),
        action_button_uninstall(&elements),
        is_theme_installed,
    ) {
        Some(outcome) => serde_json::json!({
            "error_message_hidden": outcome.error_message_hidden,
            "action_button_shown": outcome.action_button_shown,
            "action_button_uninstall_shown": outcome.action_button_uninstall_shown,
            "install_click_listener": outcome.install_click_listener,
            "uninstall_click_listener": outcome.uninstall_click_listener,
        }),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// The parent-side cells (Q2052 resolve-seam / Q2054 dispatch)
// ================================================================

/// The Q2052 modsManager wiring — the FnOnce resolve seam
/// (:10-12): the resolver leg fires EXACTLY ONCE ("resolve-gzen-
/// mods"); the carrier is constructed host-side from the call
/// fields (the observed shapes: the root join profile/chrome/
/// zen-themes, the data file join profile/zen-themes.json, the
/// pref literal zen.mods.updated-value-observer) and rides back
/// VERBATIM — the pass-through pin renders the three fields.
pub(in crate::host::equivalence) fn wire_marketplace_parent_mods_manager(
    spec: &TraceSpec,
) -> Verdict {
    let mods_data_file = f_str(&spec.call, "mods_data_file");
    let mods_root_path = f_str(&spec.call, "mods_root_path");
    let update_pref = f_str(&spec.call, "update_pref");
    let legs = RefCell::new(Vec::<String>::new());
    let resolved = mods_manager(|| {
        legs.borrow_mut().push("resolve-gzen-mods".to_string());
        ZenMods::new(
            PathBuf::from(mods_data_file.clone()),
            PathBuf::from(mods_root_path.clone()),
            update_pref.clone(),
        )
    });
    let observed = legs.borrow().clone();
    let result = serde_json::json!({
        "mods_data_file": resolved.mods_data_file.display().to_string(),
        "mods_root_path": resolved.mods_root_path.display().to_string(),
        "update_pref": resolved.update_pref,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2054 updateChildProcesses wiring — the single dispatch
/// (:65-67): the channel literal "ZenModsMarketplace:ModChanged"
/// and the SINGLE-FIELD payload ride VERBATIM; the leg renders
/// the observed JS camelCase shape modId; the async port returns
/// NOTHING (the result null).
pub(in crate::host::equivalence) fn wire_marketplace_parent_update_child_processes(
    spec: &TraceSpec,
) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let legs = RefCell::new(Vec::<String>::new());
    update_child_processes(&mod_id, |channel, payload| {
        legs.borrow_mut().push(format!(
            "send-async-message:{}|modId:{}",
            channel, payload.mod_id
        ));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
