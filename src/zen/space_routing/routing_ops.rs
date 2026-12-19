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

// --- B391 EXTENSION: the routeUri + isRouteMatching connected pair
// (Q2369 + Q2370 — the routeUri LOOP calls isRouteMatching at `:607`
// name-only; the deps normalize_url Q2371 + get_empty_route Q2373 +
// get_route Q2375 + get_default_external_route are the DONE ports of
// this module / lib.rs). Inserted BEFORE normalize_url — the original
// line order `:601` < `:629` < `:678` (the B389 section-order
// precedent).

/// Clean-room port: the route-matching predicate
/// (`isRouteMatching(uriString, route)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:629-670`,
/// Q2370 — size 42, SYNC, PUBLIC method — B360 plain-fn: the method
/// reads NO struct state; the lone dependency `#normalizeURL` is the
/// DONE port `normalize_url` above). DOMAIN (RECORDED — QUESTIONS
/// B391): (1) `uri_string: Option<&str>` — the caller `:301`
/// `this.routeUri(uri?.spec, ...)` undefined-leg REACHABLE (None ->
/// the gate-1 false); the non-string (number/bool) typeof leg is
/// UNREPRESENTABLE in the Rust domain (the callers pass string or
/// undefined only); (2) `route: Option<&RouteRecord>` — the
/// route-missing leg (`route?.reference` undefined -> gate-1 false)
/// rides None; the reference NON-STRING typeof leg is
/// UNREPRESENTABLE in the carrier (the `String` field —
/// host-conducted; the realistic domain: reference is ALWAYS a
/// string — the `getEmptyRoute` factory product `:713`). SEAM:
/// `log_error: impl Fn(String)` — the `console.error` catch leg of
/// the regex branch (the B352 tracker_ops `log_error` precedent):
/// the prefix + the reference ride VERBATIM in ONE String via
/// `format!`; the caught object `e` rides host-side; the seam is
/// `Fn` (NOT `FnOnce`) because `route_uri`'s LOOP calls this fn N
/// times (the E0382 1+N-calls lesson). QUIRKS (probe b391_probe.js
/// 20/20 — Node v24 host-language reimplementation): (1) the gate-1
/// falsy pair (None legs — probes P1/P20); (2) the empty-after-trim
/// reference gate (`reference.trim() == ""` loose — the TRIM QUIRK
/// U+FEFF/U+0085 divergence — the `normalize_url` house precedent;
/// probes P2/P3); (3) the contains leg lowercases BOTH sides
/// (`uri.includes(reference)` — probe P4); (4) the equal-to leg
/// normalizes BOTH sides through `normalize_url` (probe P6/P17 — the
/// protocol+www+trailing-slash strips); (5) the REGEX leg tests the
/// ORIGINAL `uriString` (NOT the lowercased `uri`) with the ORIGINAL
/// `route.reference` pattern + the `"i"` flag — case-neutralized
/// under `"i"`, so the original-vs-lowercased choice is
/// OBSERVATIONALLY EQUIVALENT (the Unicode edge RECORDED, not
/// pinned — probes P8/P10); (6) the INVALID-regex catch ->
/// `log_error` -> the fall-through false (probe P9); (7) the
/// unknown/missing matchType falls through the switch (probes
/// P11/P12); (8) the JS-RegExp-vs-regex-crate syntax divergence
/// (lookahead etc. — the parse error rides the catch leg; the
/// realistic domain: simple user patterns) + the UTF-16-vs-
/// codepoint edge (RECORDED). The `"i"` flag rides
/// `RegexBuilder::case_insensitive` (the WHOLE-pattern flag — the
/// inline `(?i)`-prefix alternative would mis-scope an alternation
/// pattern).
#[must_use]
pub fn is_route_matching(
    uri_string: Option<&str>,
    route: Option<&RouteRecord>,
    log_error: impl Fn(String),
) -> bool {
    // JS :630-632 — if (typeof uriString !== "string" || typeof
    //     route?.reference !== "string") { return false; } — the None
    //     legs (the non-string legs ride the RECORDED domain note).
    let (uri_string, route) = match (uri_string, route) {
        (Some(uri), Some(route)) => (uri, route),
        _ => return false,
    };
    // JS :634-637 — let reference = route.reference.toLowerCase();
    //     if (reference.trim() == "") { return false; } — the
    //     lowercased reference + the empty-after-trim gate (the TRIM
    //     QUIRK — the normalize_url house precedent).
    let reference = route.reference.to_lowercase();
    if reference.trim().is_empty() {
        return false;
    }
    // JS :639 — const uri = uriString.toLowerCase(); — the
    //     lowercased uri (the B389 toLowerCase-mirror precedent — the
    //     UTF-16-vs-chars length edge RECORDED).
    let uri = uri_string.to_lowercase();
    // JS :640-668 — switch (route.matchType) — the STRICT ===
    //     arms; the unknown/missing value falls through. The
    //     contains/equal-to arms ride MATCH GUARDS (the guard-fail
    //     falls to the default arm — the JS `break` semantics; the
    //     clippy collapsible_match house lesson).
    match route.match_type.as_str() {
        // JS :641-645 — case "contains": if (uri.includes(reference))
        //     { return true; } break; — the lowercased substring.
        "contains" if uri.contains(reference.as_str()) => return true,
        // JS :646-650 — case "equal-to": if
        //     (this.#normalizeURL(uri) == this.#normalizeURL(reference))
        //     { return true; } break; — the DONE normalize_url on
        //     BOTH sides (the Some("") falsy leg rides identically).
        "equal-to"
            if normalize_url(Some(uri.as_str())) == normalize_url(Some(reference.as_str())) =>
        {
            return true;
        }
        // JS :651-667 — case "regex": the ORIGINAL reference pattern
        //     + the ORIGINAL uriString subject + the "i" flag; the
        //     catch -> console.error -> break -> false.
        "regex" => {
            // JS :652 — let unmodifiedReference = route.reference;
            //     (the ORIGINAL case — NOT the lowercased mirror).
            let unmodified_reference = route.reference.as_str();
            // JS :655 — const regex = new RegExp(unmodifiedReference,
            //     "i"); — the "i" flag rides the WHOLE-pattern
            //     builder flag (the inline-prefix alternative would
            //     mis-scope an alternation).
            match regex::RegexBuilder::new(unmodified_reference)
                .case_insensitive(true)
                .build()
            {
                // JS :656-658 — if (regex.test(uriString)) { return
                //     true; } — the ORIGINAL uri_string subject.
                Ok(re) => {
                    if re.is_match(uri_string) {
                        return true;
                    }
                }
                // JS :659-665 — catch (e) { console.error("[ZenSpace
                //     Routing] Failed to resolve regular expression:",
                //     unmodifiedReference, e); } — the B352 precedent:
                //     the message rides VERBATIM (prefix + reference);
                //     the caught object `e` rides host-side.
                Err(_) => {
                    log_error(format!(
                        "[ZenSpaceRouting] Failed to resolve regular expression: {unmodified_reference}"
                    ));
                }
            }
        }
        // JS :668 — the default: no case matches -> the fall-through.
        _ => {}
    }
    // JS :669 — return false;
    false
}

