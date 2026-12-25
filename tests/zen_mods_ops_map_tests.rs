// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the preferences map lambda —
// `src/zen/mods/ZenMods.mjs:87` (Q2008 — inside #rebuildModsStylesheet)
// AND `src/zen/mods/ZenMods.mjs:500` (Q2028 — inside init): ONE port
// `ops::map` for BOTH attributions — the bodies are IDENTICAL (the
// ops.rs module note; the QUESTIONS B203 literal-name policy rejects
// prefixed twins). The Promise.all semantics: every worker runs, the
// first reject settles (the port: input order — the ledger item 1),
// the outputs discard on a reject; the {name, enabled, preferences}
// output shape (:90-94 == :503-507).
// Citations: ZenMods.mjs:87 + ZenMods.mjs:500 — the queue rows Q2008
// + Q2028 (own lines, exact, no ranges). Pins from probe
// b205_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs — M3 pins both-legs-ran). Complexity 9 ≤ 20 —
// the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::mods::ops::{map, ModsMapInput, ModsMapOutput, PreferenceEntry};
use std::cell::RefCell;

/// The mod-input constructor.
fn input(id: &str, name: Option<&str>, enabled: Option<bool>) -> ModsMapInput {
    ModsMapInput {
        id: id.to_string(),
        name: name.map(String::from),
        enabled,
        preferences: Some("{}".to_string()),
    }
}

/// The entry constructor — the minimal carrier (disabled_on ONLY);
/// the test identity rides the sentinel list (the map worker answers
/// the entries AS-IS — the filter is Q2025/Q2026 territory, not map
/// territory).
fn entry(sentinel: &str) -> PreferenceEntry {
    PreferenceEntry {
        disabled_on: Some(vec![sentinel.to_string()]),
    }
}

/// The happy worker — a fn item (Copy — the double-attribution test
/// passes it to TWO map calls).
fn happy_worker(_: &ModsMapInput) -> Result<Vec<PreferenceEntry>, String> {
    Ok(vec![entry("p1"), entry("p2")])
}

/// M1: the happy shape — the outputs preserve the input order; each
/// output carries {name, enabled, preferences}.
#[test]
fn happy_shape_and_order() {
    let mods = vec![
        input("a", Some("A"), Some(true)),
        input("b", Some("B"), Some(false)),
    ];
    let result = map(&mods, happy_worker);
    let outputs = result.expect("the happy path answers Ok");
    assert_eq!(
        outputs,
        vec![
            ModsMapOutput {
                name: Some("A".to_string()),
                enabled: Some(true),
                preferences: vec![entry("p1"), entry("p2")],
            },
            ModsMapOutput {
                name: Some("B".to_string()),
                enabled: Some(false),
                preferences: vec![entry("p1"), entry("p2")],
            },
        ]
    );
}

/// M2: the empty mods list — the empty output (Promise.all([])).
#[test]
fn empty_mods_empty_output() {
    let result = map(&[], happy_worker);
    assert_eq!(result, Ok(vec![]));
}

/// M3: the first reject settles — the INPUT-ORDER-FIRST error wins;
/// EVERY worker still runs (the side-effect count — the probe M3
/// both-legs-ran witness; the JS time-order divergence — the ledger
/// item 1).
#[test]
fn first_reject_wins_and_all_workers_run() {
    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mods = vec![
        input("a", Some("A"), Some(true)),
        input("b", Some("B"), Some(true)),
        input("c", Some("C"), Some(true)),
    ];
    let result = map(&mods, |m| {
        calls.borrow_mut().push(m.id.clone());
        if m.id == "a" {
            Err("e1".to_string())
        } else if m.id == "c" {
            Err("e3".to_string())
        } else {
            Ok(vec![])
        }
    });
    assert_eq!(result, Err("e1".to_string()));
    assert_eq!(*calls.borrow(), vec!["a", "b", "c"]);
}

/// M3b: a LATER reject does not override the first (the input order
/// settles — the ledger item 1).
#[test]
fn later_reject_does_not_override() {
    let mods = vec![
        input("a", Some("A"), Some(true)),
        input("b", Some("B"), Some(true)),
    ];
    let result = map(&mods, |m| {
        if m.id == "a" {
            Err("first".to_string())
        } else {
            Err("second".to_string())
        }
    });
    assert_eq!(result, Err("first".to_string()));
}

/// M4: the reject DISCARDS the outputs (no partial answer — the
/// Promise.all semantics).
#[test]
fn reject_discards_outputs() {
    let mods = vec![
        input("a", Some("A"), Some(true)),
        input("b", Some("B"), Some(true)),
    ];
    let result = map(&mods, |m| {
        if m.id == "b" {
            Err("reject-b".to_string())
        } else {
            Ok(vec![entry("p1")])
        }
    });
    // the answer is the Err — the partial outputs (the «a» entry)
    // never surface.
    assert_eq!(result, Err("reject-b".to_string()));
}

/// The undefined name leg — mod.name undefined (None) rides into the
/// output as None (the :91/:504 leg; the «undefined» stringification
/// is the TEMPLATE territory — the Q2025 catch, not the map).
#[test]
fn undefined_name_rides_as_none() {
    let mods = vec![input("a", None, Some(true))];
    let result = map(&mods, happy_worker);
    let outputs = result.expect("the happy path answers Ok");
    assert_eq!(outputs[0].name, None);
}

/// The undefined enabled leg — mod.enabled undefined (None) rides
/// into the output as None (the :92/:505 leg — the undefined-vs-falsy
/// domain: the map copies the field AS-IS).
#[test]
fn undefined_enabled_rides_as_none() {
    let mods = vec![input("a", Some("A"), None)];
    let result = map(&mods, happy_worker);
    let outputs = result.expect("the happy path answers Ok");
    assert_eq!(outputs[0].enabled, None);
}

/// The DOUBLE-ATTRIBUTION witness: the Q2008 (:87 — the rebuild
/// attribution) and the Q2028 (:500 — the init attribution) bodies
/// are IDENTICAL — the SAME port answers BOTH with the SAME shape
/// (the ONE-port-both-attributions design — the ops.rs module note).
#[test]
fn double_attribution_identical_answers() {
    let mods = vec![input("a", Some("A"), Some(true))];
    // the rebuild attribution (Q2008 — :87).
    let rebuild_answer = map(&mods, happy_worker);
    // the init attribution (Q2028 — :500).
    let init_answer = map(&mods, happy_worker);
    assert_eq!(rebuild_answer, init_answer);
    assert_eq!(
        rebuild_answer.expect("the happy path answers Ok"),
        vec![ModsMapOutput {
            name: Some("A".to_string()),
            enabled: Some(true),
            preferences: vec![entry("p1"), entry("p2")],
        }]
    );
}
