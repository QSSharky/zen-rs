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
