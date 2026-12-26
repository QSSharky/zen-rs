// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B230: the ZenCompactMode «startup-debug pair» (Q0955 + Q0957) ---
// The two debug/config primitives of the compact-mode singleton
// (`src/zen/compact-mode/ZenCompactMode.mjs`): `preInit` (:80) THEN
// the `log` getter (:151) — preInit WRITES the `_canDebugLog` field
// the log GUARD reads (the pair shares the debug-state domain; the
// `_wasInCompactMode` field belongs to OTHER ports' domains — the
// init/restore rows, out of this slice).

/// State witness of `preInit()` — the two fields it WRITES
/// (:81 / :85 — `this._wasInCompactMode` / `this._canDebugLog`; the
/// written-state convention B228/B361 — the port RETURNS the pair,
/// the host applies the writes to its singleton). MINIMAL slice:
/// `_wasInCompactMode`'s OTHER consumers (`:147` preference seeding,
/// `:178-180`/`:381`/`:436-438` typeof-guards + deletes) are OTHER
/// queue rows' domains — recorded, not touched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactModeStartupState {
    /// The `this._wasInCompactMode` field (the first pref's value).
    pub was_in_compact_mode: bool,
    /// The `this._canDebugLog` field (the second pref's value; the
    /// `log` guard below READS it — the pair domain).
    pub can_debug_log: bool,
}

/// Clean-room `preInit()`. Original
/// `src/zen/compact-mode/ZenCompactMode.mjs:80-91` (queue Q0955 —
/// size 12): TWO `Services.prefs.getBoolPref` reads —
/// `"zen.view.compact.enable-at-startup"` (default `false`, :82-83)
/// and `"zen.view.compact.debug"` (default `false`, :86-87) — the
/// KEYS and DEFAULTS are PORT-owned VERBATIM literals (the B361
/// port-owned-constants precedent); the field writes ride the
/// returned `CompactModeStartupState` witness; THEN
/// `this.addContextMenu()` (:90) — the queue Q0965 row is
/// NOT_STARTED, so the call is a HOST-conducted leg (the P5
/// recorded-seam precedent — `pinned_tab_events.rs` header:
/// dependencies whose queue rows are NOT_STARTED are modeled as
/// recorded seams, NOT ported). QUIRKS (recorded, NOT fixed):
/// (1) READ-then-CALL order — BOTH pref reads ride BEFORE the
/// `addContextMenu` call (the original's write-then-call order is
/// PRESERVED — the B228 order precedent); (2) the defaults are
/// LITERAL `false` (NOT the attribute-based `preference` getter of
/// Q0958 — different mechanism entirely); (3) the field values pass
/// through UNCHANGED (no coercion — `getBoolPref` returns a bool);
/// (4) `_canDebugLog` stays `undefined` on the singleton until
/// preInit runs (the `log` guard below relies on JS falsiness for
/// the pre-init window — recorded, the port takes the resolved
/// bool); (5) the `#`-free `this`-method convention is DROPPED
/// (B171). Probe b230_probe.js P1.1-P1.8.
pub fn pre_init(
    mut get_bool_pref: impl FnMut(&str, bool) -> bool,
    add_context_menu: impl FnOnce(),
) -> CompactModeStartupState {
    // JS: this._wasInCompactMode = Services.prefs.getBoolPref(
    //       "zen.view.compact.enable-at-startup",
    //       false
    //     );
    let was_in_compact_mode = get_bool_pref("zen.view.compact.enable-at-startup", false);
    // JS: this._canDebugLog = Services.prefs.getBoolPref(
    //       "zen.view.compact.debug",
    //       false
    //     );
    let can_debug_log = get_bool_pref("zen.view.compact.debug", false);
    // JS: this.addContextMenu(); — Q0965 NOT_STARTED: host leg.
    add_context_menu();
    CompactModeStartupState {
        was_in_compact_mode,
        can_debug_log,
    }
}

/// Clean-room `log(...args)`. Original
/// `src/zen/compact-mode/ZenCompactMode.mjs:151-156` (queue Q0957 —
/// size 6): the `_canDebugLog` guard, then `console.debug` with the
/// VERBATIM prefix `"[Zen Compact Mode]"` (SPACES, NO trailing
/// colon — unlike the family prefixes `"ZenWindowSync:"` /
/// `"[gZenWorkspaces]:"`; probe P2.3 pins the shape) and the SPREAD
/// args in order. SHAPE precedent: the Q2635 `manager_getters::log`
/// and the Q2099 `zen_window_sync::log` (same guard+prefix+spread
/// structure — family convention `args: &[&str]` + `emit:
/// impl FnOnce(Vec<String>)`). The guard flag is the host-supplied
/// field read (the pre-init `undefined` window collapses to `false`
/// — quirk (4) above); the console is the emit seam. QUIRKS
/// (recorded, NOT fixed): (1) disabled guard -> TOTAL SILENCE (no
/// emit call at all); (2) empty args -> payload = [prefix] ONLY;
/// (3) the prefix is a STRING argument (NOT interpolated into one
/// string — `console.debug` receives them as separate arguments).
/// NOTE: deliberately NOT flat re-exported — the name collides with
/// the common module's flat re-export (`log` from `pgo_training`,
/// `src/zen/common/mod.rs:68`) at the zen:: glob level (the
/// B121/B172 precedent — same as `zen_window_sync::log` /
/// `manager_getters::log`); canonical path
/// `zen::compact_mode::startup_debug::log`. Probe
/// b230_probe.js P2.1-P2.6.
pub fn log(can_debug_log: bool, args: &[&str], emit: impl FnOnce(Vec<String>)) {
    // JS: if (this._canDebugLog) {
    if can_debug_log {
        // JS: console.debug("[Zen Compact Mode]", ...args);
        // the prefix literal — VERBATIM (spaces, NO trailing colon).
        let mut payload = vec!["[Zen Compact Mode]".to_string()];
        // JS: `...args` — the spread preserves the argument order.
        payload.extend(args.iter().map(|&arg| arg.to_string()));
        emit(payload);
    }
}
