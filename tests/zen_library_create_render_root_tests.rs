// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{create_render_root, ZenLibrary};
use std::ptr::eq;

#[test]
fn unit_returns_same_reference() {
    let library = ZenLibrary::new();
    assert!(eq(&library, create_render_root(&library)));
}

#[test]
fn unit_aliases_host_not_copy() {
    // The root aliases the host — current state, not a snapshot copy.
    let mut library = ZenLibrary::new();
    library.progress = 0.1;
    let root = create_render_root(&library);
    assert_eq!(root.progress, 0.1);
    drop(root);
    library.progress = 0.9;
    let root = create_render_root(&library);
    assert_eq!(root.progress, 0.9);
}

#[test]
fn behavioral_equivalence_identity() {
    // Independent reference: a plain reborrow — the unit must return the very same object.
    let library = ZenLibrary::new();
    let reference: &ZenLibrary = &library;
    assert!(eq(reference, create_render_root(&library)));
}

#[test]
fn edge_distinct_hosts_no_cross_wiring() {
    let a = ZenLibrary::new();
    let b = ZenLibrary::new();
    let root_a = create_render_root(&a);
    let root_b = create_render_root(&b);
    assert!(eq(root_a, &a));
    assert!(eq(root_b, &b));
    assert!(!eq(root_a, root_b));
}

#[test]
fn edge_inert_payload_identity_holds() {
    let mut library = ZenLibrary::new();
    library.id = "; rm -rf /".to_string();
    library.active_tab = "<script>alert(1)</script>".to_string();
    assert!(eq(&library, create_render_root(&library)));
}

#[test]
fn security_inert_payloads_no_fabricated_shadow_root() {
    // The light-DOM contract: the root IS the host — no shadow root is fabricated, nothing is
    // constructed or interpreted. Payloads in sibling fields stay inert. No DOM/FFI in the unit.
    let mut library = ZenLibrary::new();
    library.id = "javascript:void(0)".to_string();
    let root = create_render_root(&library);
    assert!(eq(root, &library));
    assert_eq!(root.id, "javascript:void(0)");
}
