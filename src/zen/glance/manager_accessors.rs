// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! State accessors and the command-set dispatcher of the glance manager
//! (`src/zen/glance/ZenGlanceManager.mjs`; queue Q0972 `detachedBrowser`,
//! Q0975 `handleMainCommandSet`, Q0976 `currentBrowser`, Q0977
//! `currentTab`, Q0978 `currentParentTab`, Q0984/Q0985
//! `lastLinkClickData` (set/get pair), Q1006 `getFocusedTab`, Q1009
//! `getTabOrGlanceChild`, Q1181 `storeOriginalPosition` (write side)).
//!
//! Original observation: all units read manager host state (Q1181 is the
//! write side — see its unit doc) — the
//! `#detached` field (`:67` initial `null`, assigned the host object at
//! `:136-143`, reset at `:204`) and the `#glances` map keyed by glance id
//! (populated by `#registerGlance` at `:405-412` with
//! `{ tab: newTab, parentTab: currentTab, browser: newTab.linkedBrowser }`;
//! the id is tracked by `#currentGlanceID`, `:411`). The lookups
//! (`#glances.get(this.#currentGlanceID)`, `#detached?.browser`) are
//! precomputed host values injected as carriers — never fabricated or
//! recomputed (value/closure-injection precedent, B005-B012). The
//! `#`-prefixed getters are private class members, but the queue records
//! each as a position; they are modeled as free functions over the
//! injected carriers.
//!
//! Carrier note: `GlanceNode` is an opaque node handle — its `identity` tag
//! stands for JS reference identity of the underlying DOM node (Browser/Tab
//! elements); no node member is observed or modeled at these positions.
//! `null` and `undefined` fold into `None` — the carrier model draws no
//! null-vs-undefined distinction (recorded).
//!
//! `currentBrowser` queue note: the canonical name covers a second original
//! position Q0633 (`src/zen/common/modules/ZenCommonUtils.mjs:35`, a
//! `Services.wm.getMostRecentWindow("navigator:browser")` static getter —
//! a different shape, covered by canonical-name match; equivalence
//! unverified).

/// Opaque node handle for a glance-related DOM node (Browser/Tab element).
///
/// The `identity` tag stands for JS reference identity of the node (the
/// carriers pass nodes through without reading any member at these
/// positions). Model-level carrier: the tag is not an original member —
/// recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlanceNode {
    /// Model-level identity tag for the underlying node's reference
    /// identity (not an observed member; recorded).
    pub identity: u64,
}

/// The observed glance-map entry `{ tab, parentTab, browser }` — the sole
/// construction site `#registerGlance` (`ZenGlanceManager.mjs:406-410`)
/// always assigns all three members (`browser: newTab.linkedBrowser` at
/// `:409`); the members' own absence domain is unobserved at these
/// positions (recorded). Only the members read by the modeled units are
/// carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlanceEntry {
    /// Observed member `browser` (`:409`, `newTab.linkedBrowser`).
    pub browser: GlanceNode,
    /// Observed member `tab` (`:407`, `newTab`).
    pub tab: GlanceNode,
    /// Observed member `parentTab` (`:408`, `currentTab`).
    pub parent_tab: GlanceNode,
}

/// The observed `browser` member of the `#detached` host object
/// (`ZenGlanceManager.mjs:136-143` assigns `{ host, wrapper, browser,
/// startPoint, closing, resolveClosed }`; only `browser` is read by the
/// modeled unit — the other observed members are not fabricated here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DetachedGlanceHost {
    /// Observed member `browser` (`:139`; the detached host's browser).
    pub browser: GlanceNode,
}

/// Observed `closeGlance` argument `{ onTabClose: true }` at this position
/// (`ZenGlanceManager.mjs:251`). Only the observed member is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlanceCloseOptions {
    /// Observed member `onTabClose` (the literal `true` at this position).
    pub on_tab_close: bool,
}

