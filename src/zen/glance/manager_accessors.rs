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

/// Detached glance browser (`detachedBrowser`,
/// `ZenGlanceManager.mjs:69-71`, Q0972).
///
/// `get detachedBrowser() { return this.#detached?.browser ?? null; }` —
/// the optional-chain read of the `browser` member of the detached host
/// object, coalesced to `null`. `#detached` is `null` (`:67`) until
/// `openDetachedGlance` assigns the host object (`:136-143`) and is reset
/// at `:204`. The `?? null` coalesces `undefined` to `null`; both fold
/// into `None` here (the carrier model draws no null-vs-undefined
/// distinction — recorded). The host carrier is the injected precomputed
/// `#detached` value (host state, never fabricated).
#[must_use]
pub fn detached_browser(host: Option<DetachedGlanceHost>) -> Option<GlanceNode> {
    host.map(|detached| detached.browser)
}

/// Current glance browser (`currentBrowser`,
/// `ZenGlanceManager.mjs:266-268`, Q0976).
///
/// `get #currentBrowser() { return this.#glances.get(this.#currentGlanceID)?.browser; }`
/// — a private getter (queue position per the audit): the `browser` member
/// of the entry the map lookup yielded. The lookup (keyed by
/// `#currentGlanceID`, `:411`) is host state, precomputed at injection:
/// the entry or `undefined` maps to the `Option` carrier. JSDoc `:264`:
/// "@returns {Browser} The current browser or null". Queue note: the
/// canonical name also covers Q0633 (`ZenCommonUtils.mjs:35`, a
/// `Services.wm` static getter — name-matched, equivalence unverified).
#[must_use]
pub fn current_browser(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.browser)
}

/// Current glance tab (`currentTab`, `ZenGlanceManager.mjs:275-277`,
/// Q0977).
///
/// `get #currentTab() { return this.#glances.get(this.#currentGlanceID)?.tab; }`
/// — the private getter's `tab` member selection (see `current_browser`
/// for the shared lookup/injection model). JSDoc `:273`: "@returns {Tab}
/// The current tab or null".
#[must_use]
pub fn current_tab(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.tab)
}

/// Current glance parent tab (`currentParentTab`,
/// `ZenGlanceManager.mjs:284-286`, Q0978).
///
/// `get #currentParentTab() { return this.#glances.get(this.#currentGlanceID)?.parentTab; }`
/// — the private getter's `parentTab` member selection (see
/// `current_browser` for the shared lookup/injection model). JSDoc
/// `:282`: "@returns {Tab} The parent tab or null".
#[must_use]
pub fn current_parent_tab(entry: Option<GlanceEntry>) -> Option<GlanceNode> {
    entry.map(|glance| glance.parent_tab)
}

/// Command-set dispatcher (`handleMainCommandSet`,
/// `ZenGlanceManager.mjs:245-259`, Q0975).
///
/// Observed body: `const command = event.target;` then a `commandHandlers`
/// map with two fixed keys — `cmd_zenGlanceClose` (the `this.#detached`
/// truthiness selects `this.closeDetachedGlance()` vs `this.closeGlance({
/// onTabClose: true })`) and `cmd_zenGlanceSplit` (`this.splitGlance()`);
/// `const handler = commandHandlers[command.id];` then `if (handler) {
/// handler(); }`. The command element's `id` is the injected computed
/// `&str` (`event.target` — host state); the three manager methods are
/// injected as `impl FnOnce` closures (closure-injection precedent). The
/// `#detached` truthiness (`null` falsy, the `:136` object truthy; the
/// field is only ever `null` or that object shape — observed at `:67`,
/// `:136`, `:204`) is the `Option<DetachedGlanceHost>` carrier. An unknown
/// id yields no handler and no call (`if (handler)` — observed). What
/// `event.target` can be beyond a command element is unobserved at this
/// position (recorded). No DOM, no FFI, no command execution, no panic.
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

