// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{window, LibraryButton, LibraryWindow};

fn library_button(handle: u64) -> LibraryButton {
    LibraryButton {
        document_global: LibraryWindow(handle),
    }
}

/// Independent reference: a destructuring reconstruction — a distinct
/// mechanism from the direct member load.
fn reference_window(button: LibraryButton) -> LibraryWindow {
    let LibraryButton { document_global } = button;
    document_global
}

#[test]
fn unit_window_loads_document_global() {
    // The pure member load (`:123-125`): the button's `documentGlobal`
    // comes back unchanged.
    assert_eq!(window(library_button(7)), LibraryWindow(7));
}

#[test]
fn edge_window_identity_extremes() {
    // Identity survives at the extremes — the handle is opaque, its
    // value neither clamped nor folded.
    assert_eq!(window(library_button(0)), LibraryWindow(0));
    assert_eq!(window(library_button(u64::MAX)), LibraryWindow(u64::MAX));
}

#[test]
fn edge_window_two_buttons_no_crossing() {
    // Per-stack host state: the field is assigned in the constructor
    // (`:75`) and each stack reads its own button — distinct buttons
    // keep distinct handles.
    let first = library_button(11);
    let second = library_button(22);
    assert_eq!(window(first), LibraryWindow(11));
    assert_eq!(window(second), LibraryWindow(22));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for handle in [0, 1, u64::MAX] {
        let button = library_button(handle);
        assert_eq!(window(button), reference_window(button));
        assert_eq!(window(button), LibraryWindow(handle));
    }
}

#[test]
fn edge_window_repeated_read_stable() {
    // A pure load: repeated reads answer the same handle — no side
    // effect at the getter.
    let button = library_button(3);
    assert_eq!(window(button), window(button));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque window-global handle (a
    // u64 identity); inert strings are not representable, pinned by the
    // type. The consumers (`:92`, `:95`, `:100`, `:117`, `:119`, `:132`,
    // `:138`, `:144`, `:159-160`, `:242`) are separate positions. No
    // DOM, no FFI, no command execution, no panic.
    assert_eq!(window(library_button(5)), LibraryWindow(5));
    assert_ne!(window(library_button(5)), LibraryWindow(6));
}
