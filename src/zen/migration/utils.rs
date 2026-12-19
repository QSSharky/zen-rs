// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenMigrationUtils pure helpers (batch
//! B395): `normalizeUrl` (queue Q1959,
//! `src/zen/migration/ZenMigrationUtils.sys.mjs:89`, size 14) — the
//! migration URL normalizer, the ROOT of the ZenMigrationUtils
//! cluster (the family siblings `convert` Q1972 and
//! `bookmarkChildrenToItems` Q1979 CONSUME it — both DEFERRED by
//! body triage: >=2 open questions each — the childrenOf-closure /
//! PlacesUtils-constant domains; QUESTIONS B395 record). NON-FLAT
//! export: the canonical name `normalize_url` COLLIDES at the
//! zen:: glob level with the DONE `space_routing` `normalize_url`
//! (Q2369 — NAME-ONLY collision — the queue audit body-sim 0.25 <
//! 0.60 attributes it elsewhere); the B355 non-flat precedent
//! (rss_provider `options`): access via
//! `zen::migration::utils::normalize_url`.

/// The VERBATIM importable-scheme data (JS :37 —
/// `const kImportableSchemes = new Set(["http:", "https:", "file:",
/// "ftp:"])` — the B315 house style: data verbatim; the Set
/// membership becomes the array contains-check — the order is
/// irrelevant for membership).
const IMPORTABLE_SCHEMES: [&str; 4] = ["http:", "https:", "file:", "ftp:"];

/// Clean-room port: the migration URL normalizer (`normalizeUrl(url)`
/// — `src/zen/migration/ZenMigrationUtils.sys.mjs:89`, Q1959 — size
/// 14, SYNC, MODULE-LEVEL function — the leading-`#` marker is
/// ABSENT; PURE logic modulo the parse FFI — the dom/ffi=no queue
/// flags HOLD for the logic, the FFI legs ride host-extract + the
/// parse seam). Callers (name-only citation — B348): `convert`
/// (Q1972 — `normalizeUrl(data.tab.savedURL)` at :338) and
/// `bookmarkChildrenToItems` (Q1979 — `normalizeUrl(child.url)` at
/// :561). DOMAIN (RECORDED — QUESTIONS B395): (1) the JS input is
/// URL-instance | string | anything-else — the port rides
/// `Option<&str>`: the `URL.isInstance(url)` leg (:90-92) is
/// HOST-side (the host extracts `.href` — ALWAYS a string — the
/// post-conversion code path is IDENTICAL, no observable
/// divergence); the `typeof url !== "string"` leg (:93-95) = the
/// `None` input; (2) the WHATWG parse `new URL(url.trim())`
/// (:96-98) is FFI — the port rides the parse SEAM
/// (`impl FnOnce(&str) -> Option<(protocol, href)>` — the 0-or-1
/// call = FnOnce house rule; the seam `None` = the throw leg — the
/// JS `catch` (:99-101) folds to `null`); (3) the TRIM leg (:97 —
/// `url.trim()` — the JS String trim vs the Rust `str::trim`: both
/// Unicode-whitespace domains, near-identical — minor observation
/// recorded); (4) the RETURN rides the PARSED href (`parsed.href` —
/// the PARSER output, NOT the input — the parsers normalize:
/// percent-encoding, default ports...). QUIRKS (probe b395_probe.js
/// 14/14 — Node host-language reimplementation): (1) the None
/// input NEVER reaches the seam (probe P7b — the count witness);
/// (2) the seam receives the TRIMMED string (probe P8); (3) the
/// empty + whitespace-only inputs trim to "" -> the seam null ->
/// None (probes P9/P10); (4) the scheme leg: a non-importable
/// protocol -> None (probe P5); (5) the href PASSTHROUGH: the
/// parsed href rides, not the input (probe P11); (6) the seam is
/// called EXACTLY ONCE (probe P12).
#[must_use]
pub fn normalize_url(
    url: Option<&str>,
    parse_url: impl FnOnce(&str) -> Option<(String, String)>,
) -> Option<String> {
    // JS :93-95 — if (typeof url !== "string") { return null; } —
    //     the None input leg (the URL.isInstance leg :90-92 is
    //     host-side — RECORD).
    let url = url?;
    // JS :96-98 — try { const parsed = new URL(url.trim()); ...
    //     } catch { return null; } — the TRIM + the parse SEAM
    //     (the seam None = the throw leg folded).
    let (protocol, href) = parse_url(url.trim())?;
    // JS :98 — return kImportableSchemes.has(parsed.protocol) ?
    //     parsed.href : null; — the scheme check + the PARSED href
    //     return (NOT the input).
    if IMPORTABLE_SCHEMES.contains(&protocol.as_str()) {
        Some(href)
    } else {
        None
    }
}
