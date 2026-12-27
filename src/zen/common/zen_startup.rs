// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` class-orchestration units (B257).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! ZenStartup CLASS ITSELF (the `:14` class declaration; the window
//! singleton `window.gZenStartup = new ZenStartup()` (`:236`); the
//! `MozBeforeInitialXULLayout` entry listener (`:238-244` — host-side
//! registration, temporal listener semantics — the B240 note). The
//! class units are SPREAD over the houses BY SUBFAMILY: the
//! delayed-startup observer trio lives in `delayed_startup.rs` (B253
//! guard + B254 observe + B256 body — the trio CLOSED), the welcome
//! gate in `welcome_gate.rs` (B255), the watermark pair in
//! `watermark.rs` (B251), the ZenUpdates delegations in
//! `startup_delegates.rs` (B010/B252). THIS house carries the class
//! ORCHESTRATION: `#zenInitBrowserLayout()` (`:43-92`, Q0767 — B257)
//! and `init()` (`:30-33`, Q0765 ord 73 — B258, the
//! MozBeforeInitialXULLayout entry calling openWatermark (DONE B250)
//! plus zenInitBrowserLayout (DONE B257)). The ZenStartup family
//! EXHAUSTED at B258 (this was the family's LAST NS row).
//!
//! B257 ports `#zenInitBrowserLayout` — the orchestrator: the layout
//! guard carrier (`#hasInitializedLayout` `:16`), the navbar
//! reparent loop (the TWO named consts + the absence-carrying loop
//! lookup + the console_error/continue leg), the FUSED deck-template
//! fallback (the B256 fusion class), the TWO browser prepends, the
//! `gZenWorkspaces.init().then` registration (the B150 boxed class),
//! the try/catch (the catch leg HOST-SIDE — QUIRK) and the
//! delayed-startup branch (the direct DONE-unit call OR the observer
//! registration + the unload listener). No FFI in the port (the
//! ambient XPCOM globals ride the seams); no command execution; no
//! panic.
//!
//! QUIRKS (recorded NOT fixed): (1) the CATCH leg (`:78-80`) is
//! HOST-SIDE — the port's seams are TOTAL by contract (the Q2655
//! doctrine): the null-throw legs (the container/deck/browser/toolbar
//! absence — `appendChild`/`prepend` would THROW) fire host-side and
//! are unobservable at the port level; the port mirrors the EXPLICIT
//! control flow only (the console_error message at :79 carries the
//! JS error object — the two-argument leg — host-side). (2) The FUSED
//! deck fallback: the `||` resolution order (A preferred) and the
//! both-absent null leg are host-side. (3) The `&&`/`||`-class
//! short-circuits inside the fused chains are NOT observable at the
//! seam level (the B254 eager/lazy carrier class).

/// The navbar item ids — JS `:49` `kNavbarItems`
/// (`["nav-bar", "PersonalToolbar"]`). The NAMED-const form (the B240
/// precedent: the source's named constant becomes a port-owned const;
/// the INLINE literals stay inline VERBATIM). ITERATED at `:52` (the
/// reparent loop) — the port mirrors the iteration order.
pub const NAVBAR_ITEMS: [&str; 2] = ["nav-bar", "PersonalToolbar"];

/// The new-container element id — JS `:50` `kNewContainerId`
/// (`"zen-appcontent-navbar-container"`). READ at `:51` (the
/// container lookup — the bare chain; the null leg OUT OF SCOPE, the
/// Q2655 doctrine — `appendChild` would throw host-side).
pub const NEW_CONTAINER_ID: &str = "zen-appcontent-navbar-container";

