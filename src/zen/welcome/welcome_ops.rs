// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Observed tri-state of the module-level `_adBlocker` (`ZenWelcome.mjs:41`).
/// All three states directly observed at the assignment sites; nothing
/// fabricated:
/// - `Undefined`: declared `let _adBlocker;` (`:41`), reset to `undefined`
///   (`:418`); the cached-getter guard tests `_adBlocker !== undefined`
///   (`:44`).
/// - `Null`: `_adBlocker = null` on the absent branch of the `:52` ternary
///   (`installed[0] || !found[0]?.sourceURI ? null : found[0]`) and on the
///   catch path (`:55`).
/// - `Addon`: `_adBlocker = found[0]` on the found branch (`:52`) — the
///   addon object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdBlockerState {
    /// Uninitialized (`:41`) or reset to `undefined` (`:418`).
    Undefined,
    /// `_adBlocker = null` (`:52` absent branch, `:55` catch).
    Null,
    /// `_adBlocker = found[0]` (`:52`) — the installed addon object.
    Addon,
}

/// Clean-room `skip()` of the block-ads welcome card (`src/zen/welcome/ZenWelcome.mjs:789-791`, Q3046)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn skip(ad_blocker: AdBlockerState) -> bool {
    matches!(ad_blocker, AdBlockerState::Null)
}

/// Clean-room `get textContainer()` (Q3147 —
/// `src/zen/welcome/ZenWelcome.mjs:246`): the sidebar-content
/// container getter — the ONE-expression delegation
/// `document.getElementById("zen-welcome-page-sidebar-content")`
/// — the VERBATIM id (the ambient DOM FFI is the seam; the id
/// lives IN the port — B115/B118/B119 literal precedent). The
/// thin-getter family: content_container (Q3148),
/// buttons_container (Q3149), back_button (Q3150) — the B124
/// overflows thin-getter + B128 workspace_uuid RAW-passthrough
/// precedents. QUIRK (probe P5b): the "sidebar" prefix VARIES
/// per getter — NOT uniform; each id is DISTINCT (P5d).
pub fn text_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-sidebar-content");
    get_element_by_id("zen-welcome-page-sidebar-content")
}

/// Clean-room `get contentContainer()` (Q3148 —
/// `src/zen/welcome/ZenWelcome.mjs:250`): the content container
/// getter — `document.getElementById("zen-welcome-page-content")`
/// — the VERBATIM id. QUIRK (probe P5b): NO "sidebar" prefix
/// (unlike text_container/buttons_container — the ids are
/// near-identical but DISTINCT, P5d).
pub fn content_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-content");
    get_element_by_id("zen-welcome-page-content")
}

/// Clean-room `get buttonsContainer()` (Q3149 —
/// `src/zen/welcome/ZenWelcome.mjs:254`): the sidebar-buttons
/// container getter —
/// `document.getElementById("zen-welcome-page-sidebar-buttons")`
/// — the VERBATIM id (the "sidebar" prefix PRESENT here, P5b).
pub fn buttons_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-sidebar-buttons");
    get_element_by_id("zen-welcome-page-sidebar-buttons")
}

/// Clean-room `get backButton()` (Q3150 —
/// `src/zen/welcome/ZenWelcome.mjs:258`): the back-button
/// getter — `document.getElementById("zen-welcome-back")` — the
/// VERBATIM id (NO "page-" infix — the shortest id of the family,
/// P5b). Consumer: the init() click listener (:275 — the back()
/// flow, Q3153/Q3155 queued).
pub fn back_button(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-back");
    get_element_by_id("zen-welcome-back")
}

/// Clean-room `clearBrowserElements()` (Q3136 —
/// `src/zen/welcome/ZenWelcome.mjs:60`): the browser-elements
/// clear — the LOOP over `document.getElementById("browser")`
/// children (the VERBATIM "browser" id — P1a) with the skip-guard
/// `kZenElementsToIgnore.includes(element.id)` → continue (P1b),
/// then `element.style.display = "none"` — the VERBATIM literal
/// (P1d). The ignore-list is the kZenElementsToIgnore module
/// constant (:16-19 — NOT a queue row; the SAME list feeds a
/// second consumer at :402) — HOST-SIDE param data: the port
/// pins the guard STRUCTURE, not the contents (P6a/P6b — the
/// param-injection keeps both consumers independent). The empty
/// edges: empty children → only the lookup (P1e); empty
/// ignore-list → ALL hidden (P1f). The stub METHOD in welcome
/// lib.rs (:63 — println mock) is NOT touched (the B128 default;
/// the B133 method/free-fn namespace precedent).
pub fn clear_browser_elements(
    get_element_by_id: impl FnOnce(&str) -> u64,
    get_children: impl FnOnce(u64) -> Vec<u64>,
    mut get_element_id: impl FnMut(u64) -> String,
    ignore_list: &[String],
    mut set_style_display: impl FnMut(u64, String),
) {
    // JS: for (const element of document.getElementById("browser").children) {
    let browser = get_element_by_id("browser");
    let children = get_children(browser);
    for element in children {
        // JS: if (kZenElementsToIgnore.includes(element.id)) {
        //       continue; }
        if ignore_list.contains(&get_element_id(element)) {
            continue;
        }
        // JS: element.style.display = "none";
        set_style_display(element, "none".to_string());
    }
}

