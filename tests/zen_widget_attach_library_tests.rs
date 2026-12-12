// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::library::{attach_library, DownloadStack, LibraryElement};

fn library(identity: u64, owner_document: u64) -> LibraryElement {
    LibraryElement {
        owner_document,
        identity,
    }
}

#[test]
fn unit_hit_dispatches_to_the_found_stack() {
    // `:792-794`: `stacks.get(library.ownerDocument)?.attachLibrary(library);`
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    attach_library(
        &|_key| Some(DownloadStack(7)),
        &|stack, element| seen.set(Some((stack, element))),
        library(11, 42),
    );
    assert_eq!(seen.get(), Some((DownloadStack(7), library(11, 42))));
}

#[test]
fn unit_miss_dispatches_nothing() {
    // The `?.` hop: no stack under the owner document — no dispatch.
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    attach_library(
        &|_key| None,
        &|stack, element| seen.set(Some((stack, element))),
        library(11, 42),
    );
    assert_eq!(seen.get(), None);
}

#[test]
fn edge_the_lookup_receives_the_owner_document() {
    let key = Cell::new(u64::MAX);
    attach_library(
        &|owner| {
            key.set(owner);
            Some(DownloadStack(1))
        },
        &|_stack, _element| {},
        library(11, 42),
    );
    assert_eq!(key.get(), 42);
}

#[test]
fn edge_the_element_rides_through_untouched() {
    // The dispatch's second argument is the library element itself —
    // identity and owner document both preserved.
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    attach_library(
        &|_key| Some(DownloadStack(3)),
        &|stack, element| seen.set(Some((stack, element))),
        library(u64::MAX, 0),
    );
    assert_eq!(seen.get(), Some((DownloadStack(3), library(u64::MAX, 0))));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: an explicit match on the lookup result —
    // a distinct mechanism from the `if let` guard.
    fn reference_attach(
        get: &dyn Fn(u64) -> Option<DownloadStack>,
        dispatch: &dyn Fn(DownloadStack, LibraryElement),
        element: LibraryElement,
    ) {
        match get(element.owner_document) {
            Some(stack) => dispatch(stack, element),
            None => {}
        }
    }
    for hit in [Some(DownloadStack(0)), Some(DownloadStack(u64::MAX)), None] {
        for element in [library(0, 0), library(5, 9), library(u64::MAX, u64::MAX)] {
            let unit_seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
            let reference_seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
            attach_library(
                &|_key| hit,
                &|stack, got| unit_seen.set(Some((stack, got))),
                element,
            );
            reference_attach(
                &|_key| hit,
                &|stack, got| reference_seen.set(Some((stack, got))),
                element,
            );
            assert_eq!(unit_seen.get(), reference_seen.get());
        }
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // The carrier's surfaces are `u64` handles: the inert payload table
    // (`<script>`, `javascript:`, `; rm -rf /`) is not representable —
    // pinned by the type. The miss path (the `?.` hop) carries no
    // dispatch surface either. Recorded, not dropped.
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    attach_library(
        &|_key| None,
        &|stack, element| seen.set(Some((stack, element))),
        library(1, 2),
    );
    assert_eq!(seen.get(), None);
}
