// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B263: backs queue Q3110 name — original
// `ZenUBSidebarProvider.sys.mjs:26-28`, size 3, SYNC getter (the
// getter convention DROPPED by the port — a plain function, the
// B344/B171/B348 precedent). PURE constant — the literal
// "ZenUrlbarProviderSidebar" rides VERBATIM (the B227 precedent).
// COLLISION RESOLUTION (the B348 deferral note FULFILLED): the
// canonical name `name` is ALREADY carried by the global-actions
// port (B348, Q3082 — flat-exported as zen::urlbar::name); the
// sidebar twin rides the BARE canonical name in its OWN module —
// the canonical path is zen::urlbar::ub_sidebar_provider::name
// (NOT flat re-exported — the B210/B213 NOTE precedent); the
// audit's R4a import-path affinity disambiguates the two
// counterparts (this module path carries the `ub_sidebar_provider`
// segment). Sibling cited NAME-ONLY (the B169 audit lesson).
// Pins from probe b263_probe.js NM1-NM4 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenUBSidebarProvider.sys.mjs:26-28 — the queue row
// Q3110 (own line, exact).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::ub_sidebar_provider::name;

/// The VERBATIM literal (the B227 pin — pinned EXACTLY here).
const PROVIDER_NAME: &str = "ZenUrlbarProviderSidebar";

#[test]
fn unit_literal_verbatim() {
    // NM1: the literal VERBATIM (the B227 precedent).
    assert_eq!(name(), PROVIDER_NAME);
}

#[test]
fn unit_purity_two_calls() {
    // NM4: purity — two calls answer the same string.
    assert_eq!(name(), name());
}

#[test]
fn unit_twin_contrast_global_actions() {
    // NM2: family-contrast — the global-actions provider name is a
    // DIFFERENT string (the two providers never share the literal;
    // the B348 NM3 precedent — the values stay distinct even though
    // the canonical names collide).
    assert_ne!(name(), "ZenUrlbarProviderGlobalActions");
}

#[test]
fn unit_length_pin() {
    // NM3: the exact length of the VERBATIM literal (24 — the drift
    // detector for any future value change).
    assert_eq!(name().len(), 24);
}
