// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{library_on_right, ZenLibrary};

/// Build the instance carrier with a distinct observed member value (the
/// `id` tag stands for the receiver identity — the unit reads no member;
/// model-level carrier, recorded).
fn library(tag: &str) -> ZenLibrary {
    let mut lib = ZenLibrary::new();
    lib.id = tag.to_string();
    lib
}

#[test]
fn unit_some_instance_reads_flag_once() {
    // Observed contract (`ZenLibrary.mjs:195-197`): with an instance, the
    // private `#libraryOnRight` getter (Q1051, host state
    // `gZenVerticalTabsManager._prefsRightSide` behind the seam) is read
    // exactly once and its boolean comes back wrapped.
    let mut fired: u64 = 0;
    let lib = library("a");
    let result = library_on_right(Some(&lib), |_| {
        fired += 1;
        true
    });
    assert_eq!(result, Some(true));
    assert_eq!(fired, 1);
}

#[test]
fn unit_none_instance_short_circuits() {
    // `?.` fold: `getInstance()` returning null/undefined (no
    // `zen-library` element, `:52-55`) yields `None` without reading the
    // private getter — the seam never fires.
    let mut fired: u64 = 0;
    let result = library_on_right(None, |_| {
        fired += 1;
        false
    });
    assert_eq!(result, None);
    assert_eq!(fired, 0);
}

#[test]
fn edge_bool_domain_exact_no_fold() {
    // The domain is exactly `true`/`false` (the pref getter's domain,
    // default `false`); both values pass through as-is — the unit folds
    // nothing into the boolean.
    for value in [true, false] {
        let lib = library("t");
        let result = library_on_right(Some(&lib), move |_| value);
        assert_eq!(result, Some(value), "value={value:?}");
    }
}

#[test]
fn edge_seam_receives_the_instance() {
    // The seam receives exactly the injected instance (receiver identity
    // via the `id` tag) — no swap, no re-query.
    let a = library("left");
    let b = library("right");
    let mut seen_a: Option<String> = None;
    let mut seen_b: Option<String> = None;
    let ra = library_on_right(Some(&a), |lib| {
        seen_a = Some(lib.id.clone());
        true
    });
    let rb = library_on_right(Some(&b), |lib| {
        seen_b = Some(lib.id.clone());
        false
    });
    assert_eq!(seen_a.as_deref(), Some("left"));
    assert_eq!(seen_b.as_deref(), Some("right"));
    assert_eq!(ra, Some(true));
    assert_eq!(rb, Some(false));
}

#[test]
fn behavioral_reference_if_let_matches() {
    // Independent reference model (distinct code path: an `if let` chain
    // instead of the unit's `Option::map`), over both instance states.
    let reference = |instance: Option<&ZenLibrary>| -> Option<bool> {
        if let Some(l) = instance {
            Some(!l.id.is_empty())
        } else {
            None
        }
    };
    for instance in [Some(library("ref")), None] {
        let unit = library_on_right(instance.as_ref(), |l| !l.id.is_empty());
        assert_eq!(unit, reference(instance.as_ref()));
    }
}

#[test]
fn security_inert_payload_carrier_ids_inert() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — they sit in the carrier's `id`; the seam derives the
    // boolean from emptiness only. Nothing parses the payload (no DOM, no
    // command execution, no panic); the `Option` shape pins the
    // `undefined` side.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let lib = library(payload);
        let result = library_on_right(Some(&lib), |l| !l.id.is_empty());
        assert_eq!(result, Some(true), "payload={payload:?}");
        let empty = library("");
        let result_empty = library_on_right(Some(&empty), |l| !l.id.is_empty());
        assert_eq!(result_empty, Some(false), "payload={payload:?}");
    }
}
