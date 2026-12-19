// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room ATTRIBUTION unit: `createRenderRoot()` —
// `src/zen/library/ZenLibrary.mjs:845-847` (Q1377 — size 3):
// the render-root identity (the MozLitElement host IS the root).
// Citation: ZenLibrary.mjs:845 — the queue row Q1377 (own line,
// exact, no range). The port `create_render_root` lives in
// zen_library.rs:146 (the early-batch port — the queue row
// stayed NOT_STARTED on the canonical-name-collision; this bin
// attributes the row). Pins from probe b323_probe.js (54/54 —
// Node v24 host-language reimplementation).
use rewritten_rust::zen::library::{create_render_root, ZenLibrary};

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_identity() {
    // CR1: the root IS the host (identity — ptr::eq is safe).
    let library = ZenLibrary::new();
    assert!(std::ptr::eq(create_render_root(&library), &library));
}

#[test]
fn unit_identity_repeat() {
    // CR1 chain: repeated calls — identity HOLDS.
    let library = ZenLibrary::new();
    for _ in 0..3 {
        assert!(std::ptr::eq(create_render_root(&library), &library));
    }
}

#[test]
fn unit_field_visible() {
    // CR1 chain: the returned reference carries the fields.
    let mut library = ZenLibrary::new();
    library.active_tab = "history".to_string();
    let root = create_render_root(&library);
    assert_eq!(root.active_tab, "history");
}

#[test]
fn unit_two_instances() {
    // CR1 chain: two instances — each IS its own root.
    let a = ZenLibrary::new();
    let b = ZenLibrary::new();
    assert!(std::ptr::eq(create_render_root(&a), &a));
    assert!(std::ptr::eq(create_render_root(&b), &b));
}

#[test]
fn unit_distinct_instances_distinct() {
    // CR1 chain: two distinct instances — distinct roots.
    let a = ZenLibrary::new();
    let b = ZenLibrary::new();
    assert!(!std::ptr::eq(create_render_root(&a), &b));
}

#[test]
fn unit_empty_vs_set() {
    // CR1 chain: the identity holds for empty and set states.
    let empty = ZenLibrary::new();
    let mut set = ZenLibrary::new();
    set.active_tab = "x".to_string();
    assert!(std::ptr::eq(create_render_root(&empty), &empty));
    assert!(std::ptr::eq(create_render_root(&set), &set));
}

#[test]
fn unit_purity_x1000() {
    // CR2: the port is PURE — 1000 runs.
    let library = ZenLibrary::new();
    for _ in 0..1000 {
        assert!(std::ptr::eq(create_render_root(&library), &library));
    }
}