/// Clean-room port: Detached glance browser (`detachedBrowser`, `ZenGlanceManager.mjs:69-71`, Q0972)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn detached_browser(host: Option<DetachedGlanceHost>) -> Option<GlanceNode> {
    host.map(|detached| detached.browser)
}

/// Clean-room port: Current glance browser (`currentBrowser`, `ZenGlanceManager.mjs:266-268`, Q0976)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn current_browser(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.browser)
}

/// Clean-room port: Current glance tab (`currentTab`, `ZenGlanceManager.mjs:275-277`, Q0977)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn current_tab(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.tab)
}

/// Clean-room port: Current glance parent tab (`currentParentTab`, `ZenGlanceManager.mjs:284-286`, Q0978)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn current_parent_tab(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.parent_tab)
}

/// Clean-room port: Command-set dispatcher (`handleMainCommandSet`, `ZenGlanceManager.mjs:245-259`, Q0975)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn handle_main_command_set(
    command_id: &str,
    detached: Option<DetachedGlanceHost>,
    close_detached_glance: impl FnOnce(),
    close_glance: impl FnOnce(GlanceCloseOptions),
    split_glance: impl FnOnce(),
) {
    match command_id {
        "cmd_zenGlanceClose" => {
            if detached.is_some() {
                close_detached_glance();
            } else {
                close_glance(GlanceCloseOptions { on_tab_close: true });
            }
        }
        "cmd_zenGlanceSplit" => {
            split_glance();
        }
        _ => {
            // No handler for this id: `commandHandlers[command.id]` is
            // undefined and `if (handler)` skips the call (observed).
        }
    }
}

/// Clean-room port: Focused glance tab (`getFocusedTab`, `ZenGlanceManager.mjs:2010-2012`, Q1006)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn get_focused_tab(entry: Option<GlanceEntry>, a_dir: f64) -> Option<GlanceNode> {
    if a_dir < 0.0 {
        entry.map(|glance| glance.parent_tab)
    } else {
        entry.map(|glance| glance.tab)
    }
}

/// Clean-room port: Tab or its glance child (`getTabOrGlanceChild`, `ZenGlanceManager.mjs:2084-2086`, Q1009)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn get_tab_or_glance_child(
    tab: Option<GlanceNode>,
    glance_tab_of: impl FnOnce(GlanceNode) -> Option<GlanceNode>,
) -> Option<GlanceNode> {
    tab.and_then(glance_tab_of).or(tab)
}

/// The observed member shape of the `#lastLinkClickData` initial field
/// value (`ZenGlanceManager.mjs:34`): `{ clientX: 0, clientY: 0, height: 0,
/// width: 0 }` — the sole observed construction site of the initial shape,
/// its members pinned at the observed zeros. The setter's payload domain
/// is any injected object (JSDoc `:500` — "@param {object} data - The link
/// click data"); members beyond the initial shape are unobserved at these
/// positions (recorded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkClickDataInitial {
    /// Observed member `clientX` (`:34`, zero).
    pub client_x: f64,
    /// Observed member `clientY` (`:34`, zero).
    pub client_y: f64,
    /// Observed member `height` (`:34`, zero).
    pub height: f64,
    /// Observed member `width` (`:34`, zero).
    pub width: f64,
}

/// The payload of the `#lastLinkClickData` field (host-state carrier
/// member).
///
/// Observed domain split: the field's initial value is the pinned-shape
/// object at `:34`; setter writes carry an injected payload — the observed
/// writers pass data through (`ZenContentHandlerParent.sys.mjs:51` —
/// `message.data` from an IPC handler; `ZenShareManager.mjs:677` — `data`).
/// The modeled units are pure store/load and read no members of either
/// variant, so the injected side is carried as an opaque identity handle
/// (a model-level tag — not an observed member; recorded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkClickDataPayload {
    /// The initial field value (`:34`), members pinned at the observed
    /// zeros.
    Initial(LinkClickDataInitial),
    /// An injected payload from a setter write (identity handle).
    Injected(u64),
}

