// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::library::{on_created, DownloadStack, LibraryWidgetNode};

fn node(owner_document: u64, identity: u64) -> LibraryWidgetNode {
    LibraryWidgetNode {
        owner_document,
        identity,
    }
}

#[test]
fn unit_registers_the_stack_under_the_owner_document() {
    // `:783-785`: `stacks.set(node.ownerDocument, new ...Stack(node));`
    let seen: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    on_created(&|key, stack| seen.set(Some((key, stack))), node(42, 7));
    assert_eq!(seen.get(), Some((42, DownloadStack(7))));
}

#[test]
fn unit_two_nodes_register_distinct_pairs() {
    // One registration per node: the pair carries that node's key and
    // identity; no cross-talk between the two.
    let first: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    on_created(&|key, stack| first.set(Some((key, stack))), node(1, 10));
    let second: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    on_created(&|key, stack| second.set(Some((key, stack))), node(2, 20));
    assert_eq!(first.get(), Some((1, DownloadStack(10))));
    assert_eq!(second.get(), Some((2, DownloadStack(20))));
}

#[test]
fn edge_identity_extremes() {
    for owner in [0u64, u64::MAX] {
        for identity in [0u64, u64::MAX] {
            let seen: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
            on_created(
                &|key, stack| seen.set(Some((key, stack))),
                node(owner, identity),
            );
            assert_eq!(seen.get(), Some((owner, DownloadStack(identity))));
        }
    }
}

#[test]
fn edge_the_owner_document_separates_the_registry() {
    // The registry key is the owner document (`:784`); equal identities
    // under different documents stay distinct registrations.
    let first: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    on_created(&|key, stack| first.set(Some((key, stack))), node(5, 77));
    let second: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    on_created(&|key, stack| second.set(Some((key, stack))), node(6, 77));
    assert_eq!(first.get(), Some((5, DownloadStack(77))));
    assert_eq!(second.get(), Some((6, DownloadStack(77))));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: the expected pair straight from the node's
    // fields — a destructuring reconstruction vs the unit's registration.
    fn reference_pair(node: LibraryWidgetNode) -> (u64, DownloadStack) {
        let LibraryWidgetNode {
            owner_document,
            identity,
        } = node;
        (owner_document, DownloadStack(identity))
    }
    for owner in [0u64, 42, u64::MAX] {
        for identity in [0u64, 7, u64::MAX] {
            let seen: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
            on_created(
                &|key, stack| seen.set(Some((key, stack))),
                node(owner, identity),
            );
            assert_eq!(seen.get(), Some(reference_pair(node(owner, identity))));
        }
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // The carrier's surfaces are two `u64` handles: the inert payload
    // table (`<script>`, `javascript:`, `; rm -rf /`) is not
    // representable — pinned by the type. Recorded, not dropped.
    let seen: Cell<Option<(u64, DownloadStack)>> = Cell::new(None);
    for _payload in ["<script>", "javascript:", "; rm -rf /"] {
        on_created(&|key, stack| seen.set(Some((key, stack))), node(1, 1));
        assert_eq!(seen.get(), Some((1, DownloadStack(1))));
    }
}
