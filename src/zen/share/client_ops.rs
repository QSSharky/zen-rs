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

use sha2::{Digest as _, Sha256};

/// Port-owned LOCAL module constants (the B359 `MAX_CACHE_ENTRIES`
/// precedent — a LOCAL constant is NOT a Gecko value, so the B178
/// host-injection rule does not cover it; the port owns them).
///
/// `SCHEMA_URL` — original :33 (the fetch target of `#getValidator`).
/// `CACHE_FILE` — original :35 (the JSONFile cache name).
const SCHEMA_URL: &str = "resource:///modules/zen/share/share.schema.json";
const CACHE_FILE: &str = "zen-share-cache.json";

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

/// Clean-room port: the memoized validator build (`#getValidator`,
/// `src/zen/share/ZenShareClient.sys.mjs:80-87`, Q2291 — size 8):
/// a CACHED validator (:81 — the `if (!this.#validatorPromise)`
/// leg) short-circuits with the seams NEVER running; a miss runs
/// the then-chain IN ORDER (:82-84) — the schema fetch (the seam
/// carries the VERBATIM `SCHEMA_URL` + the VERBATIM credentials
/// "omit" from the options leg) then the validator build over the
/// fetched schema. The `#validatorPromise` FIELD is HOST state
/// (the B133 memoization convention — the host stores the returned
/// handle back into the field; the port mirrors the branch only).
/// The handle types V/S are OPAQUE (the port never inspects them —
/// the little_window `base_window<W, B>` generic-seam precedent).
/// The `#`-private convention is DROPPED (B171). Probe b260_probe.js
/// 27/27 (pins M1-M5).
#[must_use]
pub fn get_validator<V, S>(
    cached: Option<V>,
    fetch_schema: impl FnOnce(&'static str, &'static str) -> S,
    build_validator: impl FnOnce(S) -> V,
) -> V {
    // JS :81 — the memo-hit leg: the cached handle returns as-is.
    if let Some(validator) = cached {
        return validator;
    }
    // JS :82-84 — the miss leg: fetch(SCHEMA_URL, {credentials:
    // "omit"}) then new Validator(schema) — IN THAT ORDER.
    let schema = fetch_schema(SCHEMA_URL, "omit");
    build_validator(schema)
}

/// Clean-room port: the schema validation delegation
/// (`validateDocument`, `src/zen/share/ZenShareClient.sys.mjs:95-98`,
/// Q2292 — size 4): the validator is ACQUIRED first (:96 —
/// `await this.#getValidator()`), then the document is validated
/// with it (:97 — `validator.validate(doc)`), and the result is
/// returned AS-IS. The `await` linearization is HOST-side (B133 —
/// the acquisition seam runs to completion before the validate
/// seam). No guard on the document (an empty doc still delegates —
/// probe P6). The `#`-private convention is DROPPED (B171). Probe
/// b260_probe.js 27/27 (pins V1-V2).
#[must_use]
pub fn validate_document<V, D, R>(
    doc: &D,
    get_validator: impl FnOnce() -> V,
    validate: impl FnOnce(&V, &D) -> R,
) -> R {
    // JS :96 — the acquisition leg runs first.
    let validator = get_validator();
    // JS :97 — the validation leg with the acquired validator.
    validate(&validator, doc)
}

