// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sameBinding` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:224`
// (Q1306 — size 8): the three-way AND comparison.
// Citation: ZenKeyboardShortcuts.sys.mjs:224 — the queue row
// Q1306 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `normalizeModifiers` (its own B184
// binary — the delegation TARGET), `bindingFrom` /
// `bindingFromLegacy` (their own B182 binaries), `getConflict`
// / `setConflict` / `applyDefaultConflicts` (their own B183
// binaries). Pins from probe b184_probe.js SB1-SB6/P-L/P-T2
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::kbs::{normalize_modifiers, same_binding, CustomKeysBinding};

/// The IN-TEST reference — a fn item (NOT a closure — the
/// B182/E0597 class: a closure cannot tie the input/output
/// lifetimes; a fn item elides them correctly).
fn ref_split(m: Option<&str>) -> Vec<&str> {
    match m {
        Some(s) => s.split(',').collect(),
        None => Vec::new(),
    }
}

/// The IN-TEST reference — the single-pass model over the
/// SIBLING port `normalize_modifiers` (structurally distinct:
/// one combined pipeline vs the port's three && legs).
fn ref_same_binding(a: &CustomKeysBinding, b: &CustomKeysBinding, platform: &str) -> bool {
    let mods_equal = normalize_modifiers(&ref_split(a.modifiers.as_deref()), platform)
        == normalize_modifiers(&ref_split(b.modifiers.as_deref()), platform);
    let key_equal = a.key.as_deref().unwrap_or("").to_uppercase()
        == b.key.as_deref().unwrap_or("").to_uppercase();
    let keycode_equal = a.keycode.as_deref().unwrap_or("").to_uppercase()
        == b.keycode.as_deref().unwrap_or("").to_uppercase();
    mods_equal && key_equal && keycode_equal
}

fn binding(modifiers: Option<&str>, key: Option<&str>, keycode: Option<&str>) -> CustomKeysBinding {
    CustomKeysBinding {
        modifiers: modifiers.map(str::to_string),
        key: key.map(str::to_string),
        keycode: keycode.map(str::to_string),
    }
}

#[test]
fn unit_identical_and_order_insensitive() {
    // SB1/SB2: identical bindings compare true; the modifiers
    // leg is ORDER-INSENSITIVE (the normalize sort — "ctrl,
    // shift" ≡ "shift,ctrl" → "accel,shift").
    let platform = "linux";
    let a = binding(Some("ctrl"), Some("b"), Some("KeyB"));
    assert!(same_binding(&a, &a, platform));
    let b = binding(Some("ctrl,shift"), None, None);
    let c = binding(Some("shift,ctrl"), None, None);
    assert!(same_binding(&b, &c, platform));
    assert_eq!(
        normalize_modifiers(&["ctrl", "shift"], platform),
        "accel,shift"
    );
}

#[test]
fn unit_case_insensitive_key_and_keycode() {
    // SB3: the key/keycode legs are CASE-INSENSITIVE (the
    // toUpperCase on both sides — "b" ≡ "B").
    let platform = "linux";
    assert!(same_binding(
        &binding(None, Some("b"), None),
        &binding(None, Some("B"), None),
        platform
    ));
    assert!(same_binding(
        &binding(None, None, Some("KeyA")),
        &binding(None, None, Some("keya")),
        platform
    ));
}

#[test]
fn unit_differing_legs_false() {
    // SB4/SB5: a differing leg decides false — modifiers
    // ("ctrl" vs "alt"), key ("b" vs "c"), keycode
    // ("KeyA" vs "KeyB").
    let platform = "linux";
    assert!(!same_binding(
        &binding(Some("ctrl"), Some("b"), None),
        &binding(Some("alt"), Some("b"), None),
        platform
    ));
    assert!(!same_binding(
        &binding(None, Some("b"), None),
        &binding(None, Some("c"), None),
        platform
    ));
    assert!(!same_binding(
        &binding(None, None, Some("KeyA")),
        &binding(None, None, Some("KeyB")),
        platform
    ));
}

#[test]
fn unit_absent_modifiers_collapse() {
    // SB6 — the `?? []` quirk (recorded, not fixed): ABSENT
    // modifiers (None) ≡ EMPTY string (Some("")) — both
    // normalize to "" (the port's split_modifiers models the
    // original `modifiers?.split(",") ?? []` exactly).
    let platform = "linux";
    assert!(same_binding(
        &binding(None, Some("b"), None),
        &binding(Some(""), Some("b"), None),
        platform
    ));
    assert!(same_binding(
        &binding(None, None, None),
        &binding(Some("bogus"), None, None),
        platform
    )); // "bogus" normalizes to "" too
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the single-pass
    // model) across the matrix — INCLUDING the platform leg
    // (mac: ctrl ≡ control; win: meta dropped).
    let cases: Vec<(CustomKeysBinding, CustomKeysBinding)> = vec![
        (
            binding(Some("ctrl,meta"), Some("a"), Some("KeyA")),
            binding(Some("meta,ctrl"), Some("A"), Some("keya")),
        ),
        (
            binding(Some("ctrl"), None, None),
            binding(Some("alt"), None, None),
        ),
        (
            binding(None, Some("z"), None),
            binding(Some(""), Some("Z"), None),
        ),
    ];
    for platform in ["linux", "macosx", "win"] {
        for (a, b) in &cases {
            assert_eq!(
                same_binding(a, b, platform),
                ref_same_binding(a, b, platform),
                "{platform:?}"
            );
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers (the port
    // is stateless).
    let platform = "linux";
    let a = binding(Some("ctrl,shift"), Some("b"), None);
    let b = binding(Some("shift,ctrl"), Some("B"), None);
    for _ in 0..1000 {
        assert!(same_binding(&a, &b, platform));
        assert!(!same_binding(
            &a,
            &binding(Some("alt"), Some("b"), None),
            platform
        ));
    }
}

#[test]
fn security_bindings_are_data() {
    // SECURITY: the bindings reach the port ONLY as immutable
    // data — injection-shaped fields are upper-cased / dropped
    // by the normalize switch (never evaluated); the platform
    // is data (exact ==). No panic, no escape.
    let platform = "linux";
    let a = binding(Some("'; drop--"), Some("<script>"), None);
    let b = binding(Some("bogus"), Some("<SCRIPT>"), None);
    assert!(same_binding(&a, &b, platform)); // mods "" ≡ ""; keys "<SCRIPT>" ≡ "<SCRIPT>"
    assert!(!same_binding(
        &a,
        &binding(Some("ctrl"), None, None),
        platform
    ));
}
