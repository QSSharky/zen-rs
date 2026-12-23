// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B165: the ZenMods slice-1 wiring family ---
// --- (INTEGRATION-165 slice 1 — THIRTEEN pub free-function ports:
// --- styleSheetPath Q2002 + updatePref Q2020 + handleDisableMods
// --- Q2003 + getStylesheetPathForMod Q2004 + modsRootPath Q2021 +
// --- modsDataFile Q2022 + compareVersions Q2014 + composeModApiUrl
// --- Q2015 + sanitizeModName Q2019 + enableMod Q2033 + disableMod
// --- Q2034 + updateMods Q2035 + isModInstalled Q2040). NEW family
// --- file (the mods module had NO wiring before). getModFolder
// --- Q2023 is the PRIVATE scaffold method (lib.rs:83 — dead in the
// --- Rust code, consumed host-side as the getStylesheetPathForMod
// --- mod_folder argument); the wiring layer calls the REAL PUB ports
// --- only, so getModFolder is RECORDED, not separately wired (the
// --- scaffold-mock precedent ZenWelcome/ZenSpaceRoutingManager).
// --- NO witness bins (the b156/b157/b160/b161/b162/b163/b164
// --- pattern): the oracle is the python REPLICA (the generator) +
// --- the PROBE CONTRACTS (the b388 P1-P15 compareVersions, the
// --- b349 SN1-SN11 sanitizeModName + CA1-CA7 composeModApiUrl, the
// --- b242 P1-P4 lifecycle quartet, the B052-B054 path-join
// --- contracts) — transcribed from the port doc-comments; the
// --- generator pins the replica against the contract table (43
// --- checks) and the emitted cells cross-check it (51). The wires
// --- call the REAL ports with the seam closures recording the leg
// --- sequences in the PORT's call order (the B223+ pattern).
// --- The enable_mod/disable_mod twins are NOT re-exported at the
// --- mods level (the marketplace twin collision — lifecycle.rs
// --- module note B242); the wires import the FULL lifecycle path.
// --- The PathUtils.join seams record the pair/triple VERBATIM (the
// --- zen_kbs legacy_file_path precedent); the lifecycle legs record
// --- the OPAQUE u64 mods-handle operations in the port order.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::mods::lifecycle::{disable_mod, enable_mod};
use crate::zen::mods::{
    compare_versions, compose_mod_api_url, get_stylesheet_path_for_mod, handle_disable_mods,
    is_mod_installed, mods_data_file, mods_root_path, sanitize_mod_name, style_sheet_path,
    update_mods, update_pref,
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

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

/// The optional u64 fact (null OR absent → None — the lifecycle
/// mods-handle domain: None mirrors the JS undefined/null legs).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the u64 entry {key}")),
        ),
    }
}

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

// ================================================================
// the thirteen wires
// ================================================================

