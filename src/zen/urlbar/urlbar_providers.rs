// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the urlbar lazy-infrastructure pair (batch
//! B165): `registerZenUrlbarProviders` (queue Q3102, original
//! `src/zen/urlbar/ZenUBProvider.sys.mjs:15-24`, size 15) and
//! `addDataToLazy` (queue Q3103, original
//! `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:15-19`, size 15).
//!
//! Original observations: the `lazy` object of ZenUBProvider is
//! filled by `ChromeUtils.defineESModuleGetters` at MODULE LOAD
//! (`:7-12` — two ES-module getters, host state — the port never
//! sees the object itself, only the materialized (name, ctor)
//! pairs); the `lazyDatabaseData` state of ZenUBResultsLearner
//! (`:9`) starts as `{}` and is written ONLY by `addDataToLazy`
//! (`:15-19`; the `DEFAULT_DB_DATA = "{}"` constant and the
//! `defineLazyPreferenceGetter` callback (`:22-29`) are caller-side
//! — not the port's business). Probe b165_probe.js C1–C7, P20–P21
//! (registration) and D1–D6, P22 (lazy data).

/// Clean-room port: URL-bar provider registration
/// (`registerZenUrlbarProviders`, `ZenUBProvider.sys.mjs:15-24`,
/// Q3102). The `ProvidersManager.getInstanceForSap("urlbar")` read
/// happens FIRST — UNCONDITIONALLY, even with EMPTY lazy entries
/// (probe C1); the `«urlbar»` argument is the port-owned VERBATIM
/// literal (probe C5). The loop walks the materialized (name, ctor)
/// pairs in `Object.keys(lazy)` insertion order — the original's
/// parallel `Object.values(lazy)[i]` / `Object.keys(lazy)[i]` reads
/// share the index `i` and collapse to the aligned pair (probe C7:
/// the ctor handle is DISTINCT from the name; the guard asks for
/// the NAME, the instantiation uses the CTOR). The loop condition
/// re-reads `Object.keys(lazy).length` EVERY iteration — `lazy` is
/// static after module load and `registerProvider` never touches
/// it, so the single materialization is observationally identical
/// (probe P21 — the seam is called exactly once). The falsy guard
/// `!instance.getProvider(name)` — the host contract models the
/// provider existence as `Option<u64>`: `None` (undefined/null —
/// falsy in the original) takes the registration path. Per entry
/// the ORDER pins: `getProvider` → guard → `new provider()` →
/// `registerProvider` — the instantiation runs ONLY inside the
/// branch and its result lands as the registration's argument
/// (probe C6). Probe b165_probe.js C1–C7, P20–P21.
pub fn register_zen_urlbar_providers(
    get_instance_for_sap: impl FnOnce(&str) -> u64,
    get_lazy_entries: impl FnOnce() -> Vec<(String, u64)>,
    mut get_provider: impl FnMut(u64, &str) -> Option<u64>,
    mut new_provider: impl FnMut(u64) -> u64,
    mut register_provider: impl FnMut(u64, u64),
) {
    // JS: let instance = ProvidersManager.getInstanceForSap("urlbar");
    // (the read is UNCONDITIONAL — before the loop, even with zero
    // entries; the literal is port-owned.)
    let instance = get_instance_for_sap("urlbar");
    // JS: for (let i = 0; i < Object.keys(lazy).length; i++) {
    //       const provider = Object.values(lazy)[i];
    //       const name = Object.keys(lazy)[i];
    // (the materialization happens ONCE — the loop-condition
    // re-read is observationally identical: `lazy` is static and
    // nothing in the loop mutates it.)
    let entries = get_lazy_entries();
    for (name, ctor) in &entries {
        // JS: if (!instance.getProvider(name)) {
        //       instance.registerProvider(new provider());
        //     }
        // (the falsy guard: None → the registration path; the
        // instantiation `new provider()` runs ONLY inside the
        // branch, BEFORE the registration consumes its result.)
        if get_provider(instance, name).is_none() {
            let provider_instance = new_provider(*ctor);
            register_provider(instance, provider_instance);
        }
    }
}

/// Clean-room port: lazy database data ingest (`addDataToLazy`,
/// `ZenUBResultsLearner.sys.mjs:15-19`, Q3103). The try/catch:
/// the assignment `lazyDatabaseData = JSON.parse(data)` sits INSIDE
/// the try AFTER the parse — a parse failure (the `None` arm — the
/// host models the thrown exception) skips the assignment ENTIRELY:
/// the state keeps its previous value (probe D2). The EMPTY catch
/// (`catch {}`) swallows everything — no rethrow, no log surface;
/// the caller sees nothing (probe D4). The `data` string forwards
/// VERBATIM to the parse — no trim, no transform (probe D3). The
/// parser accepts ANY JSON — `«null»`, `«123»`, `«[1,2]»`, `«"str»`
/// all parse and assign: the `{command id: priority}` schema is a
/// CONVENTION, not a guard in this function (probe D5 — the port
/// validates nothing). Exactly one parse attempt per call — the
/// catch does not re-parse (probe D6). The parsed value is the
/// opaque `String` the host hands over (the state's consumer — the
/// `database` getter queue Q3104 — reads the same shape). Probe
/// b165_probe.js D1–D6, P22.
pub fn add_data_to_lazy(
    data: &str,
    json_parse: impl FnOnce(&str) -> Option<String>,
    set_lazy_database_data: impl FnOnce(String),
) {
    // JS: try {
    //       lazyDatabaseData = JSON.parse(data);
    //     } catch {}
    // (the assignment is INSIDE the try AFTER the parse — the
    // failure path never reaches it; the empty catch swallows.)
    if let Some(parsed) = json_parse(data) {
        set_lazy_database_data(parsed);
    }
}

