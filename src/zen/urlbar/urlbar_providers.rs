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
