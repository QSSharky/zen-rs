// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` delayed-startup observer units (B253).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! delayed-startup observer subfamily: the teardown guard
//! `#stopObservingDelayedStartup()` (`:94-100`, Q0768), the
//! nsIObserver entry `observe(aSubject, aTopic)` (`:102-109`,
//! Q0769) and the deferred-initialisation body
//! `delayedStartupFinished()` (`:111-143`, Q0770); the state
//! field `#observingDelayedStartup` (`:17`). B253 ports the FIRST
//! member — the teardown guard: `if (!this.#observingDelayedStartup)
//! { return; } this.#observingDelayedStartup = false; Services.obs
//! .removeObserver(this, "browser-delayed-startup-finished");` —
//! the GUARD + clear + single VERBATIM topic MIRROR of the
//! zen_window_sync Q2098 `uninit` shape (`src/zen/sessionstore/
//! zen_window_sync.rs:146` — the observer-lifecycle semantic
//! sibling): the state field is the `&mut bool` carrier; the seam
//! is `mut remove_observer: impl FnMut(&str)` (`Services.obs` and
//! the `this` observer argument host-side, named after the call);
//! the VERBATIM topic literal lives IN the port (the B115/B118
//! precedent; the chrome.rs:523 single-topic shape). The flag is
//! cleared BEFORE the remove (the Q2098 order). The leading-`#`
//! private marker DROPS in the Rust name (the B171 / Q2757
//! precedent). The sibling units (observe Q0769,
//! delayedStartupFinished Q0770) port in LATER batches — observe
//! (:106) will call this guard directly. No DOM beyond the seam,
//! no FFI in the port (Services.obs is XPCOM — the queue's
//! ffi=yes flag rides the seam), no command execution, no panic.

/// Clean-room port: the delayed-startup observer teardown
/// (`#stopObservingDelayedStartup()`,
/// `src/zen/common/modules/ZenStartup.mjs:94-100`, Q0768 — size 7,
/// ffi=yes (Services.obs — the XPCOM service; the queue's flag
/// rides the host-side seam, no FFI in the port); plain private
/// method → free-fn convention — the B171 / Q2757 precedent (the
/// leading-`#` marker drops). THREE beats in source order. (1)
/// :95-97 the GUARD on the state field: `if
/// (!this.#observingDelayedStartup) { return; }` — the early
/// return writes NOTHING. (2) :98 the CLEAR: `this.#
/// observingDelayedStartup = false;` — BEFORE the remove (the
/// Q2098 order; the state is the `&mut bool` carrier — the DIRECT
/// shape precedent zen_window_sync.rs:146 `uninit`). (3) :99 the
/// REMOVE: `Services.obs.removeObserver(this, "browser-delayed-
/// startup-finished");` — the VERBATIM topic literal rides the
/// seam IN the port (the B115/B118 precedent; the chrome.rs:523
/// single-topic shape); `Services.obs` and the `this` observer
/// argument are the host-side seam (the Q2097/Q2098 precedent —
/// the seam receives ONLY the topic). QUIRK (recorded NOT fixed):
/// the clear-before-remove order is UNOBSERVABLE at the seam level
/// (the seam cannot see the field) — mirrored as written. The call
/// sites: the unload listener (:86-90, host-side `once: true`)
/// and `observe` (:106 — Q0769, a LATER port calls the guard
/// directly). The body has NO switch/match (single gate-if) — the
/// GOAL section 3 per-branch rule names switch/match branches
/// ONLY, so the floor-7 set stands alone. Probe b253_probe.js
/// P1.1-P1.7.
pub fn stop_observing_delayed_startup(observing: &mut bool, mut remove_observer: impl FnMut(&str)) {
    // JS: if (!this.#observingDelayedStartup) {
    //       return;
    //     }
    if !*observing {
        return;
    }
    // JS: this.#observingDelayedStartup = false;
    *observing = false;
    // JS: Services.obs.removeObserver(this, "browser-delayed-startup-finished");
    //     — the VERBATIM topic (:99); `Services.obs` and the
    //     `this` observer argument are the host-side seam (the
    //     zen_window_sync Q2097/Q2098 precedent).
    remove_observer("browser-delayed-startup-finished");
}