// --- B348: the urlbar global-actions family quartet ---
//
// DENSE CLUSTER (policy A — one module src/zen/urlbar, homogeneous
// family): the global-actions provider identity (name Q3082 +
// get_priority Q3093) + the l10n label machinery (formatValueSync
// Q3099 + labelFor Q3100) — the provider IMPORTS labelFor from the
// sibling original file (ZenUBActionsProvider.sys.mjs:10/:191 — the
// family link is call-site-proven). Shape convention: DATA FIRST,
// seam second, caller-owned cache last (the B347 kind_for precedent);
// bare seams ride `impl FnOnce` (the mission convention). The
// l10n one-hop seam shape follows download_string (Q1104 —
// zen_library_utils.rs:46); the seam parameter is named
// `l10n_format` (NOT `format_value_sync` — the parameter would
// shadow the port's own name; the B347 naming-discipline lesson).

use std::collections::HashMap;

// --- Q3082: name (ZenUBActionsProvider.sys.mjs:143) ---

/// Clean-room port: the global-actions provider name getter
/// (`get name()`, `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:143-145`,
/// Q3082 — size 3): the PURE constant — the literal
/// "ZenUrlbarProviderGlobalActions" rides VERBATIM (the B227
/// precedent; probe NM1). FAMILY-CONTRAST: the sidebar provider
/// answers a DIFFERENT literal ("ZenUrlbarProviderSidebar" — the
/// Q3110 twin, probe NM3; the sibling is cited NAME-ONLY — the
/// B169 audit lesson: a file:line citation in the port doc would
/// CONFIRM the twin's queue row through this port's doc_cites —
/// the B348 misattribution finding); the CANONICAL-name
/// collision between the two getters is DEFERRED (two `name` fns in
/// one Rust scope are impossible — the sidebar port joins a later
/// batch with its collision resolution; the scratchpad B348 decision
/// records the deferral). The getter convention is DROPPED by the
/// port (a plain function — the B344/B171 precedent). PURE — no
/// inputs, no seams (probe NM2/NM6/NM7).
#[must_use]
pub fn name() -> &'static str {
    // JS: return "ZenUrlbarProviderGlobalActions";
    "ZenUrlbarProviderGlobalActions"
}

// --- Q3090: calculateFuzzyScore (ZenUBActionsProvider.sys.mjs:293) ---

// JS: const EXACT_MATCH_SCORE = 1_000_000;   (ZenUBActionsProvider.sys.mjs:28)
const EXACT_MATCH_SCORE: i64 = 1_000_000;
// JS: const PREFIX_MATCH_SCORE = 100_000;   (ZenUBActionsProvider.sys.mjs:29)
const PREFIX_MATCH_SCORE: i64 = 100_000;

