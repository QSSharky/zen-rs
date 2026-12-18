// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::share_dialog::ShareDialogBoost;
use regex::Regex;
use std::sync::LazyLock;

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

/// Clean-room `getOrCreateDomainEntry(domain)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:119-125` (Q0531, JSDoc
/// `:113-118` "@returns {object} The domain entry"): when the domain
/// is ABSENT, the entry is created (the observed internal call
/// `this.#createDomainEntry()` — Q0530 DONE, the `create_entry` seam
/// mirrors it; the natural wiring is `create_domain_entry`) and
/// stored; the EXISTING entry is returned as-is when present (probe
/// P2: no create, no set, identity). `get_domain` fires EXACTLY once
/// per call in both branches (probe P1a/P2b). SEAMS (member-seams
/// convention; the registeredDomains Map is caller state):
/// `has_domain` ← `registeredDomains.has(domain)`; `set_domain` ←
/// `registeredDomains.set(domain, ...)`; `get_domain` ←
/// `registeredDomains.get(domain)`. The entry carrier is the GENERIC
/// `<E>` — the stored entry may be a pre-existing one (not only the
/// factory shape; nothing fabricated). Probe pins
/// (/tmp/opencode/b103_probe.js P1a/P2; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn get_or_create_domain_entry<E>(
    domain: &str,
    has_domain: impl FnOnce(&str) -> bool,
    create_entry: impl FnOnce() -> E,
    set_domain: impl FnOnce(&str, E),
    get_domain: impl FnOnce(&str) -> E,
) -> E {
    // JS: if (!this.registeredDomains.has(domain)) {
    //         this.registeredDomains.set(domain, this.#createDomainEntry());
    //     }
    if !has_domain(domain) {
        set_domain(domain, create_entry());
    }
    // JS: return this.registeredDomains.get(domain);
    get_domain(domain)
}

/// Clean-room `getDomainEntry(domain)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:132-137` (Q0532, JSDoc
/// `:127-131` "@returns {object|null} The domain entry"): absent →
/// `null` (probe P3b: `get` NOT called); present → the stored entry
/// as-is (probe P3a: identity). SEAMS (member-seams convention):
/// `has_domain` ← `registeredDomains.has(domain)`; `get_domain` ←
/// `registeredDomains.get(domain)`. The entry carrier is the GENERIC
/// `<E>` (nothing fabricated); the domain is used VERBATIM (no falsy
/// handling inside the method — the raw-domain falsy concern belongs
/// to the caller, the `loadBoostsFromStore` seam precedent). Probe
/// pins (/tmp/opencode/b103_probe.js P3; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn get_domain_entry<E>(
    domain: &str,
    has_domain: impl FnOnce(&str) -> bool,
    get_domain: impl FnOnce(&str) -> E,
) -> Option<E> {
    // JS: if (!this.registeredDomains.has(domain)) { return null; }
    if !has_domain(domain) {
        return None;
    }
    // JS: return this.registeredDomains.get(domain);
    Some(get_domain(domain))
}

/// Clean-room `readBoostsFromStore(done)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:519-524` (Q0552, JSDoc
/// `:513-518`): `this.#readFromDisk().then(data => { this.registeredDomains
/// = data; done(); })` — the PROMISE-ERASURE precedent (Q0005 `observe`:
/// the async machinery is erased; the `.then` callback body mirrors
/// SYNCHRONOUSLY: read → assign → done; probe P4 pins the sequence +
/// the data identity passthrough). SEAMS: `read_from_disk` ←
/// `this.#readFromDisk()` (Q0555 NOT_STARTED — s31; the seam returns
/// the resolved data — the caller models the async read);
/// `set_registered_domains` ← `this.registeredDomains = data` (the
/// member write); `done` ← the `done()` callback parameter. The disk
/// data carrier is the GENERIC `<D>` — its shape is NOT observed at
/// this position (only assigned through). Probe pins
/// (/tmp/opencode/b103_probe.js P4; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn read_boosts_from_store<D>(
    read_from_disk: impl FnOnce() -> D,
    set_registered_domains: impl FnOnce(D),
    done: impl FnOnce(),
) {
    // JS: this.#readFromDisk().then(data => { ... }) — promise erased.
    let data = read_from_disk();
    // JS: this.registeredDomains = data;
    set_registered_domains(data);
    // JS: done();
    done();
}

/// Clean-room `saveBoostToStore(boost)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:504-510` (Q0551, JSDoc
/// `:498-503` "@param {object | null} boost ... If null, only saves
/// existing boosts"): a TRUTHY boost fires `this.updateBoost(boost)`
/// (Q0549 NOT_STARTED — s9, seam; probe P6a: the EXACT boost object);
/// null/undefined skip it (probe P7 — JS truthiness on an `object |
/// null` parameter: only null/undefined are falsy, so `Option<B>`
/// covers the guard exactly); THEN `this.#writeToDisk(this.registeredDomains)`
/// (Q0557 NOT_STARTED — s21, seam; the registeredDomains member read
/// is caller-side — closure capture) and `this.notify()` (Q0550
/// NOT_STARTED, seam) in the observed order (probe P6a/P7). The
/// boost carrier is the GENERIC `<B>` (nothing fabricated). Probe
/// pins (/tmp/opencode/b103_probe.js P6/P7/P8b; Node v24
/// host-language reimplementation; NOT original-code runs).
pub fn save_boost_to_store<B>(
    boost: Option<B>,
    update_boost: impl FnOnce(B),
    write_to_disk: impl FnOnce(),
    notify: impl FnOnce(),
) {
    // JS: if (boost) { this.updateBoost(boost); }
    if let Some(boost) = boost {
        update_boost(boost);
    }
    // JS: this.#writeToDisk(this.registeredDomains);
    write_to_disk();
    // JS: this.notify();
    notify();
}

/// Observed default boost-name literal (`ZenBoostsManager.sys.mjs:198`
/// — the factory's `boostName`; the DEFAULT_ZAP_MODE child-side
/// default precedent).
pub const DEFAULT_BOOST_NAME: &str = "My Boost";

/// Observed `textCaseOverride` default literal
/// (`ZenBoostsManager.sys.mjs:222`; the TOGGLE_MODE_* private-const
/// precedent).
const TEXT_CASE_NONE: &str = "none";

/// Observed dot-position pair `{ x, y }` (`ZenBoostsManager.sys.mjs:204`
/// `dotPos`, `:208` `secondaryDotPos`) — the named-member shape is
/// observed (x/y), so the carrier keeps the names (the to_xy
/// anonymous-tuple precedent shapes plain polar pairs, not named
/// members).
#[derive(Clone, Debug, PartialEq)]
pub struct DotPos {
    /// Observed member `x`.
    pub x: f64,
    /// Observed member `y`.
    pub y: f64,
}

/// Pure data carrier of the observed `boostData` literal written by
/// `getEmptyBoostEntry` (Q0536): ALL nineteen observed members
/// (`ZenBoostsManager.sys.mjs:197-230`) — a factory WRITES every
/// member, so the carrier carries all of them (the NewDomainEntry
/// both-members precedent; the BoostDataWrite two-member scoping
/// note applies to a DIFFERENT position). The numeric members are
/// f64 (JS numbers are all f64 — `55`/`1` at `:207`/`:223` are
/// integer literals, f64-exact). The empty selector arrays at
/// `:225-226` carry NO fabricated elements — the element type
/// follows the selector family (`addZapSelectorToActive`'s
/// selector: string).
#[derive(Clone, Debug, PartialEq)]
pub struct EmptyBoostData {
    /// Observed member `boostName` — `"My Boost"` (`:198`).
    pub boost_name: String,
    /// Observed member `dotAngleDeg` — `131.61` (`:203`).
    pub dot_angle_deg: f64,
    /// Observed member `dotPos` — `{ x: 0.76, y: 0.66 }` (`:204`).
    pub dot_pos: DotPos,
    /// Observed member `dotDistance` — `0.91` (`:205`).
    pub dot_distance: f64,
    /// Observed member `secondaryDotAngleDegDelta` — `55` (`:207`).
    pub secondary_dot_angle_deg_delta: f64,
    /// Observed member `secondaryDotPos` — `{ x: 0.5, y: 0.81 }`
    /// (`:208`).
    pub secondary_dot_pos: DotPos,
    /// Observed member `brightness` — `0.5` (`:210`).
    pub brightness: f64,
    /// Observed member `saturation` — `0.5` (`:211`).
    pub saturation: f64,
    /// Observed member `contrast` — `0.75` (`:212`).
    pub contrast: f64,
    /// Observed member `fontFamily` — `""` (`:214`).
    pub font_family: String,
    /// Observed member `enableColorBoost` — `false` (`:216`).
    pub enable_color_boost: bool,
    /// Observed member `smartInvert` — `false` (`:217`).
    pub smart_invert: bool,
    /// Observed member `autoTheme` — `false` (`:220`).
    pub auto_theme: bool,
    /// Observed member `textCaseOverride` — `"none"` (`:222`).
    pub text_case_override: String,
    /// Observed member `sizeOverride` — `1` (`:223`).
    pub size_override: f64,
    /// Observed member `zapSelectors` — `[]` (`:225`).
    pub zap_selectors: Vec<String>,
    /// Observed member `focusSelectors` — `[]` (`:226`).
    pub focus_selectors: Vec<String>,
    /// Observed member `customCSS` — `""` (`:227`).
    pub custom_css: String,
    /// Observed member `changeWasMade` — `false` (`:229`).
    pub change_was_made: bool,
}

/// Pure data carrier of the observed factory output
/// `{ boostData: {...} }` (`ZenBoostsManager.sys.mjs:196-231`) — the
/// single observed member `boostData`.
#[derive(Clone, Debug, PartialEq)]
pub struct EmptyBoostEntry {
    /// Observed member `boostData` (`:197`).
    pub boost_data: EmptyBoostData,
}

/// Clean-room `getEmptyBoostEntry()`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:195-232` (Q0536, JSDoc
/// `:192-194` "@returns {object} Returns a new empty boost entry"):
/// a PURE factory — the literal is written VERBATIM (all nineteen
/// members; probe P1 pins every value), a fresh object per call with
/// DEEP isolation (the nested `dotPos`/`secondaryDotPos`/arrays are
/// fresh too — probe P2: distinct + nestedDistinct + mutation
/// isolated; the create_domain_entry factory precedent). The
/// call-site quirk is RECORDED, not fixed: `createNewBoost` `:247`
/// calls `this.getEmptyBoostEntry(domain)` — the factory declares NO
/// parameter, so JS ignores the extra argument; the port calls it
/// argument-free (a port shape cannot carry an ignored argument).
/// The data-dependency comment at `:200-202` ("These initial values
/// depend on each other...") and the `Choses`-typo comment at `:219`
/// are carried VERBATIM (data notes; quirks not fixed). Probe pins
/// (/tmp/opencode/b104_probe.js P1/P2; Node v24 host-language
/// reimplementation; NOT original-code runs).
#[must_use]
pub fn get_empty_boost_entry() -> EmptyBoostEntry {
    // JS: return { boostData: { ... } };
    EmptyBoostEntry {
        boost_data: EmptyBoostData {
            // JS: boostName: "My Boost", (:198)
            boost_name: DEFAULT_BOOST_NAME.to_string(),
            // The data-dependency comment (:200-202), verbatim:
            // "These initial values depend on each other. Changing
            // one means having to recalculate all of them manually."
            // JS: dotAngleDeg: 131.61, (:203)
            dot_angle_deg: 131.61,
            // JS: dotPos: { x: 0.76, y: 0.66 }, (:204)
            dot_pos: DotPos { x: 0.76, y: 0.66 },
            // JS: dotDistance: 0.91, (:205)
            dot_distance: 0.91,
            // JS: secondaryDotAngleDegDelta: 55, (:207 — integer
            // literal, f64-exact)
            secondary_dot_angle_deg_delta: 55.0,
            // JS: secondaryDotPos: { x: 0.5, y: 0.81 }, (:208)
            secondary_dot_pos: DotPos { x: 0.5, y: 0.81 },
            // JS: brightness: 0.5, (:210)
            brightness: 0.5,
            // JS: saturation: 0.5, (:211)
            saturation: 0.5,
            // JS: contrast: 0.75, (:212)
            contrast: 0.75,
            // JS: fontFamily: "", (:214)
            font_family: String::new(),
            // JS: enableColorBoost: false, (:216)
            enable_color_boost: false,
            // JS: smartInvert: false, (:217)
            smart_invert: false,
            // JS comment (:219), verbatim incl. the "Choses" typo:
            // "Choses theme based on Zen's workspace theme"
            // JS: autoTheme: false, (:220)
            auto_theme: false,
            // JS: textCaseOverride: "none", (:222)
            text_case_override: TEXT_CASE_NONE.to_string(),
            // JS: sizeOverride: 1, (:223 — integer literal, f64-exact)
            size_override: 1.0,
            // JS: zapSelectors: [], (:225)
            zap_selectors: Vec::new(),
            // JS: focusSelectors: [], (:226)
            focus_selectors: Vec::new(),
            // JS: customCSS: "", (:227)
            custom_css: String::new(),
            // JS: changeWasMade: false, (:229)
            change_was_made: false,
        },
    }
}

/// Pure data carrier of the observed boost record `{ id, domain,
/// boostEntry }` built by `createNewBoost` (`ZenBoostsManager.sys.mjs:252`)
/// — ALL three observed members. Unlike the load-position `DomainBoost`
/// (whose `boostEntry` flows through UNTOUCHED — the opaque BoostEntry),
/// the entry here is the FRESH factory output (observed concrete type
/// at this position — `:247`).
#[derive(Clone, Debug, PartialEq)]
pub struct CreatedBoost {
    /// Observed member `id` — the `crypto.randomUUID()` result (`:246`).
    pub id: String,
    /// Observed member `domain` — the parameter value verbatim (`:252`).
    pub domain: Option<String>,
    /// Observed member `boostEntry` — the fresh empty entry (`:247`).
    pub boost_entry: EmptyBoostEntry,
}

