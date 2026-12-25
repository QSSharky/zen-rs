// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `checkForModsUpdates()` —
// `src/zen/mods/ZenMods.mjs:533` (Q2029 — size 46) + the Q2030
// `map` lambda (:537 — size 35) + the Q2031 `filter` lambda
// (:575 — size 3). Citations: ZenMods.mjs:533 / :537 / :575 — the
// queue rows Q2029 / Q2030 / Q2031 (own lines, exact, no ranges).
// R4 CITATION: this bin IMPORTS the names `map` / `filter` from
// zen::mods::lifecycle (the B202 citation discipline). Pins from
// probe b203_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs). Complexity 46/35 >
// 20 — PER-BRANCH unit tests on every branch (the GOAL §3 rule).
use rewritten_rust::zen::mods::lifecycle::{filter, map};
use rewritten_rust::zen::mods::{
    check_for_mods_updates, compare_versions, MapOutcome, ModUpdateInput, RequestOutcome,
};
use std::cell::RefCell;

const MODS_HANDLE: u64 = 42;

/// One per-mod scenario: the input ride + the seam answers.
#[derive(Clone)]
struct CheckCase {
    input: ModUpdateInput,
    request: RequestOutcome,
    version: Result<String, String>,
    remove: Result<(), String>,
}

fn check_case(
    id: &str,
    name: &str,
    current_version: Option<&str>,
    current_enabled: bool,
    request: RequestOutcome,
    version: Result<String, String>,
    remove: Result<(), String>,
) -> CheckCase {
    CheckCase {
        input: ModUpdateInput {
            mod_id: id.to_string(),
            mod_name: name.to_string(),
            version: current_version.map(String::from),
            enabled: current_enabled,
        },
        request,
        version,
        remove,
    }
}

/// The map port run — the Q2030 lambda with the seam answers.
fn run_map(order: &RefCell<Vec<String>>, case: &CheckCase) -> MapOutcome {
    map(
        MODS_HANDLE,
        case.input.clone(),
        |id| {
            order.borrow_mut().push(format!("request:{id}"));
            case.request
        },
        |h| {
            order.borrow_mut().push(format!("version:{h}"));
            case.version.clone()
        },
        |h, enabled| {
            order
                .borrow_mut()
                .push(format!("set_enabled:{h}:{enabled}"));
        },
        |id, trigger| {
            order.borrow_mut().push(format!("remove:{id}:{trigger}"));
            case.remove.clone()
        },
        |m, id, h| {
            order.borrow_mut().push(format!("set_mod:{m}:{id}:{h}"));
        },
        |w| {
            order.borrow_mut().push(format!("warn:{w}"));
        },
        |e, d| {
            order.borrow_mut().push(format!("error:{e}|{d}"));
        },
    )
}

