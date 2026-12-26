// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::sync::Arc;

pub struct ZenWindowSync {
    // Mocked fields
    swaped_tabs_entries_for_wc: HashMap<String, String>,
}

impl ZenWindowSync {
    pub fn new() -> Self {
        Self {
            swaped_tabs_entries_for_wc: HashMap::new(),
        }
    }

    pub fn on_window_close_and_browser_flushed(&self, browsers: Vec<String>) {
        // Mocked
    }

    pub fn on_tab_group_removed(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_group_moved(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_group_update(&self, _event: &str) {
        // Mocked
    }

    pub fn on_tab_ungrouped(&self) {
        // Mocked
    }

    pub fn on_zen_tab_removed_from_split(&self, _event: &str) {
        // Mocked
    }

    pub fn on_zen_split_view_tabs_split(&self, _event: &str) {
        // Mocked
    }
}

/// Clean-room port of the private `browserWindowsList` getter (`ZenWindowSync.sys.mjs:165-167`, Q2095)
/// details: archive/FUNCTIONS_modules_B056.md.
#[must_use]
pub fn browser_windows_list<T>(source: impl IntoIterator<Item = T>) -> Vec<T> {
    source.into_iter().collect()
}

/// Clean-room port of the `removeSyncHandler` method (`ZenWindowSync.sys.mjs:464-466`, Q2109)
/// details: archive/FUNCTIONS_modules_B056.md.
pub fn remove_sync_handler<T: ?Sized>(a_handler: &T, delete: impl FnOnce(&T)) {
    delete(a_handler)
}

/// Clean-room port of the `on_TabAddedToEssentials` method (`ZenWindowSync.sys.mjs:1571-1573`, Q2151)
/// details: archive/FUNCTIONS_modules_B057.md.
#[must_use]
pub fn on_tab_added_to_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}

/// Clean-room port of the `on_TabRemovedFromEssentials` method (`ZenWindowSync.sys.mjs:1575-1577`, Q2152)
/// details: archive/FUNCTIONS_modules_B057.md.
#[must_use]
pub fn on_tab_removed_from_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R {
    on_tab_move(a_event)
}

// --- B195: the sync-infrastructure family (ZenWindowSync.sys.mjs
// --- :172/:179/:189/:199/:338/:374/:452) — Q2096/Q2097/Q2098/
// --- Q2099/Q2103/Q2105/Q2108 (size 6/9/9/6/8/7/6). Probe:
// --- b195_probe.js (Node v24).

/// Clean-room port: the first-synced-window getter
/// (`get firstSyncedWindow()`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:172-177`, Q2096 —
/// size 6): `for (let window of this.#browserWindows) { return
/// window; } return null;` — the FIRST yielded window or null
/// (probe P1: order preserved; empty → None). `#browserWindows`
/// (:148) is a CUSTOM iterable — a generator over
/// `lazy.BrowserWindowTracker.orderedWindows` with the
/// getWindowId/!closed/!privateWindowOrDisabled filter; the
/// generator and its ambient reads are HOST-side — the port
/// receives the yielded windows as a slice. Generic T (the
/// `browser_windows_list` Q2095 file precedent).
#[must_use]
pub fn first_synced_window<T>(browser_windows: &[T]) -> Option<&T> {
    // JS: for (let window of this.#browserWindows) {
    //       return window;
    //     }
    // JS: return null;
    // the loop returns the FIRST element or falls through — the
    // slice's first() is the exact model.
    browser_windows.first()
}

/// Clean-room port: the sync bootstrap
/// (`init()`, `src/zen/sessionstore/ZenWindowSync.sys.mjs:179-187`,
/// Q2097 — size 9): the GUARD + set + OBSERVING loop — `if
/// (this.#initialized) { return; } this.#initialized = true; for
/// (let topic of OBSERVING) { Services.obs.addObserver(this,
/// topic); }`. The `#initialized` field (:86 — `= false`) is the
/// `&mut bool` input; the flag is set BEFORE the loop (probe P2
/// witness: the observer seam sees the flag true). OBSERVING
/// (:46-49) — the VERBATIM topic list IN the port, in order
/// (the B115/B118 literal precedent); `Services.obs` and the
/// `this` observer argument are the host-side seam (named after
/// the call). The sibling `uninit` (Q2098) mirrors the shape.
pub fn init(initialized: &mut bool, mut add_observer: impl FnMut(&str)) {
    // JS: if (this.#initialized) {
    //       return;
    //     }
    if *initialized {
        return;
    }
    // JS: this.#initialized = true;
    *initialized = true;
    // JS: for (let topic of OBSERVING) {
    //       Services.obs.addObserver(this, topic);
    //     }
    for topic in [
        "browser-window-before-show",
        "sessionstore-windows-restored",
    ] {
        add_observer(topic);
    }
}

/// Clean-room port: the sync teardown
/// (`uninit()`, `src/zen/sessionstore/ZenWindowSync.sys.mjs:189-197`,
/// Q2098 — size 9): the GUARD + clear + OBSERVING loop mirror of
/// Q2097 — `if (!this.#initialized) { return; } this.#initialized
/// = false; for (let topic of OBSERVING) { Services.obs
/// .removeObserver(this, topic); }`. The same OBSERVING VERBATIM
/// list in the same order; the flag is cleared BEFORE the loop
/// (probe P2 witness); the remove leg is the seam (named after
/// the call).
pub fn uninit(initialized: &mut bool, mut remove_observer: impl FnMut(&str)) {
    // JS: if (!this.#initialized) {
    //       return;
    //     }
    if !*initialized {
        return;
    }
    // JS: this.#initialized = false;
    *initialized = false;
    // JS: for (let topic of OBSERVING) {
    //       Services.obs.removeObserver(this, topic);
    //     }
    for topic in [
        "browser-window-before-show",
        "sessionstore-windows-restored",
    ] {
        remove_observer(topic);
    }
}

/// Clean-room port: the debug logger
/// (`log(...args)`, `src/zen/sessionstore/ZenWindowSync.sys.mjs
/// :199-204`, Q2099 — size 6): `if (lazy.gShouldLog) {
/// console.debug("ZenWindowSync:", ...args); }` — the flag guard,
/// the VERBATIM prefix `ZenWindowSync:` (trailing colon) and the
/// SPREAD args in order (probe P3: disabled → silence; empty
/// args → prefix only). The `lazy.gShouldLog` ambient getter read
/// is the host-side bool input; the console is the emit seam.
/// SHAPE precedent: the Q2635 `manager_getters::log` (same
/// guard+prefix+spread structure). NOTE: deliberately NOT flat
/// re-exported — the name collides with the common module's flat
/// re-export (`log` from `pgo_training`) at the zen:: glob level
/// (the B121/B172 precedent); canonical path
/// `zen::sessionstore::zen_window_sync::log`.
pub fn log(g_should_log: bool, args: &[&str], emit: impl FnOnce(Vec<String>)) {
    // JS: if (lazy.gShouldLog) {
    //       console.debug("ZenWindowSync:", ...args);
    //     }
    if g_should_log {
        // JS: the prefix literal — VERBATIM (trailing colon).
        let mut payload = vec!["ZenWindowSync:".to_string()];
        // JS: `...args` — the spread preserves the argument order.
        payload.extend(args.iter().map(|&arg| arg.to_string()));
        emit(payload);
    }
}

/// Clean-room port: the new-tab sync id getter
/// (`get #newTabSyncId()`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:338-344`, Q2103 —
/// size 8): ``return `${Date.now()}-${Services.uuid.generateUUID()
/// .toString().slice(1, -1)}`;`` — the TEMPLATE with the LEFT-TO-
/// RIGHT evaluation (the stamp FIRST — probe P4 order witness);
/// `Date.now()` and `Services.uuid.generateUUID().toString()` are
/// ambient FFI seams; the `.slice(1, -1)` strips the FIRST and
/// LAST characters (the UUID braces) — JS slice never panics on
/// short strings (start > end → "" — probe P4 len2/len1/len0
/// edges), the char-based model mirrors it exactly. The leading-
/// `#` private convention is DROPPED (the B171 precedent).
#[must_use]
pub fn new_tab_sync_id(
    date_now: impl FnOnce() -> u64,
    generate_uuid: impl FnOnce() -> String,
) -> String {
    // JS: `${Date.now()}-${...}` — the template evaluates left to
    // right: the stamp BEFORE the uuid.
    let stamp = date_now();
    let uuid = generate_uuid();
    // JS: .toString().slice(1, -1) — the first and last characters
    // (the braces) are dropped; a short string yields "".
    let chars: Vec<char> = uuid.chars().collect();
    let trimmed: String = if chars.len() >= 2 {
        chars[1..chars.len() - 1].iter().collect()
    } else {
        String::new()
    };
    format!("{}-{}", stamp, trimmed)
}

/// Clean-room port: the all-windows async run
/// (`async #runOnAllWindowsAsync(aWindow, aCallback)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:374-381`, Q2105 —
/// size 7): `for (let window of this.#browserWindows) { if
/// (window !== aWindow && !window._zenClosingWindow) { await
/// aCallback(window); } }` — the TWO-LEG filter with the IDENTITY
/// leg SHORT-CIRCUITING the closing read (probe P5: the aWindow
/// entry NEVER reads `_zenClosingWindow`; an absent aWindow
/// visits all; order preserved). `!==` on the host handles =
/// identity — the `T: PartialEq` bound carries it (the host
/// chooses handle types); the `_zenClosingWindow` property read
/// is the host-side seam. `async`/`await` models as the sequential
/// loop (the `observer_function` precedent — the seam is
/// synchronous, the host owns the await). The leading-`#`
/// convention is DROPPED (B171).
pub fn run_on_all_windows_async<T: PartialEq>(
    browser_windows: &[T],
    a_window: &T,
    mut is_closing: impl FnMut(&T) -> bool,
    mut a_callback: impl FnMut(&T),
) {
    // JS: for (let window of this.#browserWindows) {
    for window in browser_windows {
        // JS: if (window !== aWindow && !window._zenClosingWindow) {
        // the identity leg short-circuits the closing read.
        if window != a_window && !is_closing(window) {
            // JS: await aCallback(window);
            a_callback(window);
        }
    }
}

/// Clean-room port: the sync-handler add
/// (`addSyncHandler(aHandler)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:452-458`, Q2108 —
/// size 6): `if (!aHandler || this.#syncHandlers.has(aHandler)) {
/// return; } this.#syncHandlers.add(aHandler);` — the `||` chain
/// SHORT-CIRCUITS: the falsy handler (None = null/undefined — the
/// handlers are FUNCTIONS) NEVER reaches `has` (probe P6); the
/// `#syncHandlers` Set (:114 — `new Set()`) guards against
/// duplicates via the `has` seam and the add is the seam (both
/// host-side Set methods, named after the calls). The falsy guard
/// shape mirrors the sibling `removeSyncHandler` (Q2109 — the
/// delete seam, no guard there — the asymmetry is the JS's).
pub fn add_sync_handler<T: ?Sized>(
    a_handler: Option<&T>,
    has: impl FnOnce(&T) -> bool,
    add: impl FnOnce(&T),
) {
    // JS: if (!aHandler || this.#syncHandlers.has(aHandler)) {
    //       return;
    //     }
    let handler = match a_handler {
        // JS: !aHandler — the falsy leg short-circuits: has/add
        // NEVER run.
        None => return,
        Some(handler) => handler,
    };
    // JS: this.#syncHandlers.has(aHandler) — the Set guard.
    if has(handler) {
        return;
    }
    // JS: this.#syncHandlers.add(aHandler);
    add(handler);
}

/// Clean-room port: the synchronous all-windows runner
/// (`#runOnAllWindows(aWindow, aCallback)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:354-364`, Q2104 —
/// size 11): the loop with the IDENTITY short-circuit
/// (`window !== aWindow` — the `T: PartialEq` bound carries the
/// host identity, the Q2105 precedent) + the `_zenClosingWindow`
/// read seam + the callback leg + the TRUTHY EARLY RETURN
/// (`if (value) { return value; }` — the Option mirror carries
/// JS truthiness: None = falsy (undefined/null/0/«»/NaN) → the
/// loop CONTINUES; Some(value) = truthy → IMMEDIATE return) +
/// the `return null` fallback → None. The SIBLING of the ported
/// Q2105 `run_on_all_windows_async` (same filter; the async
/// variant has NO early return). The leading-`#` convention is
/// DROPPED (B171). Probe b236_probe.js P1/P2/P3 witnesses
/// (legs = closing read + callback ONLY — the identity
/// comparison is a plain value check, NOT a leg).
pub fn run_on_all_windows<T: PartialEq, R>(
    browser_windows: &[T],
    a_window: &T,
    mut is_closing: impl FnMut(&T) -> bool,
    mut a_callback: impl FnMut(&T) -> Option<R>,
) -> Option<R> {
    // JS: for (let window of this.#browserWindows) {
    for window in browser_windows {
        // JS: if (window !== aWindow && !window._zenClosingWindow) {
        // the identity leg SHORT-CIRCUITS the closing read.
        if window != a_window && !is_closing(window) {
            // JS: let value = aCallback(window); if (value) {
            // return value; } — the TRUTHY early return.
            if let Some(value) = a_callback(window) {
                return Some(value);
            }
        }
    }
    // JS: return null;
    None
}

/// Clean-room port: the tab-subtitle synchronizer
/// (`#syncTabSubtitle(aWindow, aOriginalItem, aTargetItem)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:595-603`, Q2115 —
/// size 9): the getAttribute(«zen-show-sublabel») leg on the
/// ORIGINAL + the querySelector(«.zen-tab-sublabel») leg on the
/// TARGET + the element TRUTHINESS guard (None = null — the
/// element is never falsy) + the setArgs leg with the TRUTHINESS
/// fallback `subLabel || "zen-default-pinned"` (null/«» → the
/// VERBATIM default; the l10n key «tabSubtitle» rides the seam
/// leg port-side; aWindow.document.l10n — the property chain is
/// host-side, the window handle rides the seam) — 2/3 legs
/// (probe b236_probe.js P2 witnesses). The leading-`#`
/// convention is DROPPED (B171).
pub fn sync_tab_subtitle(
    a_window: u64,
    a_original_item: u64,
    a_target_item: u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    set_l10n_args: impl FnOnce(u64, u64, &str, &str),
) {
    // JS: const subLabel = aOriginalItem.getAttribute("zen-show-
    // sublabel"); — the VERBATIM attribute on the ORIGINAL.
    let sub_label = get_attribute(a_original_item, "zen-show-sublabel");
    // JS: const targetLabel = aTargetItem.querySelector(".zen-tab-
    // sublabel"); — the VERBATIM selector on the TARGET.
    let target_label = query_selector(a_target_item, ".zen-tab-sublabel");
    // JS: if (targetLabel) { ... } — the element TRUTHINESS guard.
    if let Some(target) = target_label {
        // JS: tabSubtitle: subLabel || "zen-default-pinned" — the
        // TRUTHINESS fallback (null/«» falsy → the default).
        let value = match &sub_label {
            Some(label) if !label.is_empty() => label.clone(),
            _ => "zen-default-pinned".to_string(),
        };
        // JS: aWindow.document.l10n.setArgs(targetLabel,
        // { tabSubtitle: ... }); — the window + target + key +
        // value through the seam.
        set_l10n_args(a_window, target, "tabSubtitle", &value);
    }
}

/// Data contract (Q2134): the cache-read outcome — the cloned
/// history handle (the `Cu.cloneInto(cachedState.history, {})`
/// result) OR the `{ entries: [] }` fallback (the data-contract
/// variant — the object literal is constructed host-side; the
/// JS constructs it INLINE, so the port carries the EMPTY
/// variant without a seam leg).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabEntriesFromCache {
    /// The cloned-history branch (`Cu.cloneInto(history, {})`).
    Cloned(u64),
    /// The `{ entries: [] }` fallback branch.
    Empty,
}

