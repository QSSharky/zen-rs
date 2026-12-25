// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the defaults writer —
// `src/zen/mods/ZenMods.mjs:128` (Q2010 — size 48, complex: the
// per-branch witness set). The rig REPLACES the host legs: the
// preferences handle expands to the entry list (the B204 u64
// precedent — the full entry fields ride the expansion), the probe
// seams answer the typed store (unset/type-mismatch -> Err — the
// catch trigger; the reason is discarded — the JS `catch {}`
// binds NOTHING), the set seams log + store, the warn seam logs.
// Citations: ZenMods.mjs:128 — the queue row Q2010 (own line,
// exact, no range). Pins from probe b207_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs). The
// real call site: the rebuild pipeline (:98 — the getEnabledMods
// filter domain; the enabled guard is DEAD there — recorded).
use rewritten_rust::zen::mods::ops::set_defaults;
use rewritten_rust::zen::mods::ops::PrefDefault;
use rewritten_rust::zen::mods::ops::PrefDefaultsInput;
use rewritten_rust::zen::mods::ModPrefsEntry;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The rig value domain (the probe-fake semantics: the typed
/// store — getBoolPref answers ONLY a stored boolean, the
/// getStringPref leg ONLY a stored string).
#[derive(Debug, Clone, PartialEq)]
enum RigVal {
    Bool(bool),
    Str(String),
}

/// The rig call log.
#[derive(Debug, PartialEq)]
enum Call {
    GetBool(String),
    GetString(String),
    SetBool(String, bool),
    SetString(String, String),
}

/// The rig: the typed store + the call log + the warn log.
struct Rig {
    store: Rc<RefCell<HashMap<String, RigVal>>>,
    calls: Rc<RefCell<Vec<Call>>>,
    warns: Rc<RefCell<Vec<String>>>,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            store: Rc::new(RefCell::new(HashMap::new())),
            calls: Rc::new(RefCell::new(Vec::new())),
            warns: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// The entry constructor (the full consumer-side fields).
    fn entry(pref_type: &str, property: &str, default_value: PrefDefault) -> PrefDefaultsInput {
        PrefDefaultsInput {
            pref_type: pref_type.to_string(),
            property: property.to_string(),
            default_value,
        }
    }

    /// The mod carrier constructor (the B204 slice element — the
    /// name leg is UNUSED by the port; the §9 seam shape rides).
    fn mod_entry(enabled: Option<bool>, preferences: u64) -> ModPrefsEntry {
        ModPrefsEntry {
            name: None,
            enabled,
            preferences,
        }
    }

    /// Run the port: the per-handle entry expansion + the seam
    /// wiring over the rig store.
    fn run(&self, mods: &[ModPrefsEntry], entries_by_handle: Vec<(u64, Vec<PrefDefaultsInput>)>) {
        let map: HashMap<u64, Vec<PrefDefaultsInput>> = entries_by_handle.into_iter().collect();
        set_defaults(
            mods,
            move |handle: u64| map.get(&handle).cloned().unwrap_or_default(),
            |key: &str| {
                self.calls.borrow_mut().push(Call::GetBool(key.to_string()));
                match self.store.borrow().get(key) {
                    Some(RigVal::Bool(_)) => Ok(()),
                    _ => Err(()),
                }
            },
            |key: &str| {
                self.calls
                    .borrow_mut()
                    .push(Call::GetString(key.to_string()));
                match self.store.borrow().get(key) {
                    Some(RigVal::Str(_)) => Ok(()),
                    _ => Err(()),
                }
            },
            |key: &str, value: bool| {
                self.calls
                    .borrow_mut()
                    .push(Call::SetBool(key.to_string(), value));
                self.store
                    .borrow_mut()
                    .insert(key.to_string(), RigVal::Bool(value));
            },
            |key: &str, value: String| {
                self.calls
                    .borrow_mut()
                    .push(Call::SetString(key.to_string(), value.clone()));
                self.store
                    .borrow_mut()
                    .insert(key.to_string(), RigVal::Str(value));
            },
            |msg: &str| self.warns.borrow_mut().push(msg.to_string()),
        );
    }
}

/// S1: the enabled guard — Some(false) skips the WHOLE mod
/// silently (no probe, no set, no warn — P2.1). (The guard is DEAD
/// on the rebuild path — the filter domain; mirrored AS-IS.)
#[test]
fn disabled_mod_skips_silently() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(Some(false), 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry("checkbox", "p1", PrefDefault::Bool(true))],
        )],
    );
    assert!(rig.calls.borrow().is_empty(), "S1: no pref calls at all");
    assert!(rig.warns.borrow().is_empty(), "S1: silent skip");
}

