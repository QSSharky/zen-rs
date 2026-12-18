// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B234: the ZenPinnedTabManager DOM-adjacent handlers family
// --- (ZenPinnedTabManager.mjs :104/:171/:988/:1025/:1033/:1196) —
// --- Q2991/Q2998/Q3025/Q3027/Q3028/Q3032 — 6 порта (QUESTIONS
// --- #29; проба b234_probe.js PROBE_OK). Seam-паттерн B223+
// --- (DOM-ципи через швы — leg-свидетели; атрибут-литералы
// --- port-side в ноге шва — B230-прецедент). Зависимости через
// --- швы: setEssentialTabIcon (Q2992), onCloseTabShortcut (Q3010
// --- s=130 — не портирован), dragIndicator getter — Q3028 в этом
// --- же кластере. Leading-`#`/`_` у приватных снят канонизатором
// --- (B171). DEFERRED (QUESTIONS #29): Q3012 onGlanceClose —
// --- lambda-внутренность (Promise-executor); Q3019/Q3020 forEach
// --- ×2 — коллизия канона + lambda.

/// Clean-room port: the tab-icon-changed handler
/// (`onTabIconChanged(tab, url = null)` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:104`, Q2991 — size 8 —
/// PUBLIC): the dispatchEvent leg (the CustomEvent construction —
/// the VERBATIM «ZenTabIconChanged» name rides the seam; the
/// bubbles/detail options host-side) + the «zen-essential» guard →
/// the setEssentialTabIcon delegation (Q2992 seam) — 2/3 legs
/// (probe b234_probe.js P1 witnesses). The `url = null` default is
/// host-side.
pub fn on_tab_icon_changed(
    tab: u64,
    url: Option<String>,
    dispatch_event: impl FnOnce(u64, &str),
    has_attribute: impl FnOnce(u64, &str) -> bool,
    set_essential_tab_icon: impl FnOnce(u64, Option<String>),
) {
    // JS: tab.dispatchEvent(new CustomEvent("ZenTabIconChanged",
    // { bubbles: true, detail: { tab } })); — the VERBATIM event
    // name through the seam (the event construction host-side).
    dispatch_event(tab, "ZenTabIconChanged");
    // JS: if (tab.hasAttribute("zen-essential")) {
    // this.setEssentialTabIcon(tab, url); } — the guard + the
    // Q2992 delegation (the url flows verbatim).
    if has_attribute(tab, "zen-essential") {
        set_essential_tab_icon(tab, url);
    }
}

/// Clean-room port: the tab-click handler
/// (`async _onTabClick(e)` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:171`, Q2998 — size 10 —
/// ASYNC — PRIVATE): the optional-chain closest read host-side
/// (`e.target?.closest("tab")` → the tab Option) + the
/// `button === 1 && tab` guard (the STRICT numeric equality + the
/// element TRUTHINESS — an element is never falsy) + the VERBATIM
/// pref key leg + the AWAIT onCloseTabShortcut delegation (Q3010
/// seam — s=130 unported; the options object flattened to the
/// closeIfPending bool) — 0/2 legs (probe b234_probe.js P2
/// witnesses). The async Promise wrapper is host-side (B224
/// sync-port convention). Leading-`_` dropped (B171).
pub fn on_tab_click(
    event: u64,
    button: u64,
    tab: Option<u64>,
    get_bool_pref: impl FnOnce(&str) -> bool,
    close_tab_shortcut: impl FnOnce(u64, u64, bool),
) {
    // JS: if (e.button === 1 && tab) { — the STRICT numeric
    // equality + the element TRUTHINESS guard.
    if button == 1 {
        if let Some(tab) = tab {
            // JS: closeIfPending: Services.prefs.getBoolPref(
            // "zen.pinned-tab-manager.wheel-close-if-pending") —
            // the VERBATIM pref key through the seam leg.
            let close_if_pending = get_bool_pref("zen.pinned-tab-manager.wheel-close-if-pending");
            // JS: await this.onCloseTabShortcut(e, tab, {...}); —
            // the Q3010 delegation (ORDERED await — host-side;
            // the options object flattened).
            close_tab_shortcut(event, tab, close_if_pending);
        }
    }
}

