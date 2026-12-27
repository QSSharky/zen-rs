// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenUrlbarProviderSidebar quintet (batch
//! B263): name (Q3110), type (Q3111), isActive (Q3112), startQuery
//! (Q3113), score (Q3114) — original
//! `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs` (the provider
//! class extends UrlbarProvider). The family link: B414 ports
//! getViewUpdate (Q3117) from the same file into
//! urlbar_providers.rs; B348 DEFERRED the `name` canonical
//! collision to "a later batch with its collision resolution"
//! (urlbar_providers.rs B348 NOTE) — THIS is that batch: the
//! sidebar twin rides the BARE canonical name in its OWN module
//! (two `name` fns in different Rust modules are legal; the FLAT
//! zen::urlbar scope keeps only the B348 carrier — the B210/B213
//! NOTE precedent — the canonical path is
//! zen::urlbar::ub_sidebar_provider::name) and the audit's R4a
//! import-path affinity disambiguates the two counterparts. The
//! Q3111 type row: the bare canonical `type` is a RUST KEYWORD —
//! the port carries the prefixed name; the row stays NS
//! audit-owned (FINDINGS justification — the Q1364 class). Probe
//! b263_probe.js 29/29 (Node v24 host-language
//! reimplementation).

// --- carriers (the ambient UrlbarQueryContext, as READ by the
// cluster members) ---

/// One query token — the field the provider reads (:51 —
/// `t.lowerCaseValue`). The ambient token object carries more
/// keys — the extraction is HOST-side business (the B414
/// ViewUpdatePayload precedent). Probe b263_probe.js SQ3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarQueryToken<'a> {
    /// JS key `lowerCaseValue` — VERBATIM (the :51 extraction).
    pub lower_case_value: &'a str,
}

/// The query-context carrier — the fields the cluster members READ
/// from the ambient UrlbarQueryContext: `isPrivate` (:39), `tokens`
/// (the :40 length gate; the :51 lowerCaseValue extraction),
/// `sources` (:41 — the RESULT_SOURCE.TABS membership). The
/// adders' reads (`currentPage`, `maxResults` — OUT of cluster)
/// are NOT carried — the carrier grows with the family (RECORDED).
/// Probe b263_probe.js IA1-IA7, SQ1-SQ7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarQueryContext<'a> {
    /// JS key `isPrivate` — VERBATIM (the :39 leg).
    pub is_private: bool,
    /// JS key `tokens` — the query tokens (the :40 length gate;
    /// the :51 lowerCaseValue extraction).
    pub tokens: &'a [SidebarQueryToken<'a>],
    /// JS key `sources` — the result-source ids (the :41
    /// membership check — the numeric RESULT_SOURCE shape, the
    /// urlbar-module i64 convention).
    pub sources: &'a [i64],
}

// --- private VERBATIM constants (engine-oracle values) ---

// JS: UrlbarShared.RESULT_SOURCE.TABS — engine oracle
// engine/browser/components/urlbar/content/UrlbarShared.mjs:255.
const RESULT_SOURCE_TABS: i64 = 4;

// JS: lazy.UrlbarPrefs.get("suggest.openpage") — the pref-name
// literal (:42) rides VERBATIM (the B262 channel-literal
// precedent).
const SUGGEST_OPENPAGE_PREF: &str = "suggest.openpage";

// --- Q3110: name (ZenUBSidebarProvider.sys.mjs:26-28) ---

/// Clean-room port: the sidebar provider name getter
/// (`get name()`, `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:26-28`,
/// Q3110 — size 3): the PURE constant — the literal
/// "ZenUrlbarProviderSidebar" rides VERBATIM (the B227 precedent;
/// probe NM1). COLLISION RESOLUTION (the B348 deferral note
/// FULFILLED): the canonical name `name` is ALREADY carried by the
/// global-actions port (B348, Q3082 — flat-exported as
/// zen::urlbar::name); the twin rides the BARE canonical name in
/// THIS module (module separation — the FLAT zen::urlbar scope
/// keeps ONE `name`, the B348 carrier; the B210/B213 NOTE
/// precedent) — the audit's R4a import-path affinity disambiguates
/// the two counterparts (this module path carries the
/// `ub_sidebar_provider` segment). The sibling is cited NAME-ONLY
/// (the B169 audit lesson). The getter convention is DROPPED by
/// the port (a plain function — the B344/B171/B348 precedent).
/// PURE — no inputs, no seams (probe NM2/NM3/NM4).
#[must_use]
pub fn name() -> &'static str {
    // JS: return "ZenUrlbarProviderSidebar";
    "ZenUrlbarProviderSidebar"
}