/// Clean-room port: the routing resolver (`routeUri(uriString,
/// options)` — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs
/// :601-620`, Q2369 — size 20, SYNC, PUBLIC method — B360 plain-fn:
/// the two state reads `this.getAllRoutes()` /
/// `this.getDefaultExternalRoute()` ride as HOST-EXTRACTED params
/// (the DONE-sibling convention — the `get_route` house note: the
/// real ports model only the data THIS function reads; the `lib.rs`
/// manager methods are the outdated scaffolding — LEFT UNTOUCHED,
/// P4). DOMAIN (RECORDED — QUESTIONS B391): `from_external: bool`
/// rides `options.fromExternal` (the callers `:189`/`:301` pass
/// `true`, `:276` passes `false`); `default_external_route: &str`
/// rides the DONE `get_default_external_route` value; `uri_string:
/// Option<&str>` rides the `:301` `uri?.spec` undefined-leg (the
/// same RECORDED domain as the predicate). The seam `log_error: impl
/// Fn(String)` threads through the loop into `is_route_matching` (the
/// `&log_error` re-borrow — the `Fn` NOT `FnOnce` shape; the E0382
/// 1+N-calls lesson; probe P19 — the loop logs AND continues).
/// QUIRKS (probe b391_probe.js 20/20): (1) the FIRST-match-wins loop
/// (the routes order — probe P13/P16); (2) the external default leg
/// (probe P14); (3) the VERBATIM `"most-recent-space"` fallback
/// (the B315 function-local-const style — probe P15); (4) the uri
/// None leg rides the predicate gate-1 -> the default branch (probe
/// P20).
#[must_use]
pub fn route_uri(
    uri_string: Option<&str>,
    routes: &[RouteRecord],
    from_external: bool,
    default_external_route: &str,
    log_error: impl Fn(String),
) -> String {
    // JS :602 — const isExternal = options.fromExternal; — the
    //     host-extracted options member.
    let is_external = from_external;
    // JS :605-610 — const allRoutes = this.getAllRoutes(); for (const
    //     route of allRoutes) { if (this.isRouteMatching(uriString,
    //     route)) { return route.openIn; } } — the FIRST-match-wins
    //     loop (the seam re-borrow per iteration).
    for route in routes {
        if is_route_matching(uri_string, Some(route), &log_error) {
            return route.open_in.clone();
        }
    }
    // JS :614-616 — if (isExternal) { return
    //     this.getDefaultExternalRoute(); } — the host-extracted
    //     default value.
    if is_external {
        return default_external_route.to_string();
    }
    // JS :619 — return "most-recent-space"; — the VERBATIM module
    //     constant (:16 — the B315 function-local style, the
    //     get_empty_route sibling).
    const MOST_RECENT_SPACE_ROUTE: &str = "most-recent-space";
    MOST_RECENT_SPACE_ROUTE.to_string()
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