/// Clean-room `createNewBoost(domain)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:240-254` (Q0537, JSDoc
/// `:234-239` "@returns {object|null} The created boost with { id,
/// domain, boostEntry: { boostData } } or null"). FALSY-DOMAIN GUARD:
/// `!domain` → `console.error(DOMAIN_EXPECTED_ERROR)` (the SAME literal
/// as the sibling — the const's doc pins the reuse) + RETURN `null`
/// (the guard DIVERGES from `loadBoostsFromStore`'s continue-after-error
/// — already recorded in that port's doc, not unified); probe P3 pins
/// null/""/undefined: one error, null result, uuid NOT called, nothing
/// registered. HAPPY PATH (probe P4 order): `random_uuid` seam ←
/// `crypto.randomUUID()` → `get_empty_boost_entry()` — the INTRA-CLUSTER
/// factory call, wired DIRECTLY (Q0536 ported in the same batch; the
/// call-site extra argument is the recorded quirk above) →
/// `get_or_create_domain` seam ← `this.#getOrCreateDomainEntry(domain)`
/// (Q0531 DONE) → `set_boost_entry` seam ← `domainEntry.boostEntries.set(id,
/// boostEntry)`. VALUE-FLOW NUANCE (recorded): the getOrCreate RESULT is
/// not captured as a value — the set seam re-resolves the entry through
/// caller state (the registeredDomains Map); getOrCreate is IDEMPOTENT
/// and precedes the set (presence guaranteed), so the behaviour is
/// identical (the save_boost_to_store caller-side precedent; the
/// delete_domain_entry has/delete member-seams precedent). The domain
/// passes through VERBATIM (probe P5: unicode/braces). Probe pins
/// (/tmp/opencode/b104_probe.js P3/P4/P5/P7; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn create_new_boost(
    domain: Option<&str>,
    console_error: impl FnOnce(&str),
    random_uuid: impl FnOnce() -> String,
    get_or_create_domain: impl FnOnce(Option<&str>),
    set_boost_entry: impl FnOnce(Option<&str>, String, EmptyBoostEntry),
) -> Option<CreatedBoost> {
    // JS: if (!domain) { console.error("[ZenBoostsManager] Domain expected but got null."); return null; }
    if matches!(domain, None | Some("")) {
        console_error(DOMAIN_EXPECTED_ERROR);
        return None;
    }
    // JS: const id = crypto.randomUUID();
    let id = random_uuid();
    // JS: const boostEntry = this.getEmptyBoostEntry(domain); — the
    // factory declares no parameter (the call-site extra argument is
    // ignored by JS; recorded quirk — the port calls it argument-free).
    let boost_entry = get_empty_boost_entry();
    // JS: const domainEntry = this.#getOrCreateDomainEntry(domain);
    // (the result is not captured as a value — see the value-flow
    // nuance in the doc note).
    get_or_create_domain(domain);
    // JS: domainEntry.boostEntries.set(id, boostEntry);
    set_boost_entry(domain, id.clone(), boost_entry.clone());
    // JS: const boost = { id, domain, boostEntry }; return boost;
    Some(CreatedBoost {
        id,
        domain: domain.map(str::to_string),
        boost_entry,
    })
}

/// Fixed console message of the missing-id guard (observed literal,
/// `ZenBoostsManager.sys.mjs:293` — the domain-guard siblings reuse
/// DOMAIN_EXPECTED_ERROR at `:290`/`:314`; this ID string is a
/// DIFFERENT position, ported verbatim).
pub const ID_EXPECTED_ERROR: &str = "[ZenBoostsManager] ID expected but got null.";

/// The observed result shapes of `loadBoostFromStore` (Q0540): the
/// TWO record-producing branches + null (the falsy-domain path via
/// the creator's own guard — the JSDoc `@returns {object}` at `:286`
/// does not mention null; quirk recorded, not fixed; probe P6). The
/// variants mirror the two provenances: the STORED entry (opaque —
/// the load-position convention, the value flows through untouched)
/// vs the fresh factory output (the `CreatedBoost` B104 carrier —
/// returned AS-IS).
#[derive(Clone, Debug, PartialEq)]
pub enum LoadedBoost {
    /// The has-branch record `{ id, domain, boostEntry }` (`:300`).
    Existing {
        /// The raw `id` argument verbatim (None = null,
        /// Some("") = the empty string — the DomainBoost precedent).
        id: Option<String>,
        /// The raw `domain` argument verbatim.
        domain: Option<String>,
        /// The stored Map value, carried untouched (`:299`).
        boost_entry: BoostEntry,
    },
    /// The createNewBoost branch — the result AS-IS (`:302-303`),
    /// boxed for size balance (the large-variant lint) — the value
    /// is still the creator's result itself.
    Created(Box<CreatedBoost>),
}

/// Clean-room `loadBoostFromStore(domain, id)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:288-304` (Q0540, JSDoc
/// `:281-287` "@returns {object} Returns the boost with { id, domain,
/// boostEntry: { boostData } }"). BOTH guards CONTINUE (no return —
/// the load-sibling precedent; probe P345: domain-then-id order, each
/// fires once per falsy argument): the falsy domain logs
/// DOMAIN_EXPECTED_ERROR (`:290`), the falsy id logs ID_EXPECTED_ERROR
/// (`:293`). EXISTING branch (probe P1): `has(id)` → the record with
/// the STORED entry (identity). CREATED branch (probe P2):
/// `this.createNewBoost(domain)` — the result AS-IS (identity; the
/// Q0537 port wires DIRECTLY). NULL path (probe P6): a falsy domain
/// with no entry returns the creator's own null (the JSDoc omits
/// null — quirk recorded). SEAMS (member-seams convention; the
/// registeredDomains Map + its entries are caller state):
/// `console_error` ← the two `console.error` calls (impl Fn — the
/// multi-call convention, the applier.rs precedent);
/// `get_or_create_domain`
/// ← `this.#getOrCreateDomainEntry(domain)` (Q0531 DONE — the result
/// is not captured as a value: the has/get seams re-resolve through
/// caller state; getOrCreate is idempotent and precedes them — the
/// B104 value-flow nuance); `has_boost`/`get_boost` ←
/// `domainEntry.boostEntries.has(id)`/`.get(id)` (the RAW domain+id
/// flow in — falsy included, the load-position precedent);
/// `create_boost` ← `this.createNewBoost(domain)` (Option — the
/// creator's falsy-domain guard yields null, probe P6). Probe pins
/// (/tmp/opencode/b105_probe.js P1/P2/P345/P6; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn load_boost_from_store(
    domain: Option<&str>,
    id: Option<&str>,
    console_error: impl Fn(&str),
    get_or_create_domain: impl FnOnce(Option<&str>),
    has_boost: impl FnOnce(Option<&str>, Option<&str>) -> bool,
    get_boost: impl FnOnce(Option<&str>, Option<&str>) -> BoostEntry,
    create_boost: impl FnOnce(Option<&str>) -> Option<CreatedBoost>,
) -> Option<LoadedBoost> {
    // JS: if (!domain) { console.error("[ZenBoostsManager] Domain expected but got null."); }
    // — no return: the sequence CONTINUES.
    if matches!(domain, None | Some("")) {
        console_error(DOMAIN_EXPECTED_ERROR);
    }
    // JS: if (!id) { console.error("[ZenBoostsManager] ID expected but got null."); }
    // — no return: CONTINUES (domain-then-id order, probe P345).
    if matches!(id, None | Some("")) {
        console_error(ID_EXPECTED_ERROR);
    }
    // JS: const domainEntry = this.#getOrCreateDomainEntry(domain);
    get_or_create_domain(domain);
    // JS: if (domainEntry.boostEntries.has(id)) {
    if has_boost(domain, id) {
        // JS: const boostEntry = domainEntry.boostEntries.get(id);
        let boost_entry = get_boost(domain, id);
        // JS: return { id, domain, boostEntry };
        return Some(LoadedBoost::Existing {
            id: id.map(str::to_string),
            domain: domain.map(str::to_string),
            boost_entry,
        });
    }
    // JS: const boost = this.createNewBoost(domain);
    // JS: return boost; — the falsy-domain path yields null through
    // the creator's own guard (probe P6). The variant boxes the
    // result (size balance) — the value is still AS-IS.
    create_boost(domain).map(|b| LoadedBoost::Created(Box::new(b)))
}

/// Pure data carrier of the domain entry as read by
/// `loadActiveBoostFromStore` (Q0541): the TWO observed members —
/// `boostEntries` (the Map in INSERTION order as pairs — the
/// DomainBoostsEntry convention; size/has/get read through it) and
/// `activeBoostId` (`:324-328`). Each unit carries only the members
/// it reads (the DomainEntry/DomainBoostsEntry scoping notes); the
/// value type is the opaque `BoostEntry` marker (the load-position
/// convention — the values flow through untouched).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadActiveDomainEntry {
    /// Observed member `boostEntries` — Map pairs in insertion order.
    pub boost_entries: Vec<(String, BoostEntry)>,
    /// Observed member `activeBoostId` — `null` or the active key.
    pub active_boost_id: Option<String>,
}

/// The observed result shapes of `loadActiveBoostFromStore` (Q0541):
/// the TWO record-producing branches (null is the `Option` return
/// itself — `:332` + the falsy-domain path via the creator's guard;
/// the JSDoc `@returns {object | null}` at `:310`).
#[derive(Clone, Debug, PartialEq)]
pub enum LoadedActiveBoost {
    /// The empty-map branch — the createNewBoost result AS-IS
    /// (`:321`), boxed for size balance (the large-variant lint) —
    /// the value is still the creator's result itself.
    Created(Box<CreatedBoost>),
    /// The has(activeBoostId) branch record (`:328`).
    Active {
        /// `domainEntry.activeBoostId` verbatim (`:328`).
        id: Option<String>,
        /// The raw `domain` argument verbatim.
        domain: Option<String>,
        /// The stored Map value, carried untouched (`:325-327`).
        boost_entry: BoostEntry,
    },
}

/// Clean-room `loadActiveBoostFromStore(domain)`. Original
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:312-333` (Q0541, JSDoc
/// `:306-311` "@returns {object | null}"). The falsy-domain guard
/// CONTINUES (no return — probe P12: logged, then the sequence runs).
/// THREE outcomes: (a) ABSENT entry → `null` (`:332`; probe P7/P13 —
/// create NOT called); (b) EMPTY map (`size === 0`, `:320`) →
/// `this.createNewBoost(domain)` AS-IS (probe P8 — identity; the
/// falsy-domain route yields the creator's null); (c) the
/// `has(activeBoostId)` branch (`:324-328`) → the record with the
/// STORED entry (identity; probe P9). NUANCES (recorded): the
/// has→get pair collapses into ONE find (Map semantics:
/// has⟺get-presence — no observable interleaving; the total mirror
/// without expect); a null `activeBoostId` — JS `has(null)` is false
/// on the string-keyed Map, the Rust Option skip mirrors (probe P10);
/// `activeBoostId` set but absent from the Map → falls through to
/// null (probe P11). SEAMS (member-seams convention): `console_error`
/// ← the guard; `get_domain_entry` ← `this.#getDomainEntry(domain)`
/// (Q0532 DONE — the raw falsy domain flows in, the load-position
/// precedent); `create_boost` ← `this.createNewBoost(domain)` (the
/// Q0537 port — Option, the creator's guard). Probe pins
/// (/tmp/opencode/b105_probe.js P7-P13; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn load_active_boost_from_store(
    domain: Option<&str>,
    console_error: impl FnOnce(&str),
    get_domain_entry: impl FnOnce(Option<&str>) -> Option<LoadActiveDomainEntry>,
    create_boost: impl FnOnce(Option<&str>) -> Option<CreatedBoost>,
) -> Option<LoadedActiveBoost> {
    // JS: if (!domain) { console.error("[ZenBoostsManager] Domain expected but got null."); }
    // — no return: CONTINUES (probe P12).
    if matches!(domain, None | Some("")) {
        console_error(DOMAIN_EXPECTED_ERROR);
    }
    // JS: const domainEntry = this.#getDomainEntry(domain);
    // JS: if (domainEntry) {
    if let Some(entry) = get_domain_entry(domain) {
        // JS: if (domainEntry.boostEntries.size === 0) {
        //     return this.createNewBoost(domain);
        // } — the result AS-IS (probe P8; boxed for size balance).
        if entry.boost_entries.is_empty() {
            return create_boost(domain).map(|b| LoadedActiveBoost::Created(Box::new(b)));
        }
        // JS: if (domainEntry.boostEntries.has(domainEntry.activeBoostId)) {
        //     const boostEntry = domainEntry.boostEntries.get(domainEntry.activeBoostId);
        //     return { id: domainEntry.activeBoostId, domain, boostEntry };
        // } — the has→get pair collapses into ONE find (see the doc
        // note); the null activeBoostId skip mirrors has(null)=false.
        if let Some(key) = entry.active_boost_id.as_deref() {
            if let Some((_, boost_entry)) =
                entry.boost_entries.iter().find(|(k, _)| k.as_str() == key)
            {
                return Some(LoadedActiveBoost::Active {
                    id: entry.active_boost_id.clone(),
                    domain: domain.map(str::to_string),
                    boost_entry: *boost_entry,
                });
            }
        }
    }
    // JS: return null;
    None
}

// --- Q0573: areTabsOnRightSide (ZenBoostsManager.sys.mjs:1048) ---

/// Clean-room port: the vertical-tabs side probe (`areTabsOnRightSide`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:1048-1050`, Q0573 — the
/// private `#` method ported as a free function over the host seam).
/// The DOTTED pref key «zen.tabs.vertical.right-side» is port-owned
/// VERBATIM (dots, NOT underscores — probe R1); the answer returns
/// VERBATIM (true/false — the port coerces nothing); ZERO input
/// surface (the key is the CONSTANT literal). Probe b169_probe.js
/// R1–R3, P-R.
#[must_use]
pub fn are_tabs_on_right_side(get_bool_pref: impl FnOnce(&str) -> bool) -> bool {
    // JS: return Services.prefs.getBoolPref("zen.tabs.vertical.right-side");
    get_bool_pref("zen.tabs.vertical.right-side")
}

// --- Q0550: notify (ZenBoostsManager.sys.mjs:495) ---

