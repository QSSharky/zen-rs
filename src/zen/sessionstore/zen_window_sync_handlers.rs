// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! ZenWindowSync event-handler family (B196 — Q2133/Q2144/Q2145/
//! Q2148/Q2160/Q2161/Q2162): the `on_*` tab-event handlers plus the
//! generic sync delegate of `src/zen/sessionstore/ZenWindowSync.sys.mjs`.
//!
//! FILE-SPLIT NOTE: the sibling `zen_window_sync.rs` carries the legacy
//! mocked `ZenWindowSync` struct whose impl block holds stub methods
//! named `on_tab_group_moved`/`on_tab_group_update`/`on_tab_ungrouped`.
//! The duplicate scan (check-duplicates `scan_rs`) is a per-file TEXT
//! scan whose `FN_RE` matches impl methods too — a same-file top-level
//! port with one of those names would trip `rust-fn-duplicate`. Impl
//! methods do NOT occupy the module namespace (Rust path-wise the
//! names are free), so the handler family lives in its own file; the
//! impl stubs stay untouched.

/// VERBATIM sync-flag constant (JS `const SYNC_FLAG_LABEL = 1 << 0;` —
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:81`): the label bit.
pub const SYNC_FLAG_LABEL: u32 = 1 << 0;
/// VERBATIM sync-flag constant (JS `const SYNC_FLAG_ICON = 1 << 1;` —
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:82`): the icon bit.
pub const SYNC_FLAG_ICON: u32 = 1 << 1;
/// VERBATIM sync-flag constant (JS `const SYNC_FLAG_MOVE = 1 << 2;` —
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:83`): the move bit.
pub const SYNC_FLAG_MOVE: u32 = 1 << 2;

/// Clean-room port: the generic sync delegate
/// (`#delegateGenericSyncEvent(aEvent, flags = 0)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1256-1262`, Q2133 —
/// size 7): `const item = aEvent.target; if (lazy.gSyncOnlyPinnedTabs
/// && !item.pinned) { return; } this.#syncItemForAllWindows(item,
/// flags);` — the target is host-resolved (the folders `u64`-handle
/// precedent); the `lazy.gSyncOnlyPinnedTabs` ambient getter read is
/// the host-side bool input; the `&&` SHORT-CIRCUITS in order — the
/// `pinned` read NEVER happens when the flag is false (probe P1
/// witness: the reads-counter stays 0); the `#syncItemForAllWindows`
/// private method (Q2118) is the seam (named after the call). The JS
/// default `flags = 0` is the caller's concern (the Rust signature is
/// explicit). The leading-`#` private convention is DROPPED (B171).
pub fn delegate_generic_sync_event(
    event_target: u64,
    g_sync_only_pinned_tabs: bool,
    flags: u32,
    is_pinned: impl FnOnce(u64) -> bool,
    sync_item_for_all_windows: impl FnOnce(u64, u32),
) {
    // JS: const item = aEvent.target; — host-resolved handle input.
    // JS: if (lazy.gSyncOnlyPinnedTabs && !item.pinned) {
    //       return;
    //     }
    // the && short-circuits: is_pinned NEVER runs when the flag is false.
    if g_sync_only_pinned_tabs && !is_pinned(event_target) {
        return;
    }
    // JS: this.#syncItemForAllWindows(item, flags); — the Q2118 seam.
    sync_item_for_all_windows(event_target, flags);
}

/// Clean-room port: the tab-move handler (`on_TabMove(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1532-1535`, Q2148 —
/// size 4): `this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_MOVE);
/// return Promise.resolve();` — the delegate runs FIRST (probe P2
/// order witness: del-then-res), its result is DISCARDED (the seam is
/// void), and the returned value is the `Promise.resolve()` seam's
/// result (the host owns the Promise; the B133 linearization — the
/// port is SYNC, the host chains). The MOVE flag is VERBATIM
/// (`SYNC_FLAG_MOVE` = 4). The `aEvent` handle is host-resolved.
pub fn on_tab_move<T>(
    event: u64,
    delegate: impl FnOnce(u64, u32),
    resolve: impl FnOnce() -> T,
) -> T {
    // JS: this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_MOVE);
    delegate(event, SYNC_FLAG_MOVE);
    // JS: return Promise.resolve(); — the host seam's result passes.
    resolve()
}

/// Clean-room port: the tab-group-moved handler
/// (`on_TabGroupMoved(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1739-1741`, Q2160 —
/// size 3): `return this.on_TabMove(aEvent);` — a PURE pass-through:
/// the event flows into the sibling `on_tab_move` (Q2148) and its
/// result flows back unchanged (probe P3). The seam is the sibling
/// call (named after it); NO flags at this level — the MOVE flag
/// appears only downstream, inside the `on_tab_move` leg.
pub fn on_tab_group_moved<T>(event: u64, on_tab_move: impl FnOnce(u64) -> T) -> T {
    // JS: return this.on_TabMove(aEvent); — pure delegation.
    on_tab_move(event)
}