/// Clean-room port: the tab-entries cache reader
/// (`#getTabEntriesFromCache(aTab)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1270-1278`, Q2134
/// — size 9): the linkedBrowser TRUTHINESS guard + the
/// permanentKey read + the `lazy.TabStateCache.get` leg (the
/// ambient module getter — host-side singleton) + the
/// optional chain `cachedState?.history?.entries` (the history
/// leg, THEN the entries leg — the chain short-circuits per
/// missing link) + the CLONE-vs-EMPTY branches. QUIRK KEPT:
/// the CONDITION checks `entries` (truthy — an EMPTY array is
/// STILL truthy in JS → the host maps «entries present» to
/// Some) but the CLONE clones the HISTORY (`Cu.cloneInto(
/// cachedState.history, {})`) — the condition/clone-target
/// asymmetry mirrors the original exactly. Legs: 1 (no browser)
/// / 3 (cache miss) / 4 (no history) / 5 (no entries) / 6
/// (full clone — probe b236_probe.js P3 witnesses). The
/// leading-`#` convention is DROPPED (B171).
pub fn get_tab_entries_from_cache(
    tab: u64,
    linked_browser: impl FnOnce(u64) -> Option<u64>,
    permanent_key: impl FnOnce(u64) -> u64,
    cache_get: impl FnOnce(u64) -> Option<u64>,
    history_of: impl FnOnce(u64) -> Option<u64>,
    entries_of: impl FnOnce(u64) -> Option<u64>,
    clone_into: impl FnOnce(u64) -> u64,
) -> TabEntriesFromCache {
    // JS: let cachedState; if (aTab.linkedBrowser) {
    // cachedState = lazy.TabStateCache.get(
    //   aTab.linkedBrowser.permanentKey); } — the cache_get seam
    // ALREADY returns Option (None = the JS null/undefined
    // cachedState — the B232 lesson-31 double-wrap trap avoided).
    let cached_state = match linked_browser(tab) {
        Some(browser) => cache_get(permanent_key(browser)),
        None => None,
    };
    // JS: return cachedState?.history?.entries
    //   ? Cu.cloneInto(cachedState.history, {}) : { entries: [] };
    // the chain: history leg THEN entries leg; the clone takes
    // the HISTORY (the quirk above).
    if let Some(state) = cached_state {
        if let Some(history) = history_of(state) {
            if entries_of(history).is_some() {
                return TabEntriesFromCache::Cloned(clone_into(history));
            }
        }
    }
    TabEntriesFromCache::Empty
}