/// Clean-room port: the boosts-data update broadcast (`notify`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:495-497`, Q0550). The
/// B169 kill-broadcast SHAPE: `Services.obs.notifyObservers(null,
/// "zen-boosts-update")` — the subject is the literal NULL →
/// `None` (NOT undefined — the K1 differential); the topic
/// «zen-boosts-update» is port-owned VERBATIM (FAMILY DIFFERENTIAL
/// vs the Q0455 kill topic «zen-boosts-kill-editor» — the two
/// one-liners never share a topic, probe N2); NO return value
/// (JS undefined → ()); ZERO input surface. Probe b170_probe.js
/// N1–N3, P-N.
pub fn notify(notify_observers: impl FnOnce(Option<u64>, &str)) {
    // JS: Services.obs.notifyObservers(null, "zen-boosts-update");
    notify_observers(None, "zen-boosts-update");
}

// --- B241: the size-override pipeline trio (:44/:83/:93) ---

// --- Q0524: observe (ZenBoostsManager.sys.mjs:44) ---

/// Clean-room port: the boosts observer dispatcher (`observe
/// (subject, topic)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:44-53`,
/// Q0524 — size 10): the switch on the TWO PORT-SIDE VERBATIM
/// literals — «zen-boost-applied» → the `#applySizeOverride(subject)`
/// leg (subject — a PLAIN value riding the argument);
/// «zen-space-gradient-update» → the `#syncWorkspaceAccents()` leg
/// (Q0527 — ported B299 as sync_workspace_accents; the seam covers
/// the call — the B299 CHAIN-WITNESS wires the real port); NO default
/// arm — an unknown topic falls through SILENTLY (0 legs; the
/// switch-mirror). NAME COLLISION (recorded — the store_path /
/// glance-observe precedents): the canonical name `observe` is
/// ALREADY flat-exported by zen::mods (and zen::glance carries its
/// own at the full path) — this port is NOT flat-re-exported at
/// the boosts level; the canonical path is
/// zen::boosts::manager_ops::observe (the test binaries and the
/// audit attribution use exactly that path). The leading-`#`
/// convention is DROPPED (B171) — observe is a PUBLIC method here.
/// Legs: 1 (the dispatched target) / 0 (unknown topic) (probe
/// b241_probe.js P1 witnesses).
pub fn observe(
    subject: u64,
    topic: &str,
    apply_size_override: impl FnOnce(u64),
    sync_workspace_accents: impl FnOnce(),
) {
    // JS: switch (topic) { case "zen-boost-applied": ...
    //         case "zen-space-gradient-update": ... }
    match topic {
        // JS: this.#applySizeOverride(subject); — the in-family
        // port (Q0528) via seam (the B233/B238 convention).
        "zen-boost-applied" => apply_size_override(subject),
        // JS: this.#syncWorkspaceAccents(); — the Q0527 seam.
        "zen-space-gradient-update" => sync_workspace_accents(),
        // JS: NO default — the unknown topic falls through.
        _ => {}
    }
}

// --- Q0528: applySizeOverride (ZenBoostsManager.sys.mjs:83) ---

/// Clean-room port: the size-override applier (`#applySizeOverride
/// (windowGlobal)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:83-91`,
/// Q0528 — size 9): the windowGlobal property chains
/// (documentURI?.asciiHost / browsingContext.top.embedderElement)
/// are HOST-SIDE reads — the values ride the arguments (domain:
/// Option<&str> — None/«» falsy; browser: Option<u64> — None
/// falsy; the B236 l10n-chain precedent + the B238 truthiness
/// family); the `!domain || !browser || !this.registeredBoostForDomain(domain)`
/// GUARD is the || SHORT-CIRCUIT (the registered leg fires ONLY
/// when both values are truthy; registered-false → the leg RAN
/// (1 leg) then the early return); guard-true → the load leg
/// (`this.loadActiveBoostFromStore(domain).boostEntry` +
/// `{ boostData }` + `.sizeOverride` — ONE call-site leg, the
/// chain host-side; the null-load crash path is OUT of scope —
/// the guard precedes it; recorded) THEN the in-family update leg
/// (Q0529 via seam — the handle + the loaded f64). Legs: 0
/// (domain/browser falsy) / 1 (registered-false) / 3 (guard-true)
/// (probe b241_probe.js P2 witnesses). The leading-`#` convention
/// is DROPPED (B171).
pub fn apply_size_override(
    domain: Option<&str>,
    browser: Option<u64>,
    registered_boost_for_domain: impl FnOnce(&str) -> bool,
    load_size_override: impl FnOnce(&str) -> f64,
    update_boost_size_override: impl FnOnce(u64, f64),
) {
    // JS: const domain = windowGlobal.documentURI?.asciiHost; —
    // the falsy mirror: None/«» (the B238 truthiness family).
    let d = match domain {
        Some(d) if !d.is_empty() => d,
        _ => return, // the || SHORT-CIRCUIT — the rest NEVER runs.
    };
    // JS: const browser = windowGlobal.browsingContext.top.embedderElement;
    // — the falsy mirror: None (a DOM element — always truthy when present).
    let browser_handle = match browser {
        Some(handle) => handle,
        None => return, // the || SHORT-CIRCUIT.
    };
    // JS: !this.registeredBoostForDomain(domain) — the third
    // operand; the leg RAN even when it refuses.
    if !registered_boost_for_domain(d) {
        return;
    }
    // JS: const { boostData } = this.loadActiveBoostFromStore(domain).boostEntry;
    // — ONE call-site leg (the destructure + the sizeOverride read
    // are the host-side chain; the f64 rides back).
    let size_override = load_size_override(d);
    // JS: this.updateBoostSizeOverride(browser, boostData.sizeOverride);
    // — the in-family Q0529 leg via seam.
    update_boost_size_override(browser_handle, size_override);
}

// --- Q0529: updateBoostSizeOverride (ZenBoostsManager.sys.mjs:93) ---

/// Clean-room port: the zoom applier (`updateBoostSizeOverride
/// (browser, sizeOverride, disable = false)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:93-101`, Q0529 — size
/// 9): the f64 TRUTHINESS guard — the JS `sizeOverride &&`
/// truthiness mirror (the when_cutoff precedent: `!is_nan &&
/// != 0.0` — NaN/0/-0 falsy; the operand order mirrors the JS
/// evaluation — truthiness BEFORE isFinite) + the EXPLICIT
/// `isFinite(sizeOverride)` + the `(sizeOverride !== 1 ||
/// disable)` strict comparison (the JS default `disable = false`
/// rides the explicit bool parameter). Guard-true → the
/// `browser.ownerGlobal.FullZoom?.setZoom(sizeOverride, browser)`
/// leg — the property chain + the optional call HOST-SIDE (the
/// B236 l10n-chain precedent); the leg carries (browser, size).
/// Legs: 0 (guard) / 1 (setZoom) (probe b241_probe.js P3
/// witnesses — the f64 matrix: 0/-0/NaN/±Infinity/1.0×disable/
/// 2.5/0.5). The f64 fidelity model: the when_cutoff precedent
/// (IEEE semantics at every edge).
pub fn update_boost_size_override(
    browser: u64,
    size_override: f64,
    disable: bool,
    set_zoom: impl FnOnce(u64, f64),
) {
    // JS: if (sizeOverride && isFinite(sizeOverride) && (sizeOverride !== 1 || disable))
    // — the truthiness mirror (!is_nan + != 0.0), then isFinite,
    // then the !==1||disable comparison — the JS operand order.
    if !size_override.is_nan()
        && size_override != 0.0
        && size_override.is_finite()
        && (size_override != 1.0 || disable)
    {
        // JS: browser.ownerGlobal.FullZoom?.setZoom(sizeOverride, browser);
        // — the chain + the optional call host-side.
        set_zoom(browser, size_override);
    }
}

// --- B245: canBoostSite (Q0560, ZenBoostsManager.sys.mjs:681-686) ---

/// Clean-room port: the boost-eligibility check (`canBoostSite(uri)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:681-686`, Q0560 — size 6):
/// the guard `!uri || !uri.schemeIs` — BOTH legs host-resolved into the
/// two parameters (the uri OBJECT presence → `uri_present`; the schemeIs
/// METHOD presence → the `Option` seam — the B167/B233 duck-typing
/// convention: `None` = the method is missing on the object) — THEN the
/// `||` SHORT-CIRCUIT over the two scheme checks («http» THEN «https»:
/// the first truthy result skips the second call — probe b245_probe.js
/// C3/C4 pin the call sequence; C6 pins the truthy-not-true passthrough:
/// the seam's return value IS the JS `||` operand). The `!uri` leg
/// short-circuits BEFORE the method read (a null uri never touches
/// `.schemeIs` — no TypeError path).
pub fn can_boost_site(uri_present: bool, scheme_is: Option<impl FnMut(&str) -> bool>) -> bool {
    // JS: if (!uri || !uri.schemeIs) { return false; }
    if !uri_present {
        return false;
    }
    let Some(mut scheme_is) = scheme_is else {
        return false;
    };
    // JS: return uri.schemeIs("http") || uri.schemeIs("https"); — the
    // `||` short-circuit; the scheme literals are port-owned VERBATIM.
    scheme_is("http") || scheme_is("https")
}

// --- B245: shareBoost (Q0562, ZenBoostsManager.sys.mjs:809-814) ---

/// Pure data carrier of the observed `gDialogBox.open` argument object
/// (`{ parentWindow, browser, boost }`, `ZenBoostsManager.sys.mjs:812`):
/// the three field names observed at the call site; the values ride the
/// arguments (the window handle is a host value; the boost shape is the
/// `share_dialog::ShareDialogBoost` carrier — the :807 doc comment
/// «The boost: { id, domain, boostEntry }» matches its fields; the
/// multi-position carrier precedent — Q0422).
pub struct ShareBoostDialogArgs<'a> {
    /// `parentWindow` — the window the dialog shows in (:812; the value
    /// passes through UNCHANGED — the same handle the JS reads as the
    /// `gDialogBox` receiver).
    pub parent_window: u64,
    /// `browser` — the browser showing the boosted page (:809 default
    /// `null` → `None`; probe S3/S6).
    pub browser: Option<u64>,
    /// `boost` — `{ id, domain, boostEntry }` (:807 doc + :812).
    pub boost: &'a ShareDialogBoost,
}

/// Clean-room port: the share-dialog opener (`shareBoost(parentWindow,
/// boost, browser = null)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:
/// 809-814`, Q0562 — size 6): ONE delegation — `parentWindow.gDialogBox.
/// open(URL, { parentWindow, browser, boost })` — with the URL literal
/// port-owned VERBATIM «chrome://browser/content/zen-components/windows/
/// zen-boost-share.xhtml» (probe S1). The RETURN is the open call's
/// result — the JS Promise is host-side (the B224 sync-port convention);
/// the seam carries the handle (`u64`) and the port returns it unchanged
/// (probe S4 pins the passthrough). SEAM: `open` ←
/// `parentWindow.gDialogBox.open(url, args)`. The default `browser =
/// null` (:809) is the caller's `Option` (`None`; Rust has no
/// default-argument marker — the carrier documents it; probe S3).
pub fn share_boost(
    parent_window: u64,
    boost: &ShareDialogBoost,
    browser: Option<u64>,
    open: impl FnOnce(&str, ShareBoostDialogArgs) -> u64,
) -> u64 {
    // JS: return parentWindow.gDialogBox.open(
    //   "chrome://browser/content/zen-components/windows/zen-boost-share.xhtml",
    //   { parentWindow, browser, boost });
    open(
        "chrome://browser/content/zen-components/windows/zen-boost-share.xhtml",
        ShareBoostDialogArgs {
            parent_window,
            browser,
            boost,
        },
    )
}

// --- B247: selectorsForMode (Q0542, ZenBoostsManager.sys.mjs:342-348) ---

/// Clean-room port: the mode-keyed selector-list accessor
/// (`#selectorsForMode(boostData, mode)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:342-348`, Q0542 — size 7;
/// JSDoc `:335-341` "@param {string} mode - «zap» or «focus» / @returns
/// {Array} The entries of that mode"). The private-`#` convention is
/// DROPPED (B171). The TERNARY is INTERNAL (no seam): «focus» →
/// «focusSelectors», EVERYTHING ELSE → «zapSelectors» — the literals
/// are port-owned VERBATIM; `===` is CASE-SENSITIVE (probe S3b: «FOCUS»
/// takes the else leg; S3: «» too). The FALSY GUARD `!boostData[key]`
/// is seam-scoped: the seam carries the OBSERVED value shape (the
/// selector list — the factory writes `[]` at `:225-226`, the consumers
/// push strings), `None` = absent/undefined/null → the `[]` CREATE
/// fires (probe S6); `Some([])` is TRUTHY in JS → returned AS-IS (probe
/// S5 — the falsy check does NOT fire on the empty array). The
/// read→write→read sequence COLLAPSES into read→(write)→unwrap (the
/// has→get collapse precedent — the second JS read at `:347` is a
/// side-effect-free re-read of the property; probe S1b pins the JS
/// double-read the port mirrors behaviourally). IDENTITY NUANCE
/// (recorded): JS returns the STORED array by REFERENCE — consumer
/// mutations persist without a re-call (probe S4); the Rust seam
/// carries the VALUE, so consumer-side persistence is a consumer-seam
/// concern (the add/removeZapSelectorToActive Q0543/Q0544 future
/// batches). The truthy non-array passthrough (probe S7 — a string
/// value returns VERBATIM) is a JS falsiness quirk OUTSIDE the seam's
/// observed range (recorded, not modelled). Probe pins
/// (/tmp/opencode/b247_probe.js S1–S7; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn selectors_for_mode(
    mode: &str,
    get_key: impl FnOnce(&str) -> Option<Vec<String>>,
    set_key: impl FnOnce(&str, Vec<String>),
) -> Vec<String> {
    // JS: const key = mode === "focus" ? "focusSelectors" : "zapSelectors";
    let key = if mode == "focus" {
        "focusSelectors"
    } else {
        "zapSelectors"
    };
    // JS: if (!boostData[key]) { boostData[key] = []; }
    let value = get_key(key);
    if value.is_none() {
        set_key(key, Vec::new());
    }
    // JS: return boostData[key]; — the collapse (see the doc note).
    value.unwrap_or_default()
}

// --- B247: updateBoost (Q0549, ZenBoostsManager.sys.mjs:482-490) ---

