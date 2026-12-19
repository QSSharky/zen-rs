// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenSpaceRoutingManager NOT-STARTED
//! read/normalize family (batch B342): `#normalizeURL` (queue Q2371,
//! original `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:678-694`,
//! size 17), `openSpaceRoutingSettings` (Q2372, `:701-705`, size 5),
//! `getEmptyRoute` (Q2373, `:710-717`, size 8) and `getRoute` (Q2375,
//! `:735-741`, size 7) — the URL normalizer, the library-toggle
//! opener, the empty-route factory and the route lookup of the
//! routing manager (the family triad: routing_callbacks.rs B232 +
//! routing_predicates.rs B315 + this module).
//!
//! Original observations: the DONE siblings of the routes family
//! (`getAllRoutes` Q2374 / `updateRoute` Q2376 / `createNewRoute`
//! Q2377 — attributed to the `lib.rs` scaffolding MOCK methods,
//! LEFT UNTOUCHED — the P4 space-routing decision 2026-12-16) carry
//! the OUTDATED 3-field `Route` struct (no `openIn`); the REAL
//! manager route shape (the `getEmptyRoute` literal `:711-716`) has
//! FOUR fields — this module carries the port-side data contract
//! `RouteRecord` (the B233/B237 data-contract precedent; the
//! sections-module `Draft` is the sibling shape — same literals,
//! `id: null` instead of the uuid). DEFERRED from this family:
//! `removeRoute` (Q2378 — the canonical `remove_route` is OCCUPIED
//! twice: the real sections port `space_routing.rs:264` + the
//! `lib.rs` mock method `:48` — the B197 early-port-coverage
//! territory). Probe b342_probe.js NU1-NU12, OS1-OS4, ER1-ER5,
//! GR1-GR7 (Node host-language reimplementation; NOT original-code
//! runs).

/// Clean-room data contract: ONE manager route record — the shape of
/// the `getEmptyRoute` literal (`ZenSpaceRoutingManager.sys.mjs
/// :711-716`: `id` / `reference` / `openIn` / `matchType` — the
/// field order mirrors the literal; the `lib.rs` 3-field `Route`
/// struct is the outdated scaffolding mock — LEFT UNTOUCHED, P4).
/// The sections-module `Draft` (B237 — `space_routing.rs:110`) is
/// the sibling shape (the same literals, `id: null` instead of the
/// uuid). Rides through the read ports as the host-extracted
/// carrier (the `getRoute` lookup) and the factory product
/// (`getEmptyRoute`).
#[derive(Clone, Debug, PartialEq)]
pub struct RouteRecord {
    /// `id` — the record id (`:712`: `crypto.randomUUID()` for the
    /// factory product; the host conducts the generation).
    pub id: String,
    /// `reference` (`:713` — the VERBATIM empty string for the
    /// factory product).
    pub reference: String,
    /// `openIn` (`:714` — the VERBATIM `"most-recent-space"` for
    /// the factory product; the `MOST_RECENT_SPACE_ROUTE` constant
    /// `:16` — the B315 function-local-const style).
    pub open_in: String,
    /// `matchType` (`:715` — the VERBATIM `"contains"` for the
    /// factory product).
    pub match_type: String,
}

/// Clean-room port: the URL normalizer (`#normalizeURL(uriString)`
/// — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:678-694`,
/// Q2371 — size 17, SYNC, PRIVATE): the falsy guard `!uriString`
/// answers the VERBATIM empty string (None AND `Some("")` — the JS
/// falsy pair); then `trim`; then the TWO anchored case-insensitive
/// replaces (`/^https?:\/\//i` then `/^www\./i`); then the
/// trailing-slash strip (`endsWith("/")` -> `slice(0, -1)` —
/// EXACTLY ONE slash). Call site: `:647` (the normalized uri-vs-
/// reference equality). The REPLACE mirror: the B233 `is_shareable_url`
/// precedent is the TEST form (to_ascii_lowercase + starts_with) —
/// here the REPLACEMENT must keep the REMAINDER'S case, so the port
/// checks the prefix with `get(..n)` + `eq_ignore_ascii_case` on the
/// ORIGINAL slice (the https-first order mirrors the greedy `s?`).
/// TRIM QUIRK (the language divergence — the port mirrors the JS
/// via the Rust `.trim()`, the kbs/shortcuts.rs + sections/
/// space_routing.rs precedent): the JS trim set trims ZWNBSP
/// (U+FEFF) but NOT NEL (U+0085); the Rust set diverges at exactly
/// these two characters (probe NU7c/NU7d pin the reference sides).
/// Leading-`#` dropped (B171). Probe b342_probe.js NU1-NU12.
#[must_use]
pub fn normalize_url(uri_string: Option<&str>) -> String {
    // JS: if (!uriString) { return ""; } — the falsy pair: null/
    // undefined (None) AND the empty string (Some("")).
    let uri = match uri_string {
        Some(uri) if !uri.is_empty() => uri,
        _ => return String::new(),
    };
    // JS: let clean = uriString.trim(); — the TRIM QUIRK (the JS/Rust
    // trim sets diverge at U+FEFF/U+0085 — the QUIRK note above).
    let mut clean = uri.trim();
    // JS: clean = clean.replace(/^https?:\/\//i, ""); — the anchored
    // replace strips ONLY the matched prefix (the remainder keeps its
    // case — probe NU3); the greedy `s?` order = https-first; the
    // `get(..n)` guard keeps the slice on char boundaries (a
    // non-boundary prefix can NEVER match the ASCII pattern anyway).
    if clean
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
    {
        clean = &clean[8..];
    } else if clean
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
    {
        clean = &clean[7..];
    }
    // JS: clean = clean.replace(/^www\./i, ""); — the same anchored
    // replace, case-insensitive (probe NU4 — the remainder keeps its case).
    if clean
        .get(..4)
        .is_some_and(|p| p.eq_ignore_ascii_case("www."))
    {
        clean = &clean[4..];
    }
    // JS: if (clean.endsWith("/")) { clean = clean.slice(0, -1); } —
    // EXACTLY ONE trailing slash (probe NU6b — "x//" -> "x/").
    if clean.ends_with('/') {
        clean = &clean[..clean.len() - 1];
    }
    clean.to_string()
}

