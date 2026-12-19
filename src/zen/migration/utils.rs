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

// --- B397: the ZenMigrationUtils tree converters (decision B6,
// --- утренний разбор 2026-12-20): convert (Q1972) +
// --- bookmarkChildrenToItems (Q1979) — the TWO normalize_url
// --- CONSUMERS (the B395 doc name-only citation :34-37
// --- anticipated exactly this pair).

/// The VERBATIM tree-depth cap — `const kMaxTreeDepth = 32;`
/// (`ZenMigrationUtils.sys.mjs:41`); the arc_readers module
/// carries its own private copy of the same JS constant
/// (`visit_arc_tree` — the lib.rs `ARC_DEFAULT_PROFILE` precedent:
/// per-module self-contained copies — the dup gate checks function
/// bodies, not constants).
const MAX_TREE_DEPTH: usize = 32;

/// The member-selection surface at the convert position: the
/// members the `convert` body READS from each childrenOf item —
/// `item.id` (the recursion argument — :351/:360), `item.title`
/// (the tab/folder title legs + the renamed guard — :343/:345/
/// :355), `item.data ?? {}` with its THREE truthiness legs
/// (`data.tab` :337, `data.list` :350, `data.splitView` :359) +
/// the `data.tab` sub-members (`savedURL` -> the normalizeUrl
/// argument :338; `savedTitle` -> the renamed comparison :345 +
/// the title fallback :343). The other members of the item object
/// are not carried here (the B035 `DownloadOpenState` precedent).
/// HOST-EXTRACT domain (RECORDED): `title` is String (falsy -> "";
/// a truthy NON-string title diverges); `data_tab_saved_url` /
/// `data_tab_saved_title` are Option<String> (a non-string member
/// -> None — the normalizeUrl typeof leg + the renamed-comparison
/// domain).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConvertItem {
    /// The `item.id` member (the recursion argument).
    pub id: String,
    /// The `item.title` member (falsy -> "").
    pub title: String,
    /// The `data.tab` truthiness (the host-extracted flag).
    pub data_tab: bool,
    /// The `data.tab.savedURL` member (None = non-string).
    pub data_tab_saved_url: Option<String>,
    /// The `data.tab.savedTitle` member (None = undefined/
    /// non-string).
    pub data_tab_saved_title: Option<String>,
    /// The `data.list` truthiness.
    pub data_list: bool,
    /// The `data.splitView` truthiness.
    pub data_split_view: bool,
}

/// The convert result-entry carrier — the TWO pushed shapes (the
/// JS object literals :340-344 and :353-357): the TAB entry
/// (`{ type: "tab", url, title }` + the CONDITIONAL `renamed` key
/// — appended :346 ONLY when the renamed guard holds, NEVER false
/// — the bool false = the key ABSENT) and the FOLDER entry
/// (`{ type: "folder", title, items }` — pushed ONLY when the
/// recursion is non-empty — :352). The JS key order (type, url,
/// title, renamed / type, title, items) IS the construction order
/// — the variant fields mirror it (the `type` key is the variant
/// discriminant). The consumer: #flattenTabs (Q1981 — DONE
/// lib.rs:30 — the host bridges ConvertEntry -> MigrationItem).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConvertEntry {
    /// The tab entry — `renamed`: true = the key present (value
    /// true); false = the key ABSENT (probe CV5).
    Tab {
        url: String,
        title: String,
        renamed: bool,
    },
    /// The folder entry — the recursive items (non-empty by the
    /// length-guard — probe CV7).
    Folder {
        title: String,
        items: Vec<ConvertEntry>,
    },
}