/// Clean-room port: the in-memory boost update (`updateBoost(boost)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:482-490`, Q0549 — size 9;
/// JSDoc `:477-481` "@param {object} boost - The target boost"): the
/// DESTRUCTURE `{ domain, id, boostEntry }` — the three members ride
/// the arguments (the load-position RAW precedent; the falsy `id` is
/// REACHABLE — the editor `updateCurrentBoost` `ZenBoostsEditor.mjs:
/// 1475-1481` passes `loadBoostFromStore` records whose `id`/`domain`
/// carry the raw arguments verbatim; probe U3). Leg 1
/// `#getOrCreateDomainEntry(domain)` — the high-level seam (the
/// create_new_boost/load_boost_from_store precedent: the result is NOT
/// captured as a value — the set leg re-resolves the entry through
/// caller state; getOrCreate is idempotent and precedes the set, probe
/// U7). Leg 2 `domainEntry.boostEntries.set(id, boostEntry)` — the set
/// seam carries (domain, id, entry): the Map key accepts the null id
/// VERBATIM (probe U3 — JS `Map.set(null, ...)` is legal). Leg 3
/// `#syncBoostToBackend(domain)` — Q0525 NOT_STARTED (the
/// unported-covering rule; the sync_all_boosts_to_backend seam
/// precedent — the raw falsy domain flows in, probe U2). Leg 4
/// `this.notify()` — the Q0550 DONE port COMPOSED DIRECTLY (the B246
/// unzap composition precedent — the body exists exactly once here;
/// «zen-boosts-update» rides inside, probe U4). The entry carrier is
/// the GENERIC `<E>` (the EmptyBoostEntry factory origin vs the opaque
/// stored `BoostEntry` origin — nothing fabricated; the
/// save_boost_to_store generic-B precedent). Probe pins
/// (/tmp/opencode/b247_probe.js U1–U7; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn update_boost<E>(
    domain: Option<&str>,
    id: Option<&str>,
    boost_entry: E,
    get_or_create_domain: impl FnOnce(Option<&str>),
    set_boost_entry: impl FnOnce(Option<&str>, Option<&str>, E),
    sync_boost_to_backend: impl FnOnce(Option<&str>),
    notify_observers: impl FnOnce(Option<u64>, &str),
) {
    // JS: const domainEntry = this.#getOrCreateDomainEntry(domain);
    // — the result NOT captured as a value (the doc note).
    get_or_create_domain(domain);
    // JS: domainEntry.boostEntries.set(id, boostEntry);
    set_boost_entry(domain, id, boost_entry);
    // JS: this.#syncBoostToBackend(domain); — the Q0525 seam.
    sync_boost_to_backend(domain);
    // JS: this.notify(); — the Q0550 DONE port composed directly.
    notify(notify_observers);
}

// --- B247: registeredBoostForDomain (Q0559, ZenBoostsManager.sys.mjs:663-672) ---

/// Clean-room port: the registered-boost probe (`registeredBoostForDomain
/// (domain)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:663-672`, Q0559
/// — size 10; JSDoc `:657-662` "@returns {boolean} True if a boost
/// exists for the domain and is active, false otherwise"). The
/// falsy-carrying domain (`Option<&str>` — the load-position RAW
/// precedent): the null route is REACHABLE through `updateBoost` →
/// `#syncBoostToBackend(null)` (the destructure carries the raw
/// domain) → here `#getDomainEntry` → `has(null)` = false on the
/// string-keyed Map → null → the guard fails → false. Leg 1
/// `#getDomainEntry(domain)` — the high-level seam (the
/// load_active_boost_from_store `:758` precedent — the raw falsy domain
/// flows in; the GENERIC `<E>` — the guard tests PRESENCE only,
/// nothing fabricated; probe R1 witnesses the guard). Leg 2 — ONLY
/// when the entry is present: the chain `boost?.boostEntry.boostData.
/// changeWasMade ?? false` RIDES BACK through the seam (the
/// apply_size_override `load_size_override` f64-rideback precedent —
/// the chain spans the `loadActiveBoostFromStore` result whose
/// Active-branch `boostEntry` is the OPAQUE `BoostEntry` at the load
/// position: the member read is host-side). The seam range is BOOL
/// (the JSDoc `{boolean}`; the observed values: the factory `false` at
/// `:229`, the editor `true` at `:916`); the probe pins the JS `??`
/// NULLISH-only semantics as the documented differential (R5
/// undefined → false; R6 «yes»/R7 0 ride VERBATIM — the port's bool
/// seam models the observed contract). Guard-first order (probe R8:
/// getDomainEntry THEN loadActive — the load leg NEVER fires without
/// the entry, probe R1). Probe pins (/tmp/opencode/b247_probe.js R1–R8;
/// Node v24 host-language reimplementation; NOT original-code runs).
pub fn registered_boost_for_domain<E>(
    domain: Option<&str>,
    get_domain_entry: impl FnOnce(Option<&str>) -> Option<E>,
    load_active_change_was_made: impl FnOnce(Option<&str>) -> bool,
) -> bool {
    // JS: const domainEntry = this.#getDomainEntry(domain);
    // JS: if (domainEntry) {
    if get_domain_entry(domain).is_some() {
        // JS: const boost = this.loadActiveBoostFromStore(domain);
        // JS: return boost?.boostEntry.boostData.changeWasMade ?? false;
        // — the chain RIDES BACK through the seam (the doc note).
        load_active_change_was_made(domain)
    } else {
        // JS: return false;
        false
    }
}

// --- B247: isValidSharedDomain (Q0563, ZenBoostsManager.sys.mjs:816-825) ---

/// The port-owned VERBATIM shared-domain pattern
/// (`/^[a-z0-9.-]{1,253}$/i` at `ZenBoostsManager.sys.mjs:817` — the
/// JS `i` flag rides the Rust `(?i)` prefix; the history.rs
/// LazyLock+expect precedent).
static DOMAIN_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[a-z0-9.-]{1,253}$").expect("statically valid shared-domain pattern")
});

/// Clean-room port: the shared-boost domain validator
/// (`isValidSharedDomain(domain)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:816-825`, Q0563 — size 10;
/// NO JSDoc — the method directly follows the `shareBoost` JSDoc
/// block): the `typeof domain !== "string"` guard — `Option<&str>`
/// carries the observed non-string case (None = undefined/null — the
/// callers `ZenBoostsManager.sys.mjs:837` `shared?.domain` and
/// `ZenShareManager.mjs:412` `preview.doc.shared.domain`; the
/// number/object typeof cases are ABSORBED by the typed signature —
/// unobserved at the call sites; probe V3 documents); the `||`
/// SHORT-CIRCUIT — the regex NEVER evaluates for None (probe V1); the
/// `{1,253}` QUANTIFIER rejects «» (probe V4) and 254+ characters
/// (probe V6). The URL leg COMPOSES the early `url` port (`:12` — the
/// `:821-824` host comparison): the template literal «https://
/// {domain}/» is port-side VERBATIM (probe V14 — the seam receives the
/// BUILT URL string); the seam `None` = the WHATWG constructor THREW →
/// the `catch` leg → false (the early port's `None → false`). EMPIRICAL
/// QUIRKS (probe-verified): «0» → the host «0.0.0.0» (the IPv4
/// shorthand) ≠ «0» → FALSE (probe V9 — the mismatch route);
/// «999.999.999.999» → THROW → the CATCH leg (probe V10 — the catch
/// witness); dot-labels «.com»/«com.»/«a..b» preserved → TRUE (probe
/// V12); the uppercase host lowercases by the URL parser —
/// `to_lowercase` ≡ JS `toLowerCase` for the ASCII-scoped regex class
/// (probe V8). Probe pins (/tmp/opencode/b247_probe.js V1–V14; Node
/// v24 host-language reimplementation; NOT original-code runs).
pub fn is_valid_shared_domain(
    domain: Option<&str>,
    url_host: impl FnOnce(&str) -> Option<String>,
) -> bool {
    // JS: if (typeof domain !== "string" || !/^[a-z0-9.-]{1,253}$/i.test(domain)) {
    //         return false; } — the || SHORT-CIRCUIT (the regex NEVER
    // runs for None — probe V1).
    let d = match domain {
        Some(d) if DOMAIN_PATTERN.is_match(d) => d,
        _ => return false,
    };
    // JS: try { return new URL(`https://${domain}/`).host === domain.
    //     toLowerCase(); } catch (e) { return false; } — the early
    // `url` port composes the comparison; the seam None = the throw →
    // the catch leg.
    url(d, url_host(&format!("https://{d}/")).as_deref())
}

// --- B251: the ZenBoostsManager zap add/remove pair + CSS read/write pair
// --- (Q0543/Q0544/Q0556/Q0558 — user-confirmed «Zap-пара + CSS-пара»).

/// Fixed console message of the active-boost-null guard (observed literal,
/// `ZenBoostsManager.sys.mjs:360` (add) and `:382` (remove); the sibling
/// `clear` guard `:457` reuses the same string — data, ported verbatim;
/// the DOMAIN_EXPECTED_ERROR sibling precedent).
pub const ZAP_ACTIVE_NULL_ERROR: &str = "[ZenBoostsManager] Active boost is null";

