// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub trait ZenUIComponent {
    fn get_markup(&self) -> String;
}

pub struct DefaultUIComponent;

impl ZenUIComponent for DefaultUIComponent {
    fn get_markup(&self) -> String {
        String::new()
    }
}

// --- B187: the ZenUIComponent browser-progress listener pair
//     (Q943+Q944 — ZenUIComponent.sys.mjs; the established
//     name-match home for this class's real ports — the
//     scaffolding above is KEPT UNTOUCHED, the chrome.rs B178
//     precedent; the early-batch Q0939 `create` row is a
//     recorded name-collision misattribution — the sync/model.rs
//     ContextualIdentityService domain, B177/B178 lesson).

/// Clean-room port: the tabs-progress listener registration
/// (`listenBrowserTabsProgress()`,
/// `src/zen/common/sys/ui/ZenUIComponent.sys.mjs:71-73`,
/// Q943 — size 3): the chain `this.#window.gBrowser.
/// addTabsProgressListener(this)` is host plumbing with no
/// observable data — modelled as the SINGLE seam call (the
/// startup.rs:205 XPCOM-chain / base_window B185 precedent —
/// recorded, not modelled); the window (`#window` — the
/// constructor-injected field, host-side state) AND the
/// component (`this` — the listener registration argument, the
/// nsIDOMEventListener pattern — cf. `handleEvent` /
/// `addEventListener` passing `this`) forward VERBATIM to the
/// seam; W and C are `?Sized` (the B182 E0277 lesson — fat
/// references); the seam runs EXACTLY ONCE (probe L1); the JS
/// method returns undefined → `()`. The external
/// `this.listenBrowserTabsProgress()` call sites
/// (ZenSpaceRoutingNavigation / ZenProgressBar) are method
/// dispatch — the queue row is the DEFINITION (multiplicity 1
/// by the B185 convention). Probe b187_probe.js L1-L4, L6,
/// P-L, P-T2.
pub fn listen_browser_tabs_progress<W: ?Sized, C: ?Sized>(
    window: &W,
    component: &C,
    add_tabs_progress_listener: impl FnOnce(&W, &C),
) {
    // JS: this.#window.gBrowser.addTabsProgressListener(this);
    add_tabs_progress_listener(window, component)
}

/// Clean-room port: the progress listener registration
/// (`listenBrowserProgress()`,
/// `src/zen/common/sys/ui/ZenUIComponent.sys.mjs:75-77`,
/// Q944 — size 3): the HOMOGENEOUS pair member — identical
/// shape to `listen_browser_tabs_progress`, the ONLY
/// difference the registration method name
/// (`addProgressListener` vs `addTabsProgressListener` —
/// host-side; probe L6 pins the pair homogeneity); the chain
/// is host plumbing (the single-seam precedent); the window +
/// component forward VERBATIM; `?Sized`; the seam EXACTLY
/// ONCE (probe L5); undefined → `()`. Probe b187_probe.js
/// L5, L6, P-L, P-T2.
pub fn listen_browser_progress<W: ?Sized, C: ?Sized>(
    window: &W,
    component: &C,
    add_progress_listener: impl FnOnce(&W, &C),
) {
    // JS: this.#window.gBrowser.addProgressListener(this);
    add_progress_listener(window, component)
}
