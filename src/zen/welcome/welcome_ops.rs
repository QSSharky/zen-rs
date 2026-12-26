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

/// Clean-room `skip()` of the block-ads welcome card (`src/zen/welcome/ZenWelcome.mjs:789-791`, Q3185)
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

// ---------------------------------------------------------------------------
// B330 (2026-12-19): ZenSearchEngineStore tail — clone_engine /
// get_default_engine / set_default_engine (ZenWelcome.mjs:505-527).
// Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Engine field carrier for `clone_engine` (B330 — the host state as
/// DATA model, the `get_engines` (handle, name) precedent extended
/// to the four inspected fields). `None` mirrors the JS `undefined`
/// domain: a source engine missing a field yields `None`, and the
/// clone STILL carries the key (the JS loop assigns `undefined`
/// unconditionally — probe C4/C7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineFields {
    pub name: Option<String>,
    /// JS key `"alias"` — VERBATIM.
    pub alias: Option<String>,
    /// JS key `"_iconURI"` — VERBATIM (LEADING UNDERSCORE); the Rust
    /// field drops it per the snake_case convention (the B171
    /// leading-`#` precedent — the underscore is name-mangling, the
    /// key itself is wire data the host owns).
    pub icon_uri: Option<String>,
    /// JS key `"hidden"` — copied WITHOUT coercion (`false` stays
    /// `false`, probe C1).
    pub hidden: Option<bool>,
}

/// Cloned-engine carrier — the JS `clonedObj` shape (`ZenWelcome.mjs:506-514`).
/// All four loop keys ALWAYS present (the struct fields exist even when
/// the source value was `undefined` — the JS loop creates the key with
/// an `undefined` value, probe C4/C7); `original_engine` is the
/// BACK-REFERENCE handle (:512 — identity, assigned AFTER the loop).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClonedEngine {
    pub name: Option<String>,
    pub alias: Option<String>,
    pub icon_uri: Option<String>,
    pub hidden: Option<bool>,
    /// The ORIGINAL engine handle (the `originalEngine` back-reference —
    /// `setDefaultEngine` consumes it, :524).
    pub original_engine: u64,
}

/// Clean-room port: `_cloneEngine(aEngine)`
/// (`src/zen/welcome/ZenWelcome.mjs:505-515`, Q3168 — size 11): the
/// field-copy clone — the loop over the FOUR VERBATIM keys
/// `["name", "alias", "_iconURI", "hidden"]` (:508) assigns each to
/// the fresh empty object (:506), then `clonedObj.originalEngine =
/// aEngine` (:512) — the BACK-REFERENCE identity (NOT a copy). The
/// leading-`_` private convention DROPPED (B171). MODEL adaptation:
/// the engine fields ride as DATA (the `EngineFields` carrier — the
/// `get_engines` precedent); the host resolves property access
/// INCLUDING the prototype chain (JS `aEngine[i]` reads THROUGH the
/// chain — probe C6: an inherited `name` IS copied; the flat Rust
/// carrier cannot inherit — host-side note). QUIRKS (probe b330_probe.js
/// 31/31 — Node host-language reimplementation, FIRST run green):
/// (1) extra source fields are NEVER copied — only the four keys
/// (C2); (2) a missing source field still CREATES the key with
/// `undefined` (C4/C7 — `Option::None` mirror); (3) `hidden` copied
/// without coercion (C1); (4) key order: the four loop keys first,
/// `originalEngine` last (C8 — insertion order); (5) the clone starts
/// EMPTY (`{}` — no inherited keys become own keys, C6). The sibling
/// `init_specific_engine` (Q3166) consumes this port THROUGH its
/// `clone_engine` seam (`FnMut(u64) -> Result<u64, String>` — the
/// host registers the clone and answers with a handle; the JS
/// try/catch isolation rides that seam — the clone itself is the
/// pure field copy).
pub fn clone_engine(engine: u64, fields: &EngineFields) -> ClonedEngine {
    // JS :506 — const clonedObj = {}; (the loop below fills it).
    // JS :508-510 — for (const i of ["name", "alias", "_iconURI",
    // "hidden"]) { clonedObj[i] = aEngine[i]; } — the four VERBATIM
    // keys, unconditional assignment (undefined source value → the
    // key exists with undefined).
    // JS :512 — clonedObj.originalEngine = aEngine (AFTER the loop).
    ClonedEngine {
        name: fields.name.clone(),
        alias: fields.alias.clone(),
        icon_uri: fields.icon_uri.clone(),
        hidden: fields.hidden,
        original_engine: engine,
    }
}