/// Clean-room port: the zap-selector adder
/// (`addZapSelectorToActive(selector, domain, mode = "zap")` —
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:357`, Q0543 — size 14, SYNC):
/// `const boost = this.loadActiveBoostFromStore(domain); if (!boost) {
/// console.error("[ZenBoostsManager] Active boost is null"); return; }
/// const entries = this.#selectorsForMode(boost.boostEntry.boostData, mode);
/// if (!entries.includes(selector)) { entries.push(selector); }
/// this.updateBoost(boost);` — the FALSY GUARD is port-side (probe Z1: the
/// console.error leg with the VERBATIM message, then SILENT return); the
/// loadActiveBoostFromStore chain (Q0541 DONE) is host-wired — the seam
/// yields the resolved handle (the boostData read `boost.boostEntry
/// .boostData` is host-side — the rideback precedent); the selectorsForMode
/// leg (Q0542 DONE B247) is host-wired (mode + handle in, the entries list
/// out); the DEFAULT PARAMETER `mode = "zap"` resolves port-side
/// (`Option<&str>::unwrap_or` — the B248 convention; probe Z5/Z6); the
/// INCLUDES-CHECK is port-side (probe Z4: an existing selector does NOT
/// duplicate); the updateBoost leg (Q0549 DONE B247) receives the SAME
/// handle (probe Z7). The THREE-leg order (load → selectors → update) is
/// port-side (probe Z2/Z7b). MUTATION MODELING: the JS `entries` is the
/// LIVE list (`boostData[key]` — the #selectorsForMode returns the member
/// reference); `push` mutates it in place. The seam yields a SNAPSHOT; the
/// port decides the delta and RETURNS the final list for the host to apply
/// (the written-state convention — the on_toggle_invert tuple precedent;
/// the JS method itself returns undefined → the falsy-guard path maps to
/// `None`).
pub fn add_zap_selector_to_active(
    selector: &str,
    domain: Option<&str>,
    mode: Option<&str>,
    console_error: impl FnOnce(&str),
    load_active_boost: impl FnOnce(Option<&str>) -> Option<u64>,
    selectors_for_mode: impl FnOnce(&str, u64) -> Vec<String>,
    update_boost: impl FnOnce(u64),
) -> Option<Vec<String>> {
    // JS: const boost = this.loadActiveBoostFromStore(domain); — the Q0541
    // DONE chain is host-wired; the seam yields the resolved handle.
    let boost = load_active_boost(domain);
    // JS: if (!boost) { console.error("[ZenBoostsManager] Active boost is
    // null"); return; } — the falsy guard (probe Z1); the JS `return;`
    // yields undefined → None.
    let Some(boost) = boost else {
        console_error(ZAP_ACTIVE_NULL_ERROR);
        return None;
    };
    // JS: const entries = this.#selectorsForMode(boost.boostEntry.boostData,
    // mode); — the Q0542 DONE port is host-wired; the boostData read is
    // host-side; the default parameter resolves port-side.
    let mode_text = mode.unwrap_or("zap");
    let mut entries = selectors_for_mode(mode_text, boost);
    // JS: if (!entries.includes(selector)) { entries.push(selector); } —
    // the includes-check (probe Z4: no duplicate); the in-place push is
    // modeled as the returned final state (the doc note).
    if !entries.iter().any(|e| e.as_str() == selector) {
        entries.push(selector.to_string());
    }
    // JS: this.updateBoost(boost); — the Q0549 DONE port is host-wired;
    // the SAME handle flows (probe Z7).
    update_boost(boost);
    Some(entries)
}

/// Clean-room port: the zap-selector remover — the MIRROR of the adder
/// (`removeZapSelectorToActive(selector, domain, mode = "zap")` —
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:379`, Q0544 — size 15, SYNC):
/// `const boost = this.loadActiveBoostFromStore(domain); if (!boost) {
/// console.error(NULL_MSG); return; } const entries = this.#selectorsForMode
/// (boost.boostEntry.boostData, mode); const i = entries.indexOf(selector);
/// if (i !== -1) { entries.splice(i, 1); } this.updateBoost(boost);` — the
/// SAME falsy guard with the SAME VERBATIM message (probe R1/R6 mirror);
/// the indexOf/splice pair is port-side via `position`/`remove` (probe R2:
/// present → removed; R3: absent → NO splice); QUIRK PINNED: the updateBoost
/// leg runs UNCONDITIONALLY after the guard — even when the selector was
/// absent and nothing changed (probe R3b); `indexOf` removes the FIRST
/// occurrence only (probe R5 — duplicates keep the tail). MUTATION
/// MODELING: as in the adder — the seam yields a snapshot, the port
/// decides the delta and RETURNS the final list for the host to apply
/// (the falsy-guard path maps to `None` = the JS `return;`).
pub fn remove_zap_selector_to_active(
    selector: &str,
    domain: Option<&str>,
    mode: Option<&str>,
    console_error: impl FnOnce(&str),
    load_active_boost: impl FnOnce(Option<&str>) -> Option<u64>,
    selectors_for_mode: impl FnOnce(&str, u64) -> Vec<String>,
    update_boost: impl FnOnce(u64),
) -> Option<Vec<String>> {
    // JS: const boost = this.loadActiveBoostFromStore(domain); — host-wired.
    let boost = load_active_boost(domain);
    // JS: if (!boost) { console.error(NULL_MSG); return; } — the SAME guard
    // (probe R1/R6); the JS `return;` yields undefined → None.
    let Some(boost) = boost else {
        console_error(ZAP_ACTIVE_NULL_ERROR);
        return None;
    };
    // JS: const entries = this.#selectorsForMode(...); — host-wired; the
    // default parameter resolves port-side.
    let mode_text = mode.unwrap_or("zap");
    let mut entries = selectors_for_mode(mode_text, boost);
    // JS: const i = entries.indexOf(selector); if (i !== -1) {
    //     entries.splice(i, 1); } — the conditional removal (probe R2/R3;
    // FIRST occurrence only — probe R5); the in-place splice is modeled as
    // the returned final state (the doc note).
    if let Some(i) = entries.iter().position(|e| e.as_str() == selector) {
        entries.remove(i);
    }
    // JS: this.updateBoost(boost); — UNCONDITIONAL after the guard (probe
    // R3b quirk); the SAME handle flows.
    update_boost(boost);
    Some(entries)
}

/// Clean-room port: the boost-CSS reader (the private `async #readBoostCSS(id)`
/// — `src/zen/boosts/ZenBoostsManager.sys.mjs:593`, Q0556 — size 14):
/// `const fileName = `${id}.css`; const directoryPath = this.#cssPath; const
/// savePath = PathUtils.join(directoryPath, fileName); await IOUtils
/// .makeDirectory(directoryPath, { createAncestors: true }); if (await
/// IOUtils.exists(savePath)) { const css = await IOUtils.readUTF8(savePath);
/// return css; } return null;` — the TEMPLATE `${id}.css` is port-side
/// (format! — the B247 url / B248 cssSelector precedent; probe C4 exact
/// bytes); `directoryPath = this.#cssPath` is the Q0554 DONE `css_path`
/// getter — the member read is CALLER-SIDE wiring (the css_path doc note
/// names these consumers `:595`/`:644` explicitly); the awaits are HOST-SIDE
/// (the seams deliver the resolved calls; the `{createAncestors: true}`
/// options literal is host-wiring detail); the ORDER quirk pinned: the
/// makeDirectory leg ALWAYS runs BEFORE the exists check (probe C5); the
/// falsy-resolve case maps to `None` (probe C2 — the JS `return null`).
pub fn read_boost_css(
    id: &str,
    css_directory: &str,
    path_join: impl FnOnce(&str, &str) -> String,
    make_directory: impl FnOnce(&str),
    exists: impl FnOnce(&str) -> bool,
    read_utf8: impl FnOnce(&str) -> String,
) -> Option<String> {
    // JS: const fileName = `${id}.css`; — the template is port-side (probe C4).
    let file_name = format!("{id}.css");
    // JS: const savePath = PathUtils.join(directoryPath, fileName); — the
    // directory is the caller-side css_path member read (probe C3).
    let save_path = path_join(css_directory, &file_name);
    // JS: await IOUtils.makeDirectory(directoryPath, { createAncestors: true
    // }); — ALWAYS runs, BEFORE the exists check (probe C5); the await and
    // the options literal are host-side.
    make_directory(css_directory);
    // JS: if (await IOUtils.exists(savePath)) { const css = await
    // IOUtils.readUTF8(savePath); return css; } — the exists branch (probe
    // C1/C3).
    if exists(&save_path) {
        return Some(read_utf8(&save_path));
    }
    // JS: return null; — the absent file (probe C2).
    None
}

/// Clean-room port: the boost-CSS writer — the pair sibling of the reader
/// (the private `async #writeBoostCSS(id, css)` —
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:642`, Q0558 — size 14):
/// `const fileName = `${id}.css`; const directoryPath = this.#cssPath; const
/// savePath = PathUtils.join(directoryPath, fileName); if (!css ||
/// css.trim() === "") { if (await IOUtils.exists(savePath)) { await
/// IOUtils.remove(savePath); } return; } await IOUtils.makeDirectory
/// (directoryPath, { createAncestors: true }); await IOUtils.writeUTF8
/// (savePath, css);` — the TEMPLATE is port-side (probe W6); the caller-side
/// member read matches the reader (the css_path doc note); QUIRK PINNED:
/// the guard is the DISJUNCTION `!css || css.trim() === ""` — null/undefined
/// AND the empty string AND the WHITESPACE-ONLY string all take the
/// DELETION path (probe W1/W2/W3 — `Option<&str>`: None = null/undefined;
/// Some("")/Some("  ") → trim-empty); the deletion path checks exists FIRST
/// (probe W5: absent → silent return — no remove, no write); the write path
/// runs makeDirectory → writeUTF8 with NO exists check (probe W4); the JS
/// `trim()` vs Rust `str::trim` — the Unicode-White_Space sets coincide for
/// the pinned cases (ASCII whitespace; the domain limit documented, NOT
/// fixed). CALLER QUIRK (documented, NOT modelled): the `#writeToDisk`
/// caller `:624` invokes this method WITHOUT await — a floating promise
/// (the caller is a queued function; the port itself is the method body).
#[allow(clippy::too_many_arguments)]
pub fn write_boost_css(
    id: &str,
    css: Option<&str>,
    css_directory: &str,
    path_join: impl FnOnce(&str, &str) -> String,
    exists: impl FnOnce(&str) -> bool,
    remove: impl FnOnce(&str),
    make_directory: impl FnOnce(&str),
    write_utf8: impl FnOnce(&str, &str),
) {
    // JS: const fileName = `${id}.css`; — the template is port-side (probe W6).
    let file_name = format!("{id}.css");
    // JS: const savePath = PathUtils.join(directoryPath, fileName); — the
    // join runs on BOTH paths (the guard comes after — probe W1).
    let save_path = path_join(css_directory, &file_name);
    // JS: if (!css || css.trim() === "") { — the disjunctive guard (probe
    // W1/W2/W3; the reference matrix W7); `is_none_or` = the `!css ||`
    // disjunct pair (the codebase convention — shortcuts.rs/tab_switch.rs).
    if css.is_none_or(|s| s.trim().is_empty()) {
        // JS: if (await IOUtils.exists(savePath)) { await IOUtils.remove
        //     (savePath); } — the conditional deletion (probe W5).
        if exists(&save_path) {
            remove(&save_path);
        }
        // JS: return; — the silent exit (no makeDirectory, no write).
        return;
    }
    // JS: await IOUtils.makeDirectory(directoryPath, { createAncestors: true
    // }); — the write path (probe W4 order).
    make_directory(css_directory);
    // JS: await IOUtils.writeUTF8(savePath, css); — the guard above proved
    // the content non-empty.
    let css_text = css.expect("guard: falsy css returned earlier");
    write_utf8(&save_path, css_text);
}

// --- B253: the ZenBoostsManager receive-lifecycle leg (Q0564)
// --- (user-confirmed «Share-трио + receiveBoost»; the ShareDialog trio
// --- lives in share_dialog.rs).

/// Clean-room port: the shared-boost receive orchestrator
/// (`async receiveBoost(parentWindow, shared, author = null)` —
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:836`, Q0564 — size 16):
/// `if (!this.isValidSharedDomain(shared?.domain)) { return false; } const
/// args = { parentWindow, shared, author, added: false }; await parentWindow
/// .gDialogBox.open("chrome://browser/content/zen-components/windows/zen
/// -boost-receive.xhtml", args); if (args.added) { parentWindow.gZenUIManager
/// .openAndChangeToTab(`https://${shared.domain}/`); } return args.added;` —
/// the guard consumes the OPTIONAL-CHAIN value `shared?.domain` (None = the
/// chain yielded undefined — the host's `is_valid_shared_domain` (Q0563 DONE)
/// decides, wired as a seam); the default parameter `author = null` models as
/// `Option<&str>` (None = absent → the JS null); the chrome URL literal is
/// VERBATIM PORT-SIDE; the ARGS OBJECT is the OUT-PARAM MUTATION: the dialog
/// mutates `args.added` DURING the await — the open seam RETURNS the final
/// written state (the B251 written-state convention — the live-mutation
/// model); the URL template `https://${shared.domain}/` is port-side
/// (format! — the B247 url / B251 css template precedent; the guard proved
/// the domain a valid string, so the member is present); the awaits are
/// HOST-SIDE (the seam is the resolved call).
pub fn receive_boost(
    shared_domain: Option<&str>,
    parent_window: u64,
    shared_handle: u64,
    author: Option<&str>,
    is_valid_shared_domain: impl FnOnce(Option<&str>) -> bool,
    open_dialog: impl FnOnce(u64, &str, u64, Option<&str>) -> bool,
    open_and_change_to_tab: impl FnOnce(&str),
) -> bool {
    // JS: if (!this.isValidSharedDomain(shared?.domain)) { return false; }
    // — the guard on the optional-chain value (probe R2/R6; the Q0563
    // DONE port host-wired).
    if !is_valid_shared_domain(shared_domain) {
        return false;
    }
    // JS: const args = { parentWindow, shared, author, added: false };
    //     await parentWindow.gDialogBox.open("chrome://...xhtml", args);
    // — the args members ride the seam; the dialog MUTATES args.added
    // during the await; the seam returns the FINAL written state (probe
    // R3/R7; the B251 written-state convention).
    let added = open_dialog(
        parent_window,
        "chrome://browser/content/zen-components/windows/zen-boost-receive.xhtml",
        shared_handle,
        author,
    );
    // JS: if (args.added) { parentWindow.gZenUIManager.openAndChangeToTab(
    //     `https://${shared.domain}/`); } — the template port-side; the
    // guard proved the domain present (the expect is guard-backed).
    if added {
        let domain = shared_domain.expect("guard: valid shared domain present");
        open_and_change_to_tab(&format!("https://{domain}/"));
    }
    // JS: return args.added; — the SAME written state (probe R1/R5).
    added
}

// --- B265: the ZenBoostsManager disk/clear pair (Q0557/Q0547)
// --- (user-confirmed «Manager-пара»; the sibling add/remove pair
// --- lives at :1275/:1327 — B251).

/// Per-key written state of the clear unit (Q0547): `Some` = the
/// clear FIRED for that key (the final list for the host to apply —
/// the B251 written-state convention); `None` = the mode gate SKIPPED
/// the key (the list unchanged — the JS assignment never ran).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearZapOutcome {
    /// The `zapSelectors` key — `Some` when `mode !== "focus"`.
    pub zap_selectors: Option<Vec<String>>,
    /// The `focusSelectors` key — `Some` when `mode !== "zap"`.
    pub focus_selectors: Option<Vec<String>>,
}

/// Clean-room port: the active-boost selector clearer
/// (`clearZapSelectorsForActive(domain, mode = null, selectors =
/// null)` — `src/zen/boosts/ZenBoostsManager.sys.mjs:454`, Q0547 —
/// size 22, SYNC): the SIBLING of the B251 add/remove pair — the
/// SAME falsy guard with the SAME `ZAP_ACTIVE_NULL_ERROR` message
/// (the constant doc :1244-1248 already names this guard); the
/// loadActiveBoostFromStore chain (Q0541 DONE) is host-wired — the
/// seam yields the resolved handle (the B251 form); the updateBoost
/// leg (Q0549 DONE) receives the SAME handle (probe X1). The TWO
/// default parameters `mode = null`/`selectors = null` model as
/// `Option` (None = the JS null; the comparisons are
/// `Option`-vs-`Some(literal)` — probe X2/X3: the mode gates SKIP
/// keys). The clear LAMBDA (`:461-466`) is a PURE computation —
/// `selectors` truthy (Some) → the `?? []`-defaulted CURRENT list
/// filtered by `!selectors.includes(entry)` (MEMBERSHIP — EVERY
/// occurrence removed, probe X4: duplicates included); `selectors`
/// null (None) → the EMPTY list (probe X1). The current lists ride
/// as PARAMETERS (the host-extract convention; None = the undefined
/// field → the `?? []` default port-side — probe X5). The key
/// literals «zapSelectors»/«focusSelectors» are the gate KEYS — the
/// per-key outcome rides in the RETURNED carrier (the JS assigns
/// `boostData[key]` in place — the written-state model). The leg
/// order: load → guard → the TWO gated computations → updateBoost
/// (probe X6: the load leg FIRES before the guard). Probe
/// b265_probe.js X1–X7.
#[allow(clippy::too_many_arguments)]
pub fn clear_zap_selectors_for_active(
    domain: Option<&str>,
    mode: Option<&str>,
    selectors: Option<Vec<String>>,
    zap_selectors: Option<Vec<String>>,
    focus_selectors: Option<Vec<String>>,
    console_error: impl FnOnce(&str),
    load_active_boost: impl FnOnce(Option<&str>) -> Option<u64>,
    update_boost: impl FnOnce(u64),
) -> Option<ClearZapOutcome> {
    // JS: const boost = this.loadActiveBoostFromStore(domain); — the
    // Q0541 DONE chain is host-wired; the seam yields the handle.
    let boost = load_active_boost(domain);
    // JS: if (!boost) { console.error("[ZenBoostsManager] Active boost
    // is null"); return; } — the SAME guard as the B251 siblings
    // (probe X6); the JS `return;` yields undefined → None.
    let Some(boost) = boost else {
        console_error(ZAP_ACTIVE_NULL_ERROR);
        return None;
    };
    // JS: const clear = key => { boostData[key] = selectors ?
    //     (boostData[key] ?? []).filter(entry => !selectors.includes(
    //         entry)) : []; }; — the pure computation; the current
    // lists ride as parameters (None = undefined → ?? []).
    let clear_one = |current: Option<Vec<String>>| -> Vec<String> {
        match &selectors {
            Some(sel) => current
                .unwrap_or_default()
                .into_iter()
                .filter(|e| !sel.contains(e))
                .collect(),
            None => Vec::new(),
        }
    };
    // JS: if (mode !== "focus") { clear("zapSelectors"); } — the gate
    // (probe X2: the mode "focus" SKIPS the zap key).
    let cleared_zap = if mode != Some("focus") {
        Some(clear_one(zap_selectors))
    } else {
        None
    };
    // JS: if (mode !== "zap") { clear("focusSelectors"); } — the gate
    // (probe X3: the mode "zap" SKIPS the focus key).
    let cleared_focus = if mode != Some("zap") {
        Some(clear_one(focus_selectors))
    } else {
        None
    };
    // JS: this.updateBoost(boost); — the Q0549 DONE leg; the SAME
    // handle flows (the B251 Z7 precedent).
    update_boost(boost);
    Some(ClearZapOutcome {
        zap_selectors: cleared_zap,
        focus_selectors: cleared_focus,
    })
}

/// Observed `boostEntry` member projection of the disk-write unit
/// (Q0557): `boostData.customCSS` — the ORIGINAL value feeds the
/// writeBoostCSS leg (`:624`); the CLONE loses the member (the
/// `delete` leg `:619` — port-side on the carrier). The REST of
/// boostEntry is not observed here and is not fabricated (the
/// BoostEntry opaque-unit `:89-96` / DomainEntry member-scoping
/// `:24-26` precedents — the host wires the deep clone of the full
/// object; the port models the observed member only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteToDiskBoostEntry {
    /// The observed `boostData.customCSS` member (None =
    /// undefined/null — the writeBoostCSS falsy-guard domain).
    pub custom_css: Option<String>,
}

