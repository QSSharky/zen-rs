// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::key;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_returns_dia() {
    // The original body: `static get key() { return "dia"; }` — the
    // registry key of the Dia migrator, verbatim.
    assert_eq!(key(), "dia");
}

#[test]
fn unit_key_is_lowercase_word() {
    // The registry uses the key as a Map address
    // (`gMigrators.set(migratorClass.key, ...)`, engine
    // MigrationUtils `:406`); the observed value is the lowercase word
    // "dia" — no uppercase, no whitespace, no separators.
    assert_eq!(key(), "dia");
    assert!(key().bytes().all(|b| b.is_ascii_lowercase()));
}

#[test]
fn domain_no_parameters_single_point() {
    // The getter takes no receiver state and no arguments: the domain
    // is a single point. The oracle below is the literal observed
    // string, independent of the port body.
    let oracle = "dia";
    for _ in 0..16 {
        assert_eq!(key(), oracle);
    }
}

#[test]
fn edge_constant_no_side_effects() {
    // Boundary: a constant getter has no state to boundary — no
    // mutation, no allocation beyond the static literal, and the
    // returned reference is stable across calls (same address).
    let a = key();
    let b = key();
    assert!(std::ptr::eq(a, b));
    assert_eq!(a.len(), 3);
}

#[test]
fn purity_repeats_agree() {
    // No hidden state: repeated calls agree, and interleaving other
    // operations cannot change the result (nothing is stored).
    for _ in 0..3 {
        assert_eq!(key(), "dia");
        let _ = key().len();
        assert_eq!(key(), "dia");
    }
}

#[test]
fn family_registry_routing_oracle() {
    // Measured family: one definition position (:195,
    // DiaProfileMigrator — the only `static get key` in the file;
    // ArcProfileMigrator `:96` defines none and inherits its key).
    // Consumers: `engine/browser/components/migration/MigrationUtils.sys.mjs`
    // `:399`-`:406` (`gMigrators.set(migratorClass.key, ...)` behind a
    // duplicate-key guard) and `:420`-`:427` (file-migrator map). The
    // oracle below models the registry routing independently: the key
    // is the map address and duplicates are rejected.
    fn oracle_register<'a>(map: &mut Vec<(&'a str, &'a str)>, entry_key: &'static str) -> bool {
        if map.iter().any(|(k, _)| *k == entry_key) {
            false // duplicate → "Not registering."
        } else {
            map.push((entry_key, "DiaProfileMigrator"));
            true
        }
    }
    let mut map = Vec::new();
    assert!(oracle_register(&mut map, key()));
    assert!(!oracle_register(&mut map, key())); // duplicate "dia" rejected
    assert_eq!(map[0].0, "dia");
}

#[test]
fn security_total_constant_never_unwinds() {
    // Totality: the getter has no input and no seam — it cannot panic
    // for any call; catch_unwind always succeeds (the original static
    // getter has no try/catch either).
    let result = catch_unwind(AssertUnwindSafe(|| key()));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "dia");
}