/// Clean-room port: `getDefaultEngine()`
/// (`src/zen/welcome/ZenWelcome.mjs:517-520`, Q3169 — size 4):
/// `let engineName = await lazy.SearchService.getDefault(); return
/// this.getEngineByName(engineName._name);`. ASYNC host-resolved
/// (B205): the `await lazy.SearchService.getDefault()` leg is
/// host-side — the seam carries the resolved default object's `_name`
/// field. QUIRK (:519): the field read is `engineName._name` — NOT
/// `.name` (a default object WITH `.name` but WITHOUT `._name` yields
/// `undefined` — probe D3: the find matches nothing for string
/// names). The lookup rides the DONE sibling `get_engine_by_name`
/// (Q3167 — EXACT case-SENSITIVE equality, the family contrast with
/// `get_engines` P6a; FIRST match wins, D5). QUIRKS (probe b330_probe.js
/// 31/31): (1) `Option<&str>` None mirrors the missing-`_name`
/// (undefined) domain — D3; (2) D6 edge — JS `engine.name ==
/// undefined` matches a nameless engine when `_name` is undefined
/// (`undefined == undefined`); UNREACHABLE in the Rust model (the
/// list names are always `String`) — documented divergence; (3)
/// case-strictness rides the DONE sibling (D4 — "google" does NOT
/// find "Google").
pub fn get_default_engine(
    engines: &[(u64, String)],
    default_engine_name: Option<&str>,
) -> Option<u64> {
    // JS :518 — let engineName = await lazy.SearchService.getDefault();
    // (host-resolved: the default object's _name arrives as the seam
    // parameter; None = the _name field missing/undefined).
    // JS :519 — return this.getEngineByName(engineName._name);
    match default_engine_name {
        // The undefined-domain mirror: JS would compare `engine.name ==
        // undefined` — false for every String name (D6 edge: a nameless
        // engine WOULD match in JS — unreachable here, documented).
        None => None,
        Some(name) => get_engine_by_name(engines, name),
    }
}

/// Clean-room port: `setDefaultEngine(engine)`
/// (`src/zen/welcome/ZenWelcome.mjs:522-527`, Q3170 — size 6):
/// `await lazy.SearchService.setDefault(engine.originalEngine,
/// lazy.SearchService.CHANGE_REASON.USER);`. ASYNC host-resolved
/// (B205): the `await` + the `CHANGE_REASON.USER` enum member are
/// host-side (the reason is an opaque enum constant — no visible
/// literal to pin). QUIRK (:524): the argument is `engine.originalEngine`
/// — the ORIGINAL handle (the `clone_engine` back-reference, :512),
/// NOT the clone itself (probe E1); an engine NOT produced by
/// `clone_engine` carries no `originalEngine` — the host maps the
/// missing field to handle 0 (the falsy convention, probe E4). The
/// IN-CLUSTER edge: the `ClonedEngine` carrier is `clone_engine`'s
/// output (Q3168). The seam is called EXACTLY ONCE (E3).
pub fn set_default_engine(cloned: &ClonedEngine, set_default: impl FnOnce(u64)) {
    // JS :523-526 — await lazy.SearchService.setDefault(
    //   engine.originalEngine,          // :524 — the ORIGINAL handle
    //   lazy.SearchService.CHANGE_REASON.USER  // host-side enum constant
    // );
    set_default(cloned.original_engine);
}

// ---------------------------------------------------------------------------
// B414 (2026-12-21): createOption (ZenWelcome.mjs:151-176, Q3143 — size
// 26, SYNC, nested private fn). Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Input carrier for [`create_option`] — the destructured
/// `{ id, group, checked, l10n, text, extra }` parameter (`:151`).
/// The OPTIONAL legs mirror the JS `undefined` domain with `None`
/// (the B330 `EngineFields` precedent). Probe b414_probe.js CO1-CO10.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionArgs<'a> {
    /// JS key `"id"` — VERBATIM (rides into the label `for` attr AND
    /// the input `id` prop — both legs, probe CO1/CO2).
    pub id: &'a str,
    /// JS key `"group"` — VERBATIM (the input `name` prop).
    pub group: &'a str,
    /// JS key `"checked"` — the `!!checked` coercion input; `None`
    /// mirrors `undefined` (the FALSY leg — `!!undefined` is `false`,
    /// probe CO2).
    pub checked: Option<bool>,
    /// JS key `"l10n"` — the `if (l10n)` truthiness input. `None`
    /// mirrors `undefined`/absent; the EMPTY string is FALSY TOO (the
    /// JS string truthiness — the B344 FC6 family; probe CO7).
    pub l10n: Option<&'a str>,
    /// JS key `"text"` — the `textContent = text` leg value; `None`
    /// mirrors `undefined` (the unreachable-domain QUIRK — the port
    /// records the empty string, the B344 `unwrap_or_default`
    /// precedent; the DOM-side stringification of `undefined` is
    /// HOST-side business — probe CO9).
    pub text: Option<&'a str>,
    /// JS key `"extra"` — the appended child; the OPAQUE host-built
    /// handle (the `createIconWrapper`/`iconWrapper` element — the
    /// B238 u64 precedent; an element is ALWAYS truthy, so the
    /// presence IS the leg); `None` mirrors `undefined`/`null` (the
    /// falsy leg — probe CO4/CO5).
    pub extra: Option<u64>,
}