/// The domain carrier of the disk-write unit (Q0557): BOTH the
/// input Map value (insertion order — the DomainBoostsEntry `:98-110`
/// precedent; `this.registeredDomains` is caller-side — the save_
/// boost_to_store `:349-351` closure-capture note) AND the disk
/// record shape `{ activeBoostId, boostEntries }` (`:627-630`) —
/// on the disk side the boost entries are the CLONES with the
/// member deleted (the written-state object).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteToDiskDomain {
    /// The observed `activeBoostId` member — `?? null` at `:628`
    /// (None = undefined/null; the identity mapping — probe W3).
    pub active_boost_id: Option<String>,
    /// The `boostEntries` Map pairs (id, clone) in insertion order.
    pub boost_entries: Vec<(String, WriteToDiskBoostEntry)>,
}

/// Clean-room port: the disk writer (the private `#writeToDisk(map)`
/// — `src/zen/boosts/ZenBoostsManager.sys.mjs:614`, Q0557 — size 21,
/// SYNC): the TWO-level iteration (domains → boost entries;
/// insertion order — probe W4) with the per-entry THREE-leg chain
/// (`:618-624`): structuredClone (the seam — the host deep-clones
/// the full object; the port carries the observed member) → the
/// `delete clone.boostData.customCSS` leg PORT-SIDE on the carrier
/// (probe W2: the disk copy loses the member) → the writeBoostCSS
/// leg with the ORIGINAL css (probe W6: NOT the deleted clone's —
/// the Q0558 DONE port host-wired as the seam — the B251 CSS-pair
/// precedent; the floating-promise caller quirk is documented at
/// the Q0558 port `:1421-1423`). The `activeBoostId ?? null`
/// nullish is the IDENTITY mapping (probe W3 — None stays None).
/// The tail is UNCONDITIONAL (probe W5: the empty map still fires
/// the file-data write + saveSoon): `#file.data = obj` (the
/// host-state write — the seam) + `#file.saveSoon()` (the seam).
/// The JS method returns undefined → the port returns `()` (the
/// written-state object rides the set_file_data seam). The
/// registeredDomains member read is caller-side (the save_boost_
/// to_store `:349-351` precedent). Probe b265_probe.js W1–W7.
pub fn write_to_disk(
    map: &[(String, WriteToDiskDomain)],
    mut structured_clone: impl FnMut(&WriteToDiskBoostEntry) -> WriteToDiskBoostEntry,
    mut write_boost_css: impl FnMut(&str, Option<&str>),
    set_file_data: impl FnOnce(Vec<(String, WriteToDiskDomain)>),
    save_soon: impl FnOnce(),
) {
    // JS: const obj = {}; — the disk object in insertion order (the
    // Vec-of-pairs carrier; the JS object key order == insertion).
    let mut obj: Vec<(String, WriteToDiskDomain)> = Vec::new();
    // JS: for (const [domain, entry] of map) {
    for (domain, entry) in map {
        // JS: const boostsObj = {};
        let mut boosts_obj: Vec<(String, WriteToDiskBoostEntry)> = Vec::new();
        // JS: for (const [id, boostEntry] of entry.boostEntries) {
        for (id, boost_entry) in &entry.boost_entries {
            // JS: boostsObj[id] = structuredClone(boostEntry); — the
            // deep clone is host-side (the seam clones the full
            // object; the port carries the observed member).
            let mut clone = structured_clone(boost_entry);
            // JS: delete boostsObj[id].boostData.customCSS; — the
            // delete leg PORT-SIDE on the carrier (probe W2).
            clone.custom_css = None;
            boosts_obj.push((id.clone(), clone));
            // JS: this.#writeBoostCSS(id, boostEntry.boostData
            //     .customCSS); — the ORIGINAL css (probe W6); the
            // Q0558 DONE port host-wired (the seam); the await and
            // the floating-promise quirk are host-side.
            write_boost_css(id, boost_entry.custom_css.as_deref());
        }
        // JS: obj[domain] = { activeBoostId: entry.activeBoostId ??
        //     null, boostEntries: boostsObj, }; — the ?? null
        // identity (probe W3).
        obj.push((
            domain.clone(),
            WriteToDiskDomain {
                active_boost_id: entry.active_boost_id.clone(),
                boost_entries: boosts_obj,
            },
        ));
    }
    // JS: this.#file.data = obj; — the host-state write (the seam
    // consumes the object — the written-state carrier).
    set_file_data(obj);
    // JS: this.#file.saveSoon(); — the UNCONDITIONAL tail (probe
    // W5: the empty map still fires both legs).
    save_soon();
}

// --- B283: the shared-CSS sanitizer (Q0567 — the BOTTOM-UP link
// --- of the seam-closure chain: Q0565 boostDataFromShared (§9 row
// --- #144 — the DONE callers on_boost_info_button_pressed +
// --- on_get_pressed in share_dialog.rs wait on it) NEEDS this
// --- callee DONE first — seam economy: NO new NS seams opened
// --- (the port is SELF-CONTAINED: pure string/regex, NO deps).

// The three patterns of sanitizeSharedCSS — the LazyLock+expect
// precedent (DOMAIN_PATTERN above); the regexes VERBATIM (the JS
// flags: g/i → the (?i) prefixes; the g-flag semantics = Rust
// replace_all — all non-overlapping left-to-right).
static CSS_BACKSLASH_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\").expect("statically valid backslash pattern"));
static CSS_IMPORT_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)@import\b[^;{]*;?").expect("statically valid @import pattern")
});
static CSS_RESOURCE_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:url|src|image-set|image)\s*\([^)]*\)?")
        .expect("statically valid resource pattern")
});

/// Clean-room port: the shared-CSS sanitizer (`sanitizeSharedCSS(css)`
/// — `src/zen/boosts/ZenBoostsManager.sys.mjs:928`, Q0567): strips
/// everything that could make a page load a resource from CSS that
/// came from somebody else. The queue size 124 counts the doc
/// comment — the BODY is 5 lines (the chain of three replaces).
/// QUIRKS pinned: (1) the ORDER — BACKSLASHES FIRST (the doc
/// comment: the CSS parser reads u\72l() as url() — F2/F6); (2)
/// String(css || "") — the falsy coercion (null/undefined/"" → "";
/// a truthy NON-string would be String()-coerced HOST-SIDE — the
/// port receives Option<&str> — F1); (3) the @import match → the
/// SINGLE SPACE " " (NOT empty — F3/F5); (4) the \b word
/// boundaries — «@importfoo» SURVIVES, «ximage-set(y)» SURVIVES
/// (F3/F4); (5) the ALTERNATION ORDER url|src|image-set|image
/// (image-set BEFORE image — F4); (6) the class [^)]* STOPS at the
/// FIRST ) — «url((a))» → «none)» (F4); (7) the OPTIONAL closing
/// paren — «url(a» (no close) still matches → «none» (F4); (8) the
/// module precedent is_safe_shared_selector uses contains() for
/// the TRIVIAL /[{}]/.test() — this port has REAL regexes → the
/// regex crate (the Cargo.toml dependency + the DOMAIN_PATTERN
/// precedent). Probe b283_probe.js F1-F8.
#[must_use]
pub fn sanitize_shared_css(css: Option<&str>) -> String {
    // JS: String(css || "") — the falsy coercion (null/undefined/""
    // → ""; the host coerces truthy non-strings — F1).
    let css = css.unwrap_or("");
    // JS: .replace(/\\/g, "") — ALL backslashes; FIRST (the doc
    // comment — F2/F6).
    let step1 = CSS_BACKSLASH_PATTERN.replace_all(css, "");
    // JS: .replace(/@import\b[^;{]*;?/gi, " ") — the SINGLE-SPACE
    // REPLACEMENT (NOT empty — F3/F5); \b after «@import»; the
    // greedy [^;{]*; stops at the first ; or {.
    let step2 = CSS_IMPORT_PATTERN.replace_all(&step1, " ");
    // JS: .replace(/\b(?:url|src|image-set|image)\s*\([^)]*\)?/gi,
    //     "none") — the ALTERNATION ORDER; the class stops at the
    //     FIRST ); the OPTIONAL closing paren.
    let step3 = CSS_RESOURCE_PATTERN.replace_all(&step2, "none");
    step3.into_owned()
}

// --- B284: the shared-boost data converter (Q0565 — CLOSES the
// --- §9 seam row #144: the DONE callers on_boost_info_button_pressed
// --- + on_get_pressed (share_dialog.rs) wait on it; ALL THREE
// --- callees DONE — getEmptyBoostEntry Q0536 / sanitizeSharedCSS
// --- Q0567 (B283) / isSafeSharedSelector Q0568 — host-wired seams,
// --- ZERO new NS seams opened (seam economy).

/// The dynamic JS value carrier for the shared-data accessor (the
/// `data?.[key]` results — the JSON.parse outputs: numbers, strings,
/// booleans, arrays, plain objects; null/undefined/missing → None at
/// the accessor — sameShape rejects them for EVERY template type
/// (probe G2/G7)).
#[derive(Debug, Clone, PartialEq)]
pub enum SharedValue {
    Number(f64),
    Str(String),
    Bool(bool),
    Array(Vec<SharedValue>),
    Object(Vec<(String, SharedValue)>),
}