/// Data contract (Q2135): the flush outcome — the guard path
/// resolves (the JS `Promise.resolve()`), the flush path
/// returns the flush handle (the JS `lazy.TabStateFlusher.flush`
/// result — the handle flows through the seam; the Promise
/// wrapper is host-side, B224 sync-port convention).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlushTabStateOutcome {
    /// The guard path (`Promise.resolve()`).
    Resolved,
    /// The flush path (the flush seam result handle).
    Flushed(u64),
}

/// Clean-room port: the conditional tab-state flusher
/// (`#maybeFlushTabState(aTab)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1286-1291`, Q2135
/// — size 6): the `||` SHORT-CIRCUIT guard — `!aTab.linkedBrowser`
/// TRUE → the guard returns IMMEDIATELY and `hasAttribute(«pending»)`
/// NEVER reads (the match-mirror); browser present + the
/// VERBATIM «pending» attribute → resolve; else the
/// `lazy.TabStateFlusher.flush(linkedBrowser)` leg (the ambient
/// module getter — host-side singleton) — 1/2/3 legs (probe
/// b236_probe.js P4 witnesses). The Promise returns are the
/// data-contract variants (Resolved/Flushed — the Promise
/// wrapper host-side). The leading-`#` convention is DROPPED
/// (B171).
pub fn maybe_flush_tab_state(
    tab: u64,
    linked_browser: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    flush: impl FnOnce(u64) -> u64,
) -> FlushTabStateOutcome {
    // JS: if (!aTab.linkedBrowser || aTab.hasAttribute("pending")) {
    //       return Promise.resolve(); }
    // the || SHORT-CIRCUITS: the absent browser NEVER reaches
    // the attribute read.
    match linked_browser(tab) {
        None => FlushTabStateOutcome::Resolved,
        Some(browser) => {
            if has_attribute(tab, "pending") {
                FlushTabStateOutcome::Resolved
            } else {
                // JS: return lazy.TabStateFlusher.flush(
                //   aTab.linkedBrowser);
                FlushTabStateOutcome::Flushed(flush(browser))
            }
        }
    }
}