/// The Q2002 styleSheetPath wiring — the 3-component PathUtils.join
/// seam: the leg records the triple VERBATIM (the chrome /
/// zen-themes.css literals ride the port); the result rides the
/// seam answer (the host join domain).
pub(in crate::host::equivalence) fn wire_zen_mods_style_sheet_path(spec: &TraceSpec) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = style_sheet_path(&profile_dir, {
        let l = legs.clone();
        let join_result = join_result.clone();
        move |a: &str, b: &str, c: &str| {
            l.borrow_mut().push(format!("join:{}|{}|{}", a, b, c));
            join_result.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2020 updatePref wiring — the PURE constant identity (no
/// receiver, no seam): the pref key rides VERBATIM (31 chars).
pub(in crate::host::equivalence) fn wire_zen_mods_update_pref(spec: &TraceSpec) -> Verdict {
    let result = update_pref();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result.to_string())),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2003 handleDisableMods wiring — the single zero-argument
/// delegation to the #rebuildModsStylesheet target (the Q2007
/// host-side target): ONE leg per call, unit result.
pub(in crate::host::equivalence) fn wire_zen_mods_handle_disable_mods(spec: &TraceSpec) -> Verdict {
    let legs = new_legs();
    handle_disable_mods({
        let l = legs.clone();
        move || l.borrow_mut().push("rebuildModsStylesheet".to_string())
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2004 getStylesheetPathForMod wiring — the 2-component
/// PathUtils.join seam: the getModFolder output rides the
/// mod_folder argument (the Q2023 private scaffold is host-side —
/// RECORDED, not wired); the chrome.css literal rides the port.
pub(in crate::host::equivalence) fn wire_zen_mods_get_stylesheet_path_for_mod(
    spec: &TraceSpec,
) -> Verdict {
    let mod_folder = f_str(&spec.call, "mod_folder");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = get_stylesheet_path_for_mod(&mod_folder, {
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

/// The Q2021 modsRootPath wiring — the 3-component PathUtils.join
/// seam (the chrome / zen-themes literals — NO .css, the sibling
/// styleSheetPath differs): the leg records the triple VERBATIM.
pub(in crate::host::equivalence) fn wire_zen_mods_mods_root_path(spec: &TraceSpec) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = mods_root_path(&profile_dir, {
        let l = legs.clone();
        let join_result = join_result.clone();
        move |a: &str, b: &str, c: &str| {
            l.borrow_mut().push(format!("join:{}|{}|{}", a, b, c));
            join_result.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2022 modsDataFile wiring — the 2-component PathUtils.join
/// seam (the zen-themes.json literal rides VERBATIM): the leg
/// records the pair VERBATIM.
pub(in crate::host::equivalence) fn wire_zen_mods_mods_data_file(spec: &TraceSpec) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = mods_data_file(&profile_dir, {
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

/// The Q2014 compareVersions wiring — the PURE version predicate:
/// "v1 STRICTLY LESS v2" (the name/semantics divergence RECORDED —
/// FINDINGS); the string leg is the ONLY modelled leg (the
/// object/number branches are RECORDED divergences, unreachable
/// from the caller :546); no seams.
pub(in crate::host::equivalence) fn wire_zen_mods_compare_versions(spec: &TraceSpec) -> Verdict {
    let version1 = f_str(&spec.call, "version1");
    let version2 = f_str(&spec.call, "version2");
    let result = compare_versions(&version1, &version2);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2015 composeModApiUrl wiring — the PURE URL template: the
/// mod_id rides RAW (NO encodeURIComponent — the raw-ride quirk);
/// no seams.
pub(in crate::host::equivalence) fn wire_zen_mods_compose_mod_api_url(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let result = compose_mod_api_url(&mod_id);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2019 sanitizeModName wiring — the PURE two-hop replaceAll
/// chain (the patterns ride VERBATIM): the Option<&str> shape
/// models the optional-chaining quirk (None → "theme-undefined");
/// no seams.
pub(in crate::host::equivalence) fn wire_zen_mods_sanitize_mod_name(spec: &TraceSpec) -> Verdict {
    let a_name = f_opt_str(&spec.call, "a_name");
    let result = sanitize_mod_name(a_name.as_deref());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2033 enableMod wiring — the FOUR-leg lifecycle (getMods →
/// template log → mutation → writeJSON): the legs record the
/// OPAQUE u64 mods-handle operations in the PORT's call order; the
/// console.warn template rides the port VERBATIM; unit result.
pub(in crate::host::equivalence) fn wire_zen_mods_enable_mod(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let mod_name = f_str(&spec.call, "mod_name");
    let data_file = f_str(&spec.call, "data_file");
    let handle = f_u64(&spec.call, "handle");
    let legs = new_legs();
    enable_mod(
        &mod_id,
        &mod_name,
        &data_file,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                handle
            }
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("log:{}", msg))
        },
        {
            let l = legs.clone();
            move |h: u64, id: &str, enabled: bool| {
                l.borrow_mut().push(format!("set:{}:{}:{}", h, id, enabled))
            }
        },
        {
            let l = legs.clone();
            move |file: &str, h: u64| l.borrow_mut().push(format!("write:{}:{}", file, h))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2034 disableMod wiring — the EXACT MIRROR of enable_mod
/// (the same four-leg order; the template flips to "Disabling",
/// the mutation to false): the legs record the same operations.
pub(in crate::host::equivalence) fn wire_zen_mods_disable_mod(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let mod_name = f_str(&spec.call, "mod_name");
    let data_file = f_str(&spec.call, "data_file");
    let handle = f_u64(&spec.call, "handle");
    let legs = new_legs();
    disable_mod(
        &mod_id,
        &mod_name,
        &data_file,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                handle
            }
        },
        {
            let l = legs.clone();
            move |msg: &str| l.borrow_mut().push(format!("log:{}", msg))
        },
        {
            let l = legs.clone();
            move |h: u64, id: &str, enabled: bool| {
                l.borrow_mut().push(format!("set:{}:{}:{}", h, id, enabled))
            }
        },
        {
            let l = legs.clone();
            move |file: &str, h: u64| l.borrow_mut().push(format!("write:{}:{}", file, h))
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2035 updateMods wiring — the falsy-parameter guard + the
/// write + the checkForModChanges (Q2038 DEFERRED seam): the legs
/// record 3 (the None arm — get_mods fires) / 2 (the Some arm —
/// the provided map skips the fallback); unit result.
pub(in crate::host::equivalence) fn wire_zen_mods_update_mods(spec: &TraceSpec) -> Verdict {
    let mods = f_opt_u64(&spec.call, "mods");
    let data_file = f_str(&spec.call, "data_file");
    let fallback = f_u64(&spec.call, "fallback");
    let legs = new_legs();
    update_mods(
        mods,
        &data_file,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                fallback
            }
        },
        {
            let l = legs.clone();
            move |file: &str, h: u64| l.borrow_mut().push(format!("write:{}:{}", file, h))
        },
        {
            let l = legs.clone();
            move || l.borrow_mut().push("check".to_string())
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2040 isModInstalled wiring — the ?. optional-chain
/// short-circuit + the Boolean truthiness mirror: the null mods
/// answer short-circuits WITHOUT the lookup leg (ONE leg); present
/// mods run the entry read (TWO legs); bool result.
pub(in crate::host::equivalence) fn wire_zen_mods_is_mod_installed(spec: &TraceSpec) -> Verdict {
    let mod_id = f_str(&spec.call, "mod_id");
    let mods = f_opt_u64(&spec.call, "mods");
    let entry = f_opt_u64(&spec.call, "entry");
    let legs = new_legs();
    let result = is_mod_installed(
        &mod_id,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                mods
            }
        },
        {
            let l = legs.clone();
            move |h: u64, id: &str| {
                l.borrow_mut().push(format!("read:{}:{}", h, id));
                entry
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