/// The JS fontFamily pattern (:905) — the LazyLock+expect precedent
/// (DOMAIN_PATTERN); VERBATIM from the JS /^[\w\s,'"-]*$/.
/// DIVERGENCE note: the JS \w/\s are ASCII-centric; the Rust \w/\s
/// are Unicode-aware (a non-ASCII font name: JS fails → ""; Rust
/// may keep — host-language divergence — quirk note, NOT fixed).
static FONT_FAMILY_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^[\w\s,'"-]*$"#).expect("statically valid font-family pattern"));

/// The JS number-field leg (:868-876, :893-894): the string→Number
/// conversion (the value.trim() TRUTHY guard — an empty/whitespace
/// string is NOT converted → sameShape fails → skip) + the
/// Number.isFinite guard (invalid → NaN → the TEMPLATE value). The
/// Rust parse::<f64> mirrors the JS Number() for decimal/whitespace/
/// inf/nan forms; the HEX form ("0x1F" — JS 31) DIVERGES → NaN →
/// template (host-language divergence — quirk note).
fn number_field(template_value: f64, raw: Option<SharedValue>) -> f64 {
    match raw {
        Some(SharedValue::Str(s)) if !s.trim().is_empty() => {
            let converted = s.trim().parse::<f64>().unwrap_or(f64::NAN);
            if converted.is_finite() {
                converted
            } else {
                template_value
            }
        }
        Some(SharedValue::Number(n)) => {
            if n.is_finite() {
                n
            } else {
                template_value
            }
        }
        // JS: skip (continue) — the template value rides.
        _ => template_value,
    }
}

/// The JS string-field leg (:868, :895-896): sameShape — only
/// typeof "string" rides; the else leg assigns the value verbatim.
fn string_field(template_value: String, raw: Option<SharedValue>) -> String {
    match raw {
        Some(SharedValue::Str(v)) => v,
        _ => template_value,
    }
}

/// The JS bool-field leg: sameShape — only typeof "boolean" rides.
fn bool_field(template_value: bool, raw: Option<SharedValue>) -> bool {
    match raw {
        Some(SharedValue::Bool(v)) => v,
        _ => template_value,
    }
}

/// The JS object-field leg (:882-892): the MERGE — merged starts
/// from the template copy; each value entry: the field must be IN
/// the template AND the typeof must match. QUIRK: an ARRAY value
/// PASSES sameShape (typeof [] === "object") — but the merge
/// iterates the INDEX keys ("0", "1") — never IN the {x,y} template
/// → a TEMPLATE COPY (no writes — probe G7).
fn pos_field(template_value: DotPos, raw: Option<SharedValue>) -> DotPos {
    match raw {
        Some(SharedValue::Object(fields)) => {
            let mut merged = template_value.clone();
            for (field, field_value) in fields {
                match (field.as_str(), field_value) {
                    ("x", SharedValue::Number(n)) => merged.x = n,
                    ("y", SharedValue::Number(n)) => merged.y = n,
                    _ => {}
                }
            }
            merged
        }
        _ => template_value,
    }
}

/// The JS array-field leg (:880-881): sameShape — Array.isArray
/// only; the result = value.filter(item => typeof item === "string").
fn selectors_field(template_value: Vec<String>, raw: Option<SharedValue>) -> Vec<String> {
    match raw {
        Some(SharedValue::Array(items)) => items
            .into_iter()
            .filter_map(|item| match item {
                SharedValue::Str(s) => Some(s),
                _ => None,
            })
            .collect(),
        _ => template_value,
    }
}

/// Clean-room port: the shared-boost data converter
/// (`boostDataFromShared(data, name)` —
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:860`, Q0565 — size 59,
/// SYNC): converts the shared (somebody else's) boost JSON into the
/// boost data — the per-field shape-checked adoption vs the
/// getEmptyBoostEntry template + the post-loop sanitize/filter/
/// whitelist/fallback chain. The accessor models `data?.[key]`
/// (None = undefined/null/missing — sameShape rejects for EVERY
/// template type → skip — probe G2). QUIRKS pinned: (1) the
/// ITERATION ORDER = the template declaration order (the 19
/// accessor calls — G1); (2) the string→Number conversion with the
/// trim guard (G3); (3) the Number.isFinite guard (G3/G4); (4) the
/// ARRAY-on-object merge quirk (G7); (5) the array string filter
/// (G8); (6) the post-loop chain order: sanitize → zap filter →
/// focus filter → font regex → text-case whitelist → name fallback
/// → changeWasMade = true (G1/G9-G12); (7) the `name ||` fallback
/// on strings ("" falsy — G11); (8) changeWasMade UNCONDITIONAL
/// (overwrites any loop write — G12). Probe b284_probe.js G1-G13.
pub fn boost_data_from_shared(
    mut get_data_field: impl FnMut(&str) -> Option<SharedValue>,
    name: Option<&str>,
    get_empty_boost_entry: impl FnOnce() -> EmptyBoostEntry,
    sanitize_shared_css: impl FnOnce(String) -> String,
    mut is_safe_shared_selector: impl FnMut(&str) -> bool,
) -> EmptyBoostData {
    // JS: const result = this.getEmptyBoostEntry().boostData; — a
    //     FRESH template (Q0536 DONE — host-wired seam; the template
    //     values are the fallbacks).
    let mut result = get_empty_boost_entry().boost_data;
    // JS: for (const [key, template] of Object.entries(result)) { ... }
    //     — the 19 fields IN TEMPLATE DECLARATION ORDER (the Rust
    //     struct mirrors it — the accessor keys are the JS camelCase
    //     literals — G1).
    // 1. boostName (string — :198).
    result.boost_name = string_field(result.boost_name.clone(), get_data_field("boostName"));
    // 2. dotAngleDeg (number — :203).
    result.dot_angle_deg = number_field(result.dot_angle_deg, get_data_field("dotAngleDeg"));
    // 3. dotPos (object — :204).
    result.dot_pos = pos_field(result.dot_pos.clone(), get_data_field("dotPos"));
    // 4. dotDistance (number — :205).
    result.dot_distance = number_field(result.dot_distance, get_data_field("dotDistance"));
    // 5. secondaryDotAngleDegDelta (number — :207).
    result.secondary_dot_angle_deg_delta = number_field(
        result.secondary_dot_angle_deg_delta,
        get_data_field("secondaryDotAngleDegDelta"),
    );
    // 6. secondaryDotPos (object — :208).
    result.secondary_dot_pos = pos_field(
        result.secondary_dot_pos.clone(),
        get_data_field("secondaryDotPos"),
    );
    // 7. brightness (number — :210).
    result.brightness = number_field(result.brightness, get_data_field("brightness"));
    // 8. saturation (number — :211).
    result.saturation = number_field(result.saturation, get_data_field("saturation"));
    // 9. contrast (number — :212).
    result.contrast = number_field(result.contrast, get_data_field("contrast"));
    // 10. fontFamily (string — :214).
    result.font_family = string_field(result.font_family.clone(), get_data_field("fontFamily"));
    // 11. enableColorBoost (bool — :216).
    result.enable_color_boost = bool_field(
        result.enable_color_boost,
        get_data_field("enableColorBoost"),
    );
    // 12. smartInvert (bool — :217).
    result.smart_invert = bool_field(result.smart_invert, get_data_field("smartInvert"));
    // 13. autoTheme (bool — :220).
    result.auto_theme = bool_field(result.auto_theme, get_data_field("autoTheme"));
    // 14. textCaseOverride (string — :222).
    result.text_case_override = string_field(
        result.text_case_override.clone(),
        get_data_field("textCaseOverride"),
    );
    // 15. sizeOverride (number — :223).
    result.size_override = number_field(result.size_override, get_data_field("sizeOverride"));
    // 16. zapSelectors (array — :225).
    result.zap_selectors =
        selectors_field(result.zap_selectors.clone(), get_data_field("zapSelectors"));
    // 17. focusSelectors (array — :226).
    result.focus_selectors = selectors_field(
        result.focus_selectors.clone(),
        get_data_field("focusSelectors"),
    );
    // 18. customCSS (string — :227).
    result.custom_css = string_field(result.custom_css.clone(), get_data_field("customCSS"));
    // 19. changeWasMade (bool — :229 — the loop write; the
    //     post-loop UNCONDITIONAL true overwrites it — G12).
    result.change_was_made = bool_field(result.change_was_made, get_data_field("changeWasMade"));
    // JS: result.customCSS = this.sanitizeSharedCSS(result.customCSS);
    //     — Q0567 DONE (B283) — host-wired seam.
    result.custom_css = sanitize_shared_css(result.custom_css);
    // JS: for (const key of ["zapSelectors", "focusSelectors"]) {
    //     result[key] = result[key].filter(selector =>
    //         this.isSafeSharedSelector(selector)); } — the ORDER:
    //     zap FIRST (:900-904); Q0568 DONE — host-wired seam.
    result
        .zap_selectors
        .retain(|selector| is_safe_shared_selector(selector));
    result
        .focus_selectors
        .retain(|selector| is_safe_shared_selector(selector));
    // JS: result.fontFamily = /^[\w\s,'"-]*$/.test(result.fontFamily)
    //     ? result.fontFamily : "";
    if !FONT_FAMILY_PATTERN.is_match(&result.font_family) {
        result.font_family = String::new();
    }
    // JS: if (!["none", "uppercase", "lowercase", "capitalize"].includes(
    //     result.textCaseOverride)) { result.textCaseOverride = "none"; }
    if !matches!(
        result.text_case_override.as_str(),
        "none" | "uppercase" | "lowercase" | "capitalize"
    ) {
        result.text_case_override = "none".to_string();
    }
    // JS: result.boostName = name || result.boostName; — the || on
    //     strings: "" falsy → the POST-LOOP value (the host coerces
    //     non-strings — G11).
    if let Some(n) = name {
        if !n.is_empty() {
            result.boost_name = n.to_string();
        }
    }
    // JS: result.changeWasMade = true; — UNCONDITIONAL (overwrites
    //     any loop write — G12).
    result.change_was_made = true;
    result
}

// --- B296: syncBoostToBackend (Q0525, ZenBoostsManager.sys.mjs:55-63)
// --- — the backend sync owner: the seam `sync_boost_to_backend` held
// --- by the TWO DONE ports (sync_all_boosts_to_backend :183 +
// --- update_boost :1127 — the unported-covering rule) is now CLOSED
// --- by the real port; the host bridge wires the DONE holders into
// --- it (the B295 handle_close precedent).

/// Clean-room port: the per-domain backend sync (`syncBoostToBackend
/// (domain)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:55-63`, Q0525 —
/// size 9, SYNC; the leading-`#` convention DROPPED, B171): the pref +
/// safe-mode gate, the registered-boost branch (the SET path: the
/// load chain + `lazy.backend.setBoostForDomain`) vs the ELSE (the
/// REMOVE path: `lazy.backend.removeBoostForDomain`). SEAMS:
/// `boosts_enabled_pref` ← `this.boostsEnabledPref` (HOST-EXTRACT —
/// the pref field); `in_safe_mode` ← `Services.appinfo.inSafeMode`
/// (HOST-EXTRACT EAGER bool — the update_ops.rs:362 in_safe_mode
/// precedent); `registered_boost_for_domain` ←
/// `this.registeredBoostForDomain(domain)` (the Q0559 DONE port :1170
/// — seam per callee, the apply_size_override :896 precedent shape;
/// the CHAIN-WITNESS wires the REAL port); `load_boost_data` ←
/// `this.loadActiveBoostFromStore(domain).boostEntry` (the Q0526 DONE
/// load port :757 — ONE call-site leg, the destructure + the member
/// read HOST-SIDE — the apply_size_override load_size_override :897
/// precedent); `set_boost_for_domain` ← `lazy.backend.setBoostForDomain
/// (domain, boostData)` (FFI); `remove_boost_for_domain` ←
/// `lazy.backend.removeBoostForDomain(domain)` (FFI). The GENERIC
/// `<D>` carrier — the boostData at the stored-`BoostEntry` position
/// is OPAQUE (the Q0559 doc :1160-1161 — member reads host-side);
/// the update_boost `<E>` / save_boost_to_store generic-B precedent —
/// nothing fabricated; the load result rides to the set seam UNTOUCHED
/// (probe P8 identity). The domain is the RAW `Option<&str>` (NO
/// falsy guard in the body — the update_boost :1127 caller precedent:
/// the raw falsy domain flows in; «» rides like any string — probe
/// P9, the B238 truthiness family differential). QUIRKS (probe
/// b296_probe.js 9/9 pins): (1) the `&&` SHORT-CIRCUIT ×2 — pref-false
/// skips the inSafeMode READ (probe P2: reads=0 — the port takes the
/// EAGER bools, host-extract convention; the read side-effect is
/// unobservable, the `enabled` result identical) and enabled-false
/// skips the registered leg ENTIRELY (probe P2/P3 — the Rust `&&`
/// short-circuits identically); (2) registered-false → the registered
/// leg RAN (1 leg) THEN the remove path — load/set NEVER fire (probe
/// P4); (3) the NULL domain rides VERBATIM through every seam (probe
/// P5 — the update_boost null-route caller precedent); (4) the return
/// is UNDEFINED (no return statement — probe P7); (5) the leg matrix:
/// 2-leg SET path (load + set) / 1-leg REMOVE path. Probe pins
/// (/tmp/opencode/b296_probe.js P1-P9; Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn sync_boost_to_backend<D>(
    domain: Option<&str>,
    boosts_enabled_pref: bool,
    in_safe_mode: bool,
    registered_boost_for_domain: impl FnOnce(Option<&str>) -> bool,
    load_boost_data: impl FnOnce(Option<&str>) -> D,
    set_boost_for_domain: impl FnOnce(Option<&str>, D),
    remove_boost_for_domain: impl FnOnce(Option<&str>),
) {
    // JS: const enabled = this.boostsEnabledPref && !Services.appinfo.inSafeMode;
    // — the EAGER bools (host-extract); the JS short-circuit read
    //     difference is recorded (quirk 1 — unobservable read).
    let enabled = boosts_enabled_pref && !in_safe_mode;
    // JS: if (enabled && this.registeredBoostForDomain(domain)) {
    // — the && SHORT-CIRCUIT: the registered leg NEVER fires when
    //     enabled is false (quirk 1 — probe P2/P3).
    if enabled && registered_boost_for_domain(domain) {
        // JS: const { boostData } = this.loadActiveBoostFromStore(domain).boostEntry;
        // — ONE call-site leg; the destructure + the member read are
        //     the HOST-SIDE chain (quirk note — the generic <D> rides
        //     the opaque position untouched).
        let boost_data = load_boost_data(domain);
        // JS: lazy.backend.setBoostForDomain(domain, boostData);
        set_boost_for_domain(domain, boost_data);
    } else {
        // JS: lazy.backend.removeBoostForDomain(domain);
        remove_boost_for_domain(domain);
    }
}

// --- B297: makeBoostActiveForDomain (Q0545, ZenBoostsManager.sys.mjs:
// --- 401-415) — the activator: the nested entry/has guards + the
// --- FOUR unconditional tail legs; the sync_boost_to_backend seam is
// --- the B296 Q0525 port (the host bridge wires it — the update_boost
// --- :1127 seam shape) + the notify() Q0550 DONE port COMPOSED
// --- DIRECTLY (the B246 update_boost :1137 precedent — the body
// --- exists exactly once here).

/// Clean-room port: the domain-boost activator (`makeBoostActiveForDomain
/// (domain, id)`, `src/zen/boosts/ZenBoostsManager.sys.mjs:401-415`,
/// Q0545 — size 15, SYNC; JSDoc `:395-400` "@param {string} domain The
/// target domain @param {string} id The target boost id"; the
/// leading-`#` convention N/A — public method): the nested guards
/// (`#getDomainEntry` presence THEN `boostEntries.has(id)`) around the
/// `activeBoostId = id` write, then the FOUR UNCONDITIONAL tail legs.
/// SEAMS: `get_domain_entry` ← `this.#getDomainEntry(domain)` (the
/// Q0532 DONE port :301 — the guard tests PRESENCE only — the bool
/// return mirrors the `if (domainEntry)` truthiness — the Q0559
/// get_domain_entry precedent shape); `has_boost` ←
/// `domainEntry.boostEntries.has(id)` (the member read — the raw falsy
/// id rides — the update_boost U3 precedent: the Map key accepts the
/// null/empty id VERBATIM; the host re-resolves the entry through
/// caller state — the update_boost set_boost_entry precedent);
/// `set_active_boost_id` ← `domainEntry.activeBoostId = id` (the WRITE
/// leg — the host re-resolves + writes — caller state);
/// `notify_active_change` ← `Services.obs.notifyObservers(null,
/// "zen-boosts-active-change", { id })` — the THREE-argument data form
/// (the FIRST data-carrying notify seam in the module — the subject
/// null → None (the K1 differential), the topic «zen-boosts-active-change»
/// PORT-OWNED VERBATIM (the FAMILY DIFFERENTIAL vs the notify()
/// «zen-boosts-update» — the Q0550 N2 precedent), the data `{ id }`
/// single-member object HOST-SIDE-built — the id rides raw);
/// `write_to_disk` ← `this.#writeToDisk(this.registeredDomains)` (the
/// Q0557 write_to_disk DONE port :1671 is 5-param — the leg is OPAQUE
/// FnOnce() — the registeredDomains carrier + the disk machinery are
/// HOST-SIDE); `sync_boost_to_backend` ← `this.#syncBoostToBackend
/// (domain)` (the B296 Q0525 DONE port — the seam per param economy —
/// the update_boost :1127 shape; the host bridge wires the B296 port);
/// `notify_observers` ← `this.notify()` — the Q0550 DONE notify() port
/// COMPOSED DIRECTLY (the B246 update_boost :1137-1138 precedent — the
/// body exists exactly once here; «zen-boosts-update» rides inside).
/// The domain + id are the RAW `Option<&str>` (the load-position RAW
/// precedent — the falsy domain flows in — the Q0532 has(null)=false
/// guard semantics; the falsy id rides — U3). QUIRKS (probe
/// b297_probe.js 9/9 pins): (1) the NESTED guards — entry-absent skips
/// the has-boost leg ENTIRELY (probe P2), has-false skips the write
/// leg (probe P3 — the has-boost leg RAN first); (2) the FOUR tail
/// legs are UNCONDITIONAL — they fire REGARDLESS of the guards (probe
/// P1/P2/P3 — 4 tail legs always); (3) the topic «zen-boosts-active-change»
/// VERBATIM (probe P4 — the family differential); (4) the subject null
/// → None (probe P4 — the K1 differential); (5) the NULL domain + NULL
/// id ride VERBATIM through every seam (probe P5); (6) the return is
/// UNDEFINED (no return statement — probe P7); (7) the tail order —
/// notify-active THEN write-to-disk THEN sync-backend THEN notify (probe
/// P8 — the source order :410/:412/:413/:414); (8) the empty-string id
/// rides like any string (probe P9 — the U3 precedent). Probe pins
/// (/tmp/opencode/b297_probe.js P1-P9; Node v24 host-language
/// reimplementation; NOT original-code runs).
#[allow(clippy::too_many_arguments)]
pub fn make_boost_active_for_domain(
    domain: Option<&str>,
    id: Option<&str>,
    get_domain_entry: impl FnOnce(Option<&str>) -> bool,
    has_boost: impl FnOnce(Option<&str>) -> bool,
    set_active_boost_id: impl FnOnce(Option<&str>),
    notify_active_change: impl FnOnce(Option<u64>, &str, Option<&str>),
    write_to_disk: impl FnOnce(),
    sync_boost_to_backend: impl FnOnce(Option<&str>),
    notify_observers: impl FnOnce(Option<u64>, &str),
) {
    // JS: const domainEntry = this.#getDomainEntry(domain);
    // JS: if (domainEntry) { — the PRESENCE guard (the Q0532 port —
    //     the bool return mirrors the truthiness; entry-absent skips
    //     the has-boost leg ENTIRELY — quirk 1, probe P2).
    if get_domain_entry(domain) {
        // JS: if (domainEntry.boostEntries.has(id)) { — the member
        //     read (the raw falsy id rides — U3).
        if has_boost(id) {
            // JS: domainEntry.activeBoostId = id; — the WRITE leg
            //     (the host re-resolves + writes — caller state).
            set_active_boost_id(id);
        }
    }
    // JS: Services.obs.notifyObservers(null, "zen-boosts-active-change",
    //     { id }); — the UNCONDITIONAL tail leg 1 (the data form — the
    //     subject None + the topic VERBATIM + the id rides raw).
    notify_active_change(None, "zen-boosts-active-change", id);
    // JS: this.#writeToDisk(this.registeredDomains); — the
    //     UNCONDITIONAL tail leg 2 (the OPAQUE leg — the carrier +
    //     the disk machinery host-side).
    write_to_disk();
    // JS: this.#syncBoostToBackend(domain); — the UNCONDITIONAL tail
    //     leg 3 (the B296 Q0525 seam).
    sync_boost_to_backend(domain);
    // JS: this.notify(); — the UNCONDITIONAL tail leg 4 (the Q0550
    //     DONE notify() port COMPOSED DIRECTLY — the B246 precedent).
    notify(notify_observers);
}