/// Data contract (Q2137/Q2138): the canonical pinned entry — the
/// JS `{ url, title }` object literal (constructed INLINE in the
/// source → the port builds it, NO leg). `title` mirrors
/// aTab.zenStaticLabel — a PLAIN data read (value, NOT a leg;
/// the serialize_tab precedent B233); the JS undefined → None.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedEntry {
    pub url: String,
    pub title: Option<String>,
}

/// Data contract (Q2138): the pinned initial state — the JS
/// `{ entry, image }` object literal (constructed INLINE → the
/// port builds it, NO leg); `image` mirrors the optional aImage
/// handle (the JSDoc `[aImage]`; None = JS undefined).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedInitialState {
    pub entry: PinnedEntry,
    pub image: Option<u64>,
}

/// Clean-room port: the pinned-url setter (`setPinnedUrl(aTab,
/// aUrl, aImage)`, `src/zen/sessionstore/ZenWindowSync.sys.mjs
/// :1330-1337`, Q2137 — size 8): the this.log leg with the
/// VERBATIM template «Setting pinned url for tab ${aTab.id}»
/// (the id is a PLAIN data read — value, NOT a leg; the
/// template formats port-side) + the setPinnedInitialState
/// DELEGATION leg (in-family — the seam convention, the
/// serialize_tab precedent B233; the entry object
/// { url: aUrl, title: aTab.zenStaticLabel } is constructed
/// port-side as the PinnedEntry data contract; zenStaticLabel
/// is a PLAIN read → Option<String> value; the seam carries
/// tab_id in place of aTab — the Q2138 port takes the plain
/// id). 2 legs (probe b237_probe.js P1 witnesses). The
/// leading-`#` convention does NOT apply (public method).
pub fn set_pinned_url(
    tab_id: u64,
    static_label: Option<String>,
    a_url: &str,
    a_image: Option<u64>,
    log: impl FnOnce(&str),
    set_pinned_initial_state: impl FnOnce(u64, &PinnedEntry, Option<u64>),
) {
    // JS: this.log(`Setting pinned url for tab ${aTab.id}`);
    let message = format!("Setting pinned url for tab {tab_id}");
    log(&message);
    // JS: this.setPinnedInitialState(aTab, { url: aUrl, title:
    //   aTab.zenStaticLabel }, aImage); — the entry is built
    // port-side (data contract); the delegation leg mirrors the
    // call shape.
    let entry = PinnedEntry {
        url: a_url.to_string(),
        title: static_label,
    };
    set_pinned_initial_state(tab_id, &entry, a_image);
}

