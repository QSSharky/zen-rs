// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#isActivationKeyPressed(event,
// activationMethod)` — `src/zen/glance/ZenGlanceManager.mjs:1963`
// (Q1291 — size 14 — PURE bool, no legs): the platform ternary
// («macosx» → «meta», else «ctrl») + the split(+)/trim/toLowerCase
// + the «accel» substitution + the Set insertion-order dedup + the
// modifiers validation + the every-match. Citation:
// ZenGlanceManager.mjs:1963 — the queue row Q1291 (own line, exact,
// no range). Pins from probe b225_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::is_activation_key_pressed;

/// The IN-TEST reference — the predicate (mirrors the probe: the
/// accel substitution + the dedup + the validation + the
/// every-match).
fn ref_iakp(platform: &str, method: &str, ctrl: bool, alt: bool, shift: bool, meta: bool) -> bool {
    let accel = if platform == "macosx" { "meta" } else { "ctrl" };
    let mut wanted: Vec<String> = Vec::new();
    for raw in method.split('+') {
        let key = raw.trim().to_lowercase();
        let candidate = if key == "accel" {
            accel.to_string()
        } else {
            key
        };
        if !wanted.iter().any(|k| *k == candidate) {
            wanted.push(candidate);
        }
    }
    const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];
    for key in &wanted {
        if !MODIFIERS.contains(&key.as_str()) {
            return false;
        }
    }
    MODIFIERS.iter().all(|key| {
        let pressed = match *key {
            "ctrl" => ctrl,
            "alt" => alt,
            "shift" => shift,
            _ => meta,
        };
        pressed == wanted.iter().any(|k| k == key)
    })
}

#[test]
fn unit_reference_shift_only() {
    // P5: the reference shift-only match (the basic true path).
    let result = is_activation_key_pressed("linux", "shift", false, false, true, false);
    assert!(result);
    assert!(ref_iakp("linux", "shift", false, false, true, false));
}

#[test]
fn platform_metasub() {
    // P5: the macosx platform — «accel» → «meta» (the ternary);
    // meta pressed → true.
    assert!(is_activation_key_pressed(
        "macosx", "accel", false, false, false, true
    ));
    // The same «accel» on linux → «ctrl» — meta pressed → FALSE
    // (the ctrl flag required).
    assert!(!is_activation_key_pressed(
        "linux", "accel", false, false, false, true
    ));
}

#[test]
fn platform_ctrl() {
    // P5: the linux platform — «accel» → «ctrl»; ctrl pressed →
    // true; the other flags must be ABSENT (the every-match).
    assert!(is_activation_key_pressed(
        "linux", "accel", true, false, false, false
    ));
    assert!(!is_activation_key_pressed(
        "linux", "accel", true, true, false, false
    ));
}

#[test]
fn validation_corners() {
    // P5: the unknown-key validation — «bogus» → false; the empty
    // string → split gives [""] → false (the probe P5 witnesses).
    assert!(!is_activation_key_pressed(
        "linux", "bogus", false, false, true, false
    ));
    assert!(!is_activation_key_pressed(
        "linux", "", false, false, true, false
    ));
}

#[test]
fn trim_lowercase_dedup() {
    // P5: the trim+lowercase normalization — « SHIFT » → shift;
    // «shift+shift» → the Set dedup → {shift} (the insertion-order
    // dedup — the B222 name-set precedent).
    assert!(is_activation_key_pressed(
        "linux", " SHIFT ", false, false, true, false
    ));
    assert!(is_activation_key_pressed(
        "linux",
        "shift+shift",
        false,
        false,
        true,
        false
    ));
}

#[test]
fn multi_key_match() {
    // P5: the multi-key method — «ctrl+shift»: both pressed →
    // true; one missing → false (the every-match over ALL
    // modifiers).
    assert!(is_activation_key_pressed(
        "linux",
        "ctrl+shift",
        true,
        false,
        true,
        false
    ));
    assert!(!is_activation_key_pressed(
        "linux",
        "ctrl+shift",
        true,
        false,
        false,
        false
    ));
}

#[test]
fn mismatch_corners() {
    // P5: the mismatch corners — the required key NOT pressed →
    // false; an EXTRA pressed key → false (the every-match is
    // exact equality, not a subset).
    assert!(!is_activation_key_pressed(
        "linux", "shift", false, false, false, false
    ));
    assert!(!is_activation_key_pressed(
        "linux", "shift", false, false, true, true
    ));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the basic shift match ALWAYS true; the
    // mismatch corner ALWAYS false (no drift).
    for i in 0..1000u64 {
        let result = is_activation_key_pressed("linux", "shift", false, false, true, false);
        assert!(result, "iteration {i}");
        let mismatch = is_activation_key_pressed("linux", "shift", false, false, false, false);
        assert!(!mismatch, "iteration {i}");
        // The reference cross-check (the in-test model agrees).
        assert_eq!(
            result,
            ref_iakp("linux", "shift", false, false, true, false),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // Long activation strings (the split/trim stable); the unknown
    // key deep inside → false.
    let long = format!("shift+{}bogus", "a".repeat(1000));
    assert!(!is_activation_key_pressed(
        "linux", &long, false, false, true, false
    ));
    // Empty platform → the else branch («ctrl») — the «accel» →
    // ctrl (the ternary default).
    assert!(is_activation_key_pressed(
        "", "accel", true, false, false, false
    ));
    // The macosx-looking non-exact platform — «macos » (trailing
    // space) ≠ «macosx» → ctrl (the EXACT == mirror).
    assert!(!is_activation_key_pressed(
        "macos ", "accel", false, false, false, true
    ));
}
