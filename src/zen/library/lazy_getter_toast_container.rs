// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- Q1330: defineLazyGetter "toastContainer"
//     (ZenLibrary.mjs:46-48) ---

/// Clean-room port: the toast-container lazy getter
/// (`ChromeUtils.defineLazyGetter(lazy, "toastContainer",
/// function () { return document.getElementById("zen-toast-container"); });`,
/// `src/zen/library/ZenLibrary.mjs:46-48`, Q1330 — size 3): the
/// getter BODY is `return document.getElementById(ID);` — the ID
/// «zen-toast-container» is a port-owned VERBATIM literal (probe
/// L2/P-T2). The registered name «toastContainer» (the lazy-map
/// KEY) and the ONE-TIME caching of the getter's answer are
/// ChromeUtils FFI-side — RECORDED, not modelled (the port models
/// the getter body; the caching belongs to the registrar, the
/// B173 Services-FFI precedent). A MISSING element answers None
/// (getElementById's null contract — probe N1); the present
/// element passes back by identity (probe N2 — the generic `E`
/// keeps the element OPAQUE, its member surface belongs to the
/// DOM/FFI side, the B172/B177 precedent). FAMILY: the Q1329
/// app-content twin in the SPLIT module (the B173/B175
/// module-split precedent — the TWO units share the ONE canonical
/// name `define_lazy_getter`; the parent level does NOT re-export
/// either — the full module path is the reached one). The
/// consumers (`lazy.toastContainer.style.*` at `:266`/`:398` —
/// other units) are recorded.
#[must_use]
pub fn define_lazy_getter<E>(get_element_by_id: impl FnOnce(&str) -> Option<E>) -> Option<E> {
    // JS: return document.getElementById("zen-toast-container");
    get_element_by_id("zen-toast-container")
}