// --- Q3111: type (ZenUBSidebarProvider.sys.mjs:33-35) ---

// JS: UrlbarShared.PROVIDER_TYPE.PROFILE — engine oracle
// engine/browser/components/urlbar/content/UrlbarShared.mjs:311
// (the PROVIDER_TYPE enum: HEURISTIC 1 / PROFILE 2 / NETWORK 3 /
// EXTENSION 4 — :309-315).
const PROVIDER_TYPE_PROFILE: i64 = 2;

/// Clean-room port: the sidebar provider type (`get type()`,
/// `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:33-35`, Q3111 —
/// size 3): the PURE constant — UrlbarShared.PROVIDER_TYPE.PROFILE
/// rides the engine-oracle value 2 VERBATIM (probe PT1). The i64
/// shape rides the urlbar-module numeric convention (get_priority,
/// results_learner.rs:135). KEYWORD NOTE (RECORDED): the bare
/// canonical name `type` is a RUST KEYWORD — a bare `fn type` is
/// IMPOSSIBLE; the port carries the prefixed name. The queue row
/// CANNOT flip mechanically (canonical-name-match and R4 both need
/// a canonical Rust counterpart): the row stays NS audit-owned
/// with the FINDINGS justification (the Q1364 call-site-artifact
/// class). The twin Actions row (Q3083, cited NAME-ONLY — the B169
/// lesson) shares the keyword class. The getter convention is
/// DROPPED by the port (a plain function — the B344/B171/B348
/// precedent). PURE — no inputs, no seams (probe PT2/PT3).
#[must_use]
pub fn sidebar_provider_type() -> i64 {
    // JS: return UrlbarShared.PROVIDER_TYPE.PROFILE;
    PROVIDER_TYPE_PROFILE
}

// --- Q3112: isActive (ZenUBSidebarProvider.sys.mjs:37-44) ---

/// Clean-room port: the sidebar provider activation predicate
/// (`async isActive(queryContext)`,
/// `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:37-44`, Q3112 —
/// size 8; ASYNC VESTIGIAL — no `await` inside, RECORDED not
/// modelled). The &&-chain legs IN ORDER (short-circuit — probe
/// IA2/IA3 pin the pref NOT-called legs): !isPrivate (:39) then
/// !!tokens.length (:40 — the length is never negative, the EMPTY
/// check mirrors it) then sources.includes(RESULT_SOURCE.TABS)
/// (:41 — the engine-oracle value 4, UrlbarShared.mjs:255; the
/// includes() membership — ANY position, probe IA6) then
/// lazy.UrlbarPrefs.get("suggest.openpage") (:42 — the pref-name
/// literal rides VERBATIM port-side; the seam carries the
/// UrlbarPrefs.get call). The port returns bool — every JS &&-chain
/// leg is bool-shaped (false / the pref answer) and the isActive
/// contract is truthiness (the manager reads the boolean). Probe
/// b263_probe.js IA1-IA7.
pub fn is_active(query: &SidebarQueryContext<'_>, get_pref: impl FnOnce(&str) -> bool) -> bool {
    // JS :39 — !queryContext.isPrivate
    if query.is_private {
        return false;
    }
    // JS :40 — !!queryContext.tokens.length (the length is never
    //     negative — the EMPTY check mirrors it).
    if query.tokens.is_empty() {
        return false;
    }
    // JS :41 — queryContext.sources.includes(UrlbarShared
    //     .RESULT_SOURCE.TABS) — the engine-oracle value.
    if !query.sources.contains(&RESULT_SOURCE_TABS) {
        return false;
    }
    // JS :42 — lazy.UrlbarPrefs.get("suggest.openpage") — the
    //     pref-name literal rides VERBATIM port-side.
    get_pref(SUGGEST_OPENPAGE_PREF)
}

// --- Q3113: startQuery (ZenUBSidebarProvider.sys.mjs:46-61) ---