/// One recorded node of the [`create_option`] label tree (decision 6 —
/// the downloads.rs `RenderNode` form, welcome-local): the port
/// RECORDS the element tree as data; the HOST wires the real DOM
/// (the port never builds DOM).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionNode {
    /// Element: tag + attrs (name, value — INSERTION order, the JS
    /// assignment order — the mirror keeps it) + children.
    Element {
        /// The tag name (VERBATIM — the B227 constant precedent).
        tag: &'static str,
        /// The attrs in assignment order; the values are the
        /// interpolated strings (the static literals VERBATIM).
        attrs: Vec<(&'static str, String)>,
        /// The children in append order (empty for a leaf).
        children: Vec<OptionNode>,
    },
    /// The recorded `extra` child — the OPAQUE host-built handle (the
    /// `if (extra)` truthy leg; the B238 u64 precedent).
    Extra(u64),
    /// The recorded `textContent` leg — the DOM `el.textContent = text`
    /// REPLACES the children with ONE text node, so the child-model is
    /// the equivalent (the B343 `RenderNode::Text` precedent).
    Text(String),
}

/// The [`create_option`] result — the label tree + the recorded
/// `input.checked` property leg. `checked` rides as the SIBLING FIELD
/// (the B344 `disabled` precedent): `checked` is NOT a reflected
/// attribute (the dirty flag), so the tree carries the input element
/// and the carrier carries the coerced boolean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionRender {
    /// The label descriptor tree (the whole structure).
    pub node: OptionNode,
    /// The `input.checked = !!checked` coerced truthiness (the
    /// `unwrap_or(false)` — probe CO2/CO3).
    pub checked: bool,
}

/// Clean-room port: the welcome-page option builder (`createOption`,
/// `src/zen/welcome/ZenWelcome.mjs:151-176`, Q3143 — size 26, SYNC,
/// nested private fn). Builds the `label` tree: the label (class
/// VERBATIM + the `for` attr) with the children IN APPEND ORDER
/// `[input, radio-span, (extra), label-span]` (probe CO4/CO5). The
/// legs: (1) the input PROPS `type`/`id`/`name` (reflected — they ride
/// as attrs; the assignment ORDER is the mirror) + the `checked`
/// PROP (the dirty flag — the sibling field, the B344 `disabled`
/// precedent); (2) the radio span (class VERBATIM
/// `"zen-welcome-option-radio no-squircles"`); (3) the `extra` child
/// ONLY when TRUTHY (the opaque handle — the B238 u64); (4) the label
/// span (class VERBATIM `"zen-welcome-option-label"`) with the l10n
/// leg (`document.l10n.setAttributes` — recorded as the `data-l10n-id`
/// attr, the B344 declarative-form precedent — setAttributes SETS
/// exactly that attribute) when `l10n` is TRUTHY (the EMPTY string is
/// FALSY — the B344 FC6 family), else the `textContent = text` leg
/// (the `None` → empty QUIRK, probe CO9). Probe b414_probe.js CO1-CO10.
#[must_use]
pub fn create_option(args: &OptionArgs<'_>) -> OptionRender {
    // JS :152-154 — const label = document.createElement("label");
    //     label.className = "zen-welcome-option";
    //     label.setAttribute("for", id);
    // (the label attrs are assembled at the return — :175.)
    let mut children: Vec<OptionNode> = Vec::new();
    // JS :155-159 — const input = document.createElement("input");
    //     input.type = "radio";
    //     input.id = id;
    //     input.name = group;
    //     input.checked = !!checked;   (the !! — the sibling field)
    let checked = args.checked.unwrap_or(false);
    children.push(OptionNode::Element {
        tag: "input",
        attrs: vec![
            ("type", "radio".to_string()),
            ("id", args.id.to_string()),
            ("name", args.group.to_string()),
        ],
        children: vec![],
    });
    // JS :161-163 — const radio = document.createElement("span");
    //     radio.className = "zen-welcome-option-radio no-squircles";
    //     label.appendChild(radio);
    children.push(OptionNode::Element {
        tag: "span",
        attrs: vec![("class", "zen-welcome-option-radio no-squircles".to_string())],
        children: vec![],
    });
    // JS :164-166 — if (extra) { label.appendChild(extra); }
    // (the element truthiness — the presence IS the leg.)
    if let Some(handle) = args.extra {
        children.push(OptionNode::Extra(handle));
    }
    // JS :167-173 — const labelText = document.createElement("span");
    //     labelText.className = "zen-welcome-option-label";
    //     if (l10n) {
    //       document.l10n.setAttributes(labelText, l10n);
    //     } else {
    //       labelText.textContent = text;
    //     }
    match args.l10n {
        // The JS string truthiness — the EMPTY string is FALSY (the
        // B344 FC6 family — probe CO7).
        Some(l10n) if !l10n.is_empty() => children.push(OptionNode::Element {
            tag: "span",
            attrs: vec![
                ("class", "zen-welcome-option-label".to_string()),
                ("data-l10n-id", l10n.to_string()),
            ],
            children: vec![],
        }),
        _ => children.push(OptionNode::Element {
            tag: "span",
            attrs: vec![("class", "zen-welcome-option-label".to_string())],
            children: vec![OptionNode::Text(args.text.unwrap_or_default().to_string())],
        }),
    }
    // JS :174-175 — label.appendChild(labelText); return label;
    OptionRender {
        node: OptionNode::Element {
            tag: "label",
            attrs: vec![
                ("class", "zen-welcome-option".to_string()),
                ("for", args.id.to_string()),
            ],
            children,
        },
        checked,
    }
}