/// S2: enabled None/Some(true) PROCESSES — the probe-ok domain is
/// silent (no warn, no set — P2.2).
#[test]
fn undefined_and_true_enabled_process() {
    let rig = Rig::new();
    rig.store
        .borrow_mut()
        .insert("p1".to_string(), RigVal::Str("d".to_string()));
    let mods = vec![Rig::mod_entry(None, 1), Rig::mod_entry(Some(true), 2)];
    rig.run(
        &mods,
        vec![
            (
                1,
                vec![Rig::entry("text", "p1", PrefDefault::Str("d".to_string()))],
            ),
            (
                2,
                vec![Rig::entry("text", "p1", PrefDefault::Str("d".to_string()))],
            ),
        ],
    );
    assert!(rig.warns.borrow().is_empty(), "S2: probe-ok silent");
    assert_eq!(
        rig.calls
            .borrow()
            .iter()
            .filter(|c| matches!(c, Call::SetString(..) | Call::SetBool(..)))
            .count(),
        0,
        "S2: no set when probe ok"
    );
}

/// S3: the undefined default — the SILENT skip BEFORE the probe
/// (the :135 guard precedes the selection — P2.3).
#[test]
fn undefined_default_skips_before_probe() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(7, vec![Rig::entry("text", "p1", PrefDefault::Undefined)])],
    );
    assert!(
        rig.calls.borrow().is_empty(),
        "S3: no probe for undefined default"
    );
    assert!(
        rig.warns.borrow().is_empty(),
        "S3: silent (undefined default)"
    );
}

/// S4: the text-type string default — the probe throws (unset) ->
/// template-1 VERBATIM + the setString leg passthrough (P2.4).
#[test]
fn text_string_default_sets_string_leg() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry(
                "text",
                "my.prop",
                PrefDefault::Str("val".to_string()),
            )],
        )],
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Setting default value for my.prop to val (string)".to_string()],
        "S4: template 1 VERBATIM + typeof"
    );
    assert_eq!(
        *rig.calls.borrow(),
        vec![
            Call::GetString("my.prop".to_string()),
            Call::SetString("my.prop".to_string(), "val".to_string()),
        ],
        "S4: probe + setString leg"
    );
}

/// S5: the checkbox-type boolean default — the getBoolPref probe +
/// the setBool leg RAW passthrough (the boolean NOT stringified —
/// P2.5).
#[test]
fn checkbox_boolean_default_sets_bool_leg() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry("checkbox", "zen.x", PrefDefault::Bool(true))],
        )],
    );
    assert_eq!(
        rig.calls.borrow()[0],
        Call::GetBool("zen.x".to_string()),
        "S5: checkbox probes via getBoolPref"
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Setting default value for zen.x to true (boolean)".to_string()],
        "S5: typeof boolean"
    );
    assert_eq!(
        rig.calls.borrow()[1],
        Call::SetBool("zen.x".to_string(), true),
        "S5: boolean NOT stringified"
    );
}

/// S6: the text-type number default — the template «(number)» +
/// the .toString() «42» rides the setString leg (P2.6).
#[test]
fn text_number_default_stringifies() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(7, vec![Rig::entry("text", "n", PrefDefault::Num(42.0))])],
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Setting default value for n to 42 (number)".to_string()],
        "S6: typeof number + display"
    );
    assert_eq!(
        rig.calls.borrow()[1],
        Call::SetString("n".to_string(), "42".to_string()),
        "S6: number -> setString toString"
    );
}

/// S7: the INVALID type — template 1 (the host display rides the
/// interpolation) + template 2 VERBATIM + NO set (P2.7).
#[test]
fn invalid_type_double_warn_no_set() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry(
                "text",
                "o",
                PrefDefault::Other("object".to_string(), "[object Object]".to_string()),
            )],
        )],
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec![
            "[ZenMods]: Setting default value for o to [object Object] (object)".to_string(),
            "[ZenMods]: Warning, invalid data type received (object), skipping.".to_string(),
        ],
        "S7: template 1 (host display) + template 2 VERBATIM"
    );
    assert_eq!(
        rig.calls
            .borrow()
            .iter()
            .filter(|c| matches!(c, Call::SetString(..) | Call::SetBool(..)))
            .count(),
        0,
        "S7: no set"
    );
}

