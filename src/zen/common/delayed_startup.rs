// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` delayed-startup observer units (B253 + B254 + B256).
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
//!
//! B254 ports the SECOND member — the nsIObserver entry `observe`
//! (`:102-109`, Q0769): the gate on the VERBATIM topic literal +
//! the HOST-EXTRACTED window-identity bool (the ambient `window`
//! global host-side — the B356/B239 carrier precedent), then the
//! DIRECT call of this guard (:106 — the state + remove seams ride
//! through as pass-through parameters) and the
//! `delayedStartupFinished` seam (:107 — Q0770, a LATER port;
//! closure-injection B006/B252 shape). The canonical name `observe`
//! is shared repo-wide (the boosts/glance/mods/sessionstore ports
//! each export their own `observe` — the PRE-EXISTING glob-
//! ambiguity class at `zen::` level); within `zen::common` the
//! name is FREE (verified at design time — the B243 lesson); the
//! named re-export in common/mod.rs is well-defined. QUIRKS
//! (recorded NOT fixed): the JS && SHORT-CIRCUITS (the window leg
//! is READ only when the topic matches) vs the carrier model
//! (host-eager bool — the B239/B356 eager/lazy class); `==` on
//! object operands (aSubject/window) is reference equality anyway;
//! the guard's clear-before-remove order propagates THROUGH the
//! direct call (inherited from B253).
//!
//! B256 ports the THIRD member — the deferred-initialisation body
//! `delayedStartupFinished` (`:111-143`, Q0770) — completing the
//! trio (the observe doc recorded "Q0770 is an NS position — a
//! LATER port"; this port is the host-side wiring target of the
//! observe seam): the outer `promiseInitialized.then` registration
//! (the Q0754 lazy-callback shape; the TWO awaits :113-114 are
//! host-side ordering — the B252 no-fabrication class), the
//! compact-mode init seam, the hasAttribute("breakout-extend")
//! gate (the chrome.rs:617 literal-in-port shape), the cross-house
//! DONE seams (updateTabsToolbar Q0798 / closeWatermark B251 /
//! _invalidateBookmarkContainers spaces), the arrowscrollbox
//! lookup + setAttribute (the welcome_ops / library_ops precedents;
//! the no-null-guard quirk recorded), the isReady Rc<RefCell<bool>>
//! carrier (the B246 'static-boundary class — the write sits inside
//! the B150 boxed callback) and the #initialized.resolve() seam (the initialized_promise
//! module doc recorded :128 as the resolve call site), and the
//! setTimeout leg with the FUSED PlacesToolbar seam (the
//! animate_then boxed-continuation precedent — the optional chain +
//! ?? fallback + catch/then chaining are host-side promise
//! machinery). QUIRKS (recorded NOT fixed): no async wait
//! fabricated (the host runs the callback after all three promises
//! settle); the JS chain throws on a missing arrowscrollbox element
//! (the u64 handle cannot represent null); the rebuild chain ALWAYS
//! continues to the invalidation (the fallback converges; the catch
//! swallows into console.error).

use std::cell::RefCell;
use std::rc::Rc;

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

