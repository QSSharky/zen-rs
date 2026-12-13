// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenShareManager {
    // Mocked
}

impl ZenShareManager {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn import_document(&self, _doc: &str) {
        // Mocked
    }

    pub fn import_folder(&self, _item: &str, _workspace_id: &str, _parent_folder: Option<&str>) {
        // Mocked
    }

    pub fn import_split_view(&self, _item: &str, _workspace_id: &str, _folder: Option<&str>) {
        // Mocked
    }

    pub fn import_tab(&self, _item: &str, _workspace_id: &str) -> Option<String> {
        // Mocked
        Some("tab_id".to_string())
    }
}

/// Clean-room port of the private `baseUrl` getter
/// (`ZenShareClient.sys.mjs:67-69`, Q2289).
///
/// Original observation:
/// ```js
/// get #baseUrl() {
///     return lazy.gBaseUrl;
/// }
/// ```
/// No JSDoc. Private getter of class `nsZenShareClient` (`:63`);
/// the body delegates to `lazy.gBaseUrl` — a lazy preference
/// getter defined at `:17-23` (`XPCOMUtils.defineLazyPreferenceGetter`:
/// pref `zen.share.base-url`, default `""`, transform
/// `value.trim().replace(/\/+$/, "")`). The pref machinery and
/// the normalization transform are host-side (XPCOMUtils), so
/// the read is injected as a closure — pure-delegation seam
/// precedent: B059 `shortcuts_window`. The unit returns the
/// value verbatim: the trim/strip-slashes normalization lives
/// in the pref getter definition, never inside this getter
/// (recorded quirk). Type: `String` — the transform always
/// yields a string, default `""`, never null. Measured
/// consumers (3 call sites): `:164` (`createShare`:
/// `const base = this.#baseUrl` — creation URL build), `:289`
/// (`parseShareUrl`: `Services.io.newURI(this.#baseUrl)` —
/// prePath comparison), `:325` (`getShare`: template
/// `${this.#baseUrl}/api/shares/${id}`). Sibling members of
/// the class (observed only, not ported): `#authHeaders`
/// (`:71-79`), `#getValidator` (`:80-89`). The carrier's
/// initial-import mocked `ZenShareManager` struct (`:6-31`)
/// coexists with this port — recorded, not unified
/// (precedent: B057 `window_type` initial-import field). No
/// DOM, no FFI, no unsafe, no panic. Queue note: canonical
/// name `baseUrl` covers 1 original position (Q2289).
#[must_use]
pub fn base_url(get_base_url: impl FnOnce() -> String) -> String {
    get_base_url()
}

/// Clean-room port of the public `enabled` getter
/// (`ZenShareManager.mjs:52-54`, Q2304).
///
/// Original observation:
/// ```js
/// get enabled() {
///     return !gZenWorkspaces.privateWindowOrDisabled;
/// }
/// ```
/// No JSDoc. Public getter of class `nsZenShareManager extends
/// nsZenDOMOperatedFeature` (class at `:30`; base
/// `ZenCommonUtils.mjs:81-86` defines no `enabled` — not an
/// override; singleton `window.gZenShareManager`, `:891`).
/// The body negates one global property read: `gZenWorkspaces`
/// is a host-provided bare global (`zen.globals.mjs:23`);
/// `privateWindowOrDisabled` (`ZenSpaceManager.mjs:786-788`)
/// is `!this.shouldHaveWorkspaces || !this.currentWindowIsSyncing`
/// — a boolean expression. The host read is injected as a
/// value (host-read-as-value seam precedent: B058 `is_toggle`);
/// the `bool -> bool` boundary is exact — JS `!` always yields
/// a boolean, no coercion. No null-guard in the original: a
/// missing `gZenWorkspaces` global would throw host-side
/// (recorded; the ported unit is total over the bool domain).
/// Measured consumers (4): `:32` (`init`: hides the share
/// context menu items when disabled), `:41` (`init`
/// delayed-startup guard: `!this.enabled &&
/// !window.gZenLittleWindow`), `:113` (`#createAndCopyLink`
/// early return), and external `ZenViewSplitter.mjs:1193`
/// (`!gZenShareManager.enabled || !isExistingSplitView`).
/// Siblings: `enabled` is the only getter of the class
/// (observed: no other `get` member). No DOM, no FFI, no
/// unsafe, no panic. Queue note: canonical name `enabled`
/// covers 1 original position (Q2304).
#[must_use]
pub fn enabled(private_window_or_disabled: bool) -> bool {
    !private_window_or_disabled
}