/// Clean-room port: the fuzzy-match scoring predicate
/// (`#calculateFuzzyScore(target, query)`,
/// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:293-350`, Q3090 —
/// size 58; POOL-FILTER RECONSIDERATION #7 batch, step 0: the
/// size>20 clean-reason pool re-scan — the ONLY pure string
/// algorithm after the ZenMods/ZenViewSplitter/timeLeftText/
/// mergeZenTokens/sniffCharset body-triage rejections). The private
/// `#` convention is DROPPED (a plain function — the B171
/// precedent). DOMAIN (RECORDED — QUESTIONS B389): `target` rides
/// `Option<&str>` (the caller :265 — «action.extraPayload?.prettyName
/// || action.label» — the undefined leg; the falsy gate: None AND
/// Some("") — the B383 precedent); `query` rides `&str` (the
/// trimmedLowerCaseSearchString — always a string; the "" falsy leg
/// inside). The constants ride VERBATIM (the :28-29 module scope —
/// the Rust `_`-separator syntax is identical). SEMANTICS: the
/// score rides ONLY on a FULL query match (the :349 gate —
/// queryIndex === queryLen; a partial match -> 0). QUIRKS (probe
/// b389_probe.js 15/15 — Node v24 host-language reimplementation):
/// (1) the INDEX-0 CONSECUTIVE COLLISION — lastMatchIndex starts at
/// -1 and targetIndex-1 is -1 at index 0 — the FIRST character
/// match gets the +20 consecutive bonus although no match precedes
/// it (probe P9: "abc"/"ac" -> 54, NOT 34); (2) the word-boundary
/// bonus +15 at index 0 or after " " / "-" / "_" (the includes()
/// set — probes P9/P10/P11); (3) the consecutive bonus is
/// CUMULATIVE (20 x consecutiveMatches — 10/30/50 progression —
/// probe P7); (4) the distance penalty caps at min(distance-1, 10)
/// (probe P12 — the distance 13 leg pays only 10); (5) the DEAD
/// queryLen === 0 branch (:304-306 — the falsy gate catches ""
/// first — RECORDED, not modelled — probe P2); (6) the lengths ride
/// the ORIGINAL strings while the compares ride the LOWERCASED
/// mirrors — the toLowerCase length divergence (UTF-16 code units
/// vs chars; the realistic domain preserves lengths) RECORDED —
/// the Option-char === models the both-undefined TRUE leg
/// faithfully; (7) the exact-vs-prefix ORDERING (:308 before :312
/// — probe P6); (8) the case-insensitive compares (:297-298 —
/// probes P4/P13). PURE over the inputs — no seams.
#[must_use]
pub fn calculate_fuzzy_score(target: Option<&str>, query: &str) -> i64 {
    // JS :294-296 — if (!target || !query) { return 0; } — the
    //     FALSY gate (None AND Some("") — the B383 precedent).
    let Some(target) = target.filter(|t| !t.is_empty()) else {
        return 0;
    };
    if query.is_empty() {
        return 0;
    }
    // JS :297-298 — the lowercase mirrors (the toLowerCase length
    // divergence RECORDED — the realistic domain preserves lengths).
    let target_lower = target.to_lowercase();
    let query_lower = query.to_lowercase();
    // JS :299-300 — the lengths of the ORIGINAL strings (the
    // UTF-16 code units vs the Rust chars divergence RECORDED).
    let target_len = target.chars().count();
    let query_len = query.chars().count();
    // JS :301-303 — if (queryLen > targetLen) { return 0; } — the
    //     length gate. (The DEAD :304-306 queryLen === 0 branch is
    //     RECORDED — the falsy gate above catches "" first.)
    if query_len > target_len {
        return 0;
    }
    // JS :308-310 — if (targetLower === queryLower) { return
    //     EXACT_MATCH_SCORE; } — the exact match FIRST (probe P6).
    if target_lower == query_lower {
        return EXACT_MATCH_SCORE;
    }
    // JS :312-314 — if (targetLower.startsWith(queryLower)) { return
    //     PREFIX_MATCH_SCORE + queryLen; } — the prefix leg.
    if target_lower.starts_with(query_lower.as_str()) {
        return PREFIX_MATCH_SCORE + query_len as i64;
    }
    // JS :315-318 — the fuzzy-loop state.
    let mut score: i64 = 0;
    let mut query_index: usize = 0;
    // JS :317 — the -1 initial value (the COLLISION at index 0 —
    // lastMatchIndex -1 === targetIndex-1 -1 — probe P9).
    let mut last_match_index: i64 = -1;
    let mut consecutive_matches: i64 = 0;
    let lower_chars: Vec<char> = target_lower.chars().collect();
    let query_lower_chars: Vec<char> = query_lower.chars().collect();
    // JS :319 — the loop over the ORIGINAL target length.
    for target_index in 0..target_len {
        // The undefined-char legs (the toLowerCase length divergence
        // RECORDED — the Option === models the both-undefined TRUE
        // quirk faithfully — the realistic domain preserves
        // lengths).
        let tc = lower_chars.get(target_index).copied();
        let qc = query_lower_chars.get(query_index).copied();
        if query_index < query_len && tc == qc {
            // JS :324 — let bonus = 10.
            let mut bonus: i64 = 10;
            // JS :326-331 — the word-boundary bonus +15: the
            //     short-circuit at index 0; the undefined prev
            //     rides FALSE (the includes() semantics).
            let prev_boundary = target_index == 0
                || matches!(
                    lower_chars.get(target_index - 1),
                    Some(&c) if matches!(c, ' ' | '-' | '_')
                );
            if prev_boundary {
                bonus += 15;
            }
            // JS :333-338 — the consecutive bonus (20 x
            //     consecutiveMatches — CUMULATIVE); the -1
            //     COLLISION at index 0 (probe P9).
            if last_match_index == target_index as i64 - 1 {
                consecutive_matches += 1;
                bonus += 20 * consecutive_matches;
            } else {
                consecutive_matches = 0;
            }
            // JS :340-343 — the distance penalty (the cap
            //     min(distance-1, 10) — probe P12).
            if last_match_index != -1 {
                let distance = target_index as i64 - last_match_index;
                bonus -= (distance - 1).min(10);
            }
            // JS :344-346 — the accumulation.
            score += bonus;
            last_match_index = target_index as i64;
            query_index += 1;
        }
    }
    // JS :349 — return queryIndex === queryLen ? score : 0 — the
    //     FULL-match gate (a partial match -> 0 — probe P8/P14).
    if query_index == query_len {
        score
    } else {
        0
    }
}

// --- Q3093: getPriority (ZenUBActionsProvider.sys.mjs:443) ---

/// Clean-room port: the provider priority (`getPriority()`,
/// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:443-445`, Q3093 —
/// size 3): `return 0` — the numeric zero, EXACTLY (probe GP1/GP2 —
/// the boundary-contrast GP5 pins it is NOT 1). The i64 shape rides
/// the urlbar-module numeric convention (results_learner.rs:135 —
/// the priority db `HashMap<String, i64>`). The getter convention
/// is DROPPED by the port (a plain function — the B344/B171
/// precedent). PURE — no inputs, no seams (probe GP3/GP4/GP6/GP7).
#[must_use]
pub fn get_priority() -> i64 {
    // JS: return 0;
    0
}

// --- Q3099: formatValueSync (ZenUBGlobalActions.sys.mjs:347) ---

/// Clean-room port: the synchronous l10n format hop (`formatValueSync`,
/// `src/zen/urlbar/ZenUBGlobalActions.sys.mjs:347-349`, Q3099 —
/// size 3): ONE hop — `lazy.l10n.formatValueSync(l10nId)` — the
/// seam carries the lazy.l10n call (the download_string Q1104
/// one-hop precedent). The l10n id forwards VERBATIM (no trim, no
/// transform — the enable-pins precedent; probe FV1). The seam
/// result rides VERBATIM — a PURE pass-through with NO falsy leg (an
/// "" answer rides as "" — probe FV4; the XUL-escaping family is
/// createValidXULText Q0820 — a DIFFERENT unit, NOT this one —
/// probe FV6). Exactly one seam call per invocation (probe FV3);
/// two ids ride two verbatim legs (probe FV5).
#[must_use]
pub fn format_value_sync(l10n_id: &str, l10n_format: impl FnOnce(&str) -> String) -> String {
    // JS: return lazy.l10n.formatValueSync(l10nId);
    l10n_format(l10n_id)
}

// --- Q3100: labelFor (ZenUBGlobalActions.sys.mjs:359) ---