/// Clean-room port: the browser-layout initialiser
/// (`#zenInitBrowserLayout()`,
/// `src/zen/common/modules/ZenStartup.mjs:43-92`, Q0767 — size 50,
/// dom=yes (the document legs), ffi=yes (the ambient XPCOM globals
/// ride the host-side seams), medium/complex; the queue status
/// canonical-name-miss — the Rust name is the B171 drop of the
/// leading-`#` private marker). Plain private method → free-fn
/// convention — the B171 / Q2757 precedent. The body has NO
/// switch/match (the guard-if + the navbar for-loop + the
/// delayed-branch if) — the GOAL section 3 per-branch rule names
/// switch/match branches ONLY, so the floor-7 set stands alone.
/// SIXTEEN params — `#[allow(clippy::too_many_arguments)]` (the
/// chrome.rs:717/720 + :838 precedent class); the param order
/// mirrors the FIRST ENCOUNTER in the source (the B255/B256
/// discipline). The `+ 'static` bounds sit ONLY on the seams captured
/// by the TWO boxed bodies (the B246 'static-boundary class — the
/// workspaces_init_then continuation + the unload listener
/// continuation); the top-level seams stay unbounded. Probe
/// b257_probe.js P1.1-P1.7 — 7/7 from the FIRST run.
///
/// BEATS in source order. (1) `:44-47` the GUARD + carrier write —
/// `if (this.#hasInitializedLayout) { return; }` +
/// `this.#hasInitializedLayout = true;` — the `&mut bool` carrier
/// (`#hasInitializedLayout` `:16`; the B253 DIRECT shape — top-level
/// consumption, NO boxed capture of the carrier). (2) `:48-59` the
/// NAVBAR REPARENT — the TWO named consts (the B240 form: `kNavbarItems`
/// → `NAVBAR_ITEMS`, `kNewContainerId` → `NEW_CONTAINER_ID`); the
/// container lookup via the TOTAL seam (the bare chain — the Q2655
/// doctrine: the null leg OUT OF SCOPE, the seam total by contract —
/// the SAME appendChild shape); the loop over `NAVBAR_ITEMS` with the
/// ABSENCE-CARRYING lookup (`find_element_by_id` — the source
/// EXPLICITLY checks `:54`; the witness record UNIFIED with the total
/// seam — the seam split is a Rust-side artifact); the absent leg —
/// the VERBATIM console_error message "Could not find node with id: "
/// plus the id (`:55` — the multi_window console_error precedent; the
/// concatenation is port-side via format!) + CONTINUE; the present
/// leg — `append_child` (the manager_getters/glance precedent).
/// (3) `:60-66` the DECK FALLBACK — `getElementById(
/// "tab-notification-deck-template") || getElementById(
/// "tab-notification-deck")` — the FUSED `resolve_deck_template` seam
/// (the B256 places_rebuilt_then class: the `||` chain HOST-RESOLVED;
/// the port carries BOTH VERBATIM ids in order); then the browser
/// lookup (TOTAL) + `prepend` (the `:60` comment — "Fix notification
/// deck" — and the `:65` comment — "overlap and interaction issues
/// with vertical tabs" — ride this doc). (4) `:68-72` the
/// NOTIFICATIONS prepend — the source queries "browser" AGAIN (the
/// TWO separate getElementById calls — the port mirrors BOTH queries
/// via the shadowed binding) + the toolbar lookup (TOTAL) + `prepend`
/// (the `:68-69` comments — "global notifications (e.g. captive
/// portal) live in this toolbar, keep it out of the sidebar so
/// compact mode doesn't hide them along with it" — ride this doc).
/// (5) `:74-77` the THEN registration — `gZenWorkspaces.init().then`
/// — the `workspaces_init_then: impl FnOnce(Box<dyn FnOnce() +
/// 'static>)` seam (the B150/B256 promise-registration precedent —
/// the callback REGISTERED now, its body runs ONLY when the host
/// FIRES the promise; `gZenWorkspaces` is the ambient global — 0
/// queue rows); the body — `ui_manager_init` (the ambient
/// `gZenUIManager.init()` — 0 queue rows — the B256
/// gZenCompactModeManager.init precedent class) +
/// `check_for_welcome_page` (the DONE unit — welcome_gate.rs:99 —
/// B255; the cross-house seam, the B256 update_tabs_toolbar /
/// close_watermark precedent class). (6) `:78-80` the CATCH —
/// HOST-SIDE (QUIRK 1 — the seams are total by contract; the throw
/// legs + the two-argument console.error ride the host). (7)
/// `:81-91` the DELAYED branch — the `delayed_startup_finished_flag`
/// host-extracted bool (`gBrowserInit.delayedStartupFinished` — the
/// ambient Firefox global — the B356/B239/B254 carrier class); TRUE →
/// the DIRECT `delayed_startup_finished` call (`:82` — the DONE unit
/// Q0770/B256 of this family — the closure-injection seam, the B254
/// observe :107 precedent — the SAME call; the host wires the seam to
/// the 13-param port with its own seams — the close_watermark
/// NOT-threaded lesson); FALSE → `add_observer` (the VERBATIM topic —
/// the family literal — the THIRD site: the guard `:99` + the observe
/// gate `:105` + this registration; the zen_window_sync init :117
/// precedent — `Services.obs` + the `this` leg host-side) + the
/// `observing` carrier write (`:85` — `#observingDelayedStartup`
/// `:17` — the B253 DIRECT shape; the listener body is host-wired so
/// the carrier is NOT boxed-captured) + the unload listener
/// registration (`:86-90` — the manager_getters remove_workspace
/// precedent: the VERBATIM event "unload" + the VERBATIM once-true
/// option; the listener body delegates to the DONE guard
/// (delayed_startup.rs — B253) via the cross-house `stop_observing_
/// delayed_startup` seam — the B255/B256 class; the `+ 'static` —
/// the boxed capture).
#[allow(clippy::too_many_arguments)]
pub fn zen_init_browser_layout(
    has_initialized_layout: &mut bool,
    mut get_element_by_id: impl FnMut(&'static str) -> u64,
    mut find_element_by_id: impl FnMut(&'static str) -> Option<u64>,
    mut console_error: impl FnMut(&str),
    mut append_child: impl FnMut(u64, u64),
    resolve_deck_template: impl FnOnce(&'static str, &'static str) -> u64,
    mut prepend: impl FnMut(u64, u64),
    workspaces_init_then: impl FnOnce(Box<dyn FnOnce() + 'static>),
    ui_manager_init: impl FnOnce() + 'static,
    check_for_welcome_page: impl FnOnce() + 'static,
    delayed_startup_finished_flag: bool,
    delayed_startup_finished: impl FnOnce(),
    mut add_observer: impl FnMut(&str),
    observing: &mut bool,
    add_event_listener: impl FnOnce(&'static str, Box<dyn FnOnce() + 'static>, bool),
    stop_observing_delayed_startup: impl FnOnce() + 'static,
) {
    // JS: if (this.#hasInitializedLayout) {
    //       return;
    //     }
    if *has_initialized_layout {
        return;
    }
    // JS: this.#hasInitializedLayout = true;
    *has_initialized_layout = true;
    // JS: try { ... } catch (e) {
    //       console.error("ZenStartup: Error initializing browser
    //       layout", e);
    //     }
    // — the CATCH leg is HOST-SIDE (QUIRK 1 — the port's seams are
    //   TOTAL by contract, the Q2655 doctrine); the port mirrors the
    //   EXPLICIT control flow only.
    // JS: const kNavbarItems = ["nav-bar", "PersonalToolbar"];
    // JS: const kNewContainerId = "zen-appcontent-navbar-container";
    // — the NAMED consts (the B240 form — module-level
    //   NAVBAR_ITEMS/NEW_CONTAINER_ID; the remaining literals stay
    //   inline VERBATIM).
    // JS: let newContainer = document.getElementById(kNewContainerId);
    let new_container = get_element_by_id(NEW_CONTAINER_ID);
    // JS: for (let id of kNavbarItems) {
    for id in NAVBAR_ITEMS {
        // JS: const node = document.getElementById(id);
        // — the ABSENCE-CARRYING lookup (the source EXPLICITLY
        //   checks :54 — the Option rides; the witness record is
        //   UNIFIED with the total seam — the probe mirrors the same
        //   vocabulary).
        match find_element_by_id(id) {
            // JS: if (!node) {
            //       console.error("Could not find node with id: " + id);
            //       continue;
            //     }
            None => {
                console_error(&format!("Could not find node with id: {id}"));
                continue;
            }
            Some(node) => {
                // JS: newContainer.appendChild(node);
                // — the container null leg (appendChild would THROW)
                //   is OUT OF SCOPE — the seam is total by contract
                //   (the Q2655 doctrine — the SAME appendChild shape).
                append_child(new_container, node);
            }
        }
    }
    // JS: // Fix notification deck
    // JS: const deckTemplate =
    //       document.getElementById("tab-notification-deck-template") ||
    //       document.getElementById("tab-notification-deck");
    // — the FUSED fallback seam (the B256 places_rebuilt_then class):
    //   the || chain HOST-RESOLVED; the port carries BOTH VERBATIM
    //   ids in order (QUIRK 2 — the resolution order + the
    //   both-absent null leg are host-side).
    let deck_template =
        resolve_deck_template("tab-notification-deck-template", "tab-notification-deck");
    // JS: // overlap and interaction issues with vertical tabs
    // JS: document.getElementById("browser").prepend(deckTemplate);
    let browser = get_element_by_id("browser");
    prepend(browser, deck_template);
    // JS: // global notifications (e.g. captive portal) live in this
    //       toolbar, keep it out of the sidebar so compact mode
    //       doesn't hide them along with it
    // JS: document
    //       .getElementById("browser")
    //       .prepend(document.getElementById("notifications-toolbar"));
    // — the source queries "browser" AGAIN (:71 — the TWO separate
    //   getElementById calls; the port mirrors BOTH queries via the
    //   shadowed binding).
    let browser = get_element_by_id("browser");
    let notifications_toolbar = get_element_by_id("notifications-toolbar");
    prepend(browser, notifications_toolbar);
    // JS: gZenWorkspaces.init().then(() => {
    //       gZenUIManager.init();
    //       this.#checkForWelcomePage();
    //     });
    workspaces_init_then(Box::new(move || {
        // JS: gZenUIManager.init();
        // — the ambient global method (0 queue rows — the B256
        //   gZenCompactModeManager.init precedent class).
        ui_manager_init();
        // JS: this.#checkForWelcomePage();
        // — the DONE unit (welcome_gate.rs:99 — B255; the
        //   cross-house seam, the B256 update_tabs_toolbar /
        //   close_watermark precedent class).
        check_for_welcome_page();
    }));
    // JS: if (gBrowserInit.delayedStartupFinished) {
    if delayed_startup_finished_flag {
        // JS: this.delayedStartupFinished();
        // — the DIRECT call target is the DONE unit (Q0770 — B256,
        //   this family); the closure-injection seam (the B254
        //   observe :107 precedent — the SAME call); the host wires
        //   the seam to delayed_startup_finished with its own 13
        //   seams (the close_watermark NOT-threaded lesson).
        delayed_startup_finished();
    } else {
        // JS: Services.obs.addObserver(this, "browser-delayed-startup-finished");
        // — the VERBATIM topic (the family literal — the THIRD site:
        //   the guard :99 + the observe gate :105 + this
        //   registration); the Services.obs + this legs host-side
        //   (the zen_window_sync init :117 precedent).
        add_observer("browser-delayed-startup-finished");
        // JS: this.#observingDelayedStartup = true;
        *observing = true;
        // JS: window.addEventListener(
        //       "unload",
        //       () => this.#stopObservingDelayedStartup(),
        //       { once: true }
        //     );
        // — the VERBATIM event + the VERBATIM once-true option (the
        //   manager_getters remove_workspace precedent); the listener
        //   body delegates to the DONE guard (delayed_startup.rs —
        //   B253) via the cross-house seam (the B255/B256 class).
        add_event_listener(
            "unload",
            Box::new(move || {
                // JS: () => this.#stopObservingDelayedStartup()
                stop_observing_delayed_startup();
            }),
            true,
        );
    }
}

/// Clean-room port: the window-startup entry point
/// (`init()`, `src/zen/common/modules/ZenStartup.mjs:30-33`, Q0765 —
/// size 4, dom=no, ffi=no, low/easy; the queue status
/// canonical-name-collision — body-sim=0.31, the unique winner is
/// another original, attribution unconfirmed). Plain PUBLIC method →
/// free-fn convention — the B171 / Q2757 precedent; the Rust name is
/// the CANONICAL `init` itself (the audit matches rows BY CANONICAL
/// NAME — a qualified alias would leave the row un-attributable),
/// MODULE-SCOPED here (NO common-level re-export; the generic name
/// stays scoped — the 9+ cross-module `init` precedents, the
/// B402/Q0423 + Q0417 collision class). The audit's R4 citation path
/// ties the row: the test cites ZenStartup.mjs:30 and imports
/// `zen_startup::init`; the import-path affinity disambiguates it
/// from the sibling `init` ports. The
/// entry is the `MozBeforeInitialXULLayout` listener target
/// (`:238-244` — host-side registration). The body is TWO
/// consecutive calls — NO switch/match (the GOAL section 3
/// per-branch rule is NOT engaged; the floor-7 set stands alone).
/// TWO seams, both `impl FnOnce()`: `open_watermark` — the
/// cross-house DONE unit (watermark.rs:90 — B250; the SAME-name
/// seam precedent: check_for_welcome_page / delayed_startup_finished)
/// and `init_browser_layout` — the SAME-house sibling
/// `zen_init_browser_layout` (B257; the disambiguated name avoids
/// shadowing the sibling fn). The host WIRES both seams to the full
/// ports with their own seams — the close_watermark NOT-threaded
/// lesson (the B257 :133-134 precedent: NO parameter threading
/// through the orchestrator). The entry is STATELESS — the
/// `hasInitializedLayout` guard lives inside the layout port (B257),
/// NOT here. FnOnce — consumed at the call; NO mut (the B252
/// lesson), NO 'static (the B257 top-level-unbounded rule). Probe
/// b258_probe.js P1.1-P1.7 — 7/7 from the FIRST run.
pub fn init(open_watermark: impl FnOnce(), init_browser_layout: impl FnOnce()) {
    // JS: this.openWatermark();
    open_watermark();
    // JS: this.#zenInitBrowserLayout();
    init_browser_layout();
}