/// Clean-room port: the nsIObserver entry (`observe(aSubject,
/// aTopic)`, `src/zen/common/modules/ZenStartup.mjs:102-109`,
/// Q0769 — size 8, DOM=yes (the window-identity leg), ffi=yes
/// (nsIObserver interface dispatch — host-side registration);
/// plain public interface method → free-fn convention — B171; the
/// body has NO switch/match (single gate-if) — the GOAL section 3
/// per-branch rule names switch/match branches ONLY, so the
/// floor-7 set stands alone). THREE beats in source order. (1)
/// :105 the GATE: `if (aTopic == "browser-delayed-startup-finished"
/// && aSubject == window)` — the topic leg compares against the
/// VERBATIM literal IN the port (the B115/B118 precedent; the
/// literal appears at TWO sites in the home — this gate and the
/// guard's :99 remove — mirroring the JS source structure: TWO
/// anonymous literals, no named const in the source; the B240
/// shared-const form applied ONLY when the source has a named
/// constant); the window leg is the HOST-EXTRACTED bool carrier
/// (the ambient `window` global host-side — the B356/B239
/// presence-bool precedent; QUIRK: the JS && SHORT-CIRCUITS — the
/// window leg is READ only when the topic matches; the carrier
/// model receives the bool PRECOMPUTED host-eager — the B239/B356
/// eager/lazy class, unobservable at the port level; QUIRK: `==`
/// on object operands (aSubject/window) is reference equality
/// anyway — no semantic difference for references). (2) :106 the
/// GUARD — `this.#stopObservingDelayedStartup()` — the DIRECT call
/// of this module's `stop_observing_delayed_startup` (B253; the
/// module doc records the intent): the state + remove seams ride
/// through as pass-through parameters (`observing: &mut bool` +
/// `remove_observer: impl FnMut(&str)` — moved into the guard, NO
/// mut binding needed here); the guard's clear-before-remove order
/// propagates THROUGH the call (inherited from B253 — unobservable
/// at the seam level). (3) :107 the DELAYED leg —
/// `this.delayedStartupFinished()` — the closure-injection seam
/// `delayed_startup_finished: impl FnOnce()` (the B006/send_notify +
/// B252 precedent; Q0770 is an NS position — a LATER port). The
/// port returns nothing (the JS method returns undefined). The
/// comment at :103-104 (the deferral purpose — the window has
/// finished painting and starting up) rides the module doc. Probe
/// b254_probe.js P1.1-P1.7.
pub fn observe(
    subject_is_window: bool,
    topic: &str,
    observing: &mut bool,
    remove_observer: impl FnMut(&str),
    delayed_startup_finished: impl FnOnce(),
) {
    // JS: if (aTopic == "browser-delayed-startup-finished" && aSubject == window) {
    if topic == "browser-delayed-startup-finished" && subject_is_window {
        // JS: this.#stopObservingDelayedStartup();
        stop_observing_delayed_startup(observing, remove_observer);
        // JS: this.delayedStartupFinished();
        delayed_startup_finished();
    }
}