/// Clean-room port: the pinned-initial-state setter
/// (`setPinnedInitialState(aTab, aEntry, aImage)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1347-1355`, Q2138
/// — size 9): the initialState object `{ entry: aEntry, image:
/// aImage }` constructed port-side (PinnedInitialState data
/// contract) + the #runOnAllWindows DELEGATION seam — aWindow
/// NULL → the identity leg NEVER skips (the host wiring visits
/// every non-closing window; the Q2104 port carries the filter)
/// — + the per-window getItemFromWindow leg (the Q2112 seam —
/// B195-DEFER, NOT ported) with (win, tab_id) — the id is a
/// PLAIN read (value, NOT a per-window leg) + the element
/// TRUTHINESS guard (None = JS null) + the
/// _zenPinnedInitialState property WRITE leg carrying the
/// initialState. Legs: 1 (run) + per window 1 (item) + 1 when
/// the target exists (probe b237_probe.js P2 witnesses). The
/// leading-`#` convention is DROPPED (B171).
pub fn set_pinned_initial_state(
    tab_id: u64,
    a_entry: &PinnedEntry,
    a_image: Option<u64>,
    run_on_all_windows: impl FnOnce(&mut dyn FnMut(u64)),
    mut item_from_window: impl FnMut(u64, u64) -> Option<u64>,
    mut set_initial_state: impl FnMut(u64, &PinnedInitialState),
) {
    // JS: const initialState = { entry: aEntry, image: aImage };
    let initial_state = PinnedInitialState {
        entry: PinnedEntry {
            url: a_entry.url.clone(),
            title: a_entry.title.clone(),
        },
        image: a_image,
    };
    // JS: this.#runOnAllWindows(null, win => { ... }); — the
    // seam carries the callback; aWindow null → visit all.
    run_on_all_windows(&mut |win| {
        // JS: const targetTab = this.getItemFromWindow(win,
        //   aTab.id); — the Q2112 seam (B195-DEFER).
        if let Some(target) = item_from_window(win, tab_id) {
            // JS: if (targetTab) { targetTab.
            //   _zenPinnedInitialState = initialState; } — the
            // property WRITE leg.
            set_initial_state(target, &initial_state);
        }
    });
}

/// Clean-room port: the workspaces propagator
/// (`propagateWorkspacesToAllWindows(aWorkspaces)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1362-1366`, Q2139
/// — size 5): the #runOnAllWindows DELEGATION seam (aWindow
/// NULL → visit all non-closing windows; the Q2104 port carries
/// the filter) + the per-window `win.gZenWorkspaces.
/// propagateWorkspaces(aWorkspaces)` leg — the gZenWorkspaces
/// property chain is host-side (ONE leg per call site — the
/// B236 l10n-chain precedent); the workspaces handle (the JS
/// Array) flows through verbatim. Legs: 1 (run) + 1 per window
/// (probe b237_probe.js P3 witnesses). The leading-`#`
/// convention does NOT apply (public method).
pub fn propagate_workspaces_to_all_windows(
    a_workspaces: u64,
    run_on_all_windows: impl FnOnce(&mut dyn FnMut(u64)),
    mut propagate: impl FnMut(u64, u64),
) {
    // JS: this.#runOnAllWindows(null, win => { win.
    //   gZenWorkspaces.propagateWorkspaces(aWorkspaces); });
    run_on_all_windows(&mut |win| {
        propagate(win, a_workspaces);
    });
}

/// Clean-room port: the window item lookup (`getItemFromWindow
/// (aWindow, aItemId)`, `src/zen/sessionstore/ZenWindowSync
/// .sys.mjs:503-508`, Q2112 — size 6): the `!aItemId` FALSY
/// guard (None/«» falsy → None — 0 legs; the B236 truthiness
/// family — «0» is a NON-EMPTY string → TRUTHY → the lookup
/// RUNS) + the getElementById leg (the aWindow.document property
/// chain is host-side — the window handle rides the argument,
/// the B236 l10n-chain precedent; the result Option — the
/// element absent = JS null). Legs: 0 (guard) / 1 (lookup)
/// (probe b238_probe.js P1 witnesses). The B195 no-DOM cluster
/// exclusion is SUPERSEDED by the DOM-seam convention (B234/
/// B235 precedent — QUESTIONS #33).
pub fn get_item_from_window(
    a_window: u64,
    a_item_id: Option<&str>,
    get_element_by_id: impl FnOnce(u64, &str) -> Option<u64>,
) -> Option<u64> {
    // JS: if (!aItemId) { return null; } — the FALSY guard
    // short-circuits (the getElementById leg NEVER runs).
    match a_item_id {
        // JS: return aWindow.document.getElementById(aItemId);
        Some(id) if !id.is_empty() => get_element_by_id(a_window, id),
        _ => None,
    }
}

/// Clean-room port: the attribute synchronizer
/// (`#maybeSyncAttributeChange(aOriginalItem, aTargetItem,
/// aAttributeName)`, `src/zen/sessionstore/ZenWindowSync
/// .sys.mjs:517-526`, Q2113 — size 10): the hasAttribute leg on
/// the ORIGINAL + the setAttribute leg — the value = the
/// getAttribute result (the ARGUMENT evaluates FIRST — the JS
/// left-to-right order; the value flows as Option: None = JS
/// null — the B235 quirk-mirror precedent, NO re-check) — or the
/// else-branch removeAttribute leg. The attribute name flows
/// verbatim (a plain argument through every leg). Legs: 3
/// (present: has+get+set) / 2 (absent: has+remove) (probe
/// b238_probe.js P2 witnesses). The leading-`#` convention is
/// DROPPED (B171).
pub fn maybe_sync_attribute_change(
    a_original_item: u64,
    a_target_item: u64,
    a_attribute_name: &str,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    set_attribute: impl FnOnce(u64, &str, Option<&str>),
    remove_attribute: impl FnOnce(u64, &str),
) {
    // JS: if (aOriginalItem.hasAttribute(aAttributeName)) { ... }
    // — the guard leg on the ORIGINAL.
    if has_attribute(a_original_item, a_attribute_name) {
        // JS: aTargetItem.setAttribute(aAttributeName,
        //   aOriginalItem.getAttribute(aAttributeName)); — the
        // getAttribute ARGUMENT evaluates BEFORE setAttribute
        // runs (left-to-right); the value flows as Option
        // (None = null — no re-check).
        let value = get_attribute(a_original_item, a_attribute_name);
        set_attribute(a_target_item, a_attribute_name, value.as_deref());
    } else {
        // JS: aTargetItem.removeAttribute(aAttributeName);
        remove_attribute(a_target_item, a_attribute_name);
    }
}

