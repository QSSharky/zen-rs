// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get name()` —
// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:143`
// (Q3082 — size 3, the urlbar global-actions family quartet).
// Citation: ZenUBActionsProvider.sys.mjs:143 — the queue row Q3082
// (own line, exact). Siblings (name-only — the B169 audit lesson):
// the sidebar provider name getter (Q3110 — "ZenUrlbarProviderSidebar"
// — the CANONICAL collision DEFERRED to a later batch; the scratchpad
// B348 decision records it). Pins from probe b348_probe.js NM1–NM7
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::name;

fn run_name() -> &'static str {
    name()
}

/// The VERBATIM literal (the B227 pin — pinned EXACTLY here).
const PROVIDER_NAME: &str = "ZenUrlbarProviderGlobalActions";

#[test]
fn unit_literal_verbatim() {
    // NM1: the literal VERBATIM (the B227 precedent).
    assert_eq!(run_name(), PROVIDER_NAME);
}

#[test]
fn unit_purity_two_calls() {
    // NM2: purity — two calls answer the same string.
    assert_eq!(run_name(), run_name());
}

#[test]
fn unit_family_contrast_sidebar() {
    // NM3: family-contrast — the SIDEBAR provider name is a
    // DIFFERENT string (the two providers never share the literal;
    // the canonical-name collision is deferred, the values are
    // distinct).
    assert_ne!(run_name(), "ZenUrlbarProviderSidebar");
}

#[test]
fn unit_no_whitespace_trim() {
    // NM4: exact shape — no leading/trailing whitespace (the
    // VERBATIM ride keeps the literal pristine).
    assert_eq!(run_name(), run_name().trim());
}

#[test]
fn unit_prefix_shape() {
    // NM5: the prefix family shape (the ZenUrlbarProvider* class —
    // the value is NOT the bare "GlobalActions").
    assert!(run_name().starts_with("ZenUrlbarProvider"));
}

#[test]
fn unit_type_string() {
    // NM6: type pin — a &str (the compile-time shape; the runtime
    // emptiness check rides with the literal length pin below).
    assert!(!run_name().is_empty());
}

#[test]
fn unit_length_pin() {
    // The exact length of the VERBATIM literal (30 — the drift
    // detector for any future value change).
    assert_eq!(run_name().len(), 30);
}

#[test]
fn purity_1000_deterministic() {
    // NM7: x1000 — deterministic.
    for i in 0..1000 {
        assert_eq!(run_name(), PROVIDER_NAME, "nondeterministic at i={i}");
    }
}
