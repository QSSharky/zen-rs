// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the inner preferences map lambda —
// `src/zen/mods/ZenMods.mjs:185` (Q2012 — inside #writeToDom, the
// precompute at :180-201). The queue carries `map` as its OWN row
// (:185, size 15) — a COLLIDING canonical name (the 49-row `map`
// family): the R4 citation (this file:line + the `map` import
// segment — zen::mods::dom::map) confirms the row; the ops::map
// port covers :87/:500 (the B205 double attribution), NOT this
// unit (the bodies differ — this one destructures {property, type}
// and reads the two Services.prefs getters unbound, quirk 2).
// Citations: ZenMods.mjs:185 — the queue row Q2012 (own line,
// exact, no range). Pins from probe b208_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 15 ≤ 20 — the floor-7+ test set (the GOAL §3 rule);
// the probe's 8 P1 legs map onto the M1-M9 tests.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rewritten_rust::zen::mods::dom::{map, DomPrefInput, DomPrefValue};

/// The pref rig: call log + typed store (the P1 fake boundary — an
/// unset key answers the fallback; the None key misses => the
/// fallback, the P1.6 leg). The call log renders the None key as
/// "<undefined>" (the P1.6 witness).
struct Store {
    calls: Vec<String>,
    bools: HashMap<String, bool>,
    strings: HashMap<String, String>,
}

fn rig() -> (
    Rc<RefCell<Store>>,
    impl Fn(Option<&str>, bool) -> bool,
    impl Fn(Option<&str>, &str) -> String,
) {
    let store = Rc::new(RefCell::new(Store {
        calls: Vec::new(),
        bools: HashMap::new(),
        strings: HashMap::new(),
    }));
    let s1 = Rc::clone(&store);
    let get_bool = move |key: Option<&str>, def: bool| -> bool {
        let mut s = s1.borrow_mut();
        s.calls
            .push(format!("bool|{}", key.unwrap_or("<undefined>")));
        match key.and_then(|k| s.bools.get(k)) {
            Some(v) => *v,
            None => def,
        }
    };
    let s2 = Rc::clone(&store);
    let get_string = move |key: Option<&str>, def: &str| -> String {
        let mut s = s2.borrow_mut();
        s.calls
            .push(format!("string|{}", key.unwrap_or("<undefined>")));
        match key.and_then(|k| s.strings.get(k)) {
            Some(v) => v.clone(),
            None => def.to_string(),
        }
    };
    (store, get_bool, get_string)
}

fn pref(property: Option<&str>, pref_type: &str) -> DomPrefInput {
    DomPrefInput {
        property: property.map(|s| s.to_string()),
        pref_type: pref_type.to_string(),
    }
}

// P1.1: enabled undefined -> isEnabled TRUE -> the bool leg runs.
#[test]
fn m1_enabled_undefined_answers_the_bool_leg() {
    let (store, mut get_bool, mut get_string) = rig();
    store.borrow_mut().bools.insert("zen.a".to_string(), true);
    let out = map(
        None,
        &[pref(Some("zen.a"), "checkbox")],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(store.borrow().calls, ["bool|zen.a"]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].value, DomPrefValue::Bool(true));
}