/// Clean-room port: the all-windows item synchronizer
/// (`#syncItemForAllWindows(aItem, flags = 0)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:762-772`, Q2118
/// — size 11): the documentGlobal PLAIN read (a value — NOT a
/// leg; the B237 precedent) + the #runOnAllWindows DELEGATION
/// seam — aWindow = the item's OWN window (the identity leg
/// SKIPS it — host-side; the Q2104 filter carries it; UNLIKE
/// the B237 null-aWindow shape, this seam CARRIES the excluded
/// window) + the per-window getItemFromWindow leg (in-family —
/// the Q2112 port, the seam convention B233) with (win,
/// aItem.id — the id is a PLAIN read — a value) + the
/// #syncItemWithOriginal leg (Q2114 — NOT ported; the target
/// Option flows: None = JS null — the Q2114 guard handles it;
/// the flags ride verbatim; the JS arguments evaluate left to
/// right — the item leg BEFORE the sync leg). Legs: 1 (run) +
/// per window 2 (item + sync) (probe b238_probe.js P3
/// witnesses). The leading-`#` convention is DROPPED (B171).
pub fn sync_item_for_all_windows(
    a_item: u64,
    item_window: u64,
    item_id: u64,
    flags: u64,
    run_on_all_windows: impl FnOnce(u64, &mut dyn FnMut(u64)),
    mut item_from_window: impl FnMut(u64, u64) -> Option<u64>,
    mut sync_item_with_original: impl FnMut(u64, Option<u64>, u64, u64),
) {
    // JS: this.#runOnAllWindows(window, win => { ... }); — the
    // seam carries aWindow (the item's own window) + callback.
    run_on_all_windows(item_window, &mut |win| {
        // JS: this.#syncItemWithOriginal(aItem, this.
        //   getItemFromWindow(win, aItem.id), win, flags); — the
        // item leg fires BEFORE the sync leg (left-to-right).
        let target = item_from_window(win, item_id);
        sync_item_with_original(a_item, target, win, flags);
    });
}

/// Clean-room port: the docshell-swap queue enqueuer
/// (`#enqueueSwap(aCallback)`, `src/zen/sessionstore
/// /ZenWindowSync.sys.mjs:780-785`, Q2119 — size 6): the
/// #swapQueue.then(aCallback) leg — the callback REGISTERS (the
/// host Promise owns the scheduling; the port passes it
/// through) + the swap.catch(console.error) leg (the ambient
/// rejection handler — host-side; the COMMENT «Keep the queue
/// running if a swap throws» is the BEHAVIOR — the queue NEVER
/// stalls on a rejected swap) + the #swapQueue STATE WRITE leg
/// (:108 — `Promise.resolve()` initial — host-side) + the
/// `return swap;` — the ORIGINAL swap handle RETURNS (NOT the
/// catch-chained queue). The Promise wrapper is host-side (the
/// B224 sync-port convention). Legs: 3 in the EXACT order
/// (then→catch→setQueue) (probe b239_probe.js P1 witnesses).
/// The leading-`#` convention is DROPPED (B171).
pub fn enqueue_swap<R>(
    mut a_callback: impl FnMut() -> R,
    queue_then: impl FnOnce(&mut dyn FnMut() -> R) -> u64,
    queue_catch: impl FnOnce(u64) -> u64,
    set_queue: impl FnOnce(u64),
) -> u64 {
    // JS: const swap = this.#swapQueue.then(aCallback); — the
    // callback registers on the queue (the scheduling is
    // host-side).
    let swap = queue_then(&mut a_callback);
    // JS: this.#swapQueue = swap.catch(console.error); — the
    // catch chain keeps the queue alive; the state write rides
    // the seam.
    let next_queue = queue_catch(swap);
    set_queue(next_queue);
    // JS: return swap; — the ORIGINAL handle returns.
    swap
}

/// Clean-room port: the in-flight swap guard
/// (`async #withTabSwapInFlight(aOurTab, aCallback)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:793-800`, Q2120
/// — size 8): the #inflightSwapTabs.add leg (:127 — `new Set()`
/// — host-side state) + the callback leg + the FINALLY delete
/// leg (the delete ALWAYS runs — the try/finally mirror; the
/// EXCEPTION path — the callback throwing — is host-wired, the
/// B228 try-catch-host-wired precedent) + the callback result
/// FLOWS OUT (the await models as the sequential call — the
/// B224 convention). aOurTab.id — a PLAIN read (a value — NOT a
/// leg; the B237 precedent). Legs: 3 in the EXACT order
/// (add→callback→delete) (probe b239_probe.js P2 witnesses).
/// The leading-`#` convention is DROPPED (B171).
pub fn with_tab_swap_in_flight<R>(
    tab_id: u64,
    mut add_inflight: impl FnMut(u64),
    mut a_callback: impl FnMut() -> R,
    mut delete_inflight: impl FnMut(u64),
) -> R {
    // JS: this.#inflightSwapTabs.add(aOurTab.id);
    add_inflight(tab_id);
    // JS: try { return await aCallback(); } finally { ... }
    // — the callback runs; its result is held for the finally.
    let result = a_callback();
    // JS: this.#inflightSwapTabs.delete(aOurTab.id); — the
    // FINALLY leg ALWAYS runs (the delete BEFORE the result
    // flows out).
    delete_inflight(tab_id);
    result
}

// --- B354: ZenWindowSync event/window pair (Q2110/Q2130) ---