/// Clean-room port: the cached label lookup (`labelFor`,
/// `src/zen/urlbar/ZenUBGlobalActions.sys.mjs:359-368`, Q3100 —
/// size 10). Leg (1) — the cache: `labels.get(l10nId)` — the
/// module-level `labels = new Map()` (`:351`) becomes the
/// CALLER-OWNED `&mut HashMap` (the B089/B040 precedent — the cache
/// is NOT module-global in the port; a FRESH map starts empty, a
/// PRE-POPULATED map hits without the format leg — probe LF6). A
/// HIT rides the cached value VERBATIM and the format leg does NOT
/// run (probe LF2/LF4). Leg (2) — the MISS: `label =
/// formatValueSync(l10nId)` — the IN-CRATE composition to
/// [`format_value_sync`] (the `file_group_of` → `media_kind_of`
/// precedent — both ports share this batch and this file; the id
/// rides through BOTH hops verbatim — probe LF7). Leg (3) — the
/// QUIRK: `if (label)` caches ONLY the TRUTHY results (the B236
/// precedent — an EMPTY answer is NOT cached: the next call runs
/// the format leg AGAIN — the falsy retry — probe LF3). Key
/// independence: two ids cache separately (probe LF5). The observer
/// leg (`Services.obs.addObserver(() => labels.clear(),
/// "intl:app-locales-changed")` — `:353`) is HOST-SIDE (the
/// Services FFI never rides the port; the locale-change clear is
/// the host's business — the cache shape stays). PURE over the
/// inputs+seam (probe LF8).
#[must_use]
pub fn label_for(
    l10n_id: &str,
    l10n_format: impl FnOnce(&str) -> String,
    labels: &mut HashMap<String, String>,
) -> String {
    // JS: let label = labels.get(l10nId);
    //     if (label === undefined) { ... }
    if let Some(cached) = labels.get(l10n_id) {
        // JS: return label; — the HIT rides verbatim (the format
        // leg does NOT run — probe LF2).
        return cached.clone();
    }
    // JS: label = formatValueSync(l10nId);
    // (the IN-CRATE composition — the id rides through both hops.)
    let label = format_value_sync(l10n_id, l10n_format);
    // JS: if (label) { labels.set(l10nId, label); }
    // (the QUIRK: ONLY the truthy results cache — an "" answer
    // retries on the next call — probe LF3.)
    if !label.is_empty() {
        labels.insert(l10n_id.to_string(), label.clone());
    }
    // JS: return label;
    label
}

// ---------------------------------------------------------------------------
// B414 (2026-12-21): getViewUpdate (ZenUBSidebarProvider.sys.mjs:166-184,
// Q3117 — size 19, SYNC, PUBLIC method). Clean-room; no original code
// copied.
// ---------------------------------------------------------------------------

/// Input carrier for [`get_view_update`] — the `result.payload` fields
/// (:168-181). The port receives the EXTRACTED strings (the JS object
/// would carry `undefined` through verbatim — the extraction is
/// HOST-side business). Probe b414_probe.js VU1-VU9.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewUpdatePayload<'a> {
    /// JS key `"icon"` — VERBATIM (the `img` src).
    pub icon: &'a str,
    /// JS key `"titleL10n"` — VERBATIM (the l10n id for the title).
    pub title_l10n: &'a str,
    /// JS key `"path"` — VERBATIM (the folder path text).
    pub path: &'a str,
    /// JS key `"userIcon"` — VERBATIM (the user-icon src).
    pub user_icon: &'a str,
}

/// One recorded attribute value — the JS `attributes` object leg
/// carries BOTH the string values (`src`, `dir`) AND the boolean
/// `hidden` truthiness (:177/:181), so the value is tagged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttrValue {
    /// The string value (rides VERBATIM).
    Text(String),
    /// The boolean value — the `!string` JS truthiness result
    /// (the B236 family; the EMPTY string is FALSY — probe VU6/VU8).
    Bool(bool),
}

/// One recorded part of the view update — the `textContent` leg + the
/// `attributes` object (INSERTION order — the JS literal order — the
/// mirror keeps it). `text_content` is `None` when the part carries
/// NO textContent key (icon/userIcon — probe VU2/VU7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewPart {
    /// The `textContent` leg (the format-leg result or the verbatim
    /// path; `None` = the key is absent).
    pub text_content: Option<String>,
    /// The `attributes` object in literal order (name, value).
    pub attributes: Vec<(&'static str, AttrValue)>,
}

/// The [`get_view_update`] result — the four parts IN THE JS KEY ORDER
/// `icon, titleStrong, path, userIcon` (:167-183 — the struct field
/// order mirrors it; probe VU1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewUpdate {
    /// JS key `"icon"` — VERBATIM.
    pub icon: ViewPart,
    /// JS key `"titleStrong"` — VERBATIM.
    pub title_strong: ViewPart,
    /// JS key `"path"` — VERBATIM.
    pub path: ViewPart,
    /// JS key `"userIcon"` — VERBATIM.
    pub user_icon: ViewPart,
}

