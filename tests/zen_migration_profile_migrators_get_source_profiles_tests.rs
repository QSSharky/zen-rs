// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::get_source_profiles;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;

// Probe b261_probe.js 28/28 (pins S1-S7) — Node ground truth with
// mocked super.getSourceProfiles() result + lazy.l10n.formatValue
// (catch -> null pre-resolved). The Value-level shape mirrors the
// Array.isArray gate :34 IN the port.

#[test]
fn unit_non_array_super_returns_as_is() {
    // :34 `!Array.isArray(profiles)` — the non-array leg: the super
    // result returns AS-IS and the l10n seam NEVER runs (probe S1).
    let counter = Rc::new(RefCell::new(0usize));
    let result = get_source_profiles(&json!(42), |_| {
        *counter.borrow_mut() += 1;
        Some("L".to_string())
    });
    assert_eq!(result, json!(42));
    assert_eq!(*counter.borrow(), 0);
}

#[test]
fn unit_empty_array_returns_as_is() {
    // :34-35 — the length<2 leg with an empty array: as-is, the l10n
    // seam unrun (probe S2).
    let counter = Rc::new(RefCell::new(0usize));
    let result = get_source_profiles(&json!([]), |_| {
        *counter.borrow_mut() += 1;
        Some("L".to_string())
    });
    assert_eq!(result, json!([]));
    assert_eq!(*counter.borrow(), 0);
}

#[test]
fn unit_one_element_array_returns_as_is() {
    // :34-35 — a ONE-element array fails the length<2 gate: as-is,
    // the l10n seam unrun (probe S3).
    let counter = Rc::new(RefCell::new(0usize));
    let one = json!([{ "id": "a" }]);
    let result = get_source_profiles(&one, |_| {
        *counter.borrow_mut() += 1;
        Some("L".to_string())
    });
    assert_eq!(result, one);
    assert_eq!(*counter.borrow(), 0);
}

#[test]
fn unit_golden_prepend_two_profiles_with_label() {
    // :40-43 — the golden prepend: the all-profiles entry PREPENDED,
    // the two profiles spread after it IN ORDER (probe S4 — Value
    // golden + compact string golden).
    let result = get_source_profiles(&json!([{ "id": "a" }, { "id": "b" }]), |_| {
        Some("L".to_string())
    });
    assert_eq!(
        result,
        json!([
            { "id": "zen-all-profiles", "name": "L" },
            { "id": "a" },
            { "id": "b" },
        ])
    );
    assert_eq!(
        serde_json::to_string(&result).expect("serialize"),
        "[{\"id\":\"zen-all-profiles\",\"name\":\"L\"},{\"id\":\"a\"},{\"id\":\"b\"}]"
    );
}

#[test]
fn unit_catch_null_label_falls_back_verbatim() {
    // :37-41 — the l10n catch leg (None) falls back to the VERBATIM
    // "All profiles" (probe S5 — string golden).
    let result = get_source_profiles(&json!([{ "id": "a" }, { "id": "b" }]), |_| None);
    assert_eq!(
        serde_json::to_string(&result).expect("serialize"),
        "[{\"id\":\"zen-all-profiles\",\"name\":\"All profiles\"},{\"id\":\"a\"},{\"id\":\"b\"}]"
    );
}

#[test]
fn unit_falsy_label_mirror_empty_falls_back_zero_kept() {
    // :41 `name || "All profiles"` — the falsy mirror (B359 A8):
    // "" falls back; "0" is TRUTHY and stays (probe S6 — both string
    // goldens).
    let two = json!([{ "id": "a" }, { "id": "b" }]);
    let empty = get_source_profiles(&two, |_| Some(String::new()));
    assert_eq!(
        serde_json::to_string(&empty).expect("serialize"),
        "[{\"id\":\"zen-all-profiles\",\"name\":\"All profiles\"},{\"id\":\"a\"},{\"id\":\"b\"}]"
    );
    let zero = get_source_profiles(&two, |_| Some("0".to_string()));
    assert_eq!(
        serde_json::to_string(&zero).expect("serialize"),
        "[{\"id\":\"zen-all-profiles\",\"name\":\"0\"},{\"id\":\"a\"},{\"id\":\"b\"}]"
    );
}

#[test]
fn unit_l10n_id_verbatim_and_spread_order() {
    // :38 — the seam receives the VERBATIM label id; :42 — the
    // spread keeps the profiles IN ORDER with content intact (probe
    // S7).
    let seen = Rc::new(RefCell::new(Vec::new()));
    let result = get_source_profiles(
        &json!([{ "id": "a", "n": 1 }, { "id": "b", "n": 2 }]),
        |id: &'static str| {
            seen.borrow_mut().push(id.to_string());
            Some("L".to_string())
        },
    );
    assert_eq!(
        *seen.borrow(),
        vec!["migration-zen-all-profiles-label".to_string()]
    );
    assert_eq!(result.as_array().map_or(0, Vec::len), 3);
    assert_eq!(result[1], json!({ "id": "a", "n": 1 }));
    assert_eq!(result[2], json!({ "id": "b", "n": 2 }));
}