/// Clean-room port: the deferred-initialisation body
/// (`delayedStartupFinished()`,
/// `src/zen/common/modules/ZenStartup.mjs:111-143`, Q0770 — size 33,
/// DOM=yes (the gURLBar/document legs),
/// ffi=yes (the ambient XPCOM globals ride the host-side seams),
/// high/complex) — the THIRD member of the delayed-startup trio
/// (B253 guard + B254 entry — the observe doc recorded "Q0770 is an
/// NS position — a LATER port"; this port completes the family: the
/// host-side wiring target of observe's `delayed_startup_finished`
/// seam). Plain public interface method → free-fn convention — B171.
/// The body has NO switch/match (a single gate-if on the
/// hasAttribute leg) — the GOAL section 3 per-branch rule names
/// switch/match branches ONLY, so the floor-7 set stands alone.
/// THIRTEEN params — `#[allow(clippy::too_many_arguments)]` (the
/// chrome.rs:717/720 + :838 precedent class); the param order
/// mirrors the FIRST ENCOUNTER in the source (the B255 discipline).
/// ALL beat-seams carry `+ 'static` (the B150 boxed callback
/// captures them — the B246 'static-boundary class; the witness
/// side clones the Rc per closure — the B246 t4 pattern).
/// Probe b256_probe.js P1.1-P1.7 — the FIRST probe run FAILED (an
/// orchestration error: the mirrored method was never invoked before
/// settle — the B255 pin-spect class): fixed in the probe BEFORE the
/// port; the ground-truth workflow worked as designed.
///
/// BEATS in source order. (1) :112 the OUTER THEN registration —
/// `gZenWorkspaces.promiseInitialized.then(async () => {...})` — the
/// `promise_initialized_then: impl FnOnce(Box<dyn FnOnce() + 'static>)`
/// seam — the B150 boxed-closure convention (zen_folder.rs:847 — the
/// SAME seam name `promise_initialized_then`: "the callback
/// REGISTERED now, its body runs ONLY when the host FIRES the
/// promise"); the LAZY class: the body runs ONLY when the promise
/// settles — probe P1.3 pins the never-settling case. `gZenWorkspaces
/// .promiseInitialized` is the ambient ZenWorkspaces promise (0
/// queue rows). QUIRK (recorded NOT fixed): the JS callback is ASYNC
/// with TWO awaits (:113-114 — `delayedStartupPromise` — the ambient
/// global zen.globals.mjs:52 — and
/// `SessionStore.promiseAllWindowsRestored`) — the port fabricates
/// NO async wait (the B252 host-side-timing class; the
/// initialized_promise doctrine — "no then/await, no event loop");
/// the host runs the callback after ALL THREE promises settle.
/// SHAPE note: the generic R form (`impl FnOnce(R)`, the Q0754
/// shape) was REJECTED by E0308 (a caller-chosen type parameter
/// vs the port-built closure) and the `&mut dyn FnOnce()` seam
/// alternative was EMPIRICALLY rejected in scratch (E0161/E0507 —
/// a dyn FnOnce cannot be called or moved through a &mut); the
/// B150 'static box is the form that compiles. (2) :115
/// `gZenCompactModeManager.init();` — the ambient global object
/// method (ZenCompactMode.mjs:70 object literal; init :93 — the
/// nearest queue row Q0956 NS attribution-unconfirmed collision);
/// the seam is host-wired regardless. (3) :117-119 the gate —
/// `if (gURLBar.hasAttribute("breakout-extend")) { gURLBar.focus(); }`
/// — the `has_attribute` seam (the chrome.rs:617 precedent — the
/// VERBATIM literal rides IN the port at the call site; the gate
/// evaluates LAZILY — matching the JS evaluation order; the gURLBar
/// binding is the host-side ambient). The :116 comment (the
/// issue-7605 fix — "specially in compact mode") rides this doc.
/// (4) :122 `gZenUIManager.updateTabsToolbar();` — the DONE unit
/// (Q0798 tabs_toolbar.rs:132 — a DIFFERENT house file) — the
/// cross-house seam (the B255 create_update_animation precedent
/// class — the DONE unit wired host-side with its own input; the
/// :120-121 comments — the tabs-toolbar size hack — ride this doc).
/// (5) :123 `this.closeWatermark();` — the DONE unit (B251
/// watermark.rs:155 — a DIFFERENT house file, the SAME original) —
/// the cross-house seam (its SEVEN params are NOT threaded through —
/// the host wires `watermark::close_watermark` with its own seams;
/// the B255 precedent). (6) :124-126 `document.getElementById(
/// "tabbrowser-arrowscrollbox").setAttribute("orient", "vertical");`
/// — the `get_element_by_id` seam (the welcome_ops precedent — the
/// VERBATIM literal in the port, the opaque u64 handle) + the
/// `set_attribute` seam (the library_ops/zen_window_sync precedent —
/// (u64, attr, value); the handle is opaque — the witness carries
/// the literals). QUIRK (recorded NOT fixed): NO null guard — the JS
/// chain THROWS when the element is absent; the u64 handle cannot
/// represent null (the welcome_ops precedent class); the host-side
/// absence behaviour is unobservable at the port level. (7) :127
/// `this.isReady = true;` — the public field (ZenStartup.mjs:20) —
/// the `Rc<RefCell<bool>>` CARRIER — the B246 'static-boundary
/// doctrine: the B253 `&mut bool` DIRECT shape is UNAVAILABLE here
/// (the field write sits INSIDE the B150 boxed 'static callback —
/// an &mut capture would break the 'static bound); the caller
/// observes the write through the shared cell (asserted as a
/// VALUE, never an event). (8) :128 `this.#initialized.resolve();` — the resolve
/// member of `#initialized = Promise.withResolvers()` (:18) — the
/// `initialized_resolve` seam (the Q0754 resolve-as-callable
/// precedent; the initialized_promise.rs module doc RECORDED :128 as
/// the resolve call site). The opaque InitializedResolve marker — no
/// promise machinery fabricated. (9) :130-141 the setTimeout leg:
/// the `set_timeout` seam (the picker_actions/manager_lifecycle
/// precedent class — the timer registers the callback; the port
/// fabricates NO async clock; NO delay literal in the source — the
/// JS default is the host's, NOT invented in the port); the
/// callback is `Box<dyn FnOnce() + 'static>` (the close_watermark
/// animate_then boxed-continuation precedent class — the host may
/// fire it later). :134-137 — `const rebuilt = document
/// .getElementById("PlacesToolbar")?._placesView?.promiseRebuilt()
/// ?? Promise.resolve();` — the FUSED `places_rebuilt_then` seam
/// (the animate_then precedent class): the DOM lookup + the DOUBLE
/// optional chain + the ?? nullish fallback + the catch/then
/// chaining are ALL host-side promise/DOM machinery (the B252
/// host-side-timing class; NO Rust promise precedent existed at
/// design time — the fusion is the clean-room answer: the port
/// carries the VERBATIM element id "PlacesToolbar" + the
/// invalidation continuation). The :131-133 comments (the
/// anti-interleave intent — "the two async rebuilds don't interleave
/// and duplicate bookmarks"; "promiseRebuilt() returns undefined
/// when no rebuild is in flight") ride this doc. QUIRK: the chain
/// ALWAYS continues to the invalidation (the fallback converges; the
/// catch swallows errors into console.error — the :139 leg). :140
/// `.then(() => gZenWorkspaces._invalidateBookmarkContainers())` —
/// the `invalidate_bookmark_containers` seam — the DONE unit (spaces
/// manager_getters.rs:3470 — a DIFFERENT house tree; the cross-house
/// seam; the `+ 'static` bound — the boxed continuation carries it).
#[allow(clippy::too_many_arguments)]
pub fn delayed_startup_finished(
    promise_initialized_then: impl FnOnce(Box<dyn FnOnce() + 'static>),
    compact_mode_init: impl FnOnce() + 'static,
    has_attribute: impl FnOnce(&'static str) -> bool + 'static,
    urlbar_focus: impl FnOnce() + 'static,
    update_tabs_toolbar: impl FnOnce() + 'static,
    close_watermark: impl FnOnce() + 'static,
    get_element_by_id: impl FnOnce(&'static str) -> u64 + 'static,
    set_attribute: impl FnOnce(u64, &'static str, &'static str) + 'static,
    is_ready: Rc<RefCell<bool>>,
    initialized_resolve: impl FnOnce() + 'static,
    set_timeout: impl FnOnce(Box<dyn FnOnce() + 'static>) + 'static,
    places_rebuilt_then: impl FnOnce(&'static str, Box<dyn FnOnce() + 'static>) + 'static,
    invalidate_bookmark_containers: impl FnOnce() + 'static,
) {
    // JS: gZenWorkspaces.promiseInitialized.then(async () => {
    promise_initialized_then(Box::new(move || {
        // JS: await delayedStartupPromise;
        // JS: await SessionStore.promiseAllWindowsRestored;
        // — both awaits are HOST-SIDE ordering (the B252 class): the
        // port fabricates NO async wait; the host runs this callback
        // after all three promises settle (see the module doc).
        // JS: gZenCompactModeManager.init();
        compact_mode_init();
        // JS: if (gURLBar.hasAttribute("breakout-extend")) {
        if has_attribute("breakout-extend") {
            // JS: gURLBar.focus();
            urlbar_focus();
        }
        // JS: gZenUIManager.updateTabsToolbar();
        update_tabs_toolbar();
        // JS: this.closeWatermark();
        close_watermark();
        // JS: document
        //       .getElementById("tabbrowser-arrowscrollbox")
        //       .setAttribute("orient", "vertical");
        let arrowscrollbox = get_element_by_id("tabbrowser-arrowscrollbox");
        set_attribute(arrowscrollbox, "orient", "vertical");
        // JS: this.isReady = true;
        *is_ready.borrow_mut() = true;
        // JS: this.#initialized.resolve();
        initialized_resolve();
        // JS: setTimeout(() => { ... });
        set_timeout(Box::new(move || {
            // JS: const rebuilt = document
            //       .getElementById("PlacesToolbar")
            //       ?._placesView?.promiseRebuilt() ?? Promise.resolve();
            // JS: rebuilt.catch(console.error)
            //       .then(() => gZenWorkspaces._invalidateBookmarkContainers());
            places_rebuilt_then(
                "PlacesToolbar",
                Box::new(move || {
                    // JS: gZenWorkspaces._invalidateBookmarkContainers()
                    invalidate_bookmark_containers();
                }),
            );
        }));
    }));
}