/// Clean-room port: the sidebar-result view update (`getViewUpdate`,
/// `src/zen/urlbar/ZenUBSidebarProvider.sys.mjs:166-184`, Q3117 — size
/// 19, SYNC, PUBLIC method). A PURE literal-builder: the four parts
/// with their `textContent` + `attributes` legs. Leg (1) — icon: the
/// `src` attr ONLY (NO textContent key). Leg (2) — titleStrong: the
/// `textContent` = [`format_value_sync`] on `titleL10n` (the AMBIENT
/// cross-file `formatValueSync` — `ZenUBGlobalActions.sys.mjs:347` —
/// composed IN-CRATE, the [`label_for`] precedent; the seam rides
/// through BOTH hops VERBATIM) + the `dir: "ltr"` attr. Leg (3) —
/// path: the `textContent` = the verbatim path + the `dir: "ltr"` +
/// the `hidden: !path` TRUTHINESS (the EMPTY string is FALSY — the
/// B236 family; probe VU6). Leg (4) — userIcon: the `src` + the
/// `hidden: !userIcon` truthiness (probe VU8). The format-leg result
/// rides VERBATIM even when EMPTY (the leg is NOT re-checked — probe
/// VU9). Probe b414_probe.js VU1-VU9.
#[must_use]
pub fn get_view_update(
    payload: &ViewUpdatePayload<'_>,
    l10n_format: impl FnOnce(&str) -> String,
) -> ViewUpdate {
    // JS :167 — return { icon: { attributes: { src: result.payload.icon } },
    ViewUpdate {
        icon: ViewPart {
            text_content: None,
            attributes: vec![("src", AttrValue::Text(payload.icon.to_string()))],
        },
        // JS :169-172 — titleStrong: { textContent: formatValueSync(
        //     result.payload.titleL10n), attributes: { dir: "ltr" } },
        title_strong: ViewPart {
            text_content: Some(format_value_sync(payload.title_l10n, l10n_format)),
            attributes: vec![("dir", AttrValue::Text("ltr".to_string()))],
        },
        // JS :173-176 — path: { textContent: result.payload.path,
        //     attributes: { dir: "ltr", hidden: !result.payload.path } },
        path: ViewPart {
            text_content: Some(payload.path.to_string()),
            attributes: vec![
                ("dir", AttrValue::Text("ltr".to_string())),
                // The JS string truthiness — !"" is true, so the
                // hidden leg rides the EMPTY check DIRECTLY (the B236
                // family; probe VU6).
                ("hidden", AttrValue::Bool(payload.path.is_empty())),
            ],
        },
        // JS :177-182 — userIcon: { attributes: { src: ...,
        //     hidden: !result.payload.userIcon } },
        user_icon: ViewPart {
            text_content: None,
            attributes: vec![
                ("src", AttrValue::Text(payload.user_icon.to_string())),
                // The JS string truthiness — !"" is true (B236 family;
                // probe VU8).
                ("hidden", AttrValue::Bool(payload.user_icon.is_empty())),
            ],
        },
    }
}

// --- B268: the write-side pair (recordExecution + onSearchSessionEnd) ---

/// The JS `details` argument of `onSearchSessionEnd`
/// (`ZenUBActionsProvider.sys.mjs:545-559`, Q3096) — the carrier
/// mirrors the JS access path (the B267 SearchInput* carrier
/// precedent): `has_result` materialises the `details?.result`
/// TRUTHINESS (the schema: an object — presence; the B236 family),
/// `provider` the `details?.provider` read, `result_command_id` the
/// `details.result?.commandId` read (MEANINGFUL ONLY when
/// `has_result` — the original reads it INSIDE the guard). Probe
/// b268_probe.js S1-S9.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSessionEndDetails {
    pub has_result: bool,
    pub provider: Option<String>,
    pub result_command_id: Option<String>,
}

/// Clean-room port: `onSearchSessionEnd(_queryContext, _controller,
/// details)` (`ZenUBActionsProvider.sys.mjs:545-559`, Q3096 — size
/// 14): the search-session-end handler. The `details?.result` guard
/// (the original comment: "We should only record the execution if a
/// result was actually used. Otherwise we would start de-prioritizing
/// commands that were never used") gates the record leg: on a match
/// the provider identity check `details?.provider === this.name`
/// (STRICT equality — `None` never matches) picks
/// `details.result?.commandId` as `usedCommand` (else `null` stays);
/// then `zenUrlbarResultsLearner.recordExecution(usedCommand,
/// [...this.#seenCommands])` — the DIRECT call edge to Q3106
/// (results_learner.rs `record_execution`; the original `:553` is the
/// repo's ONLY recordExecution call site — the B268 pair). The
/// `#seenCommands = new Set()` reset runs UNCONDITIONALLY — OUTSIDE
/// the guard (a falsy-result session STILL clears the set).
///
/// SEAMS: `provider_name` — `this.name` (the Q3082 pure-constant
/// getter; the B340 getter convention — host-extracted input);
/// `record_execution` — the learner-singleton call (the host wires
/// the Q3106 port or the live singleton); `seen_commands` — the
/// `#seenCommands` Set as `&mut Vec` (the JS `[...set]` spread
/// materialises the Set's INSERTION ORDER + dedup HOST-side; the
/// port passes the slice to the seam verbatim).
/// `_queryContext`/`_controller` — unused (underscore-prefixed) —
/// host-side.
///
/// QUIRKS (recorded, NOT fixed): (1) `null` vs `undefined`
/// usedCommand are indistinguishable (both `None` — observationally
/// identical at every use site: the learner's falsy guard + the
/// strict `!==`); (2) the guard-falsy path STILL de-prioritises
/// nothing (no record call) but STILL resets — the reset is not the
/// guard's business; (3) the seen list passes through the seam
/// BEFORE the reset (the JS spread copies before the field
/// replacement — the order pin S10). Probe b268_probe.js S1-S9.
pub fn on_search_session_end(
    provider_name: &str,
    details: &SearchSessionEndDetails,
    seen_commands: &mut Vec<String>,
    record_execution: impl FnOnce(Option<&str>, &[String]),
) {
    // JS: if (details?.result) { ... } — the object truthiness
    // materialised as `has_result` (the B236 family).
    if details.has_result {
        // JS: let usedCommand = null;
        // JS: if (details?.provider === this.name) {
        //         usedCommand = details.result?.commandId;
        //     } — STRICT equality; None never matches.
        let used_command = if details.provider.as_deref() == Some(provider_name) {
            details.result_command_id.as_deref()
        } else {
            None
        };
        // JS: zenUrlbarResultsLearner.recordExecution(usedCommand,
        //     [...this.#seenCommands]); — the spread copy is implicit
        //     (the host materialises the Set; quirk 3).
        record_execution(used_command, seen_commands);
    }
    // JS: this.#seenCommands = new Set(); — UNCONDITIONAL, OUTSIDE
    // the guard (probe S1/S6).
    seen_commands.clear();
}

// --- B269 (Q3081): payloadAndSimpleHighlights -------------------------------

use std::borrow::Cow;