// P1.2: enabled true -> the pref processes.
#[test]
fn m2_enabled_true_processes_the_pref() {
    let (store, mut get_bool, mut get_string) = rig();
    store.borrow_mut().bools.insert("zen.a".to_string(), false);
    let out = map(
        Some(true),
        &[pref(Some("zen.a"), "checkbox")],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(out[0].value, DomPrefValue::Bool(false));
    assert_eq!(store.borrow().calls, ["bool|zen.a"]);
}

// P1.3/P1.3b: enabled false -> NO leg call; the fallback values
// (checkbox false / everything else "").
#[test]
fn m3_enabled_false_skips_the_legs_and_answers_the_fallbacks() {
    let (store, mut get_bool, mut get_string) = rig();
    store.borrow_mut().bools.insert("zen.a".to_string(), true);
    store
        .borrow_mut()
        .strings
        .insert("zen.s".to_string(), "sv".to_string());
    let out = map(
        Some(false),
        &[pref(Some("zen.a"), "checkbox"), pref(Some("zen.s"), "text")],
        &mut get_bool,
        &mut get_string,
    );
    assert!(store.borrow().calls.is_empty());
    assert_eq!(out[0].value, DomPrefValue::Bool(false));
    assert_eq!(out[1].value, DomPrefValue::Str(String::new()));
}

// P1.4: a non-checkbox type picks the string leg; the "" fallback
// VERBATIM (the miss leg).
#[test]
fn m4_dropdown_picks_the_string_leg_with_empty_fallback() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.s".to_string(), "stored".to_string());
    let out = map(
        None,
        &[
            pref(Some("zen.s"), "dropdown"),
            pref(Some("zen.miss"), "dropdown"),
        ],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(store.borrow().calls, ["string|zen.s", "string|zen.miss"]);
    assert_eq!(out[0].value, DomPrefValue::Str("stored".to_string()));
    assert_eq!(out[1].value, DomPrefValue::Str(String::new()));
}

// P1.5: DOT_RE (/\./g, :10) — every dot becomes a hyphen.
#[test]
fn m5_dot_re_replaces_every_dot() {
    let (store, mut get_bool, mut get_string) = rig();
    let out = map(
        None,
        &[pref(Some("a.b.c"), "text")],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(out[0].sanitized_property.as_deref(), Some("a-b-c"));
    // the sanitized pair is OUTPUT-only — the pref read still runs.
    assert_eq!(store.borrow().calls, ["string|a.b.c"]);
}

// P1.6: property undefined -> sanitizedProperty None (the
// `property?.` short-circuit); the seam receives the None key; the
// value answers the fallback (the None key misses at the boundary).
#[test]
fn m6_undefined_property_short_circuits_the_sanitizer() {
    let (store, mut get_bool, mut get_string) = rig();
    let out = map(
        None,
        &[pref(None, "checkbox")],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(out[0].sanitized_property, None);
    assert_eq!(store.borrow().calls, ["bool|<undefined>"]);
    assert_eq!(out[0].value, DomPrefValue::Bool(false));
}

// P1.7: the output record — property/type passthrough, the
// sanitized pair, the value.
#[test]
fn m7_output_record_passthrough() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("p.q".to_string(), "v".to_string());
    let out = map(
        None,
        &[pref(Some("p.q"), "string")],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(out[0].property.as_deref(), Some("p.q"));
    assert_eq!(out[0].pref_type, "string");
    assert_eq!(out[0].sanitized_property.as_deref(), Some("p-q"));
    assert_eq!(out[0].value, DomPrefValue::Str("v".to_string()));
}

// The Array.map order semantics: the output preserves the input
// order (the :185 map).
#[test]
fn m8_output_preserves_the_input_order() {
    let (store, mut get_bool, mut get_string) = rig();
    let out = map(
        None,
        &[
            pref(Some("z"), "text"),
            pref(Some("a"), "text"),
            pref(Some("m"), "text"),
        ],
        &mut get_bool,
        &mut get_string,
    );
    let props: Vec<Option<&str>> = out.iter().map(|o| o.property.as_deref()).collect();
    assert_eq!(props, [Some("z"), Some("a"), Some("m")]);
    // the seam calls preserve the input order too.
    assert_eq!(store.borrow().calls, ["string|z", "string|a", "string|m"]);
}

// The leg choice is PER PREF (the :188 ternary inside the lambda):
// mixed types in one call pick their own legs.
#[test]
fn m9_mixed_types_pick_their_legs_per_pref() {
    let (store, mut get_bool, mut get_string) = rig();
    store.borrow_mut().bools.insert("c".to_string(), true);
    store
        .borrow_mut()
        .strings
        .insert("s".to_string(), "sv".to_string());
    let out = map(
        None,
        &[
            pref(Some("c"), "checkbox"),
            pref(Some("s"), "string"),
            pref(Some("d"), "dropdown"),
        ],
        &mut get_bool,
        &mut get_string,
    );
    assert_eq!(store.borrow().calls, ["bool|c", "string|s", "string|d"]);
    assert_eq!(out[0].value, DomPrefValue::Bool(true));
    assert_eq!(out[1].value, DomPrefValue::Str("sv".to_string()));
    assert_eq!(out[2].value, DomPrefValue::Str(String::new()));
}
