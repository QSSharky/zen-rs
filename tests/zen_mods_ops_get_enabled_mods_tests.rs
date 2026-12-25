// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the enabled-mods selector —
// `src/zen/mods/ZenMods.mjs:104` (Q2009 — size 23, complex: the
// per-branch witness set). The rig REPLACES the host legs: the
// getBoolPref seam logs (key, default) + answers the pref store,
// the values seam materializes the getMods answer (the reject leg
// rides the Err — the port PROPAGATES it, NO catch), the console
// seams log. Citations: ZenMods.mjs:104 — the queue row Q2009
// (own line, exact, no range). Pins from probe b207_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs). The real consumers: ops::init (:336 — the seam
// Result<Vec<ModsMapInput>, String> passes the port answer
// through) + the §9 rebuild seam (host-side adaptation — B242).
use rewritten_rust::zen::mods::ops::get_enabled_mods;
use rewritten_rust::zen::mods::ops::ModsMapInput;
use std::cell::RefCell;
use std::rc::Rc;

/// The rig: the pref store + the call logs + the values answer.
struct Rig {
    disabled: bool,
    pref_calls: Rc<RefCell<Vec<(String, bool)>>>,
    values: Rc<RefCell<Vec<ModsMapInput>>>,
    reject: Option<String>,
    values_called: Rc<RefCell<bool>>,
    infos: Rc<RefCell<Vec<String>>>,
    warns: Rc<RefCell<Vec<String>>>,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            disabled: false,
            pref_calls: Rc::new(RefCell::new(Vec::new())),
            values: Rc::new(RefCell::new(Vec::new())),
            reject: None,
            values_called: Rc::new(RefCell::new(false)),
            infos: Rc::new(RefCell::new(Vec::new())),
            warns: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Run the port with the rig-wired seams.
    fn run(&self) -> Result<Vec<ModsMapInput>, String> {
        get_enabled_mods(
            |key: &str, default: bool| {
                self.pref_calls
                    .borrow_mut()
                    .push((key.to_string(), default));
                self.disabled
            },
            || {
                *self.values_called.borrow_mut() = true;
                match &self.reject {
                    Some(detail) => Err(detail.clone()),
                    None => Ok(self.values.borrow().clone()),
                }
            },
            |msg: &str| self.infos.borrow_mut().push(msg.to_string()),
            |msg: &str| self.warns.borrow_mut().push(msg.to_string()),
        )
    }
}

/// The B205 carrier constructor (the family-minimal mod).
fn map_input(id: &str, name: Option<&str>, enabled: Option<bool>) -> ModsMapInput {
    ModsMapInput {
        id: id.to_string(),
        name: name.map(str::to_owned),
        enabled,
        preferences: None,
    }
}

/// G1: the guard TRUE — the info VERBATIM + the early Ok([]); the
/// values leg is NOT reached (the early return precedes it); the
/// pref seam carries the VERBATIM key + the false default (P1.1).
#[test]
fn guard_true_early_empty() {
    let rig = Rig {
        disabled: true,
        ..Rig::new()
    };
    let result = rig.run();
    assert_eq!(result.unwrap(), Vec::<ModsMapInput>::new(), "G1: early []");
    assert_eq!(
        *rig.infos.borrow(),
        vec!["[ZenMods]: Mods are disabled by user preference.".to_string()],
        "G1: info VERBATIM"
    );
    assert!(
        !*rig.values_called.borrow(),
        "G1: values leg NOT reached (early return)"
    );
    assert_eq!(
        *rig.pref_calls.borrow(),
        vec![("zen.themes.disable-all".to_string(), false)],
        "G1: key + default VERBATIM"
    );
    assert!(
        rig.warns.borrow().is_empty(),
        "G1: no warn on the guard path"
    );
}

/// G2: the filter domain — `enabled === undefined || enabled`:
/// None/Some(true) KEEP, Some(false) DROPS (P1.2; the absent-field
/// leg rides None — the carrier domain).
#[test]
fn filter_keeps_none_and_true_drops_false() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![
        map_input("a", Some("A"), None),
        map_input("b", Some("B"), Some(false)),
        map_input("c", Some("C"), Some(true)),
        map_input("d", Some("D"), None),
    ];
    let result = rig.run().expect("G2: ok");
    let names: Vec<String> = result
        .iter()
        .map(|m| m.name.clone().unwrap_or_default())
        .collect();
    assert_eq!(
        names,
        vec!["A".to_string(), "C".to_string(), "D".to_string()],
        "G2: filter domain"
    );
}