/// JS `MAX_TEXT_LENGTH` — VERBATIM engine-oracle constant
/// (engine/browser/components/urlbar/content/UrlbarShared.mjs:403).
/// The truncation list leg cuts the three fixed props at this length.
pub const MAX_TEXT_LENGTH: usize = 255;

/// JS `HIGHLIGHT.TYPED` — VERBATIM engine-oracle constant
/// (UrlbarShared.mjs:407-411, the frozen `HIGHLIGHT` object:
/// TYPED 1 / SUGGESTED 2 / ALL 3; the port sees TYPED only — the
/// title-fallback leg stamps it). The PROVIDER_TYPE_PROFILE
/// i64-constant precedent (ub_sidebar_provider.rs:98-102).
pub const HIGHLIGHT_TYPED: i64 = 1;

/// One `payloadInfo` value — the JS object leg carries HETEROGENEOUS
/// values (the call-site `ZenUBActionsProvider.sys.mjs:376-395` passes
/// strings, the `zenAction` boolean, the `keywords` array and the
/// spread `extraPayload`), so the value is TAGGED by shape. The
/// function's guards read JS truthiness / `typeof` / `Array.isArray`
/// — every branch needs the shape visible. Probe b269_probe.js
/// P1-P22 serializer legs (`__str`/`__num`/`__bool`/`__arr`/
/// `__undefined__`/`__opaque__`).
#[derive(Debug, Clone, PartialEq)]
pub enum PayloadValue<'a> {
    /// A JS string (rides VERBATIM; `Cow` so the seam-produced
    /// replacements can own their text).
    Str(Cow<'a, str>),
    /// A JS number (the call-site `count`-style legs; `f64` mirrors
    /// the JS number domain).
    Num(f64),
    /// A JS boolean (`zenAction: true`).
    Bool(bool),
    /// A JS array (`keywords` split-leg; the nested-array `[0]`
    /// elements ride as Arr too).
    Arr(Vec<PayloadValue<'a>>),
    /// JS `null` — the entries leg SKIPS it (`!= undefined` loose
    /// equality; probe P5).
    Null,
    /// JS `undefined` — the entries leg SKIPS it; the displayUrl
    /// highlightType COPY can PRODUCE it (probe P6/P7 quirk).
    Undefined,
    /// Any other JS value (object et al — the spread `extraPayload`
    /// legs; the port never inspects it, truthiness is ALWAYS true).
    Opaque,
}

/// The token-matching outcome SHAPE for one payload key — the JS
/// ternary (`Array.isArray(value) ? value.map(...) : getTokenMatches(...)`)
/// yields TWO different array shapes, and the `.length` guard reads
/// them differently (the P14b quirk: the Mapped length counts the
/// SUBVAL SLOTS, so all-empty inner arrays still store the entry).
#[derive(Debug, Clone, PartialEq)]
pub enum HighlightLeg<H> {
    /// The One shape — `getTokenMatches` returned a flat match list
    /// (the non-array leg; falsy values arrive as the EMPTY STRING).
    One(Vec<H>),
    /// The Mapped shape — one match list PER SUBVAL (the array leg;
    /// `value.map(subval => getTokenMatches(...))`).
    Mapped(Vec<Vec<H>>),
}

/// The modeled outcome of one `payloadAndSimpleHighlights` call —
/// the JS `{ payload, payloadHighlights }` pair (the call-site
/// destructures exactly these two).
#[derive(Debug, Clone, PartialEq)]
pub struct PayloadAndSimpleHighlights<'a, H> {
    /// JS `payload` — the shaped result object, INSERTION ORDER
    /// preserved (the JS object assignment semantics: an existing
    /// key replaces IN PLACE, a new key appends — probes P10/P22 pin
    /// the in-place leg, P12b the append leg).
    pub payload: Vec<(&'a str, PayloadValue<'a>)>,
    /// JS `payloadHighlights` — the token-match map, same insertion
    /// order rules (the `highlightTypes` iteration order; probe P15).
    pub payload_highlights: Vec<(&'a str, HighlightLeg<H>)>,
}

/// JS truthiness of a payload value — EVERY guard leg of the oracle
/// reads truthiness (`!payload.title`, `payload.url`, `if
/// (highlightType)`, `value || ""`). FALSY: `false` / `0` / `-0` /
/// `NaN` / `""` / `null` / `undefined`. TRUTHY: everything else —
/// INCLUDING `[]` (arrays are ALWAYS truthy in JS, empty or not —
/// probe P19) and the opaque object (probe P20).
fn js_truthy(value: &PayloadValue<'_>) -> bool {
    match value {
        PayloadValue::Str(s) => !s.is_empty(),
        // `-0.0 == 0.0` in f64 — both falsy (JS agrees); NaN fails
        // the `!= 0.0` leg AND the is_nan leg — falsy (JS agrees).
        PayloadValue::Num(x) => *x != 0.0 && !x.is_nan(),
        PayloadValue::Bool(b) => *b,
        PayloadValue::Arr(_) | PayloadValue::Opaque => true,
        PayloadValue::Null | PayloadValue::Undefined => false,
    }
}

/// Truthiness of a possibly-ABSENT value — the JS property reads
/// (`payload.title` on a missing key yields `undefined` = falsy).
fn js_truthy_opt(value: Option<&PayloadValue<'_>>) -> bool {
    value.is_some_and(js_truthy)
}

/// JS OBJECT ASSIGNMENT semantics on an ordered entry list — an
/// existing key REPLACES IN PLACE (the reassignment legs keep the
/// FIRST position — probes P10/P22), a new key APPENDS (probe P12b
/// the append order). The linear find mirrors the small-key reality
/// (the JS object has no order guarantee beyond insertion — the port
/// keeps insertion explicitly).
fn set_entry<'a>(
    entries: &mut Vec<(&'a str, PayloadValue<'a>)>,
    name: &'a str,
    value: PayloadValue<'a>,
) {
    match entries.iter_mut().find(|(k, _)| *k == name) {
        Some(slot) => slot.1 = value,
        None => entries.push((name, value)),
    }
}