/// Clean-room port: the sidebar provider query start
/// (`async startQuery(queryContext, addCallback)`,
/// `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:46-61`, Q3113 —
/// size 16; ASYNC VESTIGIAL — no `await` inside, RECORDED not
/// modelled). Legs IN ORDER: lazy.ZenSessionStore.getSidebarData()
/// (:47 — the sidebar data rides the OPAQUE u64 handle, the B348
/// provider-instance convention; the port NEVER inspects it) then
/// the falsy guard (:48-50 — `if (!sidebar) return;` — the port
/// models the NULLISH leg (None); the JS falsy breadth (0/""/
/// false) is RECORDED — the realistic domain of getSidebarData is
/// object-or-null, probe SQ7) then the tokens mapping (:51 —
/// queryContext.tokens.map(t => t.lowerCaseValue) — the
/// extraction rides the carrier) then the score closure (:52-58 —
/// ported as the STANDALONE Q3114 unit; the closure's CAPTURE
/// (the mapped tokens) rides the leg the adders receive — the
/// future adder ports compose the score over it, the IN-CRATE
/// composition precedent) then the private adders (:59 folders
/// FIRST, :60 tabs SECOND — OUT of cluster; FnOnce seams; their
/// rows stay NS). addCallback (:46 parameter) rides the OPAQUE
/// u64 handle — start_query NEVER calls it (pass-through only —
/// probe SQ4; the call shape addCallback(this, result) is the
/// adders'/host's business). Probe b263_probe.js SQ1-SQ7.
pub fn start_query(
    query: &SidebarQueryContext<'_>,
    get_sidebar_data: impl FnOnce() -> Option<u64>,
    add_folders: impl FnOnce(u64, &[String], &SidebarQueryContext<'_>, u64),
    add_tabs: impl FnOnce(u64, &[String], &SidebarQueryContext<'_>, u64),
    add_callback: u64,
) {
    // JS :47-50 — const sidebar = lazy.ZenSessionStore
    //     .getSidebarData(); if (!sidebar) { return; }
    let Some(sidebar) = get_sidebar_data() else {
        return;
    };
    // JS :51 — const tokens = queryContext.tokens.map(t =>
    //     t.lowerCaseValue);
    let tokens: Vec<String> = query
        .tokens
        .iter()
        .map(|t| t.lower_case_value.to_string())
        .collect();
    // JS :59 — this.#addFolders(sidebar, score, queryContext,
    //     addCallback); — the score closure rides the tokens leg.
    add_folders(sidebar, &tokens, query, add_callback);
    // JS :60 — this.#addTabs(sidebar, score, queryContext,
    //     addCallback);
    add_tabs(sidebar, &tokens, query, add_callback);
}

// --- Q3114: score (ZenUBSidebarProvider.sys.mjs:52-58) ---

/// Clean-room port: the sidebar relevance score — the score
/// CLOSURE inside startQuery (`const score = text => {...}`,
/// `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:52-58`, Q3114 —
/// size 7). The port-unit is the STANDALONE function over the :51
/// CAPTURE (the mapped tokens — the FIRST parameter; the closure
/// body rides VERBATIM): text = text.toLowerCase() (:53 — the
/// REASSIGNMENT: the division rides the LOWERCASED text length);
/// the every/includes gate (:54 — a missing token kills the
/// score); the sum (:57 — reduce sum of token.length over
/// text.length). The f64 shape rides the JS number. QUIRKS
/// (probe SC3/SC5/SC8 — RECORDED, NOT fixed): (1) the NaN leg —
/// empty tokens + empty text gives 0/0 = NaN (IEEE division — the
/// Rust f64 mirrors it without panicking); (2) CASE-SENSITIVITY —
/// the tokens compare VERBATIM against the lowercased text (an
/// uppercase token NEVER matches — the :51 lowerCaseValue mapping
/// is what keeps the domain lowercase); (3) the score can EXCEED
/// 1 (the sum counts EVERY token — overlapping tokens inflate).
/// The toLowerCase vs to_lowercase and the UTF-16-vs-chars length
/// divergences ride the B389 recorded-shape (the realistic domain
/// preserves lengths). The adders' truthiness use is OUT of
/// cluster. Probe b263_probe.js SC1-SC8.
#[must_use]
pub fn score(tokens: &[String], text: &str) -> f64 {
    // JS :53 — text = text.toLowerCase() (the REASSIGNMENT — the
    //     division below rides the LOWERCASED length).
    let text_lower = text.to_lowercase();
    // JS :54-56 — if (!tokens.every(token => text.includes(token)))
    //     { return 0; } — the every-gate (a missing token kills).
    if !tokens
        .iter()
        .all(|token| text_lower.contains(token.as_str()))
    {
        return 0.0;
    }
    // JS :57 — return tokens.reduce((sum, token) => sum +
    //     token.length, 0) / text.length — the sum over the
    //     LOWERCASED text length (the :53 reassignment).
    let sum: usize = tokens.iter().map(|token| token.chars().count()).sum();
    sum as f64 / text_lower.chars().count() as f64
}
