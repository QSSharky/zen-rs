// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::toggle_expand;

/// Independent reference for the observed body
/// (`ZenVerticalTabsManager.mjs:45-49`): a pure function of the read value
/// — the flipped value goes to `"zen.view.sidebar-expanded"`, the strict
/// literal `false` to `"zen.view.use-single-toolbar"`, in that order.
fn reference_toggle_expand(old: bool) -> Vec<(String, bool)> {
    vec![
        ("zen.view.sidebar-expanded".to_string(), !old),
        ("zen.view.use-single-toolbar".to_string(), false),
    ]
}

/// Run the unit over an injected pref store; the setter target records the
/// full call log (keys and values, in order).
fn run_toggle_expand(old: bool) -> Vec<(String, bool)> {
    let mut log: Vec<(String, bool)> = Vec::new();
    toggle_expand(|| old, |key, value| log.push((key.to_string(), value)));
    log
}

#[test]
fn unit_flips_read_value_and_writes_both_keys() {
    // Observed contract (`:45-49`): read → invert → write the flipped value
    // to the expanded key, then write `false` to the single-toolbar key.
    assert_eq!(
        run_toggle_expand(true),
        vec![
            ("zen.view.sidebar-expanded".to_string(), false),
            ("zen.view.use-single-toolbar".to_string(), false),
        ]
    );
    assert_eq!(
        run_toggle_expand(false),
        vec![
            ("zen.view.sidebar-expanded".to_string(), true),
            ("zen.view.use-single-toolbar".to_string(), false),
        ]
    );
}

#[test]
fn edge_bool_domain_with_single_read() {
    // The read's carrier is `bool` — the domain is exactly `{true, false}`;
    // both sides are the whole edge domain. The getter is called exactly
    // once per toggle (the `getBoolPref` seam fires once).
    for old in [true, false] {
        let mut reads = 0usize;
        let mut log: Vec<(String, bool)> = Vec::new();
        toggle_expand(
            || {
                reads += 1;
                old
            },
            |key, value| log.push((key.to_string(), value)),
        );
        assert_eq!(reads, 1, "old={old}");
        assert_eq!(log, reference_toggle_expand(old), "old={old}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the read domain against the index-free reference model.
    for old in [true, false] {
        assert_eq!(
            run_toggle_expand(old),
            reference_toggle_expand(old),
            "old={old}"
        );
    }
}

#[test]
fn key_order_and_literal_pins() {
    // Order pin: the expanded key first, the single-toolbar key second.
    // Value pins: the first value is NOT of the read; the second is the
    // strict literal `false` on both read sides (typed bool bindings).
    let log = run_toggle_expand(true);
    let keys: Vec<&str> = log.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(
        keys,
        vec!["zen.view.sidebar-expanded", "zen.view.use-single-toolbar"]
    );
    let values: Vec<bool> = log.iter().map(|(_, value)| *value).collect();
    assert_eq!(values, vec![false, false]);

    let log2 = run_toggle_expand(false);
    let keys2: Vec<&str> = log2.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(
        keys2,
        vec!["zen.view.sidebar-expanded", "zen.view.use-single-toolbar"]
    );
    let values2: Vec<bool> = log2.iter().map(|(_, value)| *value).collect();
    assert_eq!(values2, vec![true, false]);
}

#[test]
fn purity_repeated_toggles_are_independent() {
    // No hidden state: each toggle reads, flips, and writes anew. Repeated
    // calls over the same read value agree; the two read sides give logs
    // that differ in the first value.
    assert_eq!(run_toggle_expand(true), run_toggle_expand(true));
    assert_eq!(run_toggle_expand(false), run_toggle_expand(false));
    let first = run_toggle_expand(true);
    let second = run_toggle_expand(false);
    assert_ne!(first, second);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's inputs are a `bool` and two closure targets
    // (the `Services.prefs` FFI seam); inert strings are not representable
    // at the seams (pinned by the type). The emitted keys are exactly the
    // observed literals and nothing else: the full call log equals the
    // reference on both read sides, so no other key can flow through the
    // setter target. No DOM, no command execution, no panic.
    for old in [true, false] {
        assert_eq!(run_toggle_expand(old), reference_toggle_expand(old));
    }
    // Strict-bool pin on both written values (typed via the value log).
    let log = run_toggle_expand(true);
    let values: Vec<bool> = log.iter().map(|(_, value)| *value).collect();
    assert!(matches!(values.first(), Some(false)));
    assert!(matches!(values.get(1), Some(false)));
}
