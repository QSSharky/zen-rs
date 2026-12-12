// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `new URL(...)` host comparison of `isValidSharedDomain`.
///
/// Original `src/zen/boosts/ZenBoostsManager.sys.mjs:821-824`:
/// `` return new URL(`https://${domain}/`).host === domain.toLowerCase(); ``
/// inside `try { ... } catch (e) { return false; }` — the WHATWG URL parse
/// result decides the shared-domain validity check. This unit owns the
/// observed comparison contract: the parsed URL host must equal the
/// lowercased domain; a URL parse failure (the `catch` path, `:822-824`)
/// yields `false`. WHATWG URL parsing semantics (IDNA, host normalization,
/// trailing-dot rules) are host-runtime behavior and are NOT reimplemented
/// (no fabricated runtime): the parse result is injected as
/// `Option<&str>` — `Some(host)` = parsed host, `None` = the parse threw.
/// Recorded inference: in the real flow `domain` arrives already constrained
/// by the regex pre-check `/^[a-z0-9.-]{1,253}$/i` (`:817`, a separate
/// position, not modeled here), so the `to_lowercase` Unicode edge cases
/// (e.g. U+0130) are out of domain; Rust `to_lowercase` vs JS
/// `toLowerCase` on ASCII is identical. Queue note (corrected B033): the
/// `URL` queue position — a `new URL(...)` call-site false positive of the
/// JS_FUNC_RE alt-3 class — was REMOVED by the B025 clean_text toolfix
/// (FINDINGS B025; never a function definition); the surrounding method
/// `isValidSharedDomain` is queue position Q0558
/// (ZenBoostsManager.sys.mjs:816, separate position, not modeled here).
/// No DOM, no FFI, no panic.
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

/// Clean-room `getActiveBoostId(domain)`.
///
/// Original `src/zen/boosts/ZenBoostsManager.sys.mjs:156-163`:
/// `getActiveBoostId(domain) { const domainEntry =
/// this.#getDomainEntry(domain); if (domainEntry) { return
/// domainEntry.activeBoostId; } return null; }` — doc `:150-155`: "Gets
/// the active boost id for a given domain … @returns {string | null} Will
/// return the active boost id or null". Observed contract: a registered
/// domain yields its entry's `activeBoostId`; an unregistered domain
/// yields `null`; an entry whose `activeBoostId` is `null` (no active
/// boost, `:109`) also yields `null` — both null paths collapse to the
/// single observable `None`.
///
/// The private `#getDomainEntry` (`:132-138`, a `Map` has/get over
/// `registeredDomains`) IS a queue position (Q0529, corrected B033 — the
/// B006-era note "NOT a separate queue position" predates the current audit
/// numbering; private `#`-methods ARE captured: #createDomainEntry Q0527,
/// #getOrCreateDomainEntry Q0528, #getDomainEntry Q0529, #deleteDomainEntry
/// Q0530); its own unit is a separate future position, and the `Map`
/// host-runtime is not fabricated: the lookup is injected here as `impl
/// FnOnce` (closure-injection precedent: `send_notify`,
/// `handle_select_component_select`).
/// No DOM, no FFI, no panic. Queue note: canonical name
/// `getActiveBoostId` covers 1 original position (Q0531).
pub fn get_active_boost_id(
    domain: &str,
    get_domain_entry: impl FnOnce(&str) -> Option<DomainEntry>,
) -> Option<String> {
    get_domain_entry(domain).and_then(|entry| entry.active_boost_id)
}