/// Clean-room port: the tab-group-update handler
/// (`on_TabGroupUpdate(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1743-1748`, Q2161 —
/// size 6): `return this.#delegateGenericSyncEvent(aEvent,
/// SYNC_FLAG_ICON | SYNC_FLAG_LABEL);` — the COMBINED flag (probe P4:
/// `SYNC_FLAG_ICON | SYNC_FLAG_LABEL` = 3 VERBATIM, computed from the
/// constants IN the port — the B115/B118 literal precedent). The JS
/// `return` of the void delegate is a semantic no-op — the port
/// returns `()`. The delegate seam is the Q2133 call.
pub fn on_tab_group_update(event: u64, delegate: impl FnOnce(u64, u32)) {
    // JS: return this.#delegateGenericSyncEvent(
    //       aEvent, SYNC_FLAG_ICON | SYNC_FLAG_LABEL);
    delegate(event, SYNC_FLAG_ICON | SYNC_FLAG_LABEL);
}

/// Clean-room port: the tab-ungrouped handler (`on_TabUngrouped()`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1750-1756`, Q2162 —
/// size 7): the JS comment block (no sync needed here — `on_TabMove`
/// takes care of the position; the event still fires for other
/// components such as live folders) + `return Promise.resolve();` —
/// NOTHING else runs (probe P5). NOTE: the JS signature takes NO
/// `aEvent` parameter — the Rust signature carries no event handle
/// either. QUEUE-COLLISION NOTE (B138 name-only lesson): the ZenFolders
/// counterpart Q1127 (`on_tab_ungrouped`,
/// `src/zen/folders/tab_event_handlers.rs`) is a DIFFERENT function;
/// this name is deliberately NOT flat re-exported (it collides at the
/// zen:: glob level); canonical path
/// `zen::sessionstore::zen_window_sync_handlers::on_tab_ungrouped`.
pub fn on_tab_ungrouped<T>(resolve: impl FnOnce() -> T) -> T {
    // JS: return Promise.resolve(); — the host seam's result passes.
    resolve()
}

/// Clean-room port: the tab-icon-changed handler
/// (`on_ZenTabIconChanged(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1487-1494`, Q2144 —
/// size 8): `if (!aEvent.target?._zenContentsVisible) { return; }
/// this.#maybeEditAllTabsEntryImage(aEvent.target); return
/// this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_ICON);` — the
/// optional-chain guard (an absent target NEVER reads the property —
/// the host models the whole chain as ONE truthy-bool read; falsy →
/// early return, probe P6), then the `#maybeEditAllTabsEntryImage`
/// leg (Q2142 seam — receives the TARGET handle, named after the
/// call), then the delegate with the VERBATIM ICON flag (2). Order:
/// guard → edit → delegate (probe P6 witness). The sibling
/// `on_zen_tab_label_changed` (Q2145) shares the guard but has NO
/// edit leg — the asymmetry is the JS's.
pub fn on_zen_tab_icon_changed(
    event: u64,
    target: u64,
    contents_visible: impl FnOnce(u64) -> bool,
    maybe_edit_all_tabs_entry_image: impl FnOnce(u64),
    delegate: impl FnOnce(u64, u32),
) {
    // JS: if (!aEvent.target?._zenContentsVisible) {
    //       return;
    //     }
    // the optional chain is host-resolved: absent target → falsy.
    if !contents_visible(target) {
        return;
    }
    // JS: this.#maybeEditAllTabsEntryImage(aEvent.target); — the Q2142
    // seam; it receives the TARGET (not the event).
    maybe_edit_all_tabs_entry_image(target);
    // JS: return this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_ICON);
    // the delegate is void — the `return` is a semantic no-op.
    delegate(event, SYNC_FLAG_ICON);
}

/// Clean-room port: the tab-label-changed handler
/// (`on_ZenTabLabelChanged(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1496-1502`, Q2145 —
/// size 7): the SAME optional-chain guard as Q2144, then `return
/// this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_LABEL);` — the
/// VERBATIM LABEL flag (1) and NO edit leg (probe P7; the asymmetry
/// with the icon sibling is the JS's). The delegate receives the
/// EVENT handle (the target flows only through the guard).
pub fn on_zen_tab_label_changed(
    event: u64,
    target: u64,
    contents_visible: impl FnOnce(u64) -> bool,
    delegate: impl FnOnce(u64, u32),
) {
    // JS: if (!aEvent.target?._zenContentsVisible) {
    //       return;
    //     }
    // the optional chain is host-resolved: absent target → falsy.
    if !contents_visible(target) {
        return;
    }
    // JS: return this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_LABEL);
    // the delegate is void — the `return` is a semantic no-op.
    delegate(event, SYNC_FLAG_LABEL);
}

