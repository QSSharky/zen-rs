// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::library::{detach_library, DownloadStack, LibraryElement};

fn library(identity: u64, owner_document: u64) -> LibraryElement {
    LibraryElement {
        owner_document,
        identity,
    }
}

#[test]
fn unit_detach_hit_dispatches_the_stack_method() {
    // `:796-798`: `stacks.get(library.ownerDocument)?.detachLibrary(library);`
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    detach_library(
        &|_key| Some(DownloadStack(9)),
        &|stack, element| seen.set(Some((stack, element))),
        library(21, 43),
    );
    assert_eq!(seen.get(), Some((DownloadStack(9), library(21, 43))));
}

#[test]
fn unit_detach_miss_is_silent() {
    // The `?.` hop: no stack under the owner document — no dispatch,
    // the mirror of the attach miss.
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    detach_library(
        &|_key| None,
        &|stack, element| seen.set(Some((stack, element))),
        library(21, 43),
    );
    assert_eq!(seen.get(), None);
}

#[test]
fn edge_detach_lookup_key_is_the_owner_document() {
    let key = Cell::new(u64::MAX);
    detach_library(
        &|owner| {
            key.set(owner);
            Some(DownloadStack(1))
        },
        &|_stack, _element| {},
        library(21, 43),
    );
    assert_eq!(key.get(), 43);
}

#[test]
fn edge_detach_element_preserved_including_extremes() {
    // The dispatch's second argument is the library element itself —
    // identity and owner document both preserved, extremes included.
    for element in [library(0, 0), library(u64::MAX, u64::MAX)] {
        let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
        detach_library(
            &|_key| Some(DownloadStack(4)),
            &|stack, got| seen.set(Some((stack, got))),
            element,
        );
        assert_eq!(seen.get(), Some((DownloadStack(4), element)));
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: an explicit match on the lookup result —
    // a distinct mechanism from the `if let` guard.
    fn reference_detach(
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
        for element in [library(0, 0), library(6, 8), library(u64::MAX, u64::MAX)] {
            let unit_seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
            let reference_seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
            detach_library(
                &|_key| hit,
                &|stack, got| unit_seen.set(Some((stack, got))),
                element,
            );
            reference_detach(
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
    // pinned by the type. The miss path carries no dispatch surface.
    // Recorded, not dropped.
    let seen: Cell<Option<(DownloadStack, LibraryElement)>> = Cell::new(None);
    detach_library(
        &|_key| None,
        &|stack, element| seen.set(Some((stack, element))),
        library(2, 3),
    );
    assert_eq!(seen.get(), None);
}