/// Clean-room port: the synchronous event DISPATCH core
/// (`#handleNextEventInternal(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:468-474`, Q2110 —
/// size 7): the handler name is the PORT-OWNED template
/// `on_{type}` (:469) + the typeof-function existence check
/// (:470 — the host seam asks about the CONSTRUCTED name; the
/// port NEVER inspects the method table) + the throw leg (:471 —
/// the VERBATIM «No handler for event type: » message with the
/// event type interpolated — canon #32, the Q1121 handle_event
/// precedent, src/zen/folders/tab_event_handlers.rs) + the
/// `return this[handler](aEvent)` call (:473 — the handler
/// result PROPAGATES as-is: the port does NOT truthiness-check
/// it — probe D6: 0/null/"" ride through). The event handle
/// travels VERBATIM into the dispatch seam (the method receives
/// the SAME event — the Q1121 precedent). The leading-`#`
/// convention is DROPPED (B171). Quirks pinned by probe
/// b354_probe.js (25/25, pins D1-D10).
pub fn handle_next_event_internal<R>(
    event_type: &str,
    event: u64,
    handler_exists: impl FnOnce(&str) -> bool,
    dispatch: impl FnOnce(&str, u64) -> R,
) -> Result<R, String> {
    // JS: const handler = `on_${aEvent.type}`; (:469) — the
    // template is the PORT'S (canon #32): pinned through the
    // seam arguments (probe D2/D8 — the existence seam AND the
    // dispatch seam BOTH receive the CONSTRUCTED name).
    let handler_name = format!("on_{event_type}");
    // JS: if (typeof this[handler] !== "function") { (:470) —
    // the existence check PRECEDES the call (probe D4: the throw
    // leg NEVER dispatches).
    if !handler_exists(&handler_name) {
        // JS: throw new Error(`No handler for event type:
        // ${aEvent.type}`); (:471) — the message is the PORT'S
        // (canon #32): the VERBATIM prefix + the event type
        // (probe D3/D10 — the empty-type edge).
        return Err(format!("No handler for event type: {event_type}"));
    }
    // JS: return this[handler](aEvent); (:473) — the result
    // PROPAGATES (generic R; the falsy results ride through —
    // probe D6; the dispatch fires EXACTLY ONCE — probe D9).
    Ok(dispatch(&handler_name, event))
}

/// Clean-room port: the all-windows tab lookup
/// (`#getActiveTabFromOtherWindows(aWindow, aTabId, filter)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1127-1139`, Q2130 —
/// size 9): the COMPOSITION with the ALREADY-PORTED
/// run_on_all_windows (Q2104 — the B175 affinity / the B353
/// collect-composition precedent): the identity short-circuit
/// (the SAME-object leg — the probe W2/W12 witness: the
/// identity-skipped window is NEVER asked the closing read) +
/// the `_zenClosingWindow` read + the TRUTHY early return + the
/// null fallback all ride the sibling. The callback leg does the
/// item lookup (the getItemFromWindow seam — the host wires it
/// to the real get_item_from_window port: the falsy id guard is
/// the sibling's — probe W11 chain witness) + the filter check.
/// The DEFAULT filter `tab => tab?._zenContentsVisible` (:1130
/// — the `?.` short-circuit and the truthiness are HOST-SIDE;
/// the seam receives the POSSIBLY-ABSENT item). The KEY EDGE
/// (:1135-1137): a filter-TRUE on the MISSING item returns the
/// item itself (undefined — FALSY): the loop CONTINUES (the
/// truthy early return never fires on undefined — probe W6).
/// The leading-`#` convention is DROPPED (B171). Quirks pinned
/// by probe b354_probe.js (25/25, pins W1-W13).
pub fn get_active_tab_from_other_windows<T: PartialEq, R>(
    browser_windows: &[T],
    a_window: &T,
    is_closing: impl FnMut(&T) -> bool,
    a_tab_id: Option<&str>,
    mut get_item: impl FnMut(&T, Option<&str>) -> Option<R>,
    mut filter: impl FnMut(&Option<R>) -> bool,
) -> Option<R> {
    // JS: return this.#runOnAllWindows(aWindow, win => { ... });
    // (:1132) — the composition with the Q2104 port (name-only
    // in the mirror comment — the B348 lesson).
    run_on_all_windows(browser_windows, a_window, is_closing, |win| {
        // JS: const tab = this.getItemFromWindow(win, aTabId);
        // (:1134) — the lookup seam; the id travels VERBATIM on
        // EVERY iteration (probe W7).
        let tab = get_item(win, a_tab_id);
        // JS: if (filter(tab)) { return tab; } (:1135-1136) —
        // the filter receives the POSSIBLY-ABSENT item; a
        // filter-TRUE on undefined returns undefined (FALSY) —
        // the loop CONTINUES (probe W6).
        if filter(&tab) {
            return tab;
        }
        // JS: return undefined; (:1137) — the falsy leg.
        None
    })
}

