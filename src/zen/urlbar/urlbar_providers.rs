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