/// Independent test reference for the original body
/// (ZenMods.mjs:537-571): the requestMod seam; the !guard (the
/// Falsy/Null answers return null WITHOUT the compare leg); the
/// response-version read (Err = the stringified TypeError —
/// undefined.toString() / the null-index — VERBATIM error log ->
/// null); the compare — the Q2014 pure port (true ONLY for
/// new<cur — NEVER equality); the ?? "0.0.0" substitution; the
/// loose != leg (the RAW current — the string-vs-undefined is
/// ALWAYS unequal); the order: warn -> mutation -> remove(id,
/// false) -> set -> Updated; the catch: the remove reject -> the
/// error log -> Null (the mutation already ran, the set leg is
/// SKIPPED).
fn reference_map(order: &RefCell<Vec<String>>, case: &CheckCase) -> MapOutcome {
    order
        .borrow_mut()
        .push(format!("request:{}", case.input.mod_id));
    let handle = match case.request {
        RequestOutcome::Value(handle) => handle,
        RequestOutcome::Falsy(_) | RequestOutcome::Null => return MapOutcome::Null,
    };
    order.borrow_mut().push(format!("version:{handle}"));
    let new_version = match case.version.clone() {
        Ok(version) => version,
        Err(detail) => {
            order.borrow_mut().push(format!(
                "error:[ZenMods]: Error checking for mod updates|{detail}"
            ));
            return MapOutcome::Null;
        }
    };
    let current = case.input.version.as_deref().unwrap_or("0.0.0");
    // JS: !this.#compareVersions(new.version, cur ?? "0.0.0")
    if !compare_versions(&new_version, current) {
        let unequal = match case.input.version.as_deref() {
            Some(current) => new_version != current,
            None => true,
        };
        if unequal {
            let display = case.input.version.as_deref().unwrap_or("undefined");
            order.borrow_mut().push(format!(
                "warn:[ZenMods]: Mod update found for mod {} ({}) current: {}, new: {}",
                case.input.mod_name, case.input.mod_id, display, new_version
            ));
            order
                .borrow_mut()
                .push(format!("set_enabled:{handle}:{}", case.input.enabled));
            order
                .borrow_mut()
                .push(format!("remove:{}:false", case.input.mod_id));
            if let Err(detail) = case.remove.clone() {
                order.borrow_mut().push(format!(
                    "error:[ZenMods]: Error checking for mod updates|{detail}"
                ));
                return MapOutcome::Null;
            }
            order.borrow_mut().push(format!(
                "set_mod:{MODS_HANDLE}:{}:{}",
                case.input.mod_id, handle
            ));
            return MapOutcome::Updated(handle);
        }
    }
    MapOutcome::Null
}

/// The check_for_mods_updates port run — the parent with the map
/// seam (the host closure wires lifecycle::map per case) + the
/// filter seam (the host closure wires lifecycle::filter).
fn run_check(order: &RefCell<Vec<String>>, cases: Vec<CheckCase>) -> Vec<MapOutcome> {
    let cell = RefCell::new(cases);
    check_for_mods_updates(
        || {
            order.borrow_mut().push(format!("get_mods:{MODS_HANDLE}"));
            MODS_HANDLE
        },
        |m| {
            let inputs: Vec<ModUpdateInput> =
                cell.borrow().iter().map(|c| c.input.clone()).collect();
            order
                .borrow_mut()
                .push(format!("values:{m}:{}", inputs.len()));
            inputs
        },
        |input| {
            let cases = cell.borrow();
            let case = cases
                .iter()
                .find(|c| c.input.mod_id == input.mod_id)
                .expect("case for the input id is missing");
            run_map(order, case)
        },
        |m| {
            order.borrow_mut().push(format!("update_mods:{m}"));
        },
        |outcome| {
            // the filter seam — the host closure wires the Q2031
            // filter callback.
            let keep = filter(outcome);
            order.borrow_mut().push(format!("keep:{keep}"));
            keep
        },
    )
}

/// Independent test reference for the original body
/// (ZenMods.mjs:533-578): getMods -> the Object.values walk (the
/// order rides) -> Promise.all over the map callbacks (the lambda
/// NEVER rejects — the internal catch owns every failure) ->
/// updateMods ALWAYS (the mutated map) -> the strict !== null
/// filter keeps the Updated answers IN ORDER.
fn reference_check(order: &RefCell<Vec<String>>, cases: Vec<CheckCase>) -> Vec<MapOutcome> {
    order.borrow_mut().push(format!("get_mods:{MODS_HANDLE}"));
    order
        .borrow_mut()
        .push(format!("values:{MODS_HANDLE}:{}", cases.len()));
    let mut updates = Vec::new();
    for case in &cases {
        updates.push(reference_map(order, case));
    }
    order
        .borrow_mut()
        .push(format!("update_mods:{MODS_HANDLE}"));
    let mut kept = Vec::new();
    for outcome in updates {
        // JS: return update !== null; — the strict-null verdict.
        let keep = !matches!(outcome, MapOutcome::Null);
        order.borrow_mut().push(format!("keep:{keep}"));
        if keep {
            kept.push(outcome);
        }
    }
    kept
}

fn assert_check_matrix(cases: Vec<CheckCase>) {
    let port_order = RefCell::new(Vec::new());
    let port = run_check(&port_order, cases.clone());
    let ref_order = RefCell::new(Vec::new());
    let reference = reference_check(&ref_order, cases);
    assert_eq!(port, reference, "answer mismatch");
    assert_eq!(*port_order.borrow(), *ref_order.borrow(), "leg mismatch");
}

