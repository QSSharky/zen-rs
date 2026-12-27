// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B263: backs queue Q3111 type — original
// `ZenUBSidebarProvider.sys.mjs:33-35`, size 3, SYNC getter (the
// getter convention DROPPED by the port — a plain function, the
// B344/B171/B348 precedent). The value: UrlbarShared.PROVIDER_TYPE
// .PROFILE — the engine oracle
// engine/browser/components/urlbar/content/UrlbarShared.mjs:311 = 2.
// KEYWORD NOTE (RECORDED): the bare canonical name `type` is a Rust
// KEYWORD — a bare `fn type` is IMPOSSIBLE; the port carries the
// prefixed name sidebar_provider_type. The queue row CANNOT flip
// mechanically (the audit's canonical-name-match/R4 both need a
// canonical Rust counterpart — `type` never has one): the row stays
// NS audit-owned with the FINDINGS justification (the Q1364
// call-site-artifact class). The twin Actions row (Q3083, cited
// NAME-ONLY — the B169 lesson) shares the keyword class.
// Pins from probe b263_probe.js PT1-PT3 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenUBSidebarProvider.sys.mjs:33-35 — the queue row
// Q3111 (own line, exact).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::sidebar_provider_type;

#[test]
fn unit_provider_type_profile() {
    // PT1: PROVIDER_TYPE.PROFILE = 2 (the engine oracle value —
    // UrlbarShared.mjs:311).
    assert_eq!(sidebar_provider_type(), 2);
}

#[test]
fn unit_boundary_contrast() {
    // PT2: the boundary contrast — the value is EXACTLY 2 (NOT
    // HEURISTIC = 1, NOT NETWORK = 3 — the oracle enum legs).
    assert_ne!(sidebar_provider_type(), 1);
    assert_ne!(sidebar_provider_type(), 3);
}

#[test]
fn unit_purity_two_calls() {
    // PT3: purity — two calls answer the same value.
    assert_eq!(sidebar_provider_type(), sidebar_provider_type());
}