/// Clean-room port: the pin-changed-url resetter
/// (`resetPinChangedUrl(tab)` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:988`, Q3025 — size 8 —
/// PUBLIC): the «zen-pinned-changed» attribute guard + the
/// removeAttribute×2 + removeProperty trio (the VERBATIM literals
/// «zen-pinned-changed» / «had-zen-pinned-changed» /
/// «--zen-original-tab-icon» ride the port side) — 1/4 legs (probe
/// b234_probe.js P3 witnesses).
pub fn reset_pin_changed_url(
    tab: u64,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut remove_attribute: impl FnMut(u64, &str),
    remove_property: impl FnOnce(u64, &str),
) {
    // JS: if (!tab.hasAttribute("zen-pinned-changed")) { return; }
    if !has_attribute(tab, "zen-pinned-changed") {
        return;
    }
    // JS: tab.removeAttribute("zen-pinned-changed");
    remove_attribute(tab, "zen-pinned-changed");
    // JS: tab.removeAttribute("had-zen-pinned-changed");
    remove_attribute(tab, "had-zen-pinned-changed");
    // JS: tab.style.removeProperty("--zen-original-tab-icon");
    remove_property(tab, "--zen-original-tab-icon");
}

/// Clean-room port: the dragover-class remover
/// (`removeTabContainersDragoverClass(hideIndicator = true)` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:1025`, Q3027 — size 7 —
/// PUBLIC): the dragIndicator remove leg (the Q3028 getter result —
/// host-resolved) + the `_dragIndicator = null` state reset
/// (host-side — no leg; documented) + the hideIndicator guard →
/// the optional-chain removeAttribute(«open») arm (the VERBATIM
/// attribute) — 1/2 legs (probe b234_probe.js P4 witnesses). The
/// `hideIndicator = true` default is host-side.
pub fn remove_tab_containers_dragover_class(
    hide_indicator: bool,
    drag_indicator: u64,
    active_workspace_indicator: Option<u64>,
    remove: impl FnOnce(u64),
    remove_attribute: impl FnOnce(u64, &str),
) {
    // JS: this.dragIndicator.remove(); — the getter result flows
    // through the seam (the Q3028 lazy init host-resolved).
    remove(drag_indicator);
    // JS: this._dragIndicator = null; — the state reset is
    // host-side (the port carries no state; documented).
    // JS: if (hideIndicator) { gZenWorkspaces.activeWorkspaceIndicator
    // ?.removeAttribute("open"); } — the guard + the optional
    // chain (None = the chain short-circuits).
    if hide_indicator {
        if let Some(indicator) = active_workspace_indicator {
            remove_attribute(indicator, "open");
        }
    }
}

/// Clean-room port: the drag-indicator getter
/// (`get dragIndicator()` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:1033`, Q3028 — size 8 —
/// PUBLIC GETTER): the lazy-init ladder (the TRUTHINESS guard
/// `!this._dragIndicator` — an element is never falsy → the exact
/// Option mirror) + the createElement(«div») + setId(«zen-drag-
/// indicator») + appendChild(gNavToolbox) legs (the VERBATIM
/// literals ride the port side; the parent append host-side) —
/// 0/3 legs (probe b234_probe.js P5 witnesses). The cached element
/// flows back unchanged.
pub fn drag_indicator(
    existing: Option<u64>,
    create_element: impl FnOnce(&str) -> u64,
    set_id: impl FnOnce(u64, &str),
    append_child: impl FnOnce(u64),
) -> u64 {
    match existing {
        // JS: return this._dragIndicator; — the cached element.
        Some(element) => element,
        None => {
            // JS: this._dragIndicator = document.createElement("div");
            let element = create_element("div");
            // JS: this._dragIndicator.id = "zen-drag-indicator";
            set_id(element, "zen-drag-indicator");
            // JS: gNavToolbox.appendChild(this._dragIndicator); —
            // the parent (gNavToolbox) is host-side.
            append_child(element);
            element
        }
    }
}

/// Clean-room port: the tab-label-changed handler
/// (`onTabLabelChanged(tab)` —
/// `src/zen/tabs/ZenPinnedTabManager.mjs:1196`, Q3032 — size 5 —
/// PUBLIC): the SINGLE dispatchEvent leg (the CustomEvent
/// construction host-side; the VERBATIM «ZenTabLabelChanged» name
/// rides the seam) — ALWAYS 1 leg (probe b234_probe.js P6
/// witnesses).
pub fn on_tab_label_changed(tab: u64, dispatch_event: impl FnOnce(u64, &str)) {
    // JS: tab.dispatchEvent(new CustomEvent("ZenTabLabelChanged",
    // { bubbles: true, detail: { tab } })); — the VERBATIM event
    // name through the seam.
    dispatch_event(tab, "ZenTabLabelChanged");
}