/// Read one entry by key — `None` mirrors the JS missing-property
/// read (yields `undefined`).
fn get_entry<'e, 'a>(
    entries: &'e [(&'a str, PayloadValue<'a>)],
    name: &str,
) -> Option<&'e PayloadValue<'a>> {
    entries.iter().find(|(k, _)| *k == name).map(|(_, v)| v)
}

/// Clean-room port: the result-payload shaper
/// (`payloadAndSimpleHighlights(tokens, payloadInfo)`,
/// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:77-135`, Q3081 —
/// size 59, medium). The JS oracle's legs IN ORDER:
///
/// 1. THE ENTRIES LEG (:79-95) — per `payloadInfo` entry: an ARRAY
///    value unpacks `[value, highlightType?]` (the `.length` guard
///    skips EMPTY arrays ENTIRELY — probe P4; `[0]` rides as the
///    payload value, `[1]` stamps the highlightType ONLY when
///    TRUTHY — probe P3/P16/P18); a non-array value rides when
///    `!= undefined` (the LOOSE equality skips `null` TOO — probe
///    P5; the falsy scalars 0/""/false are KEPT).
/// 2. THE TITLE FALLBACK (:97-108) — `!payload.title &&
///    !payload.fallbackTitle && payload.url && typeof url ==
///    "string"` (the && legs short-circuit IN ORDER): stamps
///    `highlightTypes.title = HIGHLIGHT.TYPED` BEFORE the seam, then
///    `try { payload.title = displayHostPort(url) } catch {}` — the
///    seam's `None` leg mirrors the catch: title stays UNSET but the
///    highlightType REMAINS stamped (QUIRK — probe P7).
/// 3. THE displayUrl LEG (:110-113) — truthy `payload.url` ONLY
///    (the typeof leg is ABSENT — the non-string url still runs the
///    leg, probe P11/P20): `payload.displayUrl =
///    prepareUrlForDisplay(url)` (the seam receives the value
///    VERBATIM — the non-string leg is honest), then
///    `highlightTypes.displayUrl = highlightTypes.url` — the copy
///    assigns UNDEFINED when the url highlightType is missing (the
///    key EXISTS with an undefined value; `Object.entries` still
///    yields it — QUIRK, probes P6/P7).
/// 4. THE TRUNCATION LEG (:115-124) — the FIXED list
///    `["displayUrl", "title", "suggestion"]` (order VERBATIM):
///    string values cut at `MAX_TEXT_LENGTH` (255); absent /
///    non-string keys SKIP (the assignment never runs). LANGUAGE
///    DIVERGENCE RECORDED (not fixed): JS `substring` counts UTF-16
///    CODE UNITS, the port counts `chars()` — identical for BMP
///    text, divergent for non-BMP astral characters (the probe
///    goldens are ASCII — units == chars there).
/// 5. THE TOKEN-MATCHING LEG (:126-134) — `tokens` falsy (`None`)
///    SKIPS the whole leg (probe P13); else per `highlightTypes`
///    entry (the `Object.entries` SNAPSHOT — the clone mirrors the
///    materialization; the order is the stamp order, probe P15):
///    the JS ternary — an ARRAY payload value MAPS per subval (the
///    Mapped shape), anything else takes the One shape with the
///    `value || ""` falsy-to-empty-string leg (probe P7 the absent
///    title arrives as ""); the `.length` guard stores the entry
///    only when non-empty — the Mapped length counts the SLOTS
///    (QUIRK — probe P14b: all-empty inner arrays still store).
///
/// SEAMS (the engine dependencies ride as caller-injected closures —
/// the B268 save_database-seam precedent; all three live in
/// UrlbarShared / Gecko beyond the queue's scope):
/// - `display_host_port` — `new URL(url).URI.displayHostPort`
///   (Gecko-specific; the `None` leg mirrors BOTH the parse-failure
///   catch AND the undefined result — indistinguishable, the B268
///   Option-seam precedent).
/// - `prepare_url_for_display` — `UrlbarShared.prepareUrlForDisplay`
///   (host-conducted: getDisplaySpec + the trimURLs pref +
///   unEscapeURIForUI — UrlbarShared.mjs:904-933); receives the
///   url value VERBATIM (the non-string leg visible).
/// - `get_token_matches` — `UrlbarShared.getTokenMatches`
///   (UrlbarShared.mjs:1496+; the engine token/result types are
///   OPAQUE to this port — the generic `T`/`H` ride through, the
///   port only branches on shapes and lengths).
///
/// Probe b269_probe.js P1-P22 (25 goldens — Node host-language
/// reimplementation; NOT original-code runs).
pub fn payload_and_simple_highlights<'a, T, H>(
    tokens: Option<&[T]>,
    payload_info: &[(&'a str, PayloadValue<'a>)],
    display_host_port: impl Fn(&str) -> Option<String>,
    prepare_url_for_display: impl Fn(&PayloadValue<'a>) -> String,
    get_token_matches: impl Fn(&[T], &PayloadValue<'a>, &PayloadValue<'a>) -> Vec<H>,
) -> PayloadAndSimpleHighlights<'a, H> {
    let mut payload: Vec<(&'a str, PayloadValue<'a>)> = Vec::new();
    let mut highlight_types: Vec<(&'a str, PayloadValue<'a>)> = Vec::new();

    // --- 1. the entries leg (:79-95) ---
    for (name, value_or_values) in payload_info {
        if let PayloadValue::Arr(items) = value_or_values {
            // JS: `if (valueOrValues.length)` — the EMPTY-array
            // guard skips the entry ENTIRELY (no payload key).
            if let Some(first) = items.first() {
                set_entry(&mut payload, name, first.clone());
                // JS: `let highlightType = valueOrValues[1]; if
                // (highlightType)` — index 1 reads undefined when
                // absent (falsy — NOT stored); a present TRUTHY type
                // stamps (string types ride VERBATIM — probe P16).
                if let Some(highlight_type) = items.get(1) {
                    if js_truthy(highlight_type) {
                        set_entry(&mut highlight_types, name, highlight_type.clone());
                    }
                }
            }
        } else if !matches!(
            value_or_values,
            PayloadValue::Null | PayloadValue::Undefined
        ) {
            // JS: `valueOrValues != undefined` — the LOOSE equality
            // skips null AND undefined; the falsy scalars (0 / "" /
            // false) are KEPT (probe P5).
            set_entry(&mut payload, name, value_or_values.clone());
        }
    }

    // --- 2. the title fallback (:97-108) ---
    // The && legs short-circuit IN ORDER: falsy title, falsy
    // fallbackTitle, truthy url, string url.
    if !js_truthy_opt(get_entry(&payload, "title"))
        && !js_truthy_opt(get_entry(&payload, "fallbackTitle"))
        && js_truthy_opt(get_entry(&payload, "url"))
    {
        // The typeof leg — the Str pattern IS the `typeof ==
        // "string"` check (probe P11/P20 the non-string url blocks).
        if let Some(PayloadValue::Str(url_str)) = get_entry(&payload, "url") {
            // QUIRK: the stamp runs BEFORE the seam — a parse
            // failure leaves highlightTypes.title recorded while
            // payload.title stays UNSET (probe P7).
            set_entry(
                &mut highlight_types,
                "title",
                PayloadValue::Num(HIGHLIGHT_TYPED as f64),
            );
            // JS: try/catch — the seam's None leg mirrors the catch
            // (title unset; the stamp above REMAINS).
            if let Some(title) = display_host_port(url_str) {
                // In-place replace when the key existed falsy
                // (probe P10/P22), append when absent (probe P6).
                set_entry(&mut payload, "title", PayloadValue::Str(Cow::Owned(title)));
            }
        }
    }

    // --- 3. the displayUrl leg (:110-113) ---
    // Truthiness ONLY (no typeof leg — the non-string url runs the
    // seam verbatim; probes P11/P20). The falsy url (0) skips the
    // whole leg (probe P21).
    if let Some(url_value) = get_entry(&payload, "url") {
        if js_truthy(url_value) {
            let prepared = prepare_url_for_display(url_value);
            set_entry(
                &mut payload,
                "displayUrl",
                PayloadValue::Str(Cow::Owned(prepared)),
            );
            // QUIRK: `highlightTypes.displayUrl =
            // highlightTypes.url` — the missing url type copies as
            // UNDEFINED (the key EXISTS; Object.entries yields it —
            // probes P6/P7).
            let url_type = get_entry(&highlight_types, "url").cloned();
            set_entry(
                &mut highlight_types,
                "displayUrl",
                url_type.unwrap_or(PayloadValue::Undefined),
            );
        }
    }

    // --- 4. the truncation leg (:115-124) ---
    // The fixed list order VERBATIM; string values cut at 255 (the
    // JS substring semantics — the chars() divergence recorded
    // above); absent / non-string keys skip (the typeof guard).
    for prop in ["displayUrl", "title", "suggestion"] {
        if let Some(slot) = payload.iter_mut().find(|(k, _)| *k == prop) {
            let truncated = match &slot.1 {
                PayloadValue::Str(current) => {
                    Some(current.chars().take(MAX_TEXT_LENGTH).collect::<String>())
                }
                _ => None,
            };
            if let Some(text) = truncated {
                slot.1 = PayloadValue::Str(Cow::Owned(text));
            }
        }
    }

    // --- 5. the token-matching leg (:126-134) ---
    let mut payload_highlights: Vec<(&'a str, HighlightLeg<H>)> = Vec::new();
    if let Some(tokens) = tokens {
        // JS: `Object.entries(highlightTypes)` MATERIALIZES a
        // snapshot — the clone mirrors it (the iteration order is
        // the stamp order: entries-leg stamps first, then the
        // fallback title, then the displayUrl copy — probe P6/P15).
        let type_entries: Vec<(&'a str, PayloadValue<'a>)> = highlight_types.clone();
        for (name, highlight_type) in type_entries {
            // JS: `let value = payload[name];` — the absent read
            // yields undefined (the `value || ""` leg below).
            let value = get_entry(&payload, name).cloned();
            let leg = match &value {
                // The ternary's array leg — MAP per subval.
                Some(PayloadValue::Arr(subvals)) => HighlightLeg::Mapped(
                    subvals
                        .iter()
                        .map(|subval| get_token_matches(tokens, subval, &highlight_type))
                        .collect(),
                ),
                // The ternary's else leg — `value || ""`: the falsy
                // values (absent/undefined/null/0/""/false/NaN)
                // arrive as the EMPTY STRING (probe P7).
                _ => {
                    let seam_value = match &value {
                        Some(v) if js_truthy(v) => v.clone(),
                        _ => PayloadValue::Str(Cow::Borrowed("")),
                    };
                    HighlightLeg::One(get_token_matches(tokens, &seam_value, &highlight_type))
                }
            };
            // JS: `if (highlights.length)` — the One length counts
            // the matches; the Mapped length counts the SUBVAL
            // SLOTS (QUIRK — probe P14b: all-empty inner arrays
            // still store the entry).
            let keep = match &leg {
                HighlightLeg::One(matches) => !matches.is_empty(),
                HighlightLeg::Mapped(slots) => !slots.is_empty(),
            };
            if keep {
                payload_highlights.push((name, leg));
            }
        }
    }

    PayloadAndSimpleHighlights {
        payload,
        payload_highlights,
    }
}
