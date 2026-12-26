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

/// Clean-room `addHasPolyfillObserver()`. Original `ZenCompactMode.mjs` registers two `ZenHasPolyfill.observeSelectorExistence` observers
/// details: FUNCTIONS.md (add_has_polyfill_observer).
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

// --- B226: the ZenHasPolyfill registry pair (Q0745 + Q0746) ---
// The two registry-half methods of `nsHasPolyfill`
// (`src/zen/common/modules/ZenHasPolyfill.mjs`), source-adjacent
// (`disconnectObserver` :68 THEN `connectObserver` :75 — the
// disconnect half is DEFINED FIRST in the original); both operate on
// the `this.observers` registry — host state, consumed here as a
// slice input (the host snapshot; the tabbox_children / flush-holder
// precedents). The id predicates (`o => o.id === observerId`) are
// single equality comparisons — they fold into PORT-SIDE data
// comparison (NO host lambda); the only seams are the two
// MutationObserver calls (disconnect / observe) — DOM internals are
// not fabricated (the opaque-carrier precedent).

/// Opaque carrier for the observed `MutationObserver` handle (the
/// `observer.observer` member of a registry entry). The payload is a
/// HOST tag (the registry id or any host-chosen u64) — the port NEVER
/// inspects the payload (opaque pass-through; the witnesses compare
/// the tags). Precedent: the CloseToken/NewTabEvent carriers, with
/// the payload addition for registry-identity witnesses (probe D1/D3,
/// C5/C7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolyfillObserverHandle(pub u64);

/// Opaque carrier for the observed element handle (the `element`
/// member — the `observe()` target). The payload is a HOST tag; the
/// port never inspects it (probe C6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolyfillElementHandle(pub u64);

/// A runtime registry entry — one `this.observers` array element of
/// `nsHasPolyfill` (the `{id, observer, element, attributeFilter}`
/// shape of the `observeSelectorExistence` push, :59-64). The
/// registration-REQUEST shape (`SelectorExistenceObserver` above) is
/// a DIFFERENT structure — this is the RUNTIME entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolyfillObserverRecord {
    pub id: u64,
    pub observer: PolyfillObserverHandle,
    pub element: PolyfillElementHandle,
    pub attribute_filter: Vec<String>,
}

/// The `observer.observe()` options literal — PORT-SIDE data
/// (the three booleans VERBATIM true; the `attributeFilter` leg is
/// the ternary result: empty array -> None = undefined, probe C3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObserveOptions {
    pub child_list: bool,
    pub subtree: bool,
    pub attributes: bool,
    pub attribute_filter: Option<Vec<String>>,
}

/// Clean-room `disconnectObserver(observerId)`. Original
/// `src/zen/common/modules/ZenHasPolyfill.mjs:68-73` (Q0745 — size
/// 6): the registry's disconnect half. The lookup:
/// `findIndex(o => o.id === observerId)` — STRICT equality (the
/// predicate folds into port-side `==` on u64; a cross-type JS
/// comparison cannot arise in the typed domain — probe D7 pins the
/// JS strictness oracle). The guard is STRICT `index !== -1` — NOT
/// truthiness: a match at index 0 FIRES (0 is falsy in JS, the
/// guard is strict — probe D5); duplicates: findIndex takes the
/// FIRST (probe D3); absent: the leg is NOT called (probe D2/D4).
/// The found entry's observer handle rides to the disconnect leg
/// (the `this.observers[index].observer.disconnect()` reach — probe
/// D1). Probe b226_probe.js D1-D7.
pub fn disconnect_observer(
    records: &[PolyfillObserverRecord],
    observer_id: u64,
    disconnect: impl FnOnce(&PolyfillObserverHandle),
) {
    // JS: const index = this.observers.findIndex(o => o.id === observerId);
    // — the id predicate is a single equality: port-side comparison.
    let index = records.iter().position(|record| record.id == observer_id);
    // JS: if (index !== -1) { this.observers[index].observer.disconnect(); }
    // — the STRICT guard (index 0 FIRES, probe D5); the reach goes
    // through the found entry (the handle identity — probe D1).
    if let Some(i) = index {
        disconnect(&records[i].observer);
    }
}

/// Clean-room `connectObserver(observerId)`. Original
/// `src/zen/common/modules/ZenHasPolyfill.mjs:75-87` (Q0746 — size
/// 13): the registry's connect half. The lookup:
/// `find(o => o.id === observerId)` — FIRST match wins on duplicates
/// (probe C5); the guard is the presence of the found entry (absent
/// -> the leg is NOT called, probe C2). The options literal is
/// PORT-SIDE VERBATIM: childList/subtree/attributes all true; the
/// `attributeFilter` leg is the ternary `length ? filter :
/// undefined` — an EMPTY array maps to undefined = None (NOT to an
/// empty array — probe C3), a NON-EMPTY array rides by content
/// (probe C4). The leg is RECEIVER-FIRST — it mirrors
/// `observer.observer.observe(observer.element, OPTIONS)` (the
/// record's observer is the receiver, the record's element the
/// target — probes C6/C7). Probe b226_probe.js C1-C8.
pub fn connect_observer(
    records: &[PolyfillObserverRecord],
    observer_id: u64,
    observe: impl FnOnce(&PolyfillObserverHandle, &PolyfillElementHandle, &ObserveOptions),
) {
    // JS: const observer = this.observers.find(o => o.id === observerId);
    // — the id predicate folds into port-side comparison; find = FIRST.
    let found = records.iter().find(|record| record.id == observer_id);
    // JS: if (observer) { observer.observer.observe(observer.element,
    //       { childList: true, subtree: true, attributes: true,
    //         attributeFilter: observer.attributeFilter.length
    //           ? observer.attributeFilter : undefined }); }
    if let Some(record) = found {
        // JS: attributeFilter: observer.attributeFilter.length
        //       ? observer.attributeFilter : undefined — the EMPTY
        //       array maps to undefined (probe C3); non-empty rides
        //       by content (probe C4).
        let attribute_filter = if record.attribute_filter.is_empty() {
            None
        } else {
            Some(record.attribute_filter.clone())
        };
        let options = ObserveOptions {
            child_list: true,
            subtree: true,
            attributes: true,
            attribute_filter,
        };
        observe(&record.observer, &record.element, &options);
    }
}