/// G3: the loading message — the join «, » VERBATIM + the template
/// (P1.3).
#[test]
fn loading_message_join_verbatim() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![
        map_input("alpha", Some("Alpha"), Some(true)),
        map_input("beta", Some("Beta"), Some(true)),
    ];
    let result = rig.run().expect("G3: ok");
    assert_eq!(result.len(), 2, "G3: two mods");
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Loading enabled Zen mods: Alpha, Beta.".to_string()],
        "G3: message VERBATIM + join ', '"
    );
}

/// G4: the JOIN QUIRK — an undefined name rides the EMPTY element
/// (Array.join semantics — NOT the «undefined» template
/// interpolation; P1.4).
#[test]
fn undefined_name_rides_empty_join_element() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![
        map_input("a", None, Some(true)),
        map_input("beta", Some("Beta"), Some(true)),
    ];
    let result = rig.run().expect("G4: ok");
    assert_eq!(
        result.len(),
        2,
        "G4: both kept (the filter reads enabled ONLY)"
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Loading enabled Zen mods: , Beta.".to_string()],
        "G4: undefined name -> '' in join (P1.4)"
    );
}

/// G5: the empty modList — the ternary else-branch VERBATIM +
/// exactly one warn (P1.5).
#[test]
fn empty_modlist_no_enabled_message() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![map_input("a", Some("A"), Some(false))];
    let result = rig.run().expect("G5: ok");
    assert!(result.is_empty(), "G5: all filtered");
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: No enabled Zen mods.".to_string()],
        "G5: else-branch VERBATIM"
    );
    assert_eq!(rig.warns.borrow().len(), 1, "G5: exactly one warn");
}

/// G6: the empty values answer — the same else-branch (P1.6 — the
/// empty-object domain of the getMods leg).
#[test]
fn empty_values_no_enabled_message() {
    let rig = Rig::new();
    let result = rig.run().expect("G6: ok");
    assert!(result.is_empty(), "G6: empty");
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: No enabled Zen mods.".to_string()],
        "G6: empty object domain"
    );
}

/// G7: the reject leg — the values seam Err PROPAGATES (the `?` —
/// NO catch in the port; the async-reject mirror, §9); the warn/
/// info legs are NOT reached (P1.7).
#[test]
fn reject_propagates_without_catch() {
    let mut rig = Rig::new();
    rig.reject = Some("getMods failed".to_string());
    let result = rig.run();
    assert_eq!(
        result.err(),
        Some("getMods failed".to_string()),
        "G7: reject rides (propagation — no catch)"
    );
    assert!(
        rig.warns.borrow().is_empty(),
        "G7: warn NOT reached on reject"
    );
    assert!(rig.infos.borrow().is_empty(), "G7: info NOT reached");
}

/// G8: the order + the identity — the warn AFTER the filter/join;
/// the return IS the filtered array (the filter keeps the element
/// references; P1.8) + the single-mod message (no comma).
#[test]
fn warn_after_filter_and_identity_return() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![map_input("solo", Some("Solo"), Some(true))];
    let result = rig.run().expect("G8: ok");
    assert_eq!(result[0].id, "solo", "G8: identity — filter keeps elements");
    assert_eq!(
        rig.warns.borrow().len(),
        1,
        "G8: single warn (order: filter -> join -> warn)"
    );
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Loading enabled Zen mods: Solo.".to_string()],
        "G8: single-mod message"
    );
}

/// G9: the guard FALSE — the info leg is GUARDED (info ONLY on the
/// guard path); the values leg proceeds (P1.2).
#[test]
fn guard_false_no_info() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![map_input("a", Some("A"), Some(true))];
    let _ = rig.run().expect("G9: ok");
    assert!(
        rig.infos.borrow().is_empty(),
        "G9: info ONLY on the guard path"
    );
    assert!(
        *rig.values_called.borrow(),
        "G9: values reached on guard-false"
    );
}

/// G10: the all-names-None domain — the join of two EMPTY elements
/// is «, » — NON-empty, so the LOADING branch rides with the
/// comma-only list (the join-quirk edge; the ternary reads the
/// string, not the mod count).
#[test]
fn all_names_none_comma_only_list() {
    let rig = Rig::new();
    *rig.values.borrow_mut() = vec![
        map_input("a", None, Some(true)),
        map_input("b", None, Some(true)),
    ];
    let result = rig.run().expect("G10: ok");
    assert_eq!(result.len(), 2, "G10: both kept");
    assert_eq!(
        *rig.warns.borrow(),
        vec!["[ZenMods]: Loading enabled Zen mods: , .".to_string()],
        "G10: comma-only list rides the loading branch"
    );
}
