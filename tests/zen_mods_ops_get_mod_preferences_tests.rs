// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getModPreferences(mod)` —
// `src/zen/mods/ZenMods.mjs:457` (Q2025 — size 27): the join path
// composition (the VERBATIM «preferences.json» literal), the guard
// legs (exists-false / the falsy preferences guard — None AND ""),
// the exists-OUTSIDE-try rejection propagation (the ledger item 3),
// the readJSON catch (the VERBATIM template + the «undefined»
// name leg) + [], the DIRECT Q2026 filter (the order preserves).
// Citation: ZenMods.mjs:457 — the queue row Q2025 (own line,
// exact, no range). Pins from probe b205_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
// Complexity 27 > 20 — PER-BRANCH unit tests on every branch
// (the GOAL §3 rule).
use rewritten_rust::zen::mods::ops::{get_mod_preferences, PreferenceEntry};
use std::cell::RefCell;

const ROOT: &str = "/root/zen-themes";

/// The default mod input — the full carrier (the guard passes).
fn mod_input(name: Option<&str>) -> rewritten_rust::zen::mods::ops::ModsMapInput {
    rewritten_rust::zen::mods::ops::ModsMapInput {
        id: "mod-a".to_string(),
        name: name.map(String::from),
        enabled: Some(true),
        preferences: Some("{}".to_string()),
    }
}

/// The entry constructor.
fn entry(disabled_on: Option<Vec<&str>>) -> PreferenceEntry {
    PreferenceEntry {
        disabled_on: disabled_on.map(|list| list.into_iter().map(String::from).collect()),
    }
}

/// The port run — the seams log their arguments into `order`; the
/// exists/read_json answers + the log_error capture ride out.
#[allow(clippy::type_complexity)]
fn run(
    order: &RefCell<Vec<String>>,
    input: &rewritten_rust::zen::mods::ops::ModsMapInput,
    exists_answer: Result<bool, String>,
    read_json_answer: Result<Vec<PreferenceEntry>, String>,
) -> (Result<Vec<PreferenceEntry>, String>, Vec<(String, String)>) {
    let mut logged: Vec<(String, String)> = Vec::new();
    let result = get_mod_preferences(
        ROOT,
        input,
        "linux",
        |root, id, file| {
            order.borrow_mut().push(format!("join:{root}/{id}/{file}"));
            format!("{root}/{id}/{file}")
        },
        |path| {
            order.borrow_mut().push(format!("exists:{path}"));
            exists_answer
        },
        |path| {
            order.borrow_mut().push(format!("read:{path}"));
            read_json_answer
        },
        |message, detail| logged.push((message.to_string(), detail)),
    );
    (result, logged)
}

/// P1-S1: exists=false — the guard fires, [] answers, the readJSON
/// leg NEVER runs (the short-circuit).
#[test]
fn exists_false_returns_empty_without_read() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let (result, _) = run(&order, &mod_input(Some("TestMod")), Ok(false), Ok(vec![]));
    assert_eq!(result, Ok(vec![]));
    assert!(!order
        .borrow()
        .iter()
        .any(|event| event.starts_with("read:")));
}

/// P1-S2: mod.preferences undefined (None) — the guard fires (the
/// exists leg TRUE — the short-circuit rides the second leg).
#[test]
fn preferences_none_returns_empty() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let input = rewritten_rust::zen::mods::ops::ModsMapInput {
        preferences: None,
        ..mod_input(Some("TestMod"))
    };
    let (result, _) = run(&order, &input, Ok(true), Ok(vec![]));
    assert_eq!(result, Ok(vec![]));
    assert!(!order
        .borrow()
        .iter()
        .any(|event| event.starts_with("read:")));
}

/// P1-S3: mod.preferences "" (the B238 family — the empty string is
/// falsy) — the guard fires.
#[test]
fn preferences_empty_string_returns_empty() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let input = rewritten_rust::zen::mods::ops::ModsMapInput {
        preferences: Some(String::new()),
        ..mod_input(Some("TestMod"))
    };
    let (result, _) = run(&order, &input, Ok(true), Ok(vec![]));
    assert_eq!(result, Ok(vec![]));
}