/// S8: the DIVERGENCE witness — the checkbox type + STRING default:
/// the ORIGINAL (probe P2.12) calls setBoolPref with the STRING
/// (the XPConnect boundary coercion); the port's typed bool seam
/// cannot carry text — the TEXT rides the string leg (RECORDED —
/// unreachable: mod schemas are type-consistent).
#[test]
fn checkbox_string_default_divergence_witness() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry(
                "checkbox",
                "zen.mix",
                PrefDefault::Str("strval".to_string()),
            )],
        )],
    );
    assert_eq!(
        rig.calls.borrow()[1],
        Call::SetString("zen.mix".to_string(), "strval".to_string()),
        "S8: TEXT rides the string leg (divergence recorded)"
    );
    assert!(
        rig.calls
            .borrow()
            .iter()
            .all(|c| !matches!(c, Call::SetBool(..))),
        "S8: bool leg NOT called (the typed seam)"
    );
}

/// S9: the text type + BOOLEAN default — the ORIGINAL (probe
/// P2.13) passes the RAW boolean to setStringPref (the boundary
/// coerces); the port mirrors via the bool Display «true».
#[test]
fn text_boolean_default_stringifies() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry("text", "zen.mix2", PrefDefault::Bool(true))],
        )],
    );
    assert_eq!(
        rig.calls.borrow()[1],
        Call::SetString("zen.mix2".to_string(), "true".to_string()),
        "S9: bool Display rides the string leg"
    );
}

/// S10: the multi-mod loop — the order + the per-mod independence
/// (the disabled mod2 contributes NOTHING — P2.9).
#[test]
fn multi_mod_order_and_independence() {
    let rig = Rig::new();
    let mods = vec![
        Rig::mod_entry(Some(true), 1),
        Rig::mod_entry(Some(false), 2),
        Rig::mod_entry(None, 3),
    ];
    rig.run(
        &mods,
        vec![
            (
                1,
                vec![Rig::entry("text", "p1", PrefDefault::Str("v1".to_string()))],
            ),
            (
                2,
                vec![Rig::entry("text", "p2", PrefDefault::Str("v2".to_string()))],
            ),
            (
                3,
                vec![Rig::entry("text", "p3", PrefDefault::Str("v3".to_string()))],
            ),
        ],
    );
    let sets: Vec<String> = rig
        .calls
        .borrow()
        .iter()
        .filter_map(|c| match c {
            Call::SetString(key, _) => Some(key.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        sets,
        vec!["p1".to_string(), "p3".to_string()],
        "S10: order p1|p3 (mod2 skipped)"
    );
    assert_eq!(rig.warns.borrow().len(), 2, "S10: warns for p1+p3 only");
}

/// S11: the empty domains — a complete no-op (P2.10).
#[test]
fn empty_domains_no_op() {
    let rig = Rig::new();
    rig.run(&[], vec![]);
    rig.run(&[Rig::mod_entry(Some(true), 7)], vec![]);
    assert!(rig.calls.borrow().is_empty(), "S11: no calls");
    assert!(rig.warns.borrow().is_empty(), "S11: no warns");
}

/// S12: the probe leg TYPE mismatch — a checkbox probe over a
/// string-stored pref THROWS -> the catch path proceeds (P2.11).
#[test]
fn checkbox_probe_type_mismatch_catches() {
    let rig = Rig::new();
    rig.store
        .borrow_mut()
        .insert("zen.bad".to_string(), RigVal::Str("not-a-bool".to_string()));
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![Rig::entry("checkbox", "zen.bad", PrefDefault::Bool(true))],
        )],
    );
    assert_eq!(
        rig.warns.borrow().len(),
        1,
        "S12: type-mismatch probe throws -> catch"
    );
    assert_eq!(
        rig.calls.borrow()[1],
        Call::SetBool("zen.bad".to_string(), true),
        "S12: set proceeds"
    );
}

/// S13: the per-mod entry sequence — three entries in order (the
/// undefined one rides silent; the probe+set legs alternate by
/// type — the loop structure).
#[test]
fn multiple_entries_per_mod_sequential() {
    let rig = Rig::new();
    let mods = vec![Rig::mod_entry(None, 7)];
    rig.run(
        &mods,
        vec![(
            7,
            vec![
                Rig::entry("text", "a", PrefDefault::Str("1".to_string())),
                Rig::entry("checkbox", "b", PrefDefault::Bool(false)),
                Rig::entry("text", "c", PrefDefault::Undefined),
            ],
        )],
    );
    assert_eq!(
        *rig.calls.borrow(),
        vec![
            Call::GetString("a".to_string()),
            Call::SetString("a".to_string(), "1".to_string()),
            Call::GetBool("b".to_string()),
            Call::SetBool("b".to_string(), false),
        ],
        "S13: sequential order (c skipped silently)"
    );
    assert_eq!(rig.warns.borrow().len(), 2, "S13: template-1 warns for a+b");
}
