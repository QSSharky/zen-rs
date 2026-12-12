// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{library_progress, ZenLibrary};

/// Build the instance carrier with a distinct observed member value (the
/// `id` tag stands for the receiver identity — the unit reads no member;
/// model-level carrier, recorded).
fn library(tag: &str) -> ZenLibrary {
    let mut lib = ZenLibrary::new();
    lib.id = tag.to_string();
    lib
}

#[test]
fn unit_some_instance_reads_progress_once() {
    // Observed contract (`ZenLibrary.mjs:191-193`): with an instance, the
    // `openProgress` getter (Q1048, host side at the seam) is read exactly
    // once and its number comes back wrapped.
    let mut fired: u64 = 0;
    let lib = library("a");
    let result = library_progress(Some(&lib), |_| {
        fired += 1;
        0.7
    });
    assert_eq!(result, Some(0.7));
    assert_eq!(fired, 1);
}

#[test]
fn unit_none_instance_short_circuits() {
    // `?.` fold: `getInstance()` returning null/undefined (no
    // `zen-library` element, `:52-55`) yields `None` without reading
    // `openProgress` — the seam never fires.
    let mut fired: u64 = 0;
    let result = library_progress(None, |_| {
        fired += 1;
        0.5
    });
    assert_eq!(result, None);
    assert_eq!(fired, 0);
}

#[test]
fn edge_f64_domain_passthrough_bit_exact() {
    // The unit compares nothing: every JS number the seam returns comes
    // back bit-exactly (`f64` is the exact fold of the JS number; the
    // `> 0.001` consumer comparison is host side).
    for value in [
        0.0_f64,
        1.0,
        -0.0,
        f64::MIN,
        f64::MAX,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.001,
        -1.5,
    ] {
        let lib = library("t");
        let result = library_progress(Some(&lib), move |_| value);
        assert_eq!(
            result.map(f64::to_bits),
            Some(value.to_bits()),
            "value={value:?}"
        );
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
    let ra = library_progress(Some(&a), |lib| {
        seen_a = Some(lib.id.clone());
        0.0
    });
    let rb = library_progress(Some(&b), |lib| {
        seen_b = Some(lib.id.clone());
        1.0
    });
    assert_eq!(seen_a.as_deref(), Some("left"));
    assert_eq!(seen_b.as_deref(), Some("right"));
    assert_eq!(ra, Some(0.0));
    assert_eq!(rb, Some(1.0));
}

#[test]
fn behavioral_reference_if_let_matches() {
    // Independent reference model (distinct code path: an `if let` chain
    // instead of the unit's `Option::map`), over both instance states.
    let reference = |instance: Option<&ZenLibrary>| -> Option<f64> {
        if let Some(l) = instance {
            Some(l.id.chars().count() as f64)
        } else {
            None
        }
    };
    for instance in [Some(library("ref")), None] {
        let unit = library_progress(instance.as_ref(), |l| l.id.chars().count() as f64);
        assert_eq!(unit, reference(instance.as_ref()));
    }
}

#[test]
fn security_inert_payload_carrier_ids_inert() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — they sit in the carrier's `id`; the seam derives a
    // number from the payload's length only. Nothing parses the payload
    // (no DOM, no command execution, no panic); the `Option` shape pins
    // the `undefined` side.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let lib = library(payload);
        let result = library_progress(Some(&lib), |l| l.id.chars().count() as f64);
        assert_eq!(
            result,
            Some(payload.chars().count() as f64),
            "payload={payload:?}"
        );
    }
}
