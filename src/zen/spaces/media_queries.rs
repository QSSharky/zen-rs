// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Media-query family of `ZenGradientGenerator.mjs` (B089 cluster
//! Q2448, Q2449): the private `#mediaQuery(query)` cache wrapper (:1488)
//! and the `isMica` getter (:1497) composing it with the fixed query
//! `"(-moz-windows-mica)"`. SEAM DESIGN (QUESTIONS.md B089 entry):
//! `window.matchMedia` is a platform call — seam `match_media: &dyn
//! Fn(&str) -> MediaQueryList`; the class cache field `#mediaQueries =
//! new Map()` (:192) is a caller-owned `&mut HashMap<String,
//! MediaQueryList>` (HashMap: the JS Map preserves insertion order, but
//! every consumer only gets/sets — order is unobservable).
//! `MediaQueryList` is the MINIMAL seam struct `{ matches }` — every
//! consumer in the original reads only `.matches` (isMica :1498,
//! canBeTransparent :1501 — ported `can_be_transparent` takes the
//! resolved bools as seams, Q2450, isDarkMode :357 seam
//! `prefers_dark_matches`, Q2402). SEAM LIMIT (documented): the JS
//! cached list is LIVE (`.matches` tracks the platform), the port
//! SNAPSHOTS `matches` at cache-insertion and returns it by value
//! (`Copy`) — the JS object identity per query is NOT preserved
//! (probe: same query → SAME object; the port returns equal values);
//! the caller refreshes by dropping/replacing the cache. JS semantics
//! (Map get/set, call-count once per distinct query, the `!list` guard
//! tests the LIST not the query) pinned by local host-language probes
//! (Node v24, `/tmp/opencode/b089_probe.js`, NOT original-code runs).

use std::collections::HashMap;

/// The fixed media query of `isMica` (`ZenGradientGenerator.mjs:1498`) —
/// verbatim `"(-moz-windows-mica)"`.
pub const K_MICA_QUERY: &str = "(-moz-windows-mica)";

/// Minimal seam struct for the platform `MediaQueryList` (module doc):
/// consumers read only `matches`. `Copy` mirrors the value semantics of
/// the port (object identity is the documented seam limit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaQueryList {
    pub matches: bool,
}

/// `mediaQuery` (`ZenGradientGenerator.mjs:1488`, Q2448) — the private
/// `#mediaQuery(query)` cache wrapper: `let list = this.#mediaQueries.get
/// (query); if (!list) { list = window.matchMedia(query);
/// this.#mediaQueries.set(query, list); } return list;`. Probe pins: a
/// HIT fires NO new matchMedia call (call-count: once per distinct
/// query); the empty-string query creates a list too (the `!list` guard
/// tests the LIST, not the query); a re-hit after another query still
/// hits the cache. SEAMS: `cache` ← the `#mediaQueries` Map field (:192,
/// caller-owned); `match_media` ← `window.matchMedia`. Returns the list
/// BY VALUE (Copy — the identity limit above).
pub fn media_query(
    cache: &mut HashMap<String, MediaQueryList>,
    match_media: &dyn Fn(&str) -> MediaQueryList,
    query: &str,
) -> MediaQueryList {
    if let Some(list) = cache.get(query) {
        return *list;
    }
    let list = match_media(query);
    cache.insert(query.to_string(), list);
    list
}

/// `isMica` (`ZenGradientGenerator.mjs:1497`, Q2449) — the getter
/// `return this.#mediaQuery("(-moz-windows-mica)").matches;`. Probe
/// pins: the query is VERBATIM `K_MICA_QUERY`; `matches` extracted (the
/// true AND false variants); the cache HIT semantics are shared with
/// `media_query` (repeated isMica calls → match_media fires once). SEAM
/// LIMIT: a JS getter takes no arguments — the port takes the cache +
/// resolver (the class members are the caller's state).
pub fn is_mica(
    cache: &mut HashMap<String, MediaQueryList>,
    match_media: &dyn Fn(&str) -> MediaQueryList,
) -> bool {
    media_query(cache, match_media, K_MICA_QUERY).matches
}
