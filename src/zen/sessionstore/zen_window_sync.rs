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