/// Clean-room port: the tab-hide handler (`on_TabHide(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1504-1516`, Q2146 —
/// size 13): `const tab = aEvent.target; const window =
/// tab.documentGlobal; if (lazy.gSyncOnlyPinnedTabs && !tab.pinned)
/// { return; } this.#runOnAllWindows(window, win => { ... });` —
/// SYMMETRIC TWIN of the `on_tab_show` port (Q2147): the two bodies
/// are structurally IDENTICAL — the only difference (hideTab vs
/// showTab) lives INSIDE the host lambda and is invisible to the
/// port (RECORDED fact, NOT fixed — probe P1.7 symmetry pin). The
/// guard is the Q2133 `delegate_generic_sync_event` shape EXACTLY:
/// the `lazy.gSyncOnlyPinnedTabs` ambient pref read is the
/// host-side bool input; `tab.pinned` rides the `is_pinned` LEG and
/// the `&&` SHORT-CIRCUITS — the pinned read NEVER happens when the
/// flag is false (probe P1.1 read-counter witness). The target/
/// window reads (`aEvent.target`, `tab.documentGlobal` — the local
/// `window` const SHADOWS the JS global name, host-side) are
/// host-resolved (u64 handle precedent — Q2133/Q2148); the
/// `#runOnAllWindows` call WITH its lambda (getItemFromWindow +
/// targetTab presence guard + gBrowser.hideTab FFI) is ONE
/// host-conducted leg (P5 recorded seam; the Q2103
/// `run_on_all_windows` iteration port — `window !== aWindow &&
/// !closing` filter — documents the underlying machinery, same
/// file; composition stays host-side). QUIRKS (recorded, NOT
/// fixed): (1) the handler returns NOTHING (undefined -> unit) —
/// the CONTRAST with `on_TabMove` (Promise.resolve, Q2148) and
/// `on_TabPinned` (Promise.all — NOT ported here); (2) the
/// leading-`#` private convention DROPPED (B171); (3) the lambda's
/// inner presence guard (targetTab) is host-side. Probe
/// b232_probe.js P1.1-P1.7.
pub fn on_tab_hide(
    event_target: u64,
    g_sync_only_pinned_tabs: bool,
    is_pinned: impl FnOnce(u64) -> bool,
    run_on_all_windows: impl FnOnce(u64),
) {
    // JS: const tab = aEvent.target;
    // JS: const window = tab.documentGlobal; — host-resolved reads.
    // JS: if (lazy.gSyncOnlyPinnedTabs && !tab.pinned) {
    //       return;
    //     }
    // the && short-circuits: is_pinned NEVER runs when the flag is
    // false (probe P1.1 witness — Q2133 pattern).
    if g_sync_only_pinned_tabs && !is_pinned(event_target) {
        return;
    }
    // JS: this.#runOnAllWindows(window, win => { ... }); — the
    // manager call with its lambda rides the host leg.
    run_on_all_windows(event_target);
}

/// Clean-room port: the tab-show handler (`on_TabShow(aEvent)`,
/// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1518-1530`, Q2147 —
/// size 13): the SYMMETRIC TWIN of `on_tab_hide` (Q2146) —
/// identical guard (`lazy.gSyncOnlyPinnedTabs && !tab.pinned`, the
/// Q2133 short-circuit shape) and identical leg shape; the ONLY
/// difference (gBrowser.hideTab -> gBrowser.showTab) lives inside
/// the host lambda (RECORDED, NOT fixed — probe P2 symmetry
/// witnesses). Same host-resolved reads (target/documentGlobal,
/// the `window` shadow noted in the twin's doc), same one-leg
/// `#runOnAllWindows` seam, same unit return (the Promise
/// contrast: the `on_TabMove` sibling Q2148 returns
/// `Promise.resolve()` — the twins return NOTHING). QUIRKS
/// (recorded, NOT fixed): see the twin's doc — the list is shared
/// verbatim; the probe pins the twin symmetry on all four guard
/// combinations (P1.7/P2.1-P2.3). Probe b232_probe.js P2.1-P2.6.
pub fn on_tab_show(
    event_target: u64,
    g_sync_only_pinned_tabs: bool,
    is_pinned: impl FnOnce(u64) -> bool,
    run_on_all_windows: impl FnOnce(u64),
) {
    // JS: const tab = aEvent.target;
    // JS: const window = tab.documentGlobal; — host-resolved reads.
    // JS: if (lazy.gSyncOnlyPinnedTabs && !tab.pinned) {
    //       return;
    //     }
    // the && short-circuits: is_pinned NEVER runs when the flag is
    // false (probe P2.1 witness — Q2133 pattern).
    if g_sync_only_pinned_tabs && !is_pinned(event_target) {
        return;
    }
    // JS: this.#runOnAllWindows(window, win => { ... }); — the
    // manager call with its lambda rides the host leg.
    run_on_all_windows(event_target);
}
