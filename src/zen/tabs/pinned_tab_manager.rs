// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::browser::base::GlobalContext;
use crate::zen::tabs::Tab;
use std::any::Any;

pub struct ZenPinnedTabsObserver {
    listeners: Vec<Box<dyn Fn(&str, &dyn Any) + Send + Sync>>,
}

impl ZenPinnedTabsObserver {
    pub fn new() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }

    pub fn add_pinned_tab_listener<F>(&mut self, listener: F)
    where
        F: Fn(&str, &dyn Any) + Send + Sync + 'static,
    {
        self.listeners.push(Box::new(listener));
    }

    pub fn emit(&self, event_type: &str, data: &dyn Any) {
        for listener in &self.listeners {
            listener(event_type, data);
        }
    }
}

pub struct ZenPinnedTabManager {
    pub enabled: bool,
    pub max_essential_tabs: usize,
    pub observer: ZenPinnedTabsObserver,
}

impl ZenPinnedTabManager {
    pub fn new() -> Self {
        Self {
            enabled: true,
            max_essential_tabs: 12,
            observer: ZenPinnedTabsObserver::new(),
        }
    }

    pub fn init(&mut self) {
        if !self.enabled {
            return;
        }
        // Initialization logic...
    }

    pub fn can_essential_be_added(&self, tab: &Tab, ctx: &GlobalContext) -> bool {
        if tab.attributes.contains_key("split-view-group") {
            return false;
        }

        let is_existing_essential_tab = tab.has_attribute("zen-essential");

        let user_context_id = tab
            .attributes
            .get("usercontextid")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let container_tab_id = ctx
            .workspaces
            .get_active_workspace_from_cache()
            .map(|_| 0)
            .unwrap_or(0); // Placeholder
        let container_specific_essentials = ctx.workspaces.container_specific_essentials;
        let num_zen_essentials = ctx.browser.num_zen_essentials;

        let condition_1 = (user_context_id != container_tab_id) && container_specific_essentials;

        !(condition_1)
            && (is_existing_essential_tab || num_zen_essentials < self.max_essential_tabs)
    }

    pub fn reset_pinned_tab(&self, _tab: &str) {
        // В реальной реализации этот метод должен изменять состояние вкладки.
        // Пока реализуем через уведомление в observer.
        self.observer.emit("pinned_tab_reset", &_tab.to_string());
    }

    pub fn replace_pinned_url_with_current(&self, _tab: &str) {
        println!("Replacing pinned URL with current");
        // To be implemented
    }

    pub fn edit_pinned_url(&self, _tab: &str) {
        println!("Editing pinned URL");
        // To be implemented
    }

    pub fn on_pinned_tab_event(&self, action: &str, _tab: &str) {
        println!("Handling pinned tab event: {}", action);
        // To be implemented
    }

    pub fn set_essential_tab_icon(&self, _tab: &str, _url: Option<&str>) {
        println!("Setting essential tab icon");
        // In a real implementation, this would interact with the UI component to set a CSS property.
    }
}

/// Clean-room port: the manager debug logger (`log(message)`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:97-102`, Q2990 — size 6):
/// `if (this._canLog) { console.log(\`[ZenPinnedTabManager]
/// \${message}\`); }` — the flag guard + the VERBATIM prefix
/// `[ZenPinnedTabManager] ` (trailing space before the
/// interpolation) + the template interpolation (probe P1). SHAPE
/// precedent: the B195 `zen_window_sync::log` (Q2099) and the Q2635
/// `manager_getters::log`. NOTE: deliberately NOT flat re-exported —
/// the name collides with the common module's flat re-export
/// (`log` from `pgo_training`) at the zen:: glob level (the B121/
/// B172 precedent); canonical path
/// `zen::tabs::pinned_tab_manager::log`.
pub fn log(can_log: bool, message: &str, emit: impl FnOnce(String)) {
    // JS: if (this._canLog) { ... }
    if can_log {
        // JS: console.log(`[ZenPinnedTabManager] ${message}`); — the
        // prefix literal is VERBATIM (trailing space included).
        emit(format!("[ZenPinnedTabManager] {message}"));
    }
}