// --- B298: toggleBoostActiveForDomain (Q0546, ZenBoostsManager.sys.mjs:
// --- 423-445) — the activator SIBLING of Q0545 (B297): the SAME
// --- cluster + the SAME seam shapes + the toggle branch (activeBoostId
// --- === id → OFF / else → ON); the THREE tail legs are INSIDE the
// --- has guard (the Q0545 DIFFERENTIAL — there they were UNCONDITIONAL).

/// Clean-room port: the domain-boost activeness toggler
/// (`toggleBoostActiveForDomain(domain, id)`,
/// `src/zen/boosts/ZenBoostsManager.sys.mjs:423-445`, Q0546 — size 23,
/// SYNC; JSDoc `:417-422` "@param {string} domain The target domain
/// @param {string} id The target boost id"; public method): the nested
/// guards (`#getDomainEntry` presence THEN `boostEntries.has(id)`)
/// around the TOGGLE branch — `activeBoostId === id` → OFF
/// (`activeBoostId = null` + notify `{ id: null }`) ELSE ON
/// (`activeBoostId = id` + notify `{ id }`) — then the THREE tail legs
/// (writeToDisk, syncBoostToBackend, notify) INSIDE the has guard (the
/// Q0545 DIFFERENTIAL — there the tail was UNCONDITIONAL). SEAMS (the
/// B297 Q0545 shapes REUSED + the new toggle read): `get_domain_entry`
/// ← `this.#getDomainEntry(domain)` (the Q0532 DONE port :301 — the
/// presence guard — the bool return mirrors `if (domainEntry)`);
/// `has_boost` ← `domainEntry.boostEntries.has(id)` (the member read —
/// the raw falsy id rides — U3); `get_active_boost_id` ←
/// `domainEntry.activeBoostId` (the NEW toggle read — the host
/// re-resolves the entry — caller state); `set_active_boost_id` ←
/// `domainEntry.activeBoostId = null/id` (the WRITE — caller state);
/// `notify_active_change` ← `Services.obs.notifyObservers(null,
/// "zen-boosts-active-change", { id: null }/{ id })` (the THREE-arg
/// data form — the B297 seam REUSED — the subject None (K1), the topic
/// «zen-boosts-active-change» PORT-OWNED VERBATIM, the data `{ id }`
/// HOST-SIDE-built — the id rides raw — the `{ id: null }` variant for
/// the OFF branch); `write_to_disk` ← `this.#writeToDisk(this
/// .registeredDomains)` (the Q0557 DONE port — OPAQUE FnOnce());
/// `sync_boost_to_backend` ← `this.#syncBoostToBackend(domain)` (the
/// B296 Q0525 DONE seam — the host bridge wires it); `notify_observers`
/// ← `this.notify()` (the Q0550 DONE notify() port COMPOSED DIRECTLY —
/// the B246 precedent). The `===` STRICT comparison rides the
/// `Option<&str>` equality (the Option PartialEq mirror — null===null
/// true, string===string content-equality — probe T5 matrix). The
/// domain + id are the RAW `Option<&str>` (the load-position RAW
/// precedent). QUIRKS (probe b298_probe.js 12/12 pins): (1) the tail
/// legs are INSIDE the has guard — entry-absent → ZERO legs (probe T3),
/// has-false → the branch + tail SKIPPED (probe T4 — the Q0545
/// DIFFERENTIAL); (2) the `===` STRICT matrix — null===null OFF (T5a),
/// "a"!=="b" ON (T5b), null!=="a" ON (T5c); (3) the data variant —
/// OFF→`{ id: null }`, ON→`{ id }` (probe T6); (4) the NULL domain +
/// NULL id ride VERBATIM (probe T7); (5) the return is UNDEFINED (probe
/// T9); (6) the tail order — write THEN sync THEN notify (probe T10 —
/// the source order :440/:441/:442). Probe pins (/tmp/opencode/
/// b298_probe.js T1-T10; Node v24 host-language reimplementation; NOT
/// original-code runs).
#[allow(clippy::too_many_arguments)]
pub fn toggle_boost_active_for_domain(
    domain: Option<&str>,
    id: Option<&str>,
    get_domain_entry: impl FnOnce(Option<&str>) -> bool,
    has_boost: impl FnOnce(Option<&str>) -> bool,
    get_active_boost_id: impl FnOnce() -> Option<String>,
    set_active_boost_id: impl FnOnce(Option<&str>),
    notify_active_change: impl FnOnce(Option<u64>, &str, Option<&str>),
    write_to_disk: impl FnOnce(),
    sync_boost_to_backend: impl FnOnce(Option<&str>),
    notify_observers: impl FnOnce(Option<u64>, &str),
) {
    // JS: const domainEntry = this.#getDomainEntry(domain);
    // JS: if (domainEntry) { — the PRESENCE guard (entry-absent → ZERO
    //     legs — quirk 1, probe T3).
    if get_domain_entry(domain) {
        // JS: if (domainEntry.boostEntries.has(id)) { — the member
        //     read (the raw falsy id rides — U3; has-false → the branch
        //     + tail SKIPPED — quirk 1, probe T4).
        if has_boost(id) {
            // JS: if (domainEntry.activeBoostId === id) { — the ===
            //     STRICT comparison (the Option<&str> equality mirror —
            //     quirk 2, probe T5).
            if get_active_boost_id().as_deref() == id {
                // JS: domainEntry.activeBoostId = null; — the OFF
                //     branch (the WRITE — caller state).
                set_active_boost_id(None);
                // JS: Services.obs.notifyObservers(null,
                //     "zen-boosts-active-change", { id: null }); — the
                //     OFF data variant `{ id: null }` (quirk 3, probe T6).
                notify_active_change(None, "zen-boosts-active-change", None);
            } else {
                // JS: domainEntry.activeBoostId = id; — the ON branch.
                set_active_boost_id(id);
                // JS: Services.obs.notifyObservers(null,
                //     "zen-boosts-active-change", { id }); — the ON data
                //     variant `{ id }` (the id rides raw).
                notify_active_change(None, "zen-boosts-active-change", id);
            }
            // JS: this.#writeToDisk(this.registeredDomains); — INSIDE
            //     the has guard (the Q0545 DIFFERENTIAL — quirk 1).
            write_to_disk();
            // JS: this.#syncBoostToBackend(domain); — INSIDE the has
            //     guard (the B296 Q0525 seam).
            sync_boost_to_backend(domain);
            // JS: this.notify(); — INSIDE the has guard (the Q0550 DONE
            //     notify() port COMPOSED DIRECTLY — the B246 precedent).
            notify(notify_observers);
        }
    }
}

// --- Q0527: syncWorkspaceAccents (ZenBoostsManager.sys.mjs:72) ---

/// Observed colour entry `{ c, isPrimary }` of the workspace theme
/// gradient list — MINIMAL seam scope (the theme_structure
/// GradientColor precedent): only the TWO fields observed at this
/// position are carried. `c` — the RGB triple: the IDL contract
/// (`nsIZenBoostsBackend.idl:38-39` — `setWorkspaceAccent(in
/// BrowsingContext, in octet aRed, in octet aGreen, in octet
/// aBlue)`) pins the arity (3 octets) and the ZenGradientGenerator
/// :308-315 construction builds `c` as a [r, g, b] number array;
/// None = the MISSING/falsy c (the `primary?.c` guard skips — probe
/// T5/T5b). The JS arity/type quirks (c = [] — truthy-empty → the
/// spread of NOTHING → the FFI call with 3 undefined args; c =
/// «abc» — the string spread → chars — probes T12/T13) are NOT
/// representable in the fixed-schema carrier — the IDL arity
/// contract stands; recorded in FINDINGS (the original runtime
/// FFI-error path is out of port scope). `is_primary` — the `find`
/// predicate value: JS truthiness resolved HOST-SIDE (the
/// theme_structure GradientColor precedent: missing = false, a
/// truthy non-boolean counts — probe T11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentColor {
    /// Observed field `c` (the RGB triple; None → the guard skips).
    pub c: Option<[u8; 3]>,
    /// Observed field `isPrimary` (host-resolved truthiness).
    pub is_primary: bool,
}

/// Clean-room `#syncWorkspaceAccents()` (`src/zen/boosts/
/// ZenBoostsManager.sys.mjs:72-81`, Q0527 — size 10, ffi-flag): the
/// workspace-accent sync — for EVERY window of the «navigator:browser»
/// enumerator: read the active-workspace theme gradient colours →
/// pick the primary (the FIRST `isPrimary`, fallback `colors[0]`) →
/// guard `primary?.c` → `lazy.backend.setWorkspaceAccent(win.
/// browsingContext, ...primary.c)`. THREE seams: get_windows
/// (Services.wm.getEnumerator — the PORT passes the literal
/// «navigator:browser» VERBATIM; the host resolves the win →
/// browsingContext mapping — the B298 host-re-resolve precedent) +
/// get_gradient_colors (the 3-level optional chain
/// `win.gZenWorkspaces?.getActiveWorkspace()?.theme?.gradientColors
/// ?? []` is a HOST-SIDE read — the B236 chain precedent; the EMPTY
/// vec IS the chain-break result — probe T9) + set_workspace_accent
/// (the FFI leg — the 3 octets ride VERBATIM, the spread arity).
/// FnMut on the TWO per-window seams (the LOOP calls them per
/// iteration — the E0596 `mut`-param lesson); get_windows is
/// evaluated ONCE (the for-head) — FnOnce.
/// QUIRKS (probe b299_probe.js 13/13): (1) the for-every-window
/// LOOP — a per-window guard-skip CONTINUES the loop (T4/T5/T7);
/// (2) `find` takes the FIRST isPrimary (T2); (3) the `?? colors[0]`
/// fallback — even when isPrimary is false/MISSING-falsy (T3); (4)
/// the `primary?.c` guard — None-c skips even when an EARLIER colour
/// had c (T5 — find already picked); (5) the empty enumerator →
/// zero sets (T6); (6) the literal VERBATIM (T8); (7) the isPrimary
/// truthiness (T11 — the host-side bool); (8) NO return (JS
/// undefined → ()); (9) the c-arity/type quirks (T12/T13 — the
/// carrier schema; the IDL contract stands). The leading-`#`
/// convention is DROPPED (B171).
pub fn sync_workspace_accents(
    get_windows: impl FnOnce(&str) -> Vec<u64>,
    mut get_gradient_colors: impl FnMut(u64) -> Vec<AccentColor>,
    mut set_workspace_accent: impl FnMut(u64, u8, u8, u8),
) {
    // JS: for (const win of Services.wm.getEnumerator(
    //        "navigator:browser")) {
    for win in get_windows("navigator:browser") {
        // JS: const colors = win.gZenWorkspaces?.getActiveWorkspace
        //     ()?.theme?.gradientColors ?? []; — the chain + ?? []
        //     are HOST-SIDE (the empty vec IS the break result).
        let colors = get_gradient_colors(win);
        // JS: const primary = colors.find(color => color.isPrimary)
        //     ?? colors[0];
        let primary = colors.iter().find(|c| c.is_primary).or(colors.first());
        // JS: if (primary?.c) { lazy.backend.setWorkspaceAccent(
        //     win.browsingContext, ...primary.c); }
        if let Some(c) = primary.and_then(|p| p.c) {
            set_workspace_accent(win, c[0], c[1], c[2]);
        }
    }
}