/// Clean-room port: the share-document identity hash
/// (`hashDocument`, `src/zen/share/ZenShareClient.sys.mjs:231-248`,
/// Q2297 — size 18): the SHA-256 hex digest of the CANONICAL
/// document JSON. Legs: (1) the merge (:233 — `{ ...doc, name:
/// name || "" }`) — a FALSY name (None or the empty string) merges
/// as "" while "0" is TRUTHY (the B359 A8 truthiness precedent);
/// an existing `doc.name` is OVERWRITTEN (the later key wins);
/// (2) the canonicalization (:232-240 — `JSON.stringify` with the
/// sorted-key replacer) — the CROSSED_DOMAIN DONE port
/// `canonical_json` (zen::sync::model — the B258 cross-domain
/// precedent) mirrors the replacer: truthy non-array objects deep
/// key-sort, arrays and scalars pass through; (3) the digest
/// (:241-244 — `crypto.subtle.digest("SHA-256", TextEncoder...)`)
/// — SHA-256 over the UTF-8 bytes (the in-repo sha2 precedent,
/// sync/model.rs `record_digest`; the algorithm rides the sha2
/// type — "SHA-256" VERBATIM anchor in this comment); (4) the hex
/// (:245-247 — `byte.toString(16).padStart(2, "0")` + join) —
/// `format!("{:02x}")` per byte. QUIRK (recorded, NOT fixed):
/// W1 — the JS replacer sorts keys by UTF-16 code units while the
/// Rust `canonical_json` sorts BYTE-wise over UTF-8 — for keys
/// above the BMP the orders DIVERGE (probe W1 pins the Rust side;
/// unrealistic domain: share-doc keys are ASCII ids); W2 — control
/// chars: JSON.stringify and serde_json AGREE on the lowercase
/// \u00xx form (probe W2 — the JS golden matches); the non-object
/// doc spread (:233) is exotic — the schema requires an object
/// (scalar/null mirror a name-only object; arrays diverge —
/// unrealistic domain). The `#`-private convention is DROPPED
/// (B171). Probe b260_probe.js 27/27 (pins G1-G5, S1-S5, W1-W2).
#[must_use]
pub fn hash_document(doc: &serde_json::Value, name: Option<String>) -> String {
    // JS :233 — the falsy-name merge: `name || ""` — None and
    // "" answer ""; any non-empty string (including "0") is
    // truthy and merges as itself (probe G3/G4).
    let name_value = match &name {
        Some(value) if !value.is_empty() => value.clone(),
        _ => String::new(),
    };
    // JS :233 — `{ ...doc, name }`: the merged object; the name
    // key OVERWRITES any existing one (the later key wins). A
    // non-object doc is the exotic spread edge (QUIRK above) —
    // the port mirrors the scalar/null case as a name-only
    // object.
    let merged = match doc {
        serde_json::Value::Object(map) => {
            let mut merged = map.clone();
            merged.insert("name".to_string(), serde_json::Value::String(name_value));
            serde_json::Value::Object(merged)
        }
        _ => {
            let mut merged = serde_json::Map::new();
            merged.insert("name".to_string(), serde_json::Value::String(name_value));
            serde_json::Value::Object(merged)
        }
    };
    // JS :232-240 — the canonical JSON: the sorted-key replacer
    // deep-sorts objects; arrays/scalars pass through. The
    // cross-domain DONE port owns the serialization (QUIRK W1/W2
    // recorded against it).
    let canonical = crate::zen::sync::model::canonical_json(&merged);
    // JS :241-244 — SHA-256 over the UTF-8 bytes of the
    // canonical string (the TextEncoder mirror is `as_bytes`;
    // the "SHA-256" algorithm rides the sha2 type).
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let digest = hasher.finalize();
    // JS :245-247 — the hex join: each byte as 2 lowercase hex
    // digits (`padStart(2, "0")` — `{:02x}`), concatenated.
    digest.iter().map(|byte| format!("{:02x}", byte)).collect()
}

/// Clean-room port: the memoized cache open (`#cache`,
/// `src/zen/share/ZenShareClient.sys.mjs:250-259`, Q2298 — size
/// 10): a CACHED JSONFile handle (:251 — the
/// `if (!this.#cacheFile)` leg) short-circuits with the seams
/// NEVER running; a miss joins the profile dir with the VERBATIM
/// `CACHE_FILE` (:253 — the `PathUtils.join(PathUtils.profileDir,
/// CACHE_FILE)` leg — the ambient profile dir rides the
/// host-extracted `profile_dir` param, the K8 pattern) and opens
/// the cache at the joined path (:252 — the `new JSONFile({path})`
/// leg). The construct + `await load()` + `data.shares ??= {}`
/// legs ride the HOST seam in that order (the B133 ambient
/// JSONFile-machinery linearization — the handle type H is OPAQUE,
/// the port never inspects it). The `#`-private convention is
/// DROPPED (B171). Probe b260_probe.js 27/27 (pins C1-C5).
#[must_use]
pub fn cache<H>(
    cached: Option<H>,
    profile_dir: &str,
    join_path: impl FnOnce(&str, &'static str) -> String,
    open_cache: impl FnOnce(String) -> H,
) -> H {
    // JS :251 — the memo-hit leg: the cached handle returns
    // as-is.
    if let Some(cache_file) = cached {
        return cache_file;
    }
    // JS :252-255 — the miss leg: join the dir with the VERBATIM
    // cache filename, then open at the joined path (the
    // construct/load/shares legs — host-side inside the seam).
    let path = join_path(profile_dir, CACHE_FILE);
    open_cache(path)
}