/// Clean-room port: the library-toggle opener
/// (`openSpaceRoutingSettings(parentWindow)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:701-705`,
/// Q2372 — size 5, SYNC): `parentWindow.customElements.get
/// ("zen-library")?.toggle("space-routing")` — the HOST conducts the
/// `customElements.get` FFI (the window + registry are host-side;
/// the queue dom=no flag MISSES this — the body touches the
/// custom-elements registry: the B340 lesson — the flags do not
/// reflect the reality): the seam carries the found element
/// as `Some` (the closure captures it) / `undefined` as `None` (the
/// `?.` chain skips — the B232 beforeResult?.targetRoute Option-seam
/// precedent). The port owns the VERBATIM `"space-routing"` literal
/// (the B227/B308 constants-verbatim precedent; the element name
/// `"zen-library"` rides host-side inside the conducted get). Probe
/// b342_probe.js OS1-OS4.
pub fn open_space_routing_settings(toggle: Option<impl FnOnce(&str)>) {
    // JS: parentWindow.customElements.get("zen-library")?.toggle("space-routing");
    // — the ?. branch: the toggle fires ONLY when the element was found.
    if let Some(toggle) = toggle {
        // JS: .toggle("space-routing") — the VERBATIM literal argument.
        toggle("space-routing");
    }
}

/// Clean-room port: the empty-route factory (`getEmptyRoute()` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:710-717`,
/// Q2373 — size 8, SYNC): the factory product — the `id` rides from
/// the `crypto.randomUUID()` host seam VERBATIM (the port performs
/// NO transform — the generation is host-conducted); the THREE
/// VERBATIM literals (`reference: ""`, `openIn: "most-recent-space"`
/// — the `MOST_RECENT_SPACE_ROUTE` constant `:16`, `matchType:
/// "contains"` — the B237 Draft precedent carries the SAME
/// literals; the constant style follows B315 routing_predicates —
/// the function-local const). Probe b342_probe.js ER1-ER5.
#[must_use]
pub fn get_empty_route(random_uuid: impl FnOnce() -> String) -> RouteRecord {
    // JS: const MOST_RECENT_SPACE_ROUTE = "most-recent-space"; — the
    // module constant (:16) VERBATIM (the B315 function-local style).
    const MOST_RECENT_SPACE_ROUTE: &str = "most-recent-space";
    // JS: return { id: crypto.randomUUID(), reference: "",
    //     openIn: "most-recent-space", matchType: "contains" };
    RouteRecord {
        // JS: id: crypto.randomUUID() — the host-conducted generation.
        id: random_uuid(),
        // JS: reference: "" — the VERBATIM empty string.
        reference: String::new(),
        // JS: openIn: "most-recent-space" — the VERBATIM constant.
        open_in: MOST_RECENT_SPACE_ROUTE.to_string(),
        // JS: matchType: "contains" — the VERBATIM literal.
        match_type: "contains".to_string(),
    }
}

/// Clean-room port: the route lookup (`getRoute(id)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:735-741`,
/// Q2375 — size 7, SYNC): the `findIndex` over the routes list
/// (the FIRST match wins — duplicate ids, probe GR6) + the
/// `structuredClone` of the found element. The mirror: the port
/// BORROWS the routes slice (the JS `#file.data.routes` original
/// stays INTACT — the `structuredClone` semantics EXACTLY, probe
/// GR4) and CLONES the found element out (`.cloned()` — the
/// `RouteRecord` derive). The absent id answers `None` (the JS
/// `null` — the `idx === -1` guard, probe GR2/GR3). The id
/// comparison is the STRICT `===` — the case-sensitive String
/// equality (probe GR5 — "R1" never matches "r1"). The routes ride
/// as the host-extracted carrier (the `#file` store is host-side —
/// the DONE-sibling convention: the real ports model only the data
/// THIS function reads). Probe b342_probe.js GR1-GR7.
#[must_use]
pub fn get_route(id: &str, routes: &[RouteRecord]) -> Option<RouteRecord> {
    // JS: const idx = this.#file.data.routes.findIndex(r => r.id === id);
    //     if (idx === -1) { return null; } — find = the FIRST match;
    //     None = the -1 guard (the absent id).
    // JS: return structuredClone(this.#file.data.routes[idx]); — the
    //     borrow + clone keeps the original list intact.
    routes.iter().find(|r| r.id == id).cloned()
}