/// Clean-room `getMotion()` (Q3137 —
/// `src/zen/welcome/ZenWelcome.mjs:69`): the motion-object
/// getter — the ONE-expression delegation `return
/// gZenUIManager.motion` — the ambient property read is the
/// seam; the handle flows back UNCHANGED (the port never
/// fabricates — P2b). The thin-getter precedents: B124
/// overflows and B128 workspace_uuid RAW-passthrough. Consumer:
/// the animate delegation (:74 — Q3138 DEFERRED, open question 31).
pub fn get_motion(read_motion: impl FnOnce() -> u64) -> u64 {
    // JS: return gZenUIManager.motion;
    read_motion()
}

/// Clean-room `parseXUL(xul)` (Q3139 —
/// `src/zen/welcome/ZenWelcome.mjs:77`): the XUL parser wrapper —
/// the ONE-expression delegation
/// `window.MozXULElement.parseXULToFragment(xul)` — the ambient
/// FFI is the seam; the xul string is DATA forwarded VERBATIM
/// (P5b — never interpreted in-port); the fragment handle flows
/// back (the consumer at :103 feeds appendChild — P6d).
pub fn parse_xul(xul: String, parse_xul_to_fragment: impl FnOnce(String) -> u64) -> u64 {
    // JS: return window.MozXULElement.parseXULToFragment(xul);
    parse_xul_to_fragment(xul)
}

/// Clean-room `get currentPage()` (Q3151 —
/// `src/zen/welcome/ZenWelcome.mjs:262`): the current-page
/// getter — the ONE-expression lookup `this.pages[this.index]`
/// (the fields are host state — passed as params). JS ARRAY
/// semantics pinned (probe P1): the lookup NEVER panics —
/// out-of-range (P1b) AND negative index (P1c — a plain property
/// lookup on a JS array) both yield `undefined` = None; empty
/// pages (P1d) = None. The index is the i32 model (the
/// page-flow domain is bounded — overflow unreachable, FINDINGS
/// B138). Consumer: next() composes this port internally
/// (P7b — the JS getter reuse `this.currentPage`).
pub fn current_page(pages: &[u64], index: i32) -> Option<u64> {
    // JS: return this.pages[this.index];
    if index < 0 {
        return None;
    }
    pages.get(index as usize).copied()
}

/// Clean-room `get content()` (Q3152 —
/// `src/zen/welcome/ZenWelcome.mjs:266`): the content field
/// getter — the ONE-expression pass-through `return
/// this.content` (the field is host state — the handle flows
/// back UNCHANGED, P2a; opaque data, P2b). NOTE (queue
/// collision): TWO OTHER original rows share the canonical name
/// `content` — Q0577 (the ZenSelectorComponent dead-wrapper
/// guard) and Q0640 (the ZenZapDissolve dead-wrapper guard) —
/// both SUBSTANTIVE (guard + return); this thin port confirms
/// ONLY the ZenWelcome row via the test-file citation (the
/// audit R4 mechanism — the B134 markup precedent; B138 lesson:
/// a FOREIGN file:line mention in a TEST header accidentally
/// confirms the cited row — foreign citations stay name-only).
/// Consumer: next() passes the field to the commit seam.
pub fn content(content_field: u64) -> u64 {
    // JS: return this.content;
    content_field
}

/// Clean-room `next()` (Q3154 — `src/zen/welcome/ZenWelcome.mjs:278`):
/// the page ADVANCE — TWO effects in the FIXED order (probe
/// P3a/P3d): (1) the OPTIONAL commit — `this.currentPage?.commit?.(this.content)`
/// — the double optional chain: the resolved page (via the
/// current_page composition, P7b) AND the callable commit
/// (queued page methods Q3181/Q3187/Q3190/Q3192 — B100
/// precedent: queued methods are seams; None models the
/// NOT-callable property) — when either is absent the commit is
/// SKIPPED (P3b/P3c) but the flow CONTINUES; (2)
/// `this.show(this.index + 1, 1)` — the show seam (Q3156
/// show — queued) with the pinned direction +1 (P3e). NO
/// guard in next (the back() guard is the pair's asymmetry,
/// P7a). The index arithmetic (+1) is the pinned behavior —
/// never on handles (P6b).
pub fn next(
    pages: &[u64],
    index: i32,
    content_field: u64,
    commit: Option<&dyn Fn(u64, u64)>,
    show: impl FnOnce(i32, i32),
) {
    // JS: this.currentPage?.commit?.(this.content);
    let current = current_page(pages, index);
    if let (Some(page), Some(commit)) = (current, commit) {
        commit(page, content_field);
    }
    // JS: this.show(this.index + 1, 1);
    show(index + 1, 1);
}