/// Clean-room port: the Arc-sidebar tree converter (`convert` —
/// the CLOSURE inside parseArcSidebar Q1970 —
/// `src/zen/migration/ZenMigrationUtils.sys.mjs:330-364`, Q1972 —
/// size 35, the queue line OWN): the recursive tab/folder/
/// splitView tree walk over the childrenOf seam. DECISION B6
/// (утренний разбор 2026-12-20): (1) the childrenOf CLOSURE
/// (:318-329 — Q1971) is the SEAM — the items-Map + parentID-
/// fallback traversal is host-side (Q1971 stays unported); (2)
/// normalizeUrl (:89 — Q1959, B395 DONE) is the DIRECT-CALL — the
/// parse seam rides as the forwarded parameter (the wrapper
/// closure — the FnOnce house rule holds INSIDE each
/// normalize_url call: 0-or-1 seam calls; the OUTER parse seam is
/// called once PER tab item — the multi-call &dyn-Fn house
/// precedent — media_preview.rs:188); (3) kMaxTreeDepth = 32 (:41)
/// — the VERBATIM `MAX_TREE_DEPTH` const. BRANCHES (the else-if
/// PRIORITY — probe CV9): data.tab FIRST (the normalizeUrl-
/// verified url + the title chain `item.title || savedTitle || ""`
/// AND the conditional renamed key — NEVER false, the bool false =
/// the key ABSENT — probe CV5); else data.list (the RECURSION at
/// depth+1 — the folder pushed ONLY when non-empty — probe CV7);
/// else data.splitView (the SPREAD-EXTEND WITHOUT a length-guard —
/// observationally equal to the list leg on an empty recursion,
/// the code differential RECORDED — probe CV8). The depth guard
/// (strict > — probe CV2: depth 32 PROCESSES, 33 guards) fires
/// BEFORE the seam (probe CV1: the seam is NOT consulted on a
/// guard trip). `item.data ?? {}` folds into the host-extracted
/// flags (an absent data = all three falsy — probe CV10). The url
/// truthiness `if (url)`: null OR the degenerate empty string ->
/// skip (probe CV6). Probe b397_probe.js CV1-CV12 (Node v24
/// host-language reimplementation; NOT original-code runs).
#[must_use]
pub fn convert(
    parent_id: &str,
    depth: usize,
    children_of: &dyn Fn(&str) -> Vec<ConvertItem>,
    parse_url: &dyn Fn(&str) -> Option<(String, String)>,
) -> Vec<ConvertEntry> {
    // JS: const result = [];
    let mut result: Vec<ConvertEntry> = Vec::new();
    // JS: if (depth > kMaxTreeDepth) { return result; } — the
    //     depth cap BEFORE the seam (the strict > — probe CV1/CV2).
    if depth > MAX_TREE_DEPTH {
        return result;
    }
    // JS: for (const item of childrenOf(parentId)) { — the
    //     childrenOf CLOSURE (:318-329, Q1971) is the SEAM
    //     (decision B6 — the traversal is host-side).
    for item in children_of(parent_id) {
        // JS: const data = item.data ?? {}; — the nullish {}
        //     fallback folds into the host-extracted flags
        //     (probe CV10).
        // JS: if (data.tab) {
        if item.data_tab {
            // JS: const url = normalizeUrl(data.tab.savedURL); —
            //     the DIRECT-CALL to the B395 DONE port
            //     (decision B6); the wrapper forwards the borrow
            //     (the outer seam is called once PER tab item).
            let url = normalize_url(item.data_tab_saved_url.as_deref(), |s| parse_url(s))
                // JS: if (url) { — the string truthiness (null OR
                //     the degenerate empty -> skip — probe CV6).
                .filter(|u| !u.is_empty());
            if let Some(url) = url {
                // JS: const entry = { type: "tab", url,
                //     title: item.title || data.tab.savedTitle || "" };
                //     — the title chain: item.title truthy -> it;
                //     else savedTitle truthy -> it; else "" (the
                //     None/"" map is the identity — probe CV4).
                let saved_title = item.data_tab_saved_title.as_deref().unwrap_or_default();
                let title = if !item.title.is_empty() {
                    item.title.clone()
                } else {
                    saved_title.to_string()
                };
                // JS: if (item.title && item.title !==
                //     data.tab.savedTitle) { entry.renamed = true; }
                //     — the renamed key appears ONLY as true (probe
                //     CV5: equal OR empty title -> ABSENT).
                let renamed = !item.title.is_empty() && item.title != saved_title;
                // JS: result.push(entry);
                result.push(ConvertEntry::Tab {
                    url,
                    title,
                    renamed,
                });
            }
        } else if item.data_list {
            // JS: } else if (data.list) { — the branch PRIORITY:
            //     tab FIRST (probe CV9: both flags -> tab ONLY).
            // JS: const folderItems = convert(item.id, depth + 1);
            let folder_items = convert(&item.id, depth + 1, children_of, parse_url);
            // JS: if (folderItems.length) {
            if !folder_items.is_empty() {
                // JS: result.push({ type: "folder",
                //     title: item.title || "", items: folderItems });
                //     — `|| ""` on the String domain is the IDENTITY
                //     (the host maps falsy -> "").
                result.push(ConvertEntry::Folder {
                    title: item.title.clone(),
                    items: folder_items,
                });
            }
        } else if item.data_split_view {
            // JS: } else if (data.splitView) {
            //     result.push(...convert(item.id, depth + 1)); } —
            //     the SPREAD-EXTEND WITHOUT a length-guard (an
            //     empty recursion pushes nothing — observationally
            //     equal, the code differential RECORDED — probe
            //     CV8).
            result.extend(convert(&item.id, depth + 1, children_of, parse_url));
        }
    }
    // JS: return result;
    result
}