/// Host-state carrier for the `#lastLinkClickData` field (`:34` initial,
/// written at `:503`, read at `:512`; the observed consumer spreads the
/// answer at `:576-581` — it fills missing `height`/`width` of the glance
/// data). The field is never nullish: the initial object at `:34`, and
/// the setter assigns the injected payload (`null`/`undefined` do not
/// arise at these positions — recorded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LastLinkClickDataStore {
    /// The current field value (host state).
    pub value: LinkClickDataPayload,
}

impl LastLinkClickDataStore {
    /// Construct the carrier with the observed initial field value (`:34`).
    #[must_use]
    pub fn new() -> Self {
        Self {
            value: LinkClickDataPayload::Initial(LinkClickDataInitial {
                client_x: 0.0,
                client_y: 0.0,
                height: 0.0,
                width: 0.0,
            }),
        }
    }
}

impl Default for LastLinkClickDataStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Clean-room port: Set the last link click data (`set lastLinkClickData(data)`, `ZenGlanceManager.mjs:502-504`, Q0984)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn set_last_link_click_data(store: &mut LastLinkClickDataStore, data: LinkClickDataPayload) {
    store.value = data;
}

/// Clean-room port: Get the last link click data (`get lastLinkClickData()`, `ZenGlanceManager.mjs:511-513`, Q0985)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn last_link_click_data(store: &LastLinkClickDataStore) -> LinkClickDataPayload {
    store.value
}

// --- Q1181: storeOriginalPosition (ZenGlanceManager.mjs:696) ---

/// Opaque handle for the glance's stored original-position value object —
/// carrier for `storeOriginalPosition`.
///
/// Original observation: the stored value is a fresh object literal
/// `{ top, left, width, height }` built by the caller
/// `#setupGlancePositioning` (`:687`); the reader side
/// `#createClosingDataFromOriginalPosition` (`:1338-1344`) parses the
/// members with `parseFloat(...) || 0` (`:1341-1344`). The store unit
/// reads no member of the value — it assigns the whole object — so the
/// member set is not modeled at this position (GlanceNode carrier
/// precedent — recorded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlanceOriginalPosition {
    /// Model-level distinguisher tag for the stored value object (not an
    /// observed member — recorded; the GlanceNode tag precedent).
    pub identity: u64,
}

/// Mutable carrier for the glance-map entry's `originalPosition` member —
/// the assignment target of `storeOriginalPosition`.
///
/// Original observation: the entry is created by `#registerGlance`
/// (`:406-410`) with `{ tab, parentTab, browser }` — `originalPosition`
/// is not assigned there; the member first appears through this store
/// (`:697`). The pre-store absence domain is unobserved at the
/// construction site — modeled as `Option`, recorded (no
/// null-vs-undefined distinction; the carrier-note precedent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlancePositionRecord {
    /// The `originalPosition` member (`:697`); `None` models the
    /// pre-store absence.
    pub original_position: Option<GlanceOriginalPosition>,
}

/// Typed error for the store's throw side (the B007 error-channel
/// precedent).
///
/// Original observation: `#storeOriginalPosition` dereferences the map
/// lookup result directly at `:697` (no `?.` guard): a missed
/// `#glances.get(this.#currentGlanceID)` yields `undefined`, and the
/// property assignment throws a `TypeError`. The engine-generated message
/// is not observed in source — not fabricated here (recorded; the
/// `set_data` typed-error precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreOriginalPositionError;

/// Clean-room port: Store the glance's original position (`storeOriginalPosition`, `ZenGlanceManager.mjs:696-698`, Q1181)
/// details: archive/FUNCTIONS_modules_B035.md.
pub fn store_original_position(
    entry: Option<&mut GlancePositionRecord>,
    position: GlanceOriginalPosition,
) -> Result<(), StoreOriginalPositionError> {
    match entry {
        Some(record) => {
            record.original_position = Some(position);
            Ok(())
        }
        None => Err(StoreOriginalPositionError),
    }
}
