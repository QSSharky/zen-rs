// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{update_pref, ZenMods};
use std::path::PathBuf;

#[test]
fn unit_returns_updated_value_observer() {
    // Observed contract (`ZenMods.mjs:412-414`): the getter body
    // returns the constant "zen.mods.updated-value-observer" — the
    // pref name the mod manager coordinates stylesheet rebuilds on,
    // verbatim.
    assert_eq!(update_pref(), "zen.mods.updated-value-observer");
}

#[test]
fn unit_pref_is_dotted_namespace_ascii() {
    // Observed shape: lowercase words in the dot-separated `zen.mods`
    // namespace, the role word hyphenated and ending with "observer" —
    // no uppercase, no whitespace, no separators other than dots and
    // hyphens.
    let value = update_pref();
    let parts: Vec<&str> = value.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0], "zen");
    assert_eq!(parts[1], "mods");
    assert!(value
        .chars()
        .all(|c| c.is_ascii_lowercase() || c == '.' || c == '-'));
    assert!(value.ends_with("observer"));
}

#[test]
fn unit_pref_length_is_measured_31() {
    // Measured during the observation pass (inline python3 len()):
    // the string is exactly 31 characters — a char-count witness
    // distinct from string equality.
    assert_eq!(update_pref().chars().count(), 31);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The getter is a constant identity: the independent reference is
    // the literal itself; every read must yield the same string (the
    // observers re-read the getter at `ZenMods.mjs:518`/`:523`/`:631-632`
    // and `zen-settings.js:36`/`:40` — repeated reads carry no state).
    const REFERENCE: &str = "zen.mods.updated-value-observer";
    for _ in 0..64 {
        assert_eq!(update_pref(), REFERENCE);
    }
}

#[test]
fn purity_carrier_field_is_separate_state() {
    // The free function reads no carrier state: the struct field
    // `update_pref` (host-supplied String, `lib.rs:13`) can hold any
    // value while the getter's constant stays put — different
    // namespaces, no collision.
    let mut carrier = ZenMods::new(
        PathBuf::from("/data/zen-themes.json"),
        PathBuf::from("/root/chrome/zen-themes"),
        "host-side-mutated".to_string(),
    );
    assert_eq!(carrier.update_pref, "host-side-mutated");
    carrier.update_pref = "another-value".to_string();
    assert_eq!(update_pref(), "zen.mods.updated-value-observer");
    assert_eq!(carrier.update_pref, "another-value");
}

#[test]
fn security_constant_has_no_injection_surface() {
    // The getter takes no input and interpolates nothing: the value
    // cannot carry payloads. Inert probes: no format specifiers, no
    // newlines or NULs, no path separators — the value is a pref name,
    // never a path.
    let value = update_pref();
    assert!(!value.contains('%'));
    assert!(!value.contains('{'));
    assert!(!value.contains('}'));
    assert!(!value.contains('\n'));
    assert!(!value.contains('\0'));
    assert!(!value.contains('/'));
    assert!(!value.contains('\\'));
}

#[test]
fn family_sibling_prefs_are_distinct() {
    // Measured sibling strings: "zen.themes.disable-all" (the
    // disable-all channel, `ZenMods.mjs:519` — the pref the
    // handleDisableMods unit observes) and near-miss mutations of this
    // unit's constant. The unit must not be confused with any of them.
    let value = update_pref();
    assert_ne!(value, "zen.themes.disable-all");
    assert_ne!(value, "zen.mods.updated-value-observer ");
    assert_ne!(value, "zen.mods.updated_value_observer");
    assert_ne!(value, "zen.mods.update-value-observer");
    assert_ne!(value, "zen.mods.updated-value-observers");
    assert_ne!(value, "zen.theme.updated-value-observer");
}
