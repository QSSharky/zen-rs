// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `normalizeModifiers` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:162`
// (Q1302 — size 28): the platform-conditional Set
// normalization — always a string.
// Citation: ZenKeyboardShortcuts.sys.mjs:162 — the queue row
// Q1302 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `sameBinding` (its own B184 binary —
// the consumer), `bindingFrom` / `bindingFromLegacy` (their
// own B182 binaries), `getConflict` / `setConflict` /
// `applyDefaultConflicts` (their own B183 binaries). Pins
// from probe b184_probe.js NM1-NM9/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::normalize_modifiers;

/// The IN-TEST reference — a BTreeSet model (sorted+unique by
/// construction — structurally distinct from the port's
/// collect-then-sort-then-dedup).
fn ref_normalize(names: &[&str], platform: &str) -> String {
    let is_mac = platform == "macosx";
    let mut set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for n in names {
        let l = n.trim().to_lowercase();
        match l.as_str() {
            "ctrl" | "control" => {
                set.insert(if is_mac { "control" } else { "accel" }.to_string());
            }
            "accel" => {
                set.insert("accel".to_string());
            }
            "meta" => {
                if is_mac {
                    set.insert("accel".to_string());
                } else if platform != "win" {
                    set.insert("meta".to_string());
                }
            }
            "alt" => {
                set.insert("alt".to_string());
            }
            "shift" => {
                set.insert("shift".to_string());
            }
            _ => {}
        }
    }
    set.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(",")
}

#[test]
fn unit_platform_branches() {
    // NM1/NM2/NM3: the platform-conditional legs — ctrl+shift
    // non-mac → "accel,shift"; mac: ctrl→control, meta→accel;
    // win: meta DROPPED (""); linux: meta→meta.
    assert_eq!(
        normalize_modifiers(&["ctrl", "shift"], "linux"),
        "accel,shift"
    );
    assert_eq!(normalize_modifiers(&["ctrl"], "macosx"), "control");
    assert_eq!(normalize_modifiers(&["meta"], "macosx"), "accel");
    assert_eq!(normalize_modifiers(&["meta"], "win"), "");
    assert_eq!(normalize_modifiers(&["meta"], "linux"), "meta");
}

#[test]
fn unit_trim_lowercase_and_exact_platform() {
    // NM4/P-T2: trim+lowercase per name; the platform
    // comparison is EXACT == (case-sensitive, no trim —
    // "Macosx"/"macosx " read as NON-mac).
    assert_eq!(normalize_modifiers(&[" Ctrl "], "linux"), "accel");
    assert_eq!(normalize_modifiers(&["CTRL"], "linux"), "accel");
    assert_eq!(normalize_modifiers(&["ctrl"], "Macosx"), "accel");
    assert_eq!(normalize_modifiers(&["ctrl"], "macosx "), "accel");
    assert_eq!(normalize_modifiers(&["ctrl"], "macosx"), "control");
}

#[test]
fn unit_dedup_and_sort() {
    // NM5/NM9: the Set dedup (ctrl+control+ctrl → ONE accel)
    // and the SORT (the answer is sorted, NOT insertion
    // order).
    assert_eq!(
        normalize_modifiers(&["ctrl", "control", "ctrl"], "linux"),
        "accel"
    );
    assert_eq!(
        normalize_modifiers(&["shift", "ctrl", "meta"], "linux"),
        "accel,meta,shift"
    );
    assert_eq!(normalize_modifiers(&["shift", "alt"], "linux"), "alt,shift");
}

#[test]
fn unit_unknown_and_empty_dropped() {
    // NM6/NM7/NM8: unknown names DROPPED (the switch has no
    // default); the empty answer is ""; accel/alt/shift
    // survive on every platform.
    assert_eq!(normalize_modifiers(&["bogus", "shift"], "linux"), "shift");
    assert_eq!(normalize_modifiers(&[], "linux"), "");
    for p in ["linux", "macosx", "win"] {
        assert_eq!(normalize_modifiers(&["accel"], p), "accel");
        assert_eq!(normalize_modifiers(&["ALT", "Shift"], p), "alt,shift");
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the BTreeSet
    // model) across the platform × names matrix.
    let platforms = ["linux", "macosx", "win", "Macosx", ""];
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["ctrl"],
        vec!["meta"],
        vec!["ctrl", "shift"],
        vec!["shift", "ctrl", "meta"],
        vec!["ctrl", "control", "ctrl"],
        vec!["bogus"],
        vec!["ALT", "Shift", "accel"],
    ];
    for p in platforms {
        for names in &cases {
            assert_eq!(
                normalize_modifiers(names, p),
                ref_normalize(names, p),
                "{:?} on {p:?}",
                names
            );
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers (the port
    // is stateless; the JS Set semantics hold).
    for _ in 0..1000 {
        assert_eq!(
            normalize_modifiers(&["ctrl", "meta"], "linux"),
            "accel,meta"
        );
        assert_eq!(normalize_modifiers(&["meta"], "win"), "");
        assert_eq!(normalize_modifiers(&["ctrl"], "macosx"), "control");
    }
}

#[test]
fn security_names_are_data() {
    // SECURITY: the names reach the port ONLY as immutable
    // data — an injection-shaped name is NOT a member (dropped
    // by the switch), never evaluated; the platform is data
    // too (exact == — no coercion). No panic, no escape.
    assert_eq!(
        normalize_modifiers(&["'; drop--", "<script>", "shift"], "linux"),
        "shift"
    );
    assert_eq!(normalize_modifiers(&["ctrl"], "'; drop--"), "accel");
}
