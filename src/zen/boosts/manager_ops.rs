// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `new URL(...)` host comparison of `isValidSharedDomain`. Original `src/zen/boosts/ZenBoostsManager.sys.mjs:821-824` (Q0558)
/// details: archive/FINDINGS_early_per_function.md.
#[must_use]
pub fn url(domain: &str, parsed_url_host: Option<&str>) -> bool {
    match parsed_url_host {
        Some(host) => host == domain.to_lowercase(),
        None => false,
    }
}

/// Pure data carrier of the observed domain-entry level read by
/// `getActiveBoostId`. Observed members (`ZenBoostsManager.sys.mjs:106-111`
/// `#createDomainEntry`): `boostEntries` (a `Map`) and `activeBoostId`
/// (`null` at `:109`, assigned a string id at `:406`). Only
/// `activeBoostId` is read by this unit; `boostEntries` is a separate
/// concern — not fabricated here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainEntry {
    /// Observed member `activeBoostId` — a `string` when a boost is
    /// active (`:406`), `null` otherwise (`:109`); JSDoc `:154`
    /// `@returns {string | null}`.
    pub active_boost_id: Option<String>,
}

/// Clean-room `getActiveBoostId(domain)`. Original `src/zen/boosts/ZenBoostsManager.sys.mjs:156-163` (Q0527,Q0528,Q0529,Q0530,Q0531)
/// details: archive/FINDINGS_batches_B033.md.
pub fn get_active_boost_id(
    domain: &str,
    get_domain_entry: impl FnOnce(&str) -> Option<DomainEntry>,
) -> Option<String> {
    get_domain_entry(domain).and_then(|entry| entry.active_boost_id)
}

/// Clean-room `isSafeSharedSelector(selector)`
/// (`ZenBoostsManager.sys.mjs:942-944`, Q0568, JSDoc `:935-941`): a
/// somebody-else's selector may go in front of a rule block without adding
/// rules of its own only when non-empty after trim and free of both brace
/// characters. Consumer `:900-904` filters the shared `zapSelectors`/
/// `focusSelectors` lists with it. Distinct from the mocked `lib` method
/// of the same name (AS-IS carrier, R3 stub-marked).
#[must_use]
pub fn is_safe_shared_selector(selector: &str) -> bool {
    !selector.trim().is_empty() && !selector.contains('{') && !selector.contains('}')
}

/// `ZenBoostsManager.sys.mjs:18`, the saveFilename field = "zen-boosts.jsonlz4" — the observed storage-file constant (kbs LEGACY_FILE precedent).
pub const SAVE_FILENAME: &str = "zen-boosts.jsonlz4";

/// Clean-room the private storePath getter (Q0553). Original `src/zen/boosts/ZenBoostsManager.sys.mjs:532-535` (JSDoc `:529-531`: "@returns {string} The full path to the boost storage file", @private): the getter joins `PathUtils.profileDir` with the saveFilename field via `PathUtils.join` — profileDir and join are caller seams (XPCOM; kbs legacy_file_path / sessionstore store_file_path precedent), the filename is the observed constant.
#[must_use]
pub fn store_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, SAVE_FILENAME)
}
