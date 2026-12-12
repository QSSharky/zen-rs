// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Opaque carrier for the `linkData` input/output pair.
///
/// Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61`:
/// `#linkData({ url, triggeringPrincipal }) { return { url, triggeringPrincipal }; }`
/// — the unit destructures two fields and repacks them into a new object
/// without reading either member. Both fields are modeled as opaque `u64`
/// handles (the unit reads no members — `DownloadStringArgs` precedent):
/// the URL is host-side data and the principal a host object; their shapes
/// stay with the host. Derived `Copy` so carriers compare in tests without
/// lifetime plumbing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentHandlerLink {
    pub url: u64,
    pub triggering_principal: u64,
}

/// Clean-room `linkData(link)`.
///
/// Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61`:
/// `#linkData({ url, triggeringPrincipal }) { return { url, triggeringPrincipal }; }`
/// — a pure destructuring/repack: the returned object carries exactly the
/// two observed fields, each passed through untouched (identity contract:
/// output field === input field). No transformation, no validation, no
/// fabrication of field meanings beyond the two observed keys; the carrier
/// fields are opaque handles. No DOM, no FFI, no navigation, no panic
/// (pure struct construction over `Copy` data). Queue note: canonical name
/// `linkData` covers 1 original position (Q0690).
#[must_use]
pub fn link_data(input: ContentHandlerLink) -> ContentHandlerLink {
    ContentHandlerLink {
        url: input.url,
        triggering_principal: input.triggering_principal,
    }
}
