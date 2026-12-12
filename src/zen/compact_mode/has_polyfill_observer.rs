// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

pub const HAS_POLYFILL_ATTRIBUTES: [&str; 4] = [
    "panelopen",
    "open",
    "breakout-extend",
    "zen-floating-urlbar",
];
pub const ZEN_COMPACT_MODE_ACTIVE: &str = "zen-compact-mode-active";
pub const SIDEBAR_OBSERVER_SELECTOR: &str = ":where([panelopen], [open], [breakout-extend]):not(#urlbar[zen-floating-urlbar='true']):not(tab):not(.zen-compact-mode-ignore)";
pub const TOOLBAR_OBSERVER_SELECTOR: &str = ":where([panelopen], [open], #urlbar:focus-within, [breakout-extend]):not(.zen-compact-mode-ignore)";
pub const TOOLBAR_WRAPPER_ID: &str = "zen-appcontent-navbar-wrapper";

/// `ZenHasPolyfill.observeSelectorExistence` registration request; no observer is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectorExistenceObserver {
    pub selector: String,
    pub target: String,
    pub attribute: String,
    pub attributes: Vec<String>,
}

/// `sidebarObserverId` + `toolbarObserverId`; `connectObserver(toolbar)` requested.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HasPolyfillObservers {
    pub sidebar_observer: SelectorExistenceObserver,
    pub toolbar_observer: SelectorExistenceObserver,
    pub connect_toolbar_observer: bool,
}

/// Clean-room `addHasPolyfillObserver()`.
///
/// Original `ZenCompactMode.mjs` registers two `ZenHasPolyfill.observeSelectorExistence` observers
/// and `ZenHasPolyfill.connectObserver(toolbarObserverId)`; no `gNavToolbox`, `document`, `ZenHasPolyfill`, DOM.
/// No observer creation/id mutation/event callback, no unknown kind, no unsafe/FFI/command, no no-op.
#[must_use]
pub fn add_has_polyfill_observer(sidebar: &str, toolbar_wrapper: &str) -> HasPolyfillObservers {
    let attributes: Vec<String> = HAS_POLYFILL_ATTRIBUTES
        .iter()
        .map(|attribute| attribute.to_string())
        .collect();
    HasPolyfillObservers {
        sidebar_observer: SelectorExistenceObserver {
            selector: SIDEBAR_OBSERVER_SELECTOR.to_string(),
            target: sidebar.to_string(),
            attribute: ZEN_COMPACT_MODE_ACTIVE.to_string(),
            attributes: attributes.clone(),
        },
        toolbar_observer: SelectorExistenceObserver {
            selector: TOOLBAR_OBSERVER_SELECTOR.to_string(),
            target: toolbar_wrapper.to_string(),
            attribute: ZEN_COMPACT_MODE_ACTIVE.to_string(),
            attributes,
        },
        connect_toolbar_observer: true,
    }
}