#[test]
fn unit_reference_matrix() {
    // The port legs + answers equal the independent reference
    // (the case matrix: update / no-update / equal / errors).
    assert_check_matrix(vec![check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("2.0.0".to_string()),
        Ok(()),
    )]);
    assert_check_matrix(vec![check_case(
        "theme-x",
        "X",
        Some("2.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("1.0.0".to_string()),
        Ok(()),
    )]);
    assert_check_matrix(vec![check_case(
        "theme-x",
        "X",
        None,
        true,
        RequestOutcome::Value(7),
        Ok("1.0.0".to_string()),
        Ok(()),
    )]);
    assert_check_matrix(vec![check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Err("Cannot read properties of undefined (reading 'toString')".to_string()),
        Ok(()),
    )]);
}

#[test]
fn branch_update_leg_order() {
    // JS :539-562 — the update path: the request -> the version
    // read -> the VERBATIM warn template -> the mutation (w-seam,
    // B240) -> remove(id, false) -> set_mod -> Updated(handle).
    let order = RefCell::new(Vec::new());
    let case = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("2.0.0".to_string()),
        Ok(()),
    );
    let answer = run_map(&order, &case);
    assert_eq!(answer, MapOutcome::Updated(7));
    assert_eq!(
        *order.borrow(),
        vec![
            "request:theme-x".to_string(),
            "version:7".to_string(),
            "warn:[ZenMods]: Mod update found for mod X (theme-x) current: 1.0.0, new: 2.0.0"
                .to_string(),
            "set_enabled:7:false".to_string(),
            "remove:theme-x:false".to_string(),
            "set_mod:42:theme-x:7".to_string(),
        ]
    );
}

#[test]
fn branch_falsy_guard_no_compare_leg() {
    // JS :541-543 — the !guard: the Null AND the Falsy answers
    // return null WITHOUT the version/compare legs.
    let order = RefCell::new(Vec::new());
    let case_null = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Null,
        Ok("2.0.0".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order, &case_null), MapOutcome::Null);
    assert_eq!(*order.borrow(), vec!["request:theme-x".to_string()]);

    let order_falsy = RefCell::new(Vec::new());
    let case_falsy = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Falsy(0),
        Ok("2.0.0".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order_falsy, &case_falsy), MapOutcome::Null);
    assert_eq!(*order_falsy.borrow(), vec!["request:theme-x".to_string()]);
}

#[test]
fn branch_no_update_two_legs() {
    // JS :545-565 — the comparison leg dies TWO ways: (a) new <
    // cur (the compare TRUE — !true kills the condition); (b) the
    // EQUAL versions (the compare NEVER answers equality — the
    // loose != leg dies). BOTH return null WITHOUT the warn.
    let order = RefCell::new(Vec::new());
    let case_newer = check_case(
        "theme-x",
        "X",
        Some("2.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("1.0.0".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order, &case_newer), MapOutcome::Null);

    let order_equal = RefCell::new(Vec::new());
    let case_equal = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("1.0.0".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order_equal, &case_equal), MapOutcome::Null);
    let legs = order_equal.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("warn:")));
    assert!(!legs.iter().any(|l| l.starts_with("remove:")));
}

#[test]
fn branch_current_version_none_substitution() {
    // JS :548 — the ?? "0.0.0" leg (the None substitutes); the
    // loose != leg: "1.0.0" != undefined is ALWAYS true — the
    // update fires; the warn template interpolates the undefined
    // current version as «undefined».
    let order = RefCell::new(Vec::new());
    let case = check_case(
        "theme-x",
        "X",
        None,
        true,
        RequestOutcome::Value(7),
        Ok("1.0.0".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order, &case), MapOutcome::Updated(7));
    assert!(order.borrow().iter().any(|l| l
        == "warn:[ZenMods]: Mod update found for mod X (theme-x) current: undefined, new: 1.0.0"));
}

