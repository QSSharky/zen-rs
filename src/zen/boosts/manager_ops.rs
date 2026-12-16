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

/// `ZenBoostsManager.sys.mjs:545` — the observed userCSS folder literal
/// (the inline `PathUtils.join` second argument; the K_PANEL_OPEN_DELAY_MS
/// named-literal precedent, B094; the SAVE_FILENAME sibling, B079).
pub const CSS_DIR_NAME: &str = "zen-boosts";

/// Clean-room the private `#cssPath` getter (Q0554). Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:543-546` (JSDoc `:538-542`:
/// "@returns {string} The full path to the boost userCSS directory",
/// @private): the getter joins `PathUtils.profileDir` with the observed
/// folder literal via `PathUtils.join` — profileDir and join are caller
/// seams (XPCOM; the store_path sibling / kbs legacy_file_path /
/// sessionstore store_file_path precedents), the folder name is the
/// observed constant. Consumers `:595` / `:644` (`directoryPath =
/// this.#cssPath`) are queued functions — caller-side wiring.
#[must_use]
pub fn css_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, CSS_DIR_NAME)
}

/// Fixed console message of the missing-domain guard (observed literal,
/// `ZenBoostsManager.sys.mjs:264`; the sibling `createNewBoost` guard
/// `:242` reuses the same string — data, ported verbatim).
pub const DOMAIN_EXPECTED_ERROR: &str = "[ZenBoostsManager] Domain expected but got null.";

/// Opaque carrier of one `boostEntries` Map value (`<id, boostEntry>`,
/// `#createDomainEntry` `:108`). The value flows from the Map into the
/// returned record untouched at this position — its members are NOT
/// observed here and are not fabricated (the sibling `createNewBoost`
/// JSDoc `:238` describes the entry shape, but that is a different
/// position; ZapBarEntry/FontClickEvent opaque-marker precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoostEntry;

/// Pure data carrier of the observed domain-entry level read by
/// `loadBoostsFromStore` (Q0538): the `boostEntries` member (`:108`,
/// a JS Map `<id, boostEntry>`) in INSERTION order as key/value pairs
/// (toggle_tab_hidden Set-order precedent — `forEach` visits in
/// insertion order). The `activeBoostId` member belongs to the
/// `DomainEntry` carrier of `getActiveBoostId` — each unit carries
/// only the members it reads (that carrier's own scoping note).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainBoostsEntry {
    /// Observed member `boostEntries` — Map pairs `(id, boostEntry)`
    /// in insertion order.
    pub boost_entries: Vec<(String, BoostEntry)>,
}

/// Observed boost record `{ id, domain, boostEntry }` built per Map
/// pair (`:272`): `id` = the Map key, `domain` = the raw argument
/// (verbatim — `null` stays `None`, the empty string stays `Some("")`),
/// `boostEntry` = the Map value carried untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainBoost {
    /// The Map key (`id` shorthand at `:272`).
    pub id: String,
    /// The raw `domain` argument (`:272` shorthand; None = null).
    pub domain: Option<String>,
    /// The Map value, carried untouched (`boostEntry` at `:272`).
    pub boost_entry: BoostEntry,
}

/// Clean-room `loadBoostsFromStore(domain)`. Original `src/zen/boosts/ZenBoostsManager.sys.mjs:262-278` (Q0538; JSDoc `:256-261` "@returns {object[] | null} All boosts for the domain or null"):
/// the `!domain` guard is ERROR-ONLY — `console.error` fires for the
/// falsy domain (null AND the empty string — applier
/// `resolve_container_id` falsy precedent) and execution CONTINUES (the
/// sibling `createNewBoost` `:240` diverges: it returns `null` after
/// the same guard — recorded, not unified). The private `#getDomainEntry`
/// (`:132`, B006: not a queue position) is injected as a seam receiving
/// the RAW domain (falsy included — the JS call happens regardless of
/// the guard); a missing entry yields `null`, a present one the records
/// in Map insertion order (an empty Map is an EMPTY ARRAY, not null).
pub fn load_boosts_from_store(
    domain: Option<&str>,
    console_error: impl FnOnce(&str),
    get_domain_entry: impl FnOnce(Option<&str>) -> Option<DomainBoostsEntry>,
) -> Option<Vec<DomainBoost>> {
    // if (!domain) { console.error(...) } — no return: the sequence continues.
    if matches!(domain, None | Some("")) {
        console_error(DOMAIN_EXPECTED_ERROR);
    }
    // const domainEntry = this.#getDomainEntry(domain); if (domainEntry) { ... }
    match get_domain_entry(domain) {
        Some(entry) => Some(
            entry
                .boost_entries
                .iter()
                .map(|(key, value)| DomainBoost {
                    id: key.clone(),
                    domain: domain.map(str::to_string),
                    boost_entry: *value,
                })
                .collect(),
        ),
        None => None,
    }
}

