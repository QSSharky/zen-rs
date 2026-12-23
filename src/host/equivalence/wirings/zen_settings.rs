// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B166: the zen-settings.js slice-1 wiring family ("marketplace
// --- family") --- (INTEGRATION-166 slice 1 — FOURTEEN pub
// --- free-function ports of src/zen/mods/marketplace.rs: observe
// --- Q0005 + removeMod Q0009 + disableMod Q0010 + enableMod Q0011 +
// --- checkForUpdateClick Q0002 + _checkForThemeUpdates Q0006 +
// --- modsList Q0007 + _initImportExport Q0003 + _importThemes
// --- Q0012 + _initDisableAll Q0004 + _exportThemes Q0014 + init
// --- Q0001 + _buildModsList Q0015 + Promise Q0013). NEW family
// --- file (the zen_settings family had NO wiring before); the
// --- marketplace DONE tier is FIFTEEN — Q0008
// --- _triggerBuildUpdateWithoutRebuild (settings/mods_update.rs:9)
// --- is the slice-2 remainder, consumed INSIDE the disable/enable
// --- ports (the flag-true + update legs) — NOT separately wired.
// --- The wires import the marketplace module by FULL path (the
// --- enable_mod/disable_mod twins collide with the lifecycle.rs
// --- pair — the b165 family-note precedent). NO witness bins for
// --- the equivalence cells (the b156/b157/b160-b165 pattern): the
// --- oracle is the python REPLICA (the generator) + the PROBE
// --- CONTRACTS (the 14 port-phase zen_mods_*_tests.rs reference_*
// --- models — they ARE the contract table); the generator pins
// --- the replica against the contract table (32 checks) and the
// --- emitted cells cross-check it (43). The wires call the REAL
// --- ports with the seam closures recording the leg sequences in
// --- the PORT's call order (the B223+ pattern); the listener
// --- registrations DROP their callbacks (the wire-side fire path
// --- mirrors the witness bins — the init_disable_all toggle
// --- listener is the single exception, stored and fired from the
// --- call facts). The seams that never fire in the recorded
// --- scenarios log the "unexpected:" marker — a stray hit would
// --- surface as an extra leg (the harness failure).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::mods::marketplace::{
    build_mods_list, check_for_theme_updates, check_for_update_click, disable_mod, enable_mod,
    export_themes, import_themes, init, init_disable_all, init_import_export, mods_list, observe,
    promise, remove_mod, FileImportEvent, FileImportResolution, ModEntry, ModOption, ModPreference,
};
use crate::zen::settings::mods_update::trigger_build_update_without_rebuild;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON — the
// b162/b163 precedent; the LOCAL-copy house pattern — the cp
// dedups the names, the Inventory does not grow from duplicates)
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

