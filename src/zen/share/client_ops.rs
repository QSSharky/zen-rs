// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B359: the share-family PAIR (Q2290+Q2299 —
//     ZenShareClient.sys.mjs; the client-operations file joins
//     the established share module — the B178 precedent: the
//     lib.rs ZenShareManager scaffolding (mocked methods) stays
//     UNTOUCHED; the serialize_ops/style_ops domains stay
//     UNTOUCHED).

/// Carrier for one auth-header record: the header name (the
/// VERBATIM lowercase id) + the value. The JS shape is a
/// one-key record — the struct carries EXACTLY one pair (a
/// secret key authorizes alone; both keys are never sent — the
/// original :72-73 prose, paraphrased; QUESTIONS.md record).
#[derive(Clone, Debug, PartialEq)]
pub struct AuthHeaders {
    pub header: &'static str,
    pub value: String,
}

/// Clean-room port: the auth-header branch (`#authHeaders`,
/// `src/zen/share/ZenShareClient.sys.mjs:71-78`, Q2290 — size 8):
/// a TRUTHY secret key (:74-75) answers the "x-secret-key"
/// header ALONE; everything else (:77) answers the "x-api-key"
/// header with the host-injected constant. The secret rides the
/// HOST seam (`lazy.gSecretKey` — host-extracted `Option<String>`);
/// QUIRK (pinned by probe b359_probe.js A2/A8, not fixed): the JS
/// truthiness treats the EMPTY string as falsy — the port mirrors
/// it with the `is_empty` guard leg (`Some("")` takes the api
/// leg; the string "0" is TRUTHY — the secret leg). The api key
/// rides the second HOST seam (`AppConstants.MOZ_MOZILLA_API_KEY`
/// — host-extracted `String`). The `#`-private convention is
/// DROPPED (B171). Probe b359_probe.js 22/22 (pins A1-A8).
#[must_use]
pub fn auth_headers(secret_key: Option<String>, api_key: String) -> AuthHeaders {
    match secret_key {
        // JS :74-76 — if (lazy.gSecretKey) { return the secret
        // record; } — the JS-truthiness mirror: Some("") is
        // falsy (probe A2/A8).
        Some(key) if !key.is_empty() => AuthHeaders {
            header: "x-secret-key",
            value: key,
        },
        // JS :77 — return the api-key record (the host constant
        // rides the seam VERBATIM — probe A4).
        _ => AuthHeaders {
            header: "x-api-key",
            value: api_key,
        },
    }
}

/// Carrier for one share-cache entry PROJECTION: the two fields
/// the prune logic reads. The port reads NO other members of the
/// entries — the host joins the full records back by key (the
/// DownloadStringArgs precedent — QUESTIONS.md record).
#[derive(Clone, Debug, PartialEq)]
pub struct ShareEntry {
    pub created_at: Option<f64>,
    pub expires_at: Option<String>,
}

/// The port-owned cap (original `src/zen/share/
/// ZenShareClient.sys.mjs:36` — a LOCAL module constant, not a
/// Gecko constant: the B178 host-injection precedent covers
/// Gecko values only; the port owns this one — recorded).
const MAX_CACHE_ENTRIES: usize = 200;

/// Clean-room port: the in-place cache prune (`#pruneCache`,
/// `src/zen/share/ZenShareClient.sys.mjs:262-275`, Q2299 — size
/// 14): (1) the filter (:264-267) — a MISSING or FALSY
/// `expiresAt` is KEPT with the parse seam NEVER running (the JS
/// `!entry.expiresAt` leg — the port mirrors the truthiness:
/// `None` and `Some("")` keep, probe P4); with a string the seam
/// (`Date.parse` — the HOST closure `parse_expires`) runs and the
/// STRICT `> now` decides (:266 — equal DROPS, probe P3; the
/// seam's `None` = NaN/invalid is filtered because `NaN > now`
/// is false, probe P5); (2) the sort (:268) — `createdAt`
/// DESC with the missing value as 0 (the `?? 0` leg — probe P6);
/// the JS sort is STABLE (equal keys keep insertion order — the
/// Rust `sort_by` is stable, probe P9); (3) the delete-all +
/// re-insert (:269-274) — the final record order is the SORTED
/// survivors capped at `MAX_CACHE_ENTRIES` (200 — probe P7/P8).
/// The shares record rides as the caller-owned projection vector
/// (the caller-owned-cache convention — the host joins the full
/// records back by key); the time legs ride the HOST seams
/// (`Date.now()` — host-extracted `now_ms: f64`). QUIRK (recorded,
/// not fixed): the integer-like-keys edge (JS objects order them
/// first) — share ids are non-integer strings, an unrealistic
/// domain; the `createdAt` NaN comparator edge — unrealistic
/// domain (the value is a number). The `#`-private convention is
/// DROPPED (B171). Probe b359_probe.js 22/22 (pins P1-P11).
pub fn prune_cache(
    shares: &mut Vec<(String, ShareEntry)>,
    now_ms: f64,
    parse_expires: impl Fn(&str) -> Option<f64>,
) {
    // JS :264-267 — the filter leg: falsy expiresAt keeps
    // seam-free; a string runs the seam with the STRICT >
    // (None/NaN drops — probe P3/P4/P5).
    let mut survivors: Vec<(String, ShareEntry)> = shares
        .iter()
        .filter(|(_, entry)| match &entry.expires_at {
            None => true,
            Some(s) if s.is_empty() => true,
            Some(s) => parse_expires(s).is_some_and(|ms| ms > now_ms),
        })
        .cloned()
        .collect();

    // JS :268 — the sort leg: createdAt DESC (the missing value
    // as 0 — the ?? 0 leg); the stable comparator (probe P6/P9).
    survivors.sort_by(|a, b| {
        b.1.created_at
            .unwrap_or(0.0)
            .partial_cmp(&a.1.created_at.unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // JS :269-274 — the delete-all + re-insert leg: the final
    // order is the sorted survivors capped at the port-owned
    // MAX_CACHE_ENTRIES (probe P7/P8/P10); the caller-owned
    // record takes the written state.
    survivors.truncate(MAX_CACHE_ENTRIES);
    *shares = survivors;
}
