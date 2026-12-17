// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `bindingFromLegacy` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:213`
// (Q1304 — size 6): the legacy destructuring wrapper —
// entries-filter (active truthy, order preserved) + the
// DIRECT `binding_from` delegation.
// Citation: ZenKeyboardShortcuts.sys.mjs:213 — the queue row
// Q1304 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `bindingFrom` (its own binary — the
// delegation TARGET, cross-called below via the full-path
// import), `bindingFromAttributes` (its own early-batch
// binary), `conflictsEnabled` / `getShortcut` (their own
// binaries). Pins from probe b182_probe.js BL1-BL4/P-L/P-T2
// (Node v24 host-language reimplementation; NOT original-
// code runs).
use rewritten_rust::zen::kbs::{binding_from, binding_from_legacy, CustomKeysBinding};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the names recorded at the normalize seam
/// (Rc — the clones SHARE the one record; the B178 lesson).
type Names = Rc<RefCell<Vec<String>>>;

fn names() -> Names {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — an explicit-loop filter model
/// (structurally distinct from the port's filter/map chain).
fn ref_names(modifiers: &[(&str, bool)]) -> Vec<String> {
    let mut out = Vec::new();
    for (name, active) in modifiers {
        if *active {
            out.push(name.to_string());
        }
    }
    out
}

/// The IN-TEST reference — the full legacy pipeline in one
/// explicit pass (structurally distinct from the port's
/// delegation).
fn ref_binding_from_legacy(
    key: Option<&str>,
    keycode: Option<&str>,
    modifiers: &[(&str, bool)],
    normalized: &str,
) -> CustomKeysBinding {
    let names = ref_names(modifiers);
    let mut binding = CustomKeysBinding {
        modifiers: if normalized.is_empty() {
            None
        } else {
            Some(normalized.to_string())
        },
        key: None,
        keycode: None,
    };
    let kc = keycode.unwrap_or("");
    if !kc.is_empty() {
        binding.keycode = Some(kc.to_uppercase());
    } else {
        let k = key.unwrap_or("");
        if !k.is_empty() {
            binding.key = Some(k.to_uppercase());
        }
    }
    binding
}

#[test]
fn unit_filter_active_preserve_order() {
    // BL1 — the filter keeps the ACTIVE pairs and the
    // insertion ORDER (the JS Object.entries order): the
    // names reach the normalize seam as ["shift","alt"] —
    // ctrl (inactive) filtered OUT.
    let rec = names();
    let r = rec.clone();
    let _binding = binding_from_legacy(
        None,
        None,
        &[("shift", true), ("ctrl", false), ("alt", true)],
        move |ns: Vec<String>| {
            r.borrow_mut().extend(ns);
            String::new()
        },
    );
    assert_eq!(*rec.borrow(), vec!["shift".to_string(), "alt".to_string()]);
}

#[test]
fn unit_empty_modifiers_collapse() {
    // BL2 — the `?? {}` collapse: the empty slice (absent
    // modifiers) → the names are EMPTY → the normalized ""
    // gate drops the modifiers field.
    let rec = names();
    let r = rec.clone();
    let binding = binding_from_legacy(Some("k"), None, &[], move |ns: Vec<String>| {
        r.borrow_mut().extend(ns);
        String::new()
    });
    assert!(rec.borrow().is_empty());
    assert_eq!(binding.modifiers, None);
    assert_eq!(binding.key.as_deref(), Some("K"));
}

#[test]
fn unit_delegation_equals_direct_call() {
    // BL3/B178 structural sharing — the legacy wrapper
    // DELEGATES to the binding_from port DIRECTLY: its answer
    // equals a direct binding_from call with the same names.
    fn stub(ns: Vec<String>) -> String {
        let mut known: Vec<String> = ns
            .iter()
            .map(|n| n.trim().to_lowercase())
            .filter(|n| matches!(n.as_str(), "accel" | "meta" | "alt" | "shift"))
            .collect();
        known.sort();
        known.dedup();
        known.join(",")
    }
    let mods = [("shift", true), ("ctrl", false), ("alt", true)];
    let got = binding_from_legacy(Some("b"), None, &mods, stub);
    let want = binding_from(
        vec!["shift".to_string(), "alt".to_string()],
        Some("b"),
        None,
        stub,
    );
    assert_eq!(got, want);
    assert_eq!(got.modifiers.as_deref(), Some("alt,shift"));
    assert_eq!(got.key.as_deref(), Some("B"));
}

#[test]
fn unit_keycode_precedence_forwarded_raw() {
    // BL4 — the key/keycode legs pass through RAW; the
    // binding_from gates own the truthiness + precedence: a
    // non-empty keycode still SWALLOWS the key.
    let binding = binding_from_legacy(Some("b"), Some("KeyA"), &[], |_| String::new());
    assert_eq!(binding.keycode.as_deref(), Some("KEYA"));
    assert_eq!(binding.key, None);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // explicit-loop model) across the matrix.
    let cases: Vec<(&'static [(&str, bool)], Option<&str>, Option<&str>, &str)> = vec![
        (
            &[("shift", true), ("ctrl", false)],
            Some("b"),
            None,
            "shift",
        ),
        (&[], Some("b"), Some("KeyA"), ""),
        (&[("alt", false)], None, None, ""),
        (&[("meta", true)], Some(""), Some(""), "meta"),
    ];
    for (mods, key, keycode, normalized) in cases {
        let got = binding_from_legacy(key, keycode, mods, move |_| normalized.to_string());
        assert_eq!(got, ref_binding_from_legacy(key, keycode, mods, normalized));
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers.
    for _ in 0..1000 {
        let binding =
            binding_from_legacy(Some("k"), None, &[("shift", true), ("ctrl", false)], |_| {
                "shift".to_string()
            });
        assert_eq!(
            binding,
            CustomKeysBinding {
                modifiers: Some("shift".to_string()),
                key: Some("K".to_string()),
                keycode: None,
            }
        );
    }
}

#[test]
fn security_names_are_data() {
    // SECURITY: the modifier names and key reach the port ONLY
    // as immutable data — an injection-shaped name forwards to
    // the seam verbatim (never evaluated); the active flag is
    // a bool (the truthiness model — no string surface).
    let rec = names();
    let r = rec.clone();
    let _binding = binding_from_legacy(
        Some("'; drop--"),
        None,
        &[("a;b<%", true)],
        move |ns: Vec<String>| {
            r.borrow_mut().extend(ns);
            String::new()
        },
    );
    assert_eq!(*rec.borrow(), vec!["a;b<%".to_string()]);
}