/// Focused glance tab (`getFocusedTab`, `ZenGlanceManager.mjs:2010-2012`,
/// Q1006).
///
/// Original observation: `getFocusedTab(aDir) { return aDir < 0 ?
/// this.#currentParentTab : this.#currentTab; }` — the ternary selects
/// between the two private `#`-getter answers (Q0977/Q0978 — the same
/// `#glances` map lookup projected to `parentTab` vs `tab`). Both getters
/// are pure projections of the injected entry carrier (the host state,
/// precomputed at injection — the family model above), so the unit models
/// the selection only: no lookup recomputation, and only the selected
/// branch's projection applies (the getters are side-effect-free reads —
/// the lazy-vs-eager fold is observationally exact, recorded). `aDir` is
/// a JS number (JSDoc `:2007`: "-1 for parent, 1 for current"; the
/// observed call site `tabbox-js.patch:73` forwards the
/// `advanceSelectedTab` direction) — `f64` is the exact JS number fold,
/// and `a_dir < 0.0` matches the original `<` comparison over the whole
/// domain (`±0.0` → false → the current side; `NaN` → false → the current
/// side — both exact). The entry's members are distinct node handles; no
/// other member is read. Observed consumer: `tabbox-js.patch:73`
/// (`startTab = gZenGlanceManager.getFocusedTab(aDir) ||
/// this.selectedItem;` — the `||` fallback is consumer-side, a separate
/// position). No DOM, no FFI, no panic.
#[must_use]
pub fn get_focused_tab(entry: Option<GlanceEntry>, a_dir: f64) -> Option<GlanceNode> {
    if a_dir < 0.0 {
        entry.map(|glance| glance.parent_tab)
    } else {
        entry.map(|glance| glance.tab)
    }
}

/// Tab or its glance child (`getTabOrGlanceChild`,
/// `ZenGlanceManager.mjs:2084-2086`, Q1009).
///
/// Original observation: `getTabOrGlanceChild(tab) { return tab?.glanceTab
/// || tab; }` — the `?.` guard short-circuits on a nullish `tab` (no
/// member read; the answer stays nullish), otherwise the `glanceTab`
/// member is read and `||` falls back to `tab` when the member's answer
/// is falsy. The member is the patched `Tab` getter (`tab-mjs.patch:173-175`:
/// `get glanceTab() { return this.querySelector("tab[zen-glance-tab]");
/// }` — the `querySelector` answer domain is `Element | null`), so `None`
/// folds exactly the falsy side (`null`/`undefined`); an element is always
/// truthy — the fold is exact, no over-folding (recorded). The member read
/// is a host computation over the tab receiver — injected as `impl FnOnce`
/// over the receiver (the `icon` Q0890 explicit-receiver precedent); it
/// fires only for a non-nullish `tab` (the short-circuit is observable).
/// The JSDoc `:2081`: "@returns {Tab} The tab or its child". Observed
/// consumer: `tabbox-js.patch:51` (`val =
/// window.gZenGlanceManager?.getTabOrGlanceChild(val) || val;` — the
/// second `||` is consumer-side). No DOM, no FFI, no panic.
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

/// Set the last link click data (`set lastLinkClickData(data)`,
/// `ZenGlanceManager.mjs:502-504`, Q0984).
///
/// Observed body: `this.#lastLinkClickData = data;` — a pure store of the
/// injected payload into the host field. JSDoc `:497-501`: "@param {object}
/// data - The link click data". Observed writers:
/// `ZenContentHandlerParent.sys.mjs:51` (`window.gZenGlanceManager
/// .lastLinkClickData = message.data;`) and `ZenShareManager.mjs:677`. No
/// read, no guard, no side effect beyond the field write. Queue note: the
/// canonical name covers both positions Q0984 (this setter) and Q0985 (the
/// getter — `last_link_click_data`). No DOM, no FFI, no panic.
pub fn set_last_link_click_data(store: &mut LastLinkClickDataStore, data: LinkClickDataPayload) {
    store.value = data;
}

/// Get the last link click data (`get lastLinkClickData()`,
/// `ZenGlanceManager.mjs:511-513`, Q0985).
///
/// Observed body: `return this.#lastLinkClickData;` — a pure load of the
/// host field. JSDoc `:506-510`: "@returns {object} The last link click
/// data". The field is never nullish (the initial object at `:34`; the
/// setter assigns the injected payload), so the answer is the payload
/// itself — not an `Option`. Observed consumer: `:576-581` — when the
/// incoming glance data lacks `height`/`width`, the spread
/// `...this.lastLinkClickData` fills them in (a consumer-side position;
/// the spread semantics are not modeled here). Queue note: the canonical
/// name covers both positions — Q0984 (the setter —
/// `set_last_link_click_data`) and Q0985 (this getter). No DOM, no FFI,
/// no panic.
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

/// Store the glance's original position (`storeOriginalPosition`,
/// `ZenGlanceManager.mjs:696-698`, Q1181).
///
/// Original observation:
/// ```js
/// #storeOriginalPosition(position) {
///   this.#glances.get(this.#currentGlanceID).originalPosition = position;
/// }
/// ```
/// A private method (queue position per the audit) — the write side of
/// the `#glances` map member `originalPosition`; JSDoc `:691-695`:
/// "Store the original position for later restoration". The lookup
/// (keyed by `#currentGlanceID`, `:411`) is host state, precomputed at
/// injection — the entry or `undefined` maps to the `Option` carrier
/// (the `current_browser` lookup/injection model, read side). The hit
/// side assigns the value object; the miss side is the observed
/// `TypeError` channel, encoded `Err` — the unit never panics.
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
