// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- Q1329: defineLazyGetter "appContentWrapper"
//     (ZenLibrary.mjs:42-44) ---

/// Clean-room port: the app-content lazy getter
/// (`ChromeUtils.defineLazyGetter(lazy, "appContentWrapper",
/// function () { return document.getElementById("zen-appcontent-wrapper"); });`,
/// `src/zen/library/ZenLibrary.mjs:42-44`, Q1329 — size 3): the
/// getter BODY is `return document.getElementById(ID);` — the ID
/// «zen-appcontent-wrapper» is a port-owned VERBATIM literal
/// (probe L1/P-T2). The registered name «appContentWrapper» (the
/// lazy-map KEY) and the ONE-TIME caching of the getter's answer
/// are ChromeUtils FFI-side — RECORDED, not modelled (the port
/// models the getter body; the caching belongs to the registrar,
/// the B173 Services-FFI precedent). A MISSING element answers
/// None (getElementById's null contract — probe N1); the present
/// element passes back by identity (probe N2 — the generic `E`
/// keeps the element OPAQUE, its member surface belongs to the
/// DOM/FFI side, the B172/B177 precedent). FAMILY: the Q1330
/// toast-container twin in the SPLIT module (the B173/B175
/// module-split precedent — the TWO units share the ONE canonical
/// name `define_lazy_getter`; the parent level does NOT re-export
/// either — the full module path is the reached one). The
/// consumers (`lazy.appContentWrapper.style.*` at `:262`/`:397` —
/// other units) are recorded.
#[must_use]
pub fn define_lazy_getter<E>(get_element_by_id: impl FnOnce(&str) -> Option<E>) -> Option<E> {
    // JS: return document.getElementById("zen-appcontent-wrapper");
    get_element_by_id("zen-appcontent-wrapper")
}