#[test]
fn branch_response_version_error() {
    // JS :546-549 + :566-569 — the missing version field THROWS
    // inside compareVersions (undefined.toString()) — the catch
    // owns it: the VERBATIM error log + null; NO warn/remove legs.
    let order = RefCell::new(Vec::new());
    let case = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Err("Cannot read properties of undefined (reading 'toString')".to_string()),
        Ok(()),
    );
    assert_eq!(run_map(&order, &case), MapOutcome::Null);
    assert_eq!(
        *order.borrow(),
        vec![
            "request:theme-x".to_string(),
            "version:7".to_string(),
            "error:[ZenMods]: Error checking for mod updates|Cannot read properties of undefined (reading 'toString')".to_string(),
        ]
    );
}

#[test]
fn branch_remove_reject_catch_shape() {
    // JS :556-568 — QUIRK: the removeMod rejection rides the
    // catch — the mutation (set_enabled) ALREADY ran, the set_mod
    // leg is SKIPPED; the VERBATIM error log; the answer Null.
    let order = RefCell::new(Vec::new());
    let case = check_case(
        "theme-x",
        "X",
        Some("1.0.0"),
        false,
        RequestOutcome::Value(7),
        Ok("2.0.0".to_string()),
        Err("ENOENT".to_string()),
    );
    assert_eq!(run_map(&order, &case), MapOutcome::Null);
    assert_eq!(
        *order.borrow(),
        vec![
            "request:theme-x".to_string(),
            "version:7".to_string(),
            "warn:[ZenMods]: Mod update found for mod X (theme-x) current: 1.0.0, new: 2.0.0"
                .to_string(),
            "set_enabled:7:false".to_string(),
            "remove:theme-x:false".to_string(),
            "error:[ZenMods]: Error checking for mod updates|ENOENT".to_string(),
        ]
    );
}

#[test]
fn branch_empty_values_and_always_update_mods() {
    // JS :534-577 — the empty walk: the map legs NEVER run;
    // updateMods STILL runs (the QUIRK cascade rides the seam);
    // the filter yields [].
    let order = RefCell::new(Vec::new());
    let answer = run_check(&order, vec![]);
    assert_eq!(answer, vec![]);
    assert_eq!(
        *order.borrow(),
        vec![
            format!("get_mods:{MODS_HANDLE}"),
            format!("values:{MODS_HANDLE}:0"),
            format!("update_mods:{MODS_HANDLE}"),
        ]
    );
}

#[test]
fn branch_order_preservation_across_promise_all() {
    // JS :536-572 — Promise.all preserves the values order: the
    // three-mod walk (update / no-update / falsy) keeps the
    // Updated answer FIRST; the keep legs ride the map order.
    let cases = vec![
        check_case(
            "a",
            "A",
            Some("1.0.0"),
            false,
            RequestOutcome::Value(1),
            Ok("2.0.0".to_string()),
            Ok(()),
        ),
        check_case(
            "b",
            "B",
            Some("2.0.0"),
            false,
            RequestOutcome::Value(2),
            Ok("1.0.0".to_string()),
            Ok(()),
        ),
        check_case(
            "c",
            "C",
            Some("1.0.0"),
            false,
            RequestOutcome::Null,
            Ok("9.9.9".to_string()),
            Ok(()),
        ),
    ];
    let order = RefCell::new(Vec::new());
    let answer = run_check(&order, cases);
    assert_eq!(answer, vec![MapOutcome::Updated(1)]);
    let legs = order.borrow();
    let keeps: Vec<bool> = legs
        .iter()
        .filter_map(|l| l.strip_prefix("keep:").map(|v| v == "true"))
        .collect();
    assert_eq!(keeps, vec![true, false, false]);
}

#[test]
fn r4_citation_filter_strict_verdict() {
    // R4 citation — the Q2031 filter imported BY NAME: the
    // strict !== null verdict (the Updated survives; the Null
    // dies; the undefined leg is unreachable — the map produces
    // only Updated/Null, recorded).
    assert!(filter(MapOutcome::Updated(7)));
    assert!(!filter(MapOutcome::Null));
}