// ---------------------------------------------------------------------------
// B234 (2026-12-27): ZenWelcome «welcome-builders» — createIconWrapper
// (ZenWelcome.mjs:135-149, Q3142 — descriptor tree) + unpinInstalledAddon
// (ZenWelcome.mjs:180-193, Q3144 — regex widgetId). Clean-room; no
// original code copied.
// ---------------------------------------------------------------------------

/// Clean-room port: the engine icon wrapper builder (`createIconWrapper
/// (url)`, `src/zen/welcome/ZenWelcome.mjs:135-149`, Q3142 — size 15,
/// SYNC): the three-element DOM tree RECORDED as a descriptor (the
/// decision-6 `OptionNode` Element form — the B414 createOption
/// precedent; the port never builds DOM, the HOST wires it; the variant
/// set is shared, only Element is used here — no Extra/Text legs). The
/// tree: the wrapper div (class VERBATIM `"engine-icon-wrapper"` — :137)
/// with the children in APPEND order `[iconBackdrop, icon]` (:147 — the
/// backdrop FIRST, the z-order: backdrop BEHIND); the backdrop img
/// (class `"engine-icon-backdrop"` — :139) and the icon img (class
/// `"engine-icon"` — :141, the CHAINED size `icon.width = icon.height =
/// 40` — :142: the INNER (height) lands BEFORE the outer (width) in the
/// attr order; the 40 rides as the string `"40"` — the reflected-prop-
/// to-attr leg, the B414 property-vs-attribute precedent). The `if
/// (url)` leg (:143-146): the JS string TRUTHINESS — None (undefined)
/// AND the EMPTY string are BOTH falsy (the B344 FC6 family); truthy →
/// `icon.src = url` (:144 — the icon leg FIRST) then `iconBackdrop.src
/// = url` (:145) — the src attr lands LAST on each img. CONSUMER: the
/// createOption `extra` child (the `OptionArgs.extra` doc — the B238
/// u64 precedent). QUIRKS (recorded, NOT fixed): (1) the chained
/// assignment :142 — height-before-width (the attr mirror keeps it);
/// (2) the url domain: string-or-undefined (a non-string truthy url —
/// out of domain, the host maps); (3) the className assignments are the
/// attr mirror (the reflected property). Probe b234_probe.js P1.1-P1.7.
#[must_use]
pub fn create_icon_wrapper(url: Option<&str>) -> OptionNode {
    // JS :138-139 — const iconBackdrop = document.createElement("img");
    //     iconBackdrop.className = "engine-icon-backdrop";
    // JS :140-142 — const icon = document.createElement("img");
    //     icon.className = "engine-icon";
    //     icon.width = icon.height = 40;  (the chained — height FIRST)
    let mut backdrop_attrs: Vec<(&'static str, String)> =
        vec![("class", "engine-icon-backdrop".to_string())];
    let mut icon_attrs: Vec<(&'static str, String)> = vec![
        ("class", "engine-icon".to_string()),
        ("height", "40".to_string()),
        ("width", "40".to_string()),
    ];
    // JS :143-146 — if (url) { icon.src = url; iconBackdrop.src = url; }
    // the EMPTY string is FALSY too (the JS string truthiness — the
    // B344 FC6 family); the icon leg (:144) is assigned BEFORE the
    // backdrop leg (:145) — the src lands LAST on each img.
    if let Some(url) = url.filter(|u| !u.is_empty()) {
        icon_attrs.push(("src", url.to_string()));
        backdrop_attrs.push(("src", url.to_string()));
    }
    let backdrop = OptionNode::Element {
        tag: "img",
        attrs: backdrop_attrs,
        children: vec![],
    };
    let icon = OptionNode::Element {
        tag: "img",
        attrs: icon_attrs,
        children: vec![],
    };
    // JS :147 — iconWrapper.append(iconBackdrop, icon); (backdrop FIRST).
    let children = vec![backdrop, icon];
    // JS :136-137 + :148 — const iconWrapper = document.createElement
    //     ("div"); iconWrapper.className = "engine-icon-wrapper";
    //     return iconWrapper;
    OptionNode::Element {
        tag: "div",
        attrs: vec![("class", "engine-icon-wrapper".to_string())],
        children,
    }
}

/// Clean-room port: the installed-addon widget unpin (`unpinInstalledAddon
/// (addon)`, `src/zen/welcome/ZenWelcome.mjs:180-193`, Q3144 — size 14):
/// the widgetId computation is PORT-OWNED — `addon.id.toLowerCase().
/// replace(/[^a-z0-9_-]/g, "_") + "-browser-action"` (:181-182): the
/// toLowerCase FIRST, then the VERBATIM regex class `[^a-z0-9_-]` with
/// the g flag (EVERY disallowed char -> `"_"`; the allowed set rides
/// UNCHANGED), then the VERBATIM suffix `"-browser-action"`. The addon
/// parameter: the body reads ONLY `addon.id` — the `&str` input mirrors
/// it. The try-block (:183-189): the placement guard `lazy.
/// CustomizableUI.getPlacementOfWidget(widgetId)` truthiness (the leg
/// returns bool — the host maps the null/undefined placement) gates
/// `addWidgetToArea(widgetId, lazy.CustomizableUI.AREA_ADDONS)`
/// (:185-188) — the ambient constant is a HOST input (the B228
/// precedent; its value is not visible in this source). The catch
/// (:190-191 — `console.error(ex)`) is HOST-conducted: the legs are
/// host FFI, the port has no throw path (the B133 seam discipline).
/// CONSUMER: installAddons (:208 — the post-install unpin). QUIRKS
/// (recorded, NOT fixed): (1) the UNICODE caveat — JS toLowerCase vs
/// Rust to_lowercase can diverge on exotic characters (the get_engines
/// P6d / FINDINGS B139 precedent — the pinned domain is ASCII addon
/// ids); (2) the non-BMP edge — the JS regex (no u flag) scans UTF-16
/// code units (a surrogate pair yields TWO underscores), the Rust char
/// loop yields ONE (the pinned domain is ASCII/latin); (3) the
/// placement truthiness rides the leg. Probe b234_probe.js P2.1-P2.7.
pub fn unpin_installed_addon(
    addon_id: &str,
    area_addons: &str,
    get_placement_of_widget: impl FnOnce(&str) -> bool,
    add_widget_to_area: impl FnOnce(&str, &str),
) {
    // JS :181-182 — const widgetId = addon.id.toLowerCase().replace(
    //     /[^a-z0-9_-]/g, "_") + "-browser-action";
    let mut widget_id = String::with_capacity(addon_id.len() + 15);
    for ch in addon_id.to_lowercase().chars() {
        // the VERBATIM class [^a-z0-9_-] -> "_" (the g flag: EVERY
        // disallowed char; the allowed set rides UNCHANGED).
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-' {
            widget_id.push(ch);
        } else {
            widget_id.push('_');
        }
    }
    widget_id.push_str("-browser-action");
    // JS :183-189 — try { if (getPlacementOfWidget(widgetId)) {
    //     addWidgetToArea(widgetId, AREA_ADDONS); } } catch (ex) {
    //     console.error(ex); } — the catch is HOST-conducted (the legs
    // are host FFI; the port has no throw path).
    if get_placement_of_widget(&widget_id) {
        add_widget_to_area(&widget_id, area_addons);
    }
}