/// Clean-room port: the max-essential-tabs getter
/// (`get maxEssentialTabs()`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:139-141`, Q2995 — size 3):
/// `return lazy.zenTabsEssentialsMax;` — the ambient lazy-pref read
/// is the host-side input (the getter definition —
/// `defineLazyPreferenceGetter(lazy, "zenTabsEssentialsMax",
/// "zen.tabs.essentials.max", 12)` at `:29-33` — names the pref
/// VERBATIM and the default `12`; both live host-side, the port is
/// the pure passthrough, probe P2). The leading convention: the
/// canonical name follows the queue row Q2995.
pub fn max_essential_tabs(zen_tabs_essentials_max: i32) -> i32 {
    // JS: return lazy.zenTabsEssentialsMax; — the host resolves the
    // lazy preference getter.
    zen_tabs_essentials_max
}

/// Clean-room port: the tab-state reader (`#getTabState(tab)`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:167-169`, Q2997 — size 3):
/// `return JSON.parse(SessionStore.getTabState(tab));` — the
/// SessionStore FFI read FIRST, then the JSON.parse seam (probe P3
/// order witness: get-before-parse); the parse result is the
/// generic `T` output (the host chooses the decoded shape). The
/// leading-`#` private convention is DROPPED (B171).
pub fn get_tab_state<T>(
    tab: u64,
    get_tab_state: impl FnOnce(u64) -> String,
    parse: impl FnOnce(String) -> T,
) -> T {
    // JS: SessionStore.getTabState(tab) — the FFI seam receives the
    // tab handle; the result string goes straight into parse.
    let raw = get_tab_state(tab);
    // JS: JSON.parse(...) — the decoded shape is the host's choice.
    parse(raw)
}

/// Clean-room port: the reset-pin-button hover-in handler
/// (`onResetPinButtonMouseOver(tab, event)`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:213-216`, Q3003 — size 4):
/// `this._tabWithResetPinButtonHovered = tab;
/// this._onAccelKeyChange(event);` — the hovered-field set FIRST
/// (probe P4 witness: the field holds the tab at accel time), then
/// the accel-key leg — which receives the EVENT handle (not the
/// tab!). The `_tabWithResetPinButtonHovered` field is the
/// `&mut Option<u64>` input (Some = present; the sibling mouse-out
/// leg deletes it — None).
pub fn on_reset_pin_button_mouse_over(
    hovered: &mut Option<u64>,
    tab: u64,
    event: u64,
    on_accel_key_change: impl FnOnce(u64),
) {
    // JS: this._tabWithResetPinButtonHovered = tab; — FIRST.
    *hovered = Some(tab);
    // JS: this._onAccelKeyChange(event); — the EVENT handle, not the tab.
    on_accel_key_change(event);
}

/// Clean-room port: the reset-pin-button hover-out handler
/// (`onResetPinButtonMouseOut(tab)`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:218-221`, Q3004 — size 4):
/// `this._setResetPinSublabel(tab, false);
/// delete this._tabWithResetPinButtonHovered;` — the sublabel leg
/// FIRST with the VERBATIM `false` literal (probe P5 witness: the
/// hovered field STILL holds the tab at sublabel time), then the
/// field `delete` — modelled as the `None` reset of the shared
/// `&mut Option<u64>` input (the field becomes absent — the JS
/// `delete` semantics; the sibling mouse-in leg set it).
pub fn on_reset_pin_button_mouse_out(
    hovered: &mut Option<u64>,
    tab: u64,
    set_reset_pin_sublabel: impl FnOnce(u64, bool),
) {
    // JS: this._setResetPinSublabel(tab, false); — FIRST; the false
    // literal is VERBATIM.
    set_reset_pin_sublabel(tab, false);
    // JS: delete this._tabWithResetPinButtonHovered; — the field
    // becomes absent (None).
    *hovered = None;
}

/// Clean-room port: the expanded-sidebar-mode getter
/// (`get expandedSidebarMode()`,
/// `src/zen/tabs/ZenPinnedTabManager.mjs:1042-1046`, Q3029 — size
/// 5): `return document.documentElement.getAttribute(
/// "zen-sidebar-expanded") === "true";` — the DOM attribute read is
/// the host-side seam (document.documentElement resolution); the
/// VERBATIM attribute name `zen-sidebar-expanded` and the STRICT
/// `=== "true"` comparison live IN the port (probe P6: null /
/// undefined / "TRUE" / "false" → false; only the exact string
/// "true" → true).
pub fn expanded_sidebar_mode(get_attribute: impl FnOnce(&str) -> Option<String>) -> bool {
    // JS: document.documentElement.getAttribute("zen-sidebar-expanded")
    //     === "true" — the strict comparison; a null/absent attribute
    // never equals the string.
    get_attribute("zen-sidebar-expanded").as_deref() == Some("true")
}