/// Clean-room `syncAllBoostsToBackend()`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:65-70` (Q0526):
/// `lazy.backend.removeAllBoosts()` fires FIRST (observed order —
/// before any iteration), then `#syncBoostToBackend(domain)` for
/// every `registeredDomains` key. SEAMS: `remove_all_boosts` ← the
/// `lazy.backend.removeAllBoosts()` expression (the anonymous `lazy`
/// getter is excluded by design — not a queue position);
/// `domain_keys` ← `this.registeredDomains.keys()` (Map INSERTION
/// order — the `forEach` visit-order precedent of `loadBoostsFromStore`;
/// the caller supplies the keys, the port consumes them);
/// `sync_boost_to_backend` ← `this.#syncBoostToBackend(domain)`
/// (Q0525 NOT_STARTED — s9, pref/safe-mode/registered-boost complex —
/// seam per the unported-covering rule; multi-call seam → `impl Fn`,
/// the applier.rs precedent). Probe pins (/tmp/opencode/b101_probe.js
/// P6/P7/P8; Node v24 host-language reimplementation; NOT
/// original-code runs): P6 remove-before-all-syncs + insertion order
/// (b, a, c preserved); P7 empty domains → remove only, zero syncs;
/// P8 purity + 1000 keys all synced.
pub fn sync_all_boosts_to_backend(
    remove_all_boosts: impl FnOnce(),
    domain_keys: impl IntoIterator<Item = String>,
    sync_boost_to_backend: impl Fn(&str),
) {
    // JS: lazy.backend.removeAllBoosts();
    remove_all_boosts();
    // JS: for (const domain of this.registeredDomains.keys()) { ... }
    for domain in domain_keys {
        sync_boost_to_backend(&domain);
    }
}

/// Pure data carrier of a NEW domain entry as created by
/// `createDomainEntry` (Q0530): BOTH observed members at their
/// observed initial values (`ZenBoostsManager.sys.mjs:106-111`:
/// `boostEntries: new Map()` — empty at `:108`, `activeBoostId: null`
/// at `:109`). The sibling `DomainEntry` carrier scopes to
/// `getActiveBoostId`'s read (its own note: `boostEntries` "is a
/// separate concern — not fabricated here"); this factory unit WRITES
/// both members, so the carrier carries both. The `boostEntries`
/// member uses the `DomainBoostsEntry` insertion-order convention
/// (a fresh empty Map = an empty Vec).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewDomainEntry {
    /// Observed member `boostEntries` — a fresh empty Map (`:108`).
    pub boost_entries: Vec<(String, BoostEntry)>,
    /// Observed member `activeBoostId` — `null` (`:109`).
    pub active_boost_id: Option<String>,
}

/// Clean-room `createDomainEntry()`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:106-111` (Q0530, JSDoc
/// `:103-105` "@returns {object} New domain entry with empty boost map
/// and active boost id"): a PURE factory — a fresh entry per call
/// (probe P3: distinct objects, mutation isolation); the consumer
/// `#getOrCreateDomainEntry` `:121` stores it via
/// `registeredDomains.set(domain, this.#createDomainEntry())`.
/// Probe pins (/tmp/opencode/b101_probe.js P3/P3b; Node v24
/// host-language reimplementation; NOT original-code runs).
#[must_use]
pub fn create_domain_entry() -> NewDomainEntry {
    // JS: return { boostEntries: new Map(), activeBoostId: null };
    NewDomainEntry {
        boost_entries: Vec::new(),
        active_boost_id: None,
    }
}

/// Clean-room `deleteDomainEntry(domain)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:144-148` (Q0533): the
/// `has` guard is REDUNDANT in JS Map semantics (deleting an absent
/// key is a no-op) — recorded, mirrored, not simplified (quirk).
/// SEAMS (member-seams convention): `has_domain` ←
/// `this.registeredDomains.has(domain)`; `delete_domain` ←
/// `this.registeredDomains.delete(domain)` (the registeredDomains Map
/// is caller state — the concrete collection type is not observed
/// here). The caller `:182` fires the delete only when the entry's
/// `boostEntries.size === 0`. Probe pins (/tmp/opencode/b101_probe.js
/// P4/P5/P5b; Node v24 host-language reimplementation; NOT
/// original-code runs): P4 present → has + one delete, domain
/// removed; P5 absent → has fires, delete does NOT (the guard
/// witness); P5b the empty-string domain behaves like any key.
pub fn delete_domain_entry(
    domain: &str,
    has_domain: impl FnOnce(&str) -> bool,
    delete_domain: impl FnOnce(&str),
) {
    // JS: if (this.registeredDomains.has(domain)) { ... }
    if has_domain(domain) {
        // JS: this.registeredDomains.delete(domain);
        delete_domain(domain);
    }
}
