// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{is_open, MediaPreviewRoot};

fn root(is_connected: bool) -> MediaPreviewRoot {
    MediaPreviewRoot { is_connected }
}

/// Independent reference: an explicit match — a distinct mechanism from
/// the `Option` combinator chain.
fn reference_is_open(root: Option<MediaPreviewRoot>) -> bool {
    match root {
        Some(node) => node.is_connected,
        None => false,
    }
}

#[test]
fn unit_null_root_is_closed() {
    // `#root` init `null` (`:43`) — the `?.` guard short-circuits, the
    // member is never read.
    assert!(!is_open(None));
}

#[test]
fn unit_connected_root_is_open() {
    // The built root (`:155`) with `isConnected` true reads open (`:59`).
    assert!(is_open(Some(root(true))));
}

#[test]
fn edge_disconnected_root_is_closed() {
    // The root exists but is detached — the member read still answers
    // false (the `!!` fold of the member, `:59`).
    assert!(!is_open(Some(root(false))));
}

#[test]
fn edge_boolean_domain_exact() {
    // `isConnected` is a read-only DOM boolean; the `!!` fold is exact
    // over `{true, false}` — no other member value exists in the observed
    // domain (recorded).
    assert!(!is_open(Some(root(false))));
    assert!(is_open(Some(root(true))));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    assert_eq!(is_open(None), reference_is_open(None));
    assert_eq!(
        is_open(Some(root(true))),
        reference_is_open(Some(root(true)))
    );
    assert_eq!(
        is_open(Some(root(false))),
        reference_is_open(Some(root(false)))
    );
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque DOM-node handle carrying a
    // boolean member; inert strings are not representable, pinned by the
    // type; no DOM, no FFI, no command execution, no panic. The root's
    // `remove()`/style consumers (`:186`, `:229-230`, `:245-246`) and the
    // `isOpen` guards (`:188`, `:223`, `:384`) are separate positions.
    assert!(!is_open(None));
    assert!(is_open(Some(root(true))));
    assert!(!is_open(Some(root(false))));
}