/// The member-selection surface at the bookmarkChildrenToItems
/// position: the members the `#bookmarkChildrenToItems` body READS
/// from each tree child — `child.type` (the THREE-WAY strict
/// comparison: undefined / TYPE_FOLDER / TYPE_BOOKMARK — anything
/// else SKIPS the child with NO leg), `child.title` (the `|| ""`
/// title leg — :555/:563), `child.url` (the normalizeUrl argument
/// — :561), `child.children` (the recursion input — :553; an
/// absent children list folds to the EMPTY Vec:
/// `Array.isArray(undefined)` = false -> the empty iteration ->
/// the IDENTICAL observable outcome). HOST-EXTRACT domain
/// (RECORDED): `child_type` None = undefined; a NULL type maps to
/// None (CONVENTIONS §3 — the JS `null !== undefined` strict
/// distinction: the port routes null to the TAB leg where JS
/// SKIPS it — DIVERGENCE RECORDED; null-type nodes are outside
/// the insertTree contract — probe BC8 witnesses the JS side).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookmarkChild {
    /// The `child.type` member (None = undefined; the Gecko
    /// TYPE_FOLDER/TYPE_BOOKMARK values are host-extract
    /// parameters — decision B6: not port-owned).
    pub child_type: Option<i64>,
    /// The `child.title` member (falsy -> "").
    pub title: String,
    /// The `child.url` member (None = non-string).
    pub url: Option<String>,
    /// The `child.children` tree (absent -> empty).
    pub children: Vec<BookmarkChild>,
}

/// The bookmark-tree result-entry carrier — the TWO pushed shapes
/// (:555/:563): the FOLDER entry (`{ type: "folder", title, items }`
/// — non-empty items by the length-guard) and the TAB entry
/// (`{ type: "tab", url, title }` — the normalizeUrl-verified
/// url). The JS key order IS the construction order (the variant
/// fields mirror it — the `type` key is the variant discriminant).
/// The caller: bookmarkTreeToItems (Q1978 — the sibling wrapper,
/// a future batch candidate).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BookmarkItem {
    /// The tab entry.
    Tab { url: String, title: String },
    /// The folder entry — the recursive items (non-empty by the
    /// length-guard — probe BC4).
    Folder {
        title: String,
        items: Vec<BookmarkItem>,
    },
}