/// Clean-room port: the pinned tab state setter (`setPinnedTabState
/// (aTab)`, `src/zen/sessionstore/ZenWindowSync.sys.mjs:1301-1320`,
/// Q2136 — size 20): the `.finally()` callback body IS the port —
/// `return this.#maybeFlushTabState(aTab).finally(() => {...});` —
/// the B133 LINEARIZATION (the port is SYNC; the flush call and the
/// promise chain are HOST-side; the `on_tab_move` Q2148 resolve-leg
/// precedent covers simple seam results — here the chain is BUILT
/// host-side, so the port returns unit). The callback: (1) the log
/// call — the VERBATIM template `Setting pinned initial state for
/// tab ${aTab.id}` (the family `log` Q2099 — the sibling port in
/// this file — carries the `ZenWindowSync:` prefix); (2) the
/// `#getTabEntriesFromCache` destructuring (the Q2134 port
/// documents the machinery; the Cloned-history -> (entries, index)
/// mapping is host-side — the leg returns the pair); (3) the
/// PORT-OWNED index arithmetic — `typeof index === "number" ?
/// index : entries.length` then `--` (the 1-based-cache comment
/// :1309 VERBATIM; the decrement itself at :1310), `Math.min(., entries.length - 1)`,
/// `Math.max(., 0)`; (4) the `(entries[activeIndex] ||
/// entries[0]) ?? null` fallback — the JS entries are OBJECTS
/// (always truthy): the `||` fires ONLY on undefined (the
/// empty-array case), `?? null` maps undefined to None — the
/// object-truthiness premise is RECORDED, the Rust mirror is the
/// direct `entries.get(clamped)`; (5) the `setPinnedInitialState`
/// sibling call — the field reads (`entryToUse?.url` /
/// `entryToUse?.title`) are host-side and the call itself rides a
/// leg (its own three legs are host values — the B231 flash-leg
/// precedent; the ported `set_pinned_initial_state` documents the
/// machinery). The image read (`getAttribute("image") ||
/// gBrowser.getIcon` — :1305-1307 FFI) is host-resolved (None =
/// the JS null). QUIRKS (recorded, NOT fixed): (1) the NaN index
/// edge — `typeof NaN === "number"` passes, JS then yields
/// `entries[NaN]` = undefined -> the `||` fallback reaches
/// entries[0]; the Rust integer model cannot carry NaN (assumption:
/// the cache index is an integer or non-number — the host maps
/// anything else to None); (2) the leading-`#` convention is
/// DROPPED for the cache reader (B171); (3) the return promise is
/// host-owned (unit). Probe b233_probe.js P1.1-P1.7.
pub fn set_pinned_tab_state(
    tab_id: u64,
    g_should_log: bool,
    log_emit: impl FnOnce(Vec<String>),
    tab_entries_from_cache: impl FnOnce(u64) -> (Vec<u64>, Option<i64>),
    image: Option<u64>,
    set_pinned_initial_state: impl FnOnce(u64, Option<u64>, Option<u64>),
) {
    // JS: return this.#maybeFlushTabState(aTab).finally(() => {
    // the flush + chain are HOST-side (B133 linearization).
    // JS: this.log(`Setting pinned initial state for tab ${aTab.id}`);
    // the template is VERBATIM (:1303); the family log (Q2099, this
    // file) carries the prefix and the gate.
    let message = format!("Setting pinned initial state for tab {}", tab_id);
    log(g_should_log, &[message.as_str()], log_emit);
    // JS: let { entries, index } = this.#getTabEntriesFromCache(aTab);
    // the Q2134 leg returns the (entries, index) pair (the Cloned
    // mapping is host-side; None index = non-number).
    let (entries, index) = tab_entries_from_cache(tab_id);
    // JS: let image = aTab.getAttribute("image") ||
    //       aTab.documentGlobal.gBrowser.getIcon(aTab); — the FFI
    // || chain is host-resolved (rides the `image` input).
    // JS: let activeIndex = typeof index === "number" ? index : entries.length;
    let mut active_index: i64 = match index {
        Some(i) => i,
        None => entries.len() as i64,
    };
    // JS: // Tab state cache gives us the index starting from 1 instead of 0.
    // JS: activeIndex--;
    active_index -= 1;
    // JS: activeIndex = Math.min(activeIndex, entries.length - 1);
    active_index = active_index.min(entries.len() as i64 - 1);
    // JS: activeIndex = Math.max(activeIndex, 0);
    active_index = active_index.max(0);
    // JS: let entryToUse = (entries[activeIndex] || entries[0]) ?? null;
    // OBJECT-truthiness premise: the || fires only on undefined (the
    // empty-array case); ?? null = None. The direct get mirrors it.
    let entry_to_use: Option<u64> = entries.get(active_index as usize).copied();
    // JS: this.setPinnedInitialState(aTab, { url: entryToUse?.url,
    //       title: entryToUse?.title }, image); — the field reads are
    // host-side; the sibling call rides the leg (B231 precedent).
    set_pinned_initial_state(tab_id, entry_to_use, image);
}

/// Clean-room port: the all-tabs entry image editor
/// (`#maybeEditAllTabsEntryImage(aTab)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1427-1439`, Q2142 —
/// size 13): the TWO-condition guard `!aTab?._zenPinnedInitialState
/// || aTab._zenPinnedInitialState.image` (the optional chain is
/// host-resolved; the `||` SHORT-CIRCUITS — the image read NEVER
/// happens when the state is absent, the Q2133 read-counter witness
/// pattern), then the image value read (`getAttribute("image") ||
/// gBrowser.getIcon` — :1431-1432 FFI, host-resolved, None = the
/// JS null) and the `#runOnAllWindows(null, lambda)` call — ONE
/// host leg carrying (tab, image): the lambda (getItemFromWindow +
/// the targetTab presence guard + the `._zenPinnedInitialState
/// .image = image` WRITE across windows) is host-conducted (the
/// P5 recorded seam; the Q2103 iteration port documents the
/// machinery). PAIR DOMAIN: the writer/reader of
/// `_zenPinnedInitialState` beside `set_pinned_tab_state` (Q2136 —
/// the B230 criterion). QUIRKS (recorded, NOT fixed): (1) the
/// leading-`#` private convention DROPPED (B171); (2) the guard's
/// first condition reads through an optional chain (a null/undefined
/// tab maps to has=false — silence); (3) the family seam
/// `maybeEditAllTabsEntryImage` is already referenced by the ported
/// `on_zen_tab_icon_changed` (Q2144, handlers file — the leg
/// parameter); this port CLOSES that seam (the host may wire the
/// leg to it). Probe b233_probe.js P2.1-P2.7.
pub fn maybe_edit_all_tabs_entry_image(
    tab_id: u64,
    has_pinned_initial_state: bool,
    image: Option<u64>,
    initial_state_image: impl FnOnce(u64) -> bool,
    run_on_all_windows: impl FnOnce(u64, Option<u64>),
) {
    // JS: if (!aTab?._zenPinnedInitialState || aTab._zenPinned
    //       InitialState.image) {
    //       return;
    //     }
    // the || short-circuits: initial_state_image NEVER runs when the
    // state is absent (probe P2.1 witness — Q2133 pattern).
    if !has_pinned_initial_state || initial_state_image(tab_id) {
        return;
    }
    // JS: let image = aTab.getAttribute("image") || aTab
    //       .documentGlobal.gBrowser.getIcon(aTab); — host-resolved.
    // JS: this.#runOnAllWindows(null, win => { ... .image = image; });
    // the call with its lambda rides the host leg (P5 seam).
    run_on_all_windows(tab_id, image);
}