/// Clean-room `back()` (Q3155 — `src/zen/welcome/ZenWelcome.mjs:283`):
/// the page BACK — the GUARD `this.index <= 0` returns WITHOUT
/// the show call (QUIRK pinned P4d: the guard is INCLUSIVE —
/// index 0 ALSO returns, not just negative); otherwise
/// `this.show(this.index - 1, -1)` — the show seam (Q3156)
/// with the pinned direction -1 (P4e). The pair asymmetry
/// (P7a): back guards, next does NOT.
pub fn back(index: i32, show: impl FnOnce(i32, i32)) {
    // JS: if (this.index <= 0) { return; }
    if index <= 0 {
        return;
    }
    // JS: this.show(this.index - 1, -1);
    show(index - 1, -1)
}

/// Clean-room `getEngines()` (Q3165 —
/// `src/zen/welcome/ZenWelcome.mjs:480`): the engine-list
/// reader — the filter over the engines (host state as DATA —
/// the (handle, name) pairs; the B138 pages-slice precedent)
/// EXCLUDING the names containing the VERBATIM literals
/// "wikipedia" OR "ebay" — substring match (includes — P1c:
/// "amazon-wikipedia-search" excluded; P1d: the "wikipeia"
/// typo KEPT) and CASE-INSENSITIVE (toLowerCase FIRST — P1b:
/// "Wikipedia"/"WIKIPEDIA" excluded). Order PRESERVED (P1e);
/// empty list → empty result (P1f). The literals are FIXED
/// data (P5a); the name is the ONLY inspected domain — the
/// handles are opaque (P5b). UNICODE caveat (P6d): JS
/// toLowerCase vs Rust to_lowercase can diverge on exotic
/// characters — the pinned domain is ASCII engine names
/// (FINDINGS B139). The family CONTRAST (P6a): the sibling
/// get_engine_by_name uses EXACT case-SENSITIVE equality on
/// the SAME list.
pub fn get_engines(engines: &[(u64, String)]) -> Vec<u64> {
    // JS: return this._engines.filter(engine => !(engine.name.toLowerCase().includes("wikipedia") ||
    //       engine.name.toLowerCase().includes("ebay")));
    engines
        .iter()
        .filter(|(_, name)| {
            let lower = name.to_lowercase();
            !(lower.contains("wikipedia") || lower.contains("ebay"))
        })
        .map(|(handle, _)| *handle)
        .collect()
}

/// Clean-room `initSpecificEngine(engines)` (Q3166 —
/// `src/zen/welcome/ZenWelcome.mjs:490`): the engine
/// initialiser — the LOOP over the input engines with
/// PER-ENGINE try/catch isolation (P2b): the clone seam
/// (this._cloneEngine — host-side) returns Result; Ok → the
/// push seam (this._engines.push — host mutation, P6b
/// read-vs-write); Err → the console.error seam (the caught
/// exception travels AS DATA — P5c — never rethrown) and the
/// loop CONTINUES (one engine's failure never aborts the
/// others). Empty input → no effects (P2d). The error type is
/// String (the host stringifies the thrown value — the seam
/// contract). The sibling Q3164 init is SKIPPED — the name
/// `init` collides with existing free fns (the B137 animate
/// precedent).
pub fn init_specific_engine(
    engines: &[u64],
    mut clone_engine: impl FnMut(u64) -> Result<u64, String>,
    mut push_engine: impl FnMut(u64),
    mut log_error: impl FnMut(String),
) {
    // JS: for (const engine of engines) {
    //   try { this._engines.push(this._cloneEngine(engine)); }
    //   catch (e) { console.error(e); } }
    for engine in engines {
        match clone_engine(*engine) {
            Ok(cloned) => push_engine(cloned),
            Err(e) => log_error(e),
        }
    }
}

/// Clean-room `getEngineByName(aName)` (Q3167 —
/// `src/zen/welcome/ZenWelcome.mjs:501`): the exact-name
/// reader — the find over the engines (host state as DATA)
/// with EXACT case-SENSITIVE equality (the JS `==` on two
/// strings — P3b: "google" does NOT find "Google"; P3c:
/// "wiki" does NOT substring-match). FIRST match wins (P3d —
/// find, not filter); no match → None (P3e — undefined =
/// None). The FAMILY CONTRAST (P6a): the sibling get_engines
/// uses substring + case-INSENSITIVE on the SAME list — the
/// two readers intentionally DIFFER (verbatim semantics).
pub fn get_engine_by_name(engines: &[(u64, String)], a_name: &str) -> Option<u64> {
    // JS: return this._engines.find(engine => engine.name == aName);
    engines
        .iter()
        .find(|(_, name)| name == a_name)
        .map(|(handle, _)| *handle)
}