/// Clean-room port: the bookmark-children converter
/// (`#bookmarkChildrenToItems(children, depth)` — the leading-`#`
/// private convention DROPPED, B171 —
/// `src/zen/migration/ZenMigrationUtils.sys.mjs:543-568`, Q1979 —
/// size 26): the recursive PlacesUtils-insertTree walker. DECISION
/// B6 (утренний разбор 2026-12-20): the PlacesUtils
/// TYPE_FOLDER/TYPE_BOOKMARK constants are HOST-EXTRACT PARAMETERS
/// (`type_folder`/`type_bookmark` — the Gecko values are NOT
/// port-owned); normalizeUrl (:89 — Q1959, B395 DONE) is the
/// DIRECT-CALL (the parse-seam forwarding — the convert twin
/// design); kMaxTreeDepth = 32 (:41) — the VERBATIM
/// `MAX_TREE_DEPTH` (shared with convert — the same module
/// constant). GUARDS: the depth cap (strict > — the convert
/// twin) BEFORE the loop; the isArray leg (`Array.isArray(children)
/// ? children : []`) SUBSUMED by the slice type (the B345 `pairs`
/// precedent — the host passes the empty slice for a non-array —
/// probe BC2); the falsy-child guard (`if (!child) continue`)
/// SUBSUMED by the element type (a null element is
/// unrepresentable — the host filters; a skipped element
/// contributes NOTHING — observationally identical — probe BC3).
/// BRANCHES: type === TYPE_FOLDER -> the folder leg (the
/// recursion at depth+1 — pushed ONLY when non-empty — probe
/// BC4); type === undefined OR type === TYPE_BOOKMARK -> the tab
/// leg (the normalizeUrl-verified url — the truthiness `if (url)`:
/// null OR degenerate empty -> skip — probe BC9; the title
/// `|| ""` — probe BC10); ANY other type -> SKIP, no leg (probe
/// BC7: type 99; probe BC8: the NULL type — the host None-map
/// divergence RECORDED). Probe b397_probe.js BC1-BC11 (Node v24
/// host-language reimplementation; NOT original-code runs).
#[must_use]
pub fn bookmark_children_to_items(
    children: &[BookmarkChild],
    depth: usize,
    type_folder: i64,
    type_bookmark: i64,
    parse_url: &dyn Fn(&str) -> Option<(String, String)>,
) -> Vec<BookmarkItem> {
    // JS: const result = [];
    let mut result: Vec<BookmarkItem> = Vec::new();
    // JS: if (depth > kMaxTreeDepth) { return result; }
    if depth > MAX_TREE_DEPTH {
        return result;
    }
    // JS: for (const child of Array.isArray(children) ? children : []) {
    // — the isArray + falsy-child legs SUBSUMED (see the doc).
    for child in children {
        // JS: if (child.type === lazy.PlacesUtils.bookmarks.TYPE_FOLDER) {
        if child.child_type == Some(type_folder) {
            // JS: const items = this.#bookmarkChildrenToItems(child.children, depth + 1);
            let items = bookmark_children_to_items(
                &child.children,
                depth + 1,
                type_folder,
                type_bookmark,
                parse_url,
            );
            // JS: if (items.length) {
            if !items.is_empty() {
                // JS: result.push({ type: "folder", title: child.title || "", items });
                // — `|| ""` on the String domain is the IDENTITY.
                result.push(BookmarkItem::Folder {
                    title: child.title.clone(),
                    items,
                });
            }
        // JS: } else if (child.type === undefined ||
        //     child.type === lazy.PlacesUtils.bookmarks.TYPE_BOOKMARK) {
        } else if child.child_type.is_none() || child.child_type == Some(type_bookmark) {
            // JS: const url = normalizeUrl(child.url); — the
            //     DIRECT-CALL (decision B6); the wrapper forwards
            //     the borrow.
            let url = normalize_url(child.url.as_deref(), |s| parse_url(s))
                // JS: if (url) { — the string truthiness (probe BC9).
                .filter(|u| !u.is_empty());
            if let Some(url) = url {
                // JS: result.push({ type: "tab", url, title: child.title || "" });
                result.push(BookmarkItem::Tab {
                    url,
                    title: child.title.clone(),
                });
            }
        }
        // JS: — NO else leg: any other type value SKIPS the child
        //     (probe BC7/BC8).
    }
    // JS: return result;
    result
}