/// P1-S4: the happy path — the DIRECT Q2026 filter: [win] KEEPS,
/// undefined KEEPS, [linux] DROPS; the ORDER preserves.
#[test]
fn happy_path_filters_and_preserves_order() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let entries = vec![
        entry(Some(vec!["win"])),
        entry(None),
        entry(Some(vec!["linux"])),
    ];
    let (result, _) = run(&order, &mod_input(Some("TestMod")), Ok(true), Ok(entries));
    let kept = result.expect("the happy path answers Ok");
    assert_eq!(kept, vec![entry(Some(vec!["win"])), entry(None)]);
}

/// P1-S5: the readJSON rejection — the catch owns it: the VERBATIM
/// template + the stringified detail + [].
#[test]
fn read_json_reject_logs_template_and_returns_empty() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let (result, logged) = run(
        &order,
        &mod_input(Some("TestMod")),
        Ok(true),
        Err("boom".to_string()),
    );
    assert_eq!(result, Ok(vec![]));
    assert_eq!(
        logged,
        vec![(
            "[ZenMods]: Error reading mod preferences for TestMod:".to_string(),
            "boom".to_string()
        )]
    );
}

/// P1-S5b: the undefined name leg — the template interpolates
/// «undefined» (the B203 warn-template precedent).
#[test]
fn read_json_reject_undefined_name_interpolates() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let (result, logged) = run(&order, &mod_input(None), Ok(true), Err("boom".to_string()));
    assert_eq!(result, Ok(vec![]));
    assert_eq!(
        logged[0].0,
        "[ZenMods]: Error reading mod preferences for undefined:"
    );
}

/// The ledger item 3: the exists rejection PROPAGATES (the exists
/// leg sits OUTSIDE the try — :464 vs :468): the port answers Err
/// (the catch that owns it — the Q2027 init catch — sits inside the
/// ported chain).
#[test]
fn exists_reject_propagates_as_err() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let (result, logged) = run(
        &order,
        &mod_input(Some("TestMod")),
        Err("exists-reject".to_string()),
        Ok(vec![]),
    );
    assert_eq!(result, Err("exists-reject".to_string()));
    assert!(logged.is_empty());
    assert!(!order
        .borrow()
        .iter()
        .any(|event| event.starts_with("read:")));
}

/// P1-S6: the path composition — the join seam receives
/// (root, id, «preferences.json») — the VERBATIM literal rides.
#[test]
fn join_receives_verbatim_file_literal() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let _ = run(&order, &mod_input(Some("TestMod")), Ok(false), Ok(vec![]));
    assert!(order
        .borrow()
        .contains(&format!("join:{ROOT}/mod-a/preferences.json")));
}

/// P1-S7: the exists leg receives the COMPOSED path (the join
/// answer).
#[test]
fn exists_receives_composed_path() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let _ = run(&order, &mod_input(Some("TestMod")), Ok(true), Ok(vec![]));
    let events = order.borrow();
    let join_index = events
        .iter()
        .position(|event| event.starts_with("join:"))
        .expect("the join leg runs");
    let exists_index = events
        .iter()
        .position(|event| event.starts_with("exists:"))
        .expect("the exists leg runs");
    assert!(join_index < exists_index);
    assert_eq!(
        events[exists_index],
        format!("exists:{ROOT}/mod-a/preferences.json")
    );
}

/// The guard-pass leg: a NON-empty preferences string proceeds to
/// the readJSON leg (the falsy guard is the empty string ONLY).
#[test]
fn non_empty_preferences_proceeds_to_read() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let input = rewritten_rust::zen::mods::ops::ModsMapInput {
        preferences: Some("0".to_string()),
        ..mod_input(Some("TestMod"))
    };
    let (result, _) = run(&order, &input, Ok(true), Ok(vec![]));
    assert_eq!(result, Ok(vec![]));
    assert!(order
        .borrow()
        .iter()
        .any(|event| event.starts_with("read:")));
}