/// The optional bool fact (null OR absent → false — the wire-side
/// fire-path switches).
fn f_opt_bool(call: &Value, key: &str) -> bool {
    call.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The Rust-style bool rendering for the leg strings.
fn rb(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

/// The file-import event fact (the VERBATIM trace token → the port
/// enum; an unknown token panics — the trace carries the known one).
fn f_event(call: &Value) -> FileImportEvent {
    match f_str(call, "event").as_str() {
        "FileSelected" => FileImportEvent::FileSelected,
        "TimeoutReached" => FileImportEvent::TimeoutReached,
        "Cancelled" => FileImportEvent::Cancelled,
        _ => panic!("the trace carries a known file-import event"),
    }
}

/// The mods array fact → the port ModEntry list (the call JSON
/// shape: name/version/enabled/id/description/homepage/
/// has_preferences; the nulls ride the optional fields).
fn f_mods(call: &Value) -> Vec<ModEntry> {
    call["mods"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the mods array"))
        .iter()
        .map(|m| ModEntry {
            name: f_str_raw(&m["name"]),
            version: m
                .get("version")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            enabled: m.get("enabled").and_then(|v| v.as_bool()),
            id: f_str_raw(&m["id"]),
            description: f_str_raw(&m["description"]),
            homepage: m
                .get("homepage")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            has_preferences: m["has_preferences"]
                .as_bool()
                .unwrap_or_else(|| panic!("the trace carries the has_preferences bool")),
        })
        .collect()
}

/// The prefs array fact → the port ModPreference list (the call
/// JSON shape: property/label/pref_type/placeholder/default_value/
/// default_bool/options).
fn f_prefs(call: &Value) -> Vec<ModPreference> {
    call["prefs"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the prefs array"))
        .iter()
        .map(|p| {
            let options = match p["options"].as_array() {
                Some(arr) => arr
                    .iter()
                    .map(|o| ModOption {
                        label: f_str_raw(&o["label"]),
                        value_type: f_str_raw(&o["value_type"]),
                        value_text: f_str_raw(&o["value_text"]),
                    })
                    .collect(),
                None => Vec::new(),
            };
            ModPreference {
                property: f_str_raw(&p["property"]),
                label: f_str_raw(&p["label"]),
                pref_type: f_str_raw(&p["pref_type"]),
                placeholder: p
                    .get("placeholder")
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                default_value: p
                    .get("default_value")
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                default_bool: p.get("default_bool").and_then(|v| v.as_bool()),
                options,
            }
        })
        .collect()
}

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

/// The toggle-listener slot (the init_disable_all fire path — the
/// stored listener the wire fires from the call facts).
type ToggleSlot = Rc<RefCell<Option<Box<dyn FnMut(bool)>>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

/// The export fail-step gate — the scripted failure the trace rides
/// ("None" = no failure; the named step → Err — the witness-bin
/// FailStep domain).
fn fail_step_err(fail_step: &str, step: &str) -> Result<(), ()> {
    if fail_step == step {
        Err(())
    } else {
        Ok(())
    }
}

// ================================================================
// the fourteen wires
// ================================================================

/// The Q0005 observe wiring — the single zero-argument delegation to
/// the _buildModsList target (the Q0015 host-side target): ONE leg
/// per call, unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_observe(spec: &TraceSpec) -> Verdict {
    let legs = new_legs();
    observe({
        let l = legs.clone();
        move || l.borrow_mut().push("build_mods_list".to_string())
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0009 removeMod wiring — the remove handle forwards the id
/// once, then the update once — NO rebuild-flag step (the family
/// asymmetry vs disable/enable): unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_remove_mod(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let legs = new_legs();
    remove_mod(
        &mod_id,
        {
            let l = legs.clone();
            move |id: &str| l.borrow_mut().push(format!("remove:{}", id))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("update".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0010 disableMod wiring — the disable handle, then the
/// composed member _triggerBuildUpdateWithoutRebuild (the Q0008
/// flag-true + update pair — the slice-2 remainder rides INSIDE
/// the port): unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_disable_mod(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let legs = new_legs();
    disable_mod(
        &mod_id,
        {
            let l = legs.clone();
            move |id: &str| l.borrow_mut().push(format!("disable:{}", id))
        },
        {
            let l = legs.clone();
            move |value: bool| l.borrow_mut().push(format!("flag_{}", rb(value)))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("update".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0011 enableMod wiring — the EXACT MIRROR of disableMod (the
/// same three-leg shape; the handle flips to "enable"): unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_enable_mod(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let legs = new_legs();
    enable_mod(
        &mod_id,
        {
            let l = legs.clone();
            move |id: &str| l.borrow_mut().push(format!("enable:{}", id))
        },
        {
            let l = legs.clone();
            move |value: bool| l.borrow_mut().push(format!("flag_{}", rb(value)))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("update".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0002 checkForUpdateClick wiring — the guard-true pair
/// (preventDefault once, then _checkForThemeUpdates(event) once —
/// the order); the guard-false arm records NOTHING at all (the
/// silent early-return): unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_check_for_update_click(
    spec: &TraceSpec,
) -> Verdict {
    let guard = f_bool(&spec.call, "target_is_check_updates");
    let event = f_str(&spec.call, "event");
    let legs = new_legs();
    check_for_update_click(
        guard,
        &event,
        {
            let l = legs.clone();
            move || l.borrow_mut().push("prevent_default".to_string())
        },
        {
            let l = legs.clone();
            move |e: &String| l.borrow_mut().push(format!("theme_updates:{}", e))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0006 _checkForThemeUpdates wiring — the disabled-write
/// carrying the literal true, THEN the dispatch of the port-owned
/// event name: unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_check_for_theme_updates(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_str(&spec.call, "event");
    let legs = new_legs();
    check_for_theme_updates(
        &event,
        {
            let l = legs.clone();
            move |e: &String, disabled: bool| {
                l.borrow_mut()
                    .push(format!("disable:{}:{}", e, rb(disabled)))
            }
        },
        {
            let l = legs.clone();
            move |name: &str| l.borrow_mut().push(format!("dispatch:{}", name))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0007 modsList wiring — the lazy cache: the hit returns the
/// cached token WITHOUT the fetch and WITHOUT the cache write; the
/// miss reads once, fetches the verbatim element id once, writes
/// the fetched value (or NONE) and returns it: the Option<String>
/// result (null on the absent element).
pub(in crate::host::equivalence) fn wire_zen_settings_mods_list(spec: &TraceSpec) -> Verdict {
    let cached = f_opt_str(&spec.call, "cached");
    let found = f_opt_str(&spec.call, "found");
    let legs = new_legs();
    let result = mods_list(
        {
            let l = legs.clone();
            let cached = cached.clone();
            move || match &cached {
                Some(c) => {
                    l.borrow_mut().push("read:hit".to_string());
                    Some(c.clone())
                }
                None => {
                    l.borrow_mut().push("read:miss".to_string());
                    None
                }
            }
        },
        {
            let l = legs.clone();
            move |element: Option<String>| {
                l.borrow_mut()
                    .push(format!("write:{}", element.as_deref().unwrap_or("none")))
            }
        },
        {
            let l = legs.clone();
            let found = found.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get:{}", id));
                found.clone()
            }
        },
    );
    let legs = legs.borrow().clone();
    let result_value = match &result {
        Some(v) => Value::String(v.clone()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result_value),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0003 _initImportExport wiring — BOTH lookups first (the
/// import id, then the export id), then each truthy button
/// registers the click listener — import before export: unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_init_import_export(
    spec: &TraceSpec,
) -> Verdict {
    let import_button = f_opt_str(&spec.call, "import_button");
    let export_button = f_opt_str(&spec.call, "export_button");
    let legs = new_legs();
    init_import_export(
        {
            let l = legs.clone();
            let import_button = import_button.clone();
            let export_button = export_button.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get:{}", id));
                match id {
                    "zenThemeMarketplaceImport" => import_button.clone(),
                    "zenThemeMarketplaceExport" => export_button.clone(),
                    _ => None,
                }
            }
        },
        {
            let l = legs.clone();
            move |button: String, event: &str| {
                l.borrow_mut()
                    .push(format!("listen_import:{}:{}", button, event))
            }
        },
        {
            let l = legs.clone();
            move |button: String, event: &str| {
                l.borrow_mut()
                    .push(format!("listen_export:{}:{}", button, event))
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0012 _importThemes wiring — the boxes reset (SUCCESS first,
/// then ERROR — reversed), the input + five configs, the executor
/// wiring (change / 60000 ms / cancel), the click; the FileSelected
/// event proceeds through the import body (Err → error write +
/// box shown) then removes the input; the Timeout/Cancel events
/// abort BEFORE the removal (the recorded early-return quirk). The
/// listener registrations DROP their callbacks (the wire-side
/// fire path); the warn/clear seams never fire: unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_import_themes(spec: &TraceSpec) -> Verdict {
    let error_box = f_opt_str(&spec.call, "error_box");
    let success_box = f_opt_str(&spec.call, "success_box");
    let input_token = f_str(&spec.call, "input_token");
    let event = f_event(&spec.call);
    let outcome_ok = f_str(&spec.call, "outcome") == "Ok";
    let legs = new_legs();
    let timeout_counter: Rc<RefCell<u64>> = Rc::new(RefCell::new(0));
    import_themes::<String, u64>(
        {
            let l = legs.clone();
            let error_box = error_box.clone();
            let success_box = success_box.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get:{}", id));
                match id {
                    "zenThemeMarketplaceImportFailure" => error_box.clone(),
                    "zenThemeMarketplaceImportSuccess" => success_box.clone(),
                    _ => None,
                }
            }
        },
        {
            let l = legs.clone();
            move |b: &String, hidden: bool| {
                l.borrow_mut().push(format!("hidden:{}:{}", b, rb(hidden)))
            }
        },
        {
            let l = legs.clone();
            let input_token = input_token.clone();
            move |tag: &str| {
                l.borrow_mut().push(format!("create:{}", tag));
                input_token.clone()
            }
        },
        {
            let l = legs.clone();
            move |b: &String, value: &str| l.borrow_mut().push(format!("type:{}:{}", b, value))
        },
        {
            let l = legs.clone();
            move |b: &String, value: &str| l.borrow_mut().push(format!("accept:{}:{}", b, value))
        },
        {
            let l = legs.clone();
            move |b: &String, value: &str| l.borrow_mut().push(format!("display:{}:{}", b, value))
        },
        {
            let l = legs.clone();
            move |b: &String, name: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("attr:{}:{}:{}", b, name, value))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, event: &str, _callback: Box<dyn FnMut()>| {
                l.borrow_mut().push(format!("listen:{}:{}", event, b))
            }
        },
        {
            let l = legs.clone();
            let counter = timeout_counter.clone();
            move |ms: u64, _callback: Box<dyn FnMut()>| {
                l.borrow_mut().push(format!("arm_timeout:{}", ms));
                let mut n = counter.borrow_mut();
                *n += 1;
                *n
            }
        },
        {
            let l = legs.clone();
            move |_handle: &u64| l.borrow_mut().push("unexpected:clear_timeout".to_string())
        },
        {
            let l = legs.clone();
            move |b: &String| l.borrow_mut().push(format!("click:{}", b))
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("warn:{}", msg))
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("error:{}", msg))
        },
        {
            let l = legs.clone();
            move |b: &String| l.borrow_mut().push(format!("remove:{}", b))
        },
        event,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("run_import".to_string());
                if outcome_ok {
                    Ok(())
                } else {
                    Err(())
                }
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0004 _initDisableAll wiring — the getBoolPref, the toggle
/// build, the class/pressed/l10n writes (the two ternary suffixes),
/// the toggle listener (the display ternary + the setBoolPref
/// negation + the l10n mirror), the tail guard display "none" when
/// disabled, the returned toggle token. The wire STORES the toggle
/// listener and FIRES it from the call facts (the witness-bin fire
/// path — the single wire-side fire exception of the family): the
/// toggle token result.
pub(in crate::host::equivalence) fn wire_zen_settings_init_disable_all(
    spec: &TraceSpec,
) -> Verdict {
    let are_mods_disabled = f_bool(&spec.call, "are_mods_disabled");
    let fire = f_opt_bool(&spec.call, "fire");
    let pressed = f_opt_bool(&spec.call, "pressed");
    let legs = new_legs();
    let listener_slot: ToggleSlot = Rc::new(RefCell::new(None));
    let result = init_disable_all::<String>(
        {
            let l = legs.clone();
            move |property: &str, default: bool| {
                l.borrow_mut()
                    .push(format!("get_pref:{}:{}", property, rb(default)));
                are_mods_disabled
            }
        },
        {
            let l = legs.clone();
            move |tag: &str| {
                l.borrow_mut().push(format!("create:{}", tag));
                "toggle-token".to_string()
            }
        },
        {
            let l = legs.clone();
            move |b: &String, class: &str| l.borrow_mut().push(format!("class:{}:{}", b, class))
        },
        {
            let l = legs.clone();
            move |b: &String, value: bool| {
                l.borrow_mut().push(format!("pressed:{}:{}", b, rb(value)))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, key: &str| l.borrow_mut().push(format!("l10n:{}:{}", b, key))
        },
        {
            let l = legs.clone();
            let slot = listener_slot.clone();
            move |b: &String, callback: Box<dyn FnMut(bool)>| {
                l.borrow_mut().push(format!("listen_toggle:{}", b));
                *slot.borrow_mut() = Some(callback);
            }
        },
        {
            let l = legs.clone();
            move |display: &str| l.borrow_mut().push(format!("mods_display:{}", display))
        },
        {
            let l = legs.clone();
            move |property: &str, value: bool| {
                l.borrow_mut()
                    .push(format!("set_pref:{}:{}", property, rb(value)))
            }
        },
    );
    if fire {
        if let Some(mut callback) = listener_slot.borrow_mut().take() {
            callback(pressed);
        }
    }
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0014 _exportThemes wiring — the boxes reset (reversed), the
/// try body: serialization (indent 2), the filepicker contract, the
/// init / defaultString / defaultExtension / appendFilter /
/// appendFilters chain, the awaited open result compared against
/// returnOK/returnReplace AND the file truthiness; on pass:
/// writeUTF8, then the success box shown. Any step failure routes
/// to the catch: the error message + the error box shown. The fail
/// step rides the call fact (the witness-bin FailStep domain):
/// unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_export_themes(spec: &TraceSpec) -> Verdict {
    let error_box = f_opt_str(&spec.call, "error_box");
    let success_box = f_opt_str(&spec.call, "success_box");
    let picker_token = f_str(&spec.call, "picker_token");
    let file = f_opt_str(&spec.call, "file");
    let result = f_str(&spec.call, "result");
    let fail_step = f_str(&spec.call, "fail_step");
    let mods_json = f_str(&spec.call, "mods_json");
    let legs = new_legs();
    export_themes::<String, String, String, String>(
        {
            let l = legs.clone();
            let error_box = error_box.clone();
            let success_box = success_box.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get:{}", id));
                match id {
                    "zenThemeMarketplaceExportFailure" => error_box.clone(),
                    "zenThemeMarketplaceExportSuccess" => success_box.clone(),
                    _ => None,
                }
            }
        },
        {
            let l = legs.clone();
            move |b: &String, hidden: bool| {
                l.borrow_mut().push(format!("hidden:{}:{}", b, rb(hidden)))
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            let mods_json = mods_json.clone();
            move |indent: usize| {
                l.borrow_mut().push(format!("get_mods_json:{}", indent));
                if fail_step == "GetModsJson" {
                    Err(())
                } else {
                    Ok(mods_json.clone())
                }
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            let picker_token = picker_token.clone();
            move |contract: &str| {
                l.borrow_mut().push(format!("create_picker:{}", contract));
                if fail_step == "CreatePicker" {
                    Err(())
                } else {
                    Ok(picker_token.clone())
                }
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String, title: &str| {
                l.borrow_mut().push(format!("init_picker:{}:{}", p, title));
                fail_step_err(&fail_step, "InitPicker")
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String, value: &str| {
                l.borrow_mut()
                    .push(format!("default_string:{}:{}", p, value));
                fail_step_err(&fail_step, "DefaultString")
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String, value: &str| {
                l.borrow_mut()
                    .push(format!("default_extension:{}:{}", p, value));
                fail_step_err(&fail_step, "DefaultExtension")
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String, filter: &str, extension: &str| {
                l.borrow_mut()
                    .push(format!("append_filter:{}:{}:{}", p, filter, extension));
                fail_step_err(&fail_step, "AppendFilter")
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String| {
                l.borrow_mut().push(format!("append_filters:{}", p));
                fail_step_err(&fail_step, "AppendFilters")
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            let result = result.clone();
            move |p: &String| {
                l.borrow_mut().push(format!("open_picker:{}", p));
                if fail_step == "OpenPicker" {
                    Err(())
                } else {
                    Ok(result.clone())
                }
            }
        },
        {
            let l = legs.clone();
            let file = file.clone();
            move |p: &String| {
                l.borrow_mut().push(format!("picker_file:{}", p));
                file.clone()
            }
        },
        {
            let l = legs.clone();
            let fail_step = fail_step.clone();
            move |p: &String, path: &String, json: &str| {
                l.borrow_mut()
                    .push(format!("write_utf8:{}:{}:{}", p, path, json));
                fail_step_err(&fail_step, "WriteUtf8")
            }
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("error:{}", msg))
        },
        "ok".to_string(),
        "replace".to_string(),
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0001 init wiring — both lookups first (the check-button,
/// the header), the combined falsy guard, the latch guard, the
/// conditional gZenMods bootstrap, the toggle build+append,
/// initImportExport, the latch, the prefs observer + unload-once,
/// the awaited build (Err stops the sequence), the click
/// registration, the finished listener, the unload cleanup. The
/// registered callbacks DROP (the wire-side fire path); the
/// listener-body seams log the "unexpected:" marker: unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_init(spec: &TraceSpec) -> Verdict {
    let check = f_opt_str(&spec.call, "check");
    let header = f_opt_str(&spec.call, "header");
    let latch = f_bool(&spec.call, "latch");
    let gzen_missing = f_bool(&spec.call, "gzen_missing");
    let build_err = f_bool(&spec.call, "build_err");
    let legs = new_legs();
    init::<String, String>(
        {
            let l = legs.clone();
            let check = check.clone();
            let header = header.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("get:{}", id));
                match id {
                    "zenThemeMarketplaceCheckForUpdates" => check.clone(),
                    "zenMarketplaceHeader" => header.clone(),
                    _ => None,
                }
            }
        },
        latch,
        gzen_missing,
        {
            let l = legs.clone();
            move || l.borrow_mut().push("bootstrap".to_string())
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("build_toggle".to_string());
                "toggle-token".to_string()
            }
        },
        {
            let l = legs.clone();
            move |header: &String, toggle: &String| {
                l.borrow_mut().push(format!("append:{}:{}", header, toggle))
            }
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("init_import_export".to_string())
        },
        {
            let l = legs.clone();
            move |value: bool| l.borrow_mut().push(format!("latch:{}", rb(value)))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("add_observer".to_string())
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("unexpected:remove_prefs_observer".to_string())
            }
        },
        {
            let l = legs.clone();
            move |event: &str, once: bool, _callback: Box<dyn FnMut()>| {
                l.borrow_mut()
                    .push(format!("unload:{}:{}", event, rb(once)))
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("build_mods_list".to_string());
                if build_err {
                    Err(())
                } else {
                    Ok(())
                }
            }
        },
        {
            let l = legs.clone();
            move |_: &String| {
                l.borrow_mut()
                    .push("unexpected:target_is_check_updates".to_string());
                false
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("unexpected:prevent_default".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: bool| {
                l.borrow_mut()
                    .push("unexpected:set_event_target_disabled".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: &str| l.borrow_mut().push("unexpected:dispatch_event".to_string())
        },
        {
            let l = legs.clone();
            move |b: &String, event: &str, _callback: Box<dyn FnMut(&String)>| {
                l.borrow_mut()
                    .push(format!("click_register:{}:{}", b, event))
            }
        },
        {
            let l = legs.clone();
            move |event: &str, _callback: Box<dyn FnMut(bool)>| {
                l.borrow_mut().push(format!("doc_listen:{}", event))
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: bool| {
                l.borrow_mut()
                    .push("unexpected:set_check_updates_disabled".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: bool| l.borrow_mut().push("unexpected:set_box_hidden".to_string())
        },
        {
            let l = legs.clone();
            move |_: &str| {
                l.borrow_mut()
                    .push("unexpected:remove_document_listener".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str| {
                l.borrow_mut()
                    .push("unexpected:remove_click_listener".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: &str| {
                l.borrow_mut()
                    .push("unexpected:set_mods_list_html".to_string())
            }
        },
        {
            let l = legs.clone();
            move |_: bool| {
                l.borrow_mut()
                    .push("unexpected:set_do_not_rebuild_mods_list".to_string())
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q0013 Promise wiring — the three observed events → the
/// outcome object: change resolves the file (the pending timeout
/// cleared); the 60000 ms timeout resolves null (the abort warn,
/// nothing to clear); the cancel clears the timeout but NEVER
/// resolves (the recorded pending quirk). The port types are not
/// Serialize — the wire encodes the outcome into the wire Value:
/// no legs.
pub(in crate::host::equivalence) fn wire_zen_settings_promise(spec: &TraceSpec) -> Verdict {
    let event = f_event(&spec.call);
    let outcome = promise(event);
    let resolution = match outcome.resolution {
        FileImportResolution::ResolveFile => "ResolveFile",
        FileImportResolution::ResolveNullAbort => "ResolveNullAbort",
        FileImportResolution::PendingForever => "PendingForever",
    };
    let result = serde_json::json!({
        "resolution": resolution,
        "timeout_cleared": outcome.timeout_cleared,
    });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The marker leg — the seam that never fires in the recorded
/// scenarios (the listener-body / interactive-branch seams); a
/// stray hit would surface as an extra leg (the harness failure).
fn mark(legs: &Legs, name: &str) {
    legs.borrow_mut().push(format!("unexpected:{}", name));
}

/// The Q0015 _buildModsList wiring — the guard trio (the absent
/// modsList element / the _doNotRebuildModsList flag / the getMods
/// Err), the name sort, the per-mod skeleton (the fragment markup,
/// the dialog + toggle build, the seven appends, the close/toggle
/// listeners, the title/description/uninstall queries), the
/// preference sections (dropdown / checkbox / string / the warn
/// skips) and the tail replaceChildren + remove. The element
/// counter rides the PORT's call order across the three creators
/// (create / xul / fragment — the shared e-token sequence); the
/// listener registrations DROP their callbacks; the listener-body
/// seams log the "unexpected:" marker: unit result.
pub(in crate::host::equivalence) fn wire_zen_settings_build_mods_list(spec: &TraceSpec) -> Verdict {
    let mods_list_token = f_opt_str(&spec.call, "mods_list_token");
    let do_not_rebuild = f_bool(&spec.call, "do_not_rebuild");
    let mods_err = f_bool(&spec.call, "mods_err");
    let prefs_err = f_bool(&spec.call, "prefs_err");
    let bool_pref = f_bool(&spec.call, "bool_pref");
    let mods = f_mods(&spec.call);
    let prefs = f_prefs(&spec.call);
    let legs = new_legs();
    let counter: Rc<RefCell<u64>> = Rc::new(RefCell::new(0));
    build_mods_list::<String, String>(
        {
            let l = legs.clone();
            let mods_list_token = mods_list_token.clone();
            move || {
                l.borrow_mut().push("get_mods_list".to_string());
                mods_list_token.clone()
            }
        },
        do_not_rebuild,
        {
            let l = legs.clone();
            move |value: bool| l.borrow_mut().push(format!("dnrb:{}", rb(value)))
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                if mods_err {
                    Err(())
                } else {
                    Ok(mods)
                }
            }
        },
        |a: &str, b: &str| a.cmp(b),
        |name: &str| name.replace(' ', "-"),
        {
            let l = legs.clone();
            move |entry: &ModEntry| {
                l.borrow_mut().push(format!("get_prefs:{}", entry.id));
                if prefs_err {
                    Err(())
                } else {
                    Ok(prefs.clone())
                }
            }
        },
        {
            let l = legs.clone();
            let counter = counter.clone();
            move |tag: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("create:{}:{}", tag, token));
                token
            }
        },
        {
            let l = legs.clone();
            let counter = counter.clone();
            move |tag: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("xul:{}:{}", tag, token));
                token
            }
        },
        {
            let l = legs.clone();
            let counter = counter.clone();
            move |markup: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut()
                    .push(format!("fragment:{}:{}", token, markup));
                token
            }
        },
        {
            let l = legs.clone();
            move |b: &String, sel: &str| {
                l.borrow_mut().push(format!("query:{}:{}", b, sel));
                format!("q:{}", sel)
            }
        },
        {
            let l = legs.clone();
            move |b: &String, sel: &str| {
                let _ = sel;
                mark(&l, "closest");
                b.clone()
            }
        },
        {
            let l = legs.clone();
            move |parent: &String, child: &String| {
                l.borrow_mut().push(format!("append:{}:{}", parent, child))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, class: &str| l.borrow_mut().push(format!("class:{}:{}", b, class))
        },
        {
            let l = legs.clone();
            move |b: &String, text: &str| l.borrow_mut().push(format!("text:{}:{}", b, text))
        },
        {
            let l = legs.clone();
            move |b: &String, id: &str| l.borrow_mut().push(format!("id:{}:{}", b, id))
        },
        {
            let l = legs.clone();
            move |b: &String, value: bool| {
                l.borrow_mut().push(format!("pressed:{}:{}", b, rb(value)))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, value: &str| l.borrow_mut().push(format!("value:{}:{}", b, value))
        },
        {
            let l = legs.clone();
            move |_: &String| {
                mark(&l, "get_element_value");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: &String| {
                mark(&l, "get_menulist_selected_value");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |b: &String, class: &str| l.borrow_mut().push(format!("add_class:{}:{}", b, class))
        },
        {
            let l = legs.clone();
            move |b: &String, name: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("attr_set:{}:{}:{}", b, name, value))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, name: &str| l.borrow_mut().push(format!("attr_remove:{}:{}", b, name))
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str| {
                mark(&l, "has_element_attribute");
                false
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str| {
                mark(&l, "get_attribute");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: &str| {
                mark(&l, "get_element_by_id");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |b: &String, key: &str| l.borrow_mut().push(format!("l10n:{}:{}", b, key))
        },
        {
            let l = legs.clone();
            move |b: &String, key: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("l10n_named:{}:{}:{}", b, key, value))
            }
        },
        {
            let l = legs.clone();
            move |_: &str| {
                mark(&l, "format_l10n_value");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: &str| {
                mark(&l, "confirm_message");
                false
            }
        },
        {
            let l = legs.clone();
            move |_: &String| mark(&l, "dialog_close")
        },
        {
            let l = legs.clone();
            move |_: &String| mark(&l, "show_modal")
        },
        {
            let l = legs.clone();
            move |_: &str, _: &str| mark(&l, "open_window")
        },
        {
            let l = legs.clone();
            move |b: &String, event: &str, _callback: Box<dyn FnMut()>| {
                l.borrow_mut().push(format!("listen:{}:{}", b, event))
            }
        },
        {
            let l = legs.clone();
            move |b: &String, event: &str, _callback: Box<dyn FnMut(&String)>| {
                l.borrow_mut().push(format!("listen_event:{}:{}", b, event))
            }
        },
        {
            let l = legs.clone();
            move |handler: Box<dyn FnMut(&String)>, ms: u64| {
                l.borrow_mut().push(format!("debounce:{}", ms));
                handler
            }
        },
        {
            let l = legs.clone();
            move |_: &String| {
                mark(&l, "event_target_element");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: u64, _callback: Box<dyn FnMut()>| mark(&l, "arm_timeout")
        },
        {
            let l = legs.clone();
            move |property: &str, default: &str| {
                l.borrow_mut()
                    .push(format!("get_str_pref:{}:{}", property, default));
                format!("saved:{}", property)
            }
        },
        {
            let l = legs.clone();
            move |_: &str, _: &str| mark(&l, "set_string_pref")
        },
        {
            let l = legs.clone();
            move |property: &str, default: bool| {
                l.borrow_mut().push(format!(
                    "get_bool_pref:{}:{}:{}",
                    property,
                    rb(default),
                    rb(bool_pref)
                ));
                bool_pref
            }
        },
        {
            let l = legs.clone();
            move |_: &str, _: bool| mark(&l, "set_bool_pref")
        },
        {
            let l = legs.clone();
            move |_: &str| {
                mark(&l, "create_browser_element");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: &str| {
                mark(&l, "get_browser_element_by_id");
                None
            }
        },
        {
            let l = legs.clone();
            move |_: &String| mark(&l, "append_browser_body_child")
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str| mark(&l, "set_element_display")
        },
        {
            let l = legs.clone();
            move || {
                mark(&l, "query_root_element");
                String::new()
            }
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str| mark(&l, "remove_style_property")
        },
        {
            let l = legs.clone();
            move |_: &String, _: &str, _: &str| mark(&l, "set_style_property")
        },
        {
            let l = legs.clone();
            move |_: &str| mark(&l, "zen_mods_remove")
        },
        {
            let l = legs.clone();
            move |_: &str| mark(&l, "zen_mods_disable")
        },
        {
            let l = legs.clone();
            move |_: &str| mark(&l, "zen_mods_enable")
        },
        {
            let l = legs.clone();
            move || mark(&l, "trigger_mods_update")
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("warn:{}", msg))
        },
        {
            let l = legs.clone();
            move |list: &String, new_list: &String| {
                l.borrow_mut()
                    .push(format!("replace_children:{}:{}", list, new_list))
            }
        },
        {
            let l = legs.clone();
            move |b: &String| l.borrow_mut().push(format!("remove:{}", b))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the slice-2 remainder (INTEGRATION-167) — the STANDALONE Q0008
// port: the family-DONE-tier closer. The slice-1 disable/enable
// cells already ride the SAME pair INSIDE the composed ports
// (marketplace.rs :37/:49) — this wire records it on its own.
// ================================================================

/// The Q0008 _triggerBuildUpdateWithoutRebuild wiring — the
/// flag-true + update pair as a STANDALONE port; the witness
/// contract (settings/tests.rs): the flag set BEFORE the trigger
/// (:163 then :164), the literal exactly true, each dispatch
/// exactly once. Unit result. The leg tokens are the FAMILY
/// convention (b166: "flag_true" + "update") — the witness log
/// words are the port-side contract names, NOT the wire tokens.
pub(in crate::host::equivalence) fn wire_zen_settings_trigger_build_update_without_rebuild(
    spec: &TraceSpec,
) -> Verdict {
    let legs = new_legs();
    trigger_build_update_without_rebuild(
        {
            let l = legs.clone();
            move |value: bool| l.borrow_mut().push(format!("flag_{}", rb(value)))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("update".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
