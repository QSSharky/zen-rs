// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `bindingFrom` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:199`
// (Q1303 — size 13): the binding builder — normalize via the
// seam + presence folding + the keycode-ELSE-key precedence +
// toUpperCase.
// Citation: ZenKeyboardShortcuts.sys.mjs:199 — the queue row
// Q1303 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `bindingFromAttributes` (its own
// early-batch binary), `bindingFromLegacy` (its own binary),
// `conflictsEnabled` / `getShortcut` (their own binaries).
// Pins from probe b182_probe.js BF1-BF7/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::{binding_from, CustomKeysBinding};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the names recorded at the normalize seam
/// (Rc — the clones SHARE the one record; the B178 lesson).
type Names = Rc<RefCell<Vec<String>>>;

fn names() -> Names {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam — records the names, answers the fixed string.
fn seam(answer: &'static str, rec: Names) -> impl FnOnce(Vec<String>) -> String {
    move |ns: Vec<String>| {
        rec.borrow_mut().extend(ns);
        answer.to_string()
    }
}

/// The IN-TEST reference — an early-return control-flow model
/// (structurally distinct from the port's match gates).
fn ref_binding_from(
    key: Option<&str>,
    keycode: Option<&str>,
    normalized: &str,
) -> CustomKeysBinding {
    let mut binding = CustomKeysBinding {
        modifiers: None,
        key: None,
        keycode: None,
    };
    if !normalized.is_empty() {
        binding.modifiers = Some(normalized.to_string());
    }
    let kc = keycode.unwrap_or("");
    if !kc.is_empty() {
        binding.keycode = Some(kc.to_uppercase());
        return binding; // the precedence: the key leg NEVER runs
    }
    let k = key.unwrap_or("");
    if !k.is_empty() {
        binding.key = Some(k.to_uppercase());
    }
    binding
}

#[test]
fn unit_modifiers_verbatim_names_recorded() {
    // BF1: the normalized answer passes back VERBATIM (the port
    // does not re-normalize); the names reach the seam
    // VERBATIM (order preserved — the Vec forwards as-is).
    let rec = names();
    let binding = binding_from(
        vec!["Shift".to_string(), "Ctrl".to_string()],
        None,
        None,
        seam("accel,shift", rec.clone()),
    );
    assert_eq!(binding.modifiers.as_deref(), Some("accel,shift"));
    assert_eq!(binding.key, None);
    assert_eq!(binding.keycode, None);
    assert_eq!(*rec.borrow(), vec!["Shift".to_string(), "Ctrl".to_string()]);
}

#[test]
fn unit_keycode_precedence_quirk() {
    // BF2 — the PRECEDENCE quirk (recorded, not fixed): a
    // NON-EMPTY keycode SWALLOWS the key (the JS else-if) —
    // the key field stays ABSENT.
    let binding = binding_from(vec![], Some("b"), Some("KeyA"), |_| String::new());
    assert_eq!(binding.keycode.as_deref(), Some("KEYA"));
    assert_eq!(binding.key, None);
}

#[test]
fn unit_truthy_gates_empty_strings() {
    // BF5/BF6/BF7 — the TRUTHY gates ("" falsy everywhere):
    // an empty normalized answer → modifiers ABSENT; an empty
    // keycode FALLS THROUGH to the key leg; an empty key →
    // key ABSENT.
    let b5 = binding_from(vec!["bogus".to_string()], None, None, |_| String::new());
    assert_eq!(b5.modifiers, None);

    let b6 = binding_from(vec![], Some("b"), Some(""), |_| String::new());
    assert_eq!(b6.key.as_deref(), Some("B"));
    assert_eq!(b6.keycode, None);

    let b7 = binding_from(vec![], Some(""), None, |_| String::new());
    assert_eq!(b7.key, None);
}

#[test]
fn unit_uppercase_exact_literals() {
    // P-T2: the upper-casing is EXACT — «KeyA»→«KEYA»,
    // «shift»→«SHIFT» (ASCII-identical to the JS toUpperCase).
    let rec = names();
    let b = binding_from(vec![], Some("shift"), None, seam("", rec.clone()));
    assert_eq!(b.key.as_deref(), Some("SHIFT"));
    let b2 = binding_from(vec![], None, Some("KeyA"), seam("", rec));
    assert_eq!(b2.keycode.as_deref(), Some("KEYA"));
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // early-return model) across the matrix.
    let cases: Vec<(Option<&str>, Option<&str>, &str)> = vec![
        (None, None, "accel,shift"),
        (Some("b"), None, ""),
        (Some("b"), Some("KeyA"), ""),
        (Some(""), Some(""), "mods"),
        (None, Some("k"), ""),
        (Some("z"), None, "x"),
    ];
    for (key, keycode, normalized) in cases {
        let got = binding_from(vec![], key, keycode, move |_| normalized.to_string());
        assert_eq!(
            got,
            ref_binding_from(key, keycode, normalized),
            "{:?} {:?}",
            key,
            keycode
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL bindings.
    for _ in 0..1000 {
        let rec = names();
        let b = binding_from(
            vec!["Shift".to_string()],
            Some("a"),
            None,
            seam("shift", rec.clone()),
        );
        assert_eq!(
            b,
            CustomKeysBinding {
                modifiers: Some("shift".to_string()),
                key: Some("A".to_string()),
                keycode: None,
            }
        );
    }
}

#[test]
fn security_inputs_are_data() {
    // SECURITY: key/keycode reach the port ONLY as immutable
    // data — an injection-shaped string is upper-cased and
    // carried (never evaluated); the names Vec forwards to the
    // seam verbatim. No panic, no escape.
    let rec = names();
    let b = binding_from(
        vec!["a;b<%".to_string()],
        Some("'; drop--"),
        None,
        seam("", rec.clone()),
    );
    assert_eq!(b.key.as_deref(), Some("'; DROP--"));
    assert_eq!(*rec.borrow(), vec!["a;b<%".to_string()]);
}
