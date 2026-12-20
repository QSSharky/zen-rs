// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::sync::Arc;

pub struct ZenMultiWindowFeature {
    // In a real implementation, this would interact with the window manager.
    // For now, we mock the browsers and current browser.
}

impl ZenMultiWindowFeature {
    pub fn new() -> Self {
        Self {}
    }

    /// Mocked: returns all browser windows.
    pub fn get_browsers() -> Vec<String> {
        vec!["browser_1".to_string(), "browser_2".to_string()]
    }

    /// Mocked: returns the most recent browser window.
    pub fn get_current_browser() -> String {
        "browser_1".to_string()
    }

    /// Mocked: returns true if the current window is the active window.
    pub fn is_active_window(&self, window_id: &str) -> bool {
        window_id == Self::get_current_browser()
    }

    /// Returns true if the provided browser is the current browser.
    pub fn window_is_active(&self, browser_id: &str) -> bool {
        browser_id == Self::get_current_browser()
    }

    /// Asynchronously iterates over all windows as active, if the current window is active.
    pub async fn foreach_window_as_active<F>(&self, mut callback: F)
    where
        F: FnMut(String) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
    {
        if !self.is_active_window(&Self::get_current_browser()) {
            return;
        }
        let _ = self.foreach_window(callback).await;
    }

    /// Asynchronously iterates over all windows.
    pub async fn foreach_window<F>(&self, mut callback: F)
    where
        F: FnMut(String) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
    {
        for browser in Self::get_browsers() {
            if browser == "closed" {
                continue;
            }
            let _ = callback(browser).await;
        }
    }

    /// Synchronously iterates over all windows.
    pub fn foreach_window_sync<F>(&self, mut callback: F)
    where
        F: FnMut(String),
    {
        for browser in Self::get_browsers() {
            if browser == "closed" {
                continue;
            }
            callback(browser);
        }
    }
}

pub struct ZenDOMOperatedFeature;
impl ZenDOMOperatedFeature {
    pub fn new() -> Self {
        Self {}
    }
}

pub struct ZenPreloadedFeature;
impl ZenPreloadedFeature {
    pub fn new() -> Self {
        Self {}
    }
}

// --- Q0728: browsers (ZenCommonUtils.mjs:31) ---

/// Clean-room port: the browser-window enumerator getter
/// (`browsers`, `src/zen/common/modules/ZenCommonUtils.mjs:31-33`,
/// Q0728 — the `nsZenMultiWindowFeature` static getter, ported as
/// a free function over the host seam; NOTE the scaffold struct
/// `ZenMultiWindowFeature` ABOVE carries a MOCKED `get_browsers` —
/// the mock is LEFT UNTOUCHED (the `urlbar_close` mock-precedent;
/// the mock names differ from the canonical one, so both live
/// here side by side). ONE hop: `Services.wm.getEnumerator
/// ("navigator:browser")` — the aURL literal is port-owned
/// VERBATIM and SHARED with the Q0729 sibling (probe B4 pin); the
/// answer is the enumerator handle — the API never answers null
/// (the handle is ALWAYS present — `u64`, NOT `Option`; the
/// nullability differential vs the Q0729 window). Probe
/// b170_probe.js B1/B4/B5, P-B.
#[must_use]
pub fn browsers(get_enumerator: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return Services.wm.getEnumerator("navigator:browser");
    get_enumerator("navigator:browser")
}

// --- Q0729: currentBrowser (ZenCommonUtils.mjs:35) ---

/// Clean-room port: the most-recent-window getter (`currentBrowser`,
/// `src/zen/common/modules/ZenCommonUtils.mjs:35-37`, Q0729 — the
/// static-getter sibling of Q0728). ONE hop: `Services.wm.
/// getMostRecentWindow("navigator:browser")` — the SAME aURL
/// literal (probe B4 pins the shared literal); the answer MAY BE
/// NULL (no matching window — the API is nullable) → `Option<u64>`:
/// the present window passes VERBATIM (probe B2); the NULL answer
/// returns VERBATIM — the port NEVER fabricates a window (probe
/// B3). NOTE — the canonical name COLLIDES with the glance
/// module's `current_browser` (a DIFFERENT unit — the queue row
/// Q0729 carries the canonical-name-collision note): this port is
/// NOT re-exported at the common level (the ambiguous glob
/// warning lesson, B167) — reached via the full module path,
/// exactly as the test binaries and the audit attribution use.
/// Probe b170_probe.js B2–B5, P-B.
#[must_use]
pub fn current_browser(get_most_recent_window: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: return Services.wm.getMostRecentWindow("navigator:browser");
    get_most_recent_window("navigator:browser")
}

// --- Q0734: forEachWindowSync (ZenCommonUtils.mjs:67) ---

/// Carrier for the window read — the OBSERVED read-shape of the
/// `browser` object inside the Q0734 body: `browser.closed` (:70) is
/// the ONLY member the ported body itself reads. The callback receives
/// the carrier BY REFERENCE — JS passes the WHOLE window object to the
/// callback; the callback-side reads are host-bridge business and the
/// carrier grows with demand (the per-site read-shape lesson, B306
/// Q0607 precedent). Derived `Copy` so tests compare without lifetime
/// plumbing (ContentHandlerLink / EventModifiers precedent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowCarrier {
    pub closed: bool,
}

/// Clean-room port: the synchronous window iteration (`forEachWindowSync`,
/// `src/zen/common/modules/ZenCommonUtils.mjs:67-78`, Q0734 — size 12,
/// SYNC, dom=no ffi=no, easy). The class method reads NO `this` (it
/// iterates the STATIC `nsZenMultiWindowFeature.browsers` getter) —
/// the free function is the faithful mirror (the detached-call probe
/// P10 pins that the body never touches the receiver). The static
/// getter (:31-33 — `Services.wm.getEnumerator("navigator:browser")`)
/// is HOST STATE: `for...of` evaluates the iterable expression ONCE
/// per loop entry, so the items arrive as the slice parameter
/// (host-extract; the Q0728 port owns the getter itself).
/// QUIRKS (probe b309_probe.js 30/30 — Node host-language
/// reimplementation): (1) `continue` sits INSIDE the per-iteration
/// `try` (:71) with NO `finally` — the closed skip simply proceeds to
/// the next window (probe P2/P9); (2) the `try` is PER-ITERATION —
/// a throwing callback is caught (:74-76), logged via `console.error`,
/// and the loop CONTINUES with the next window (probe P4/P15); (3)
/// `console.error(e)` receives the THROWN VALUE VERBATIM — string,
/// object, null, undefined alike (probe P5); the Rust seam carries
/// the value as `String` (the applier/shortcuts throw-seam precedent)
/// — the host closure stringifies whatever it throws; (4) `if
/// (browser.closed)` is JS TRUTHINESS (:70) — falsy values (0, "",
/// null, undefined) count as NOT closed and the callback RUNS; the
/// carrier `closed: bool` carries the host-side truthiness conversion
/// (probe P6 pins the JS side); (5) the callback's RETURN value is
/// ignored — only a throw is observed (probe P7); (6) `console.error`
/// fires ONLY on a throw — never on normal iterations (probe P8);
/// (7) the closed read happens BEFORE the callback (probe P12) — a
/// closed window never reaches the callback, so a throwing callback
/// is unreachable for it (probe P14); (8) the JS function returns
/// undefined — the Rust `()` mirrors that. The mock `foreach_window_sync`
/// method on the scaffold struct ABOVE stays UNTOUCHED (the Q0728
/// mock-precedent note :96-99 — the names differ, both live side by
/// side); the async twin Q0733 `forEachWindow` (:54) is the standing
/// B269 async-class deferral.
pub fn for_each_window_sync(
    browsers: &[WindowCarrier],
    mut callback: impl FnMut(&WindowCarrier) -> Result<(), String>,
    mut console_error: impl FnMut(&str),
) {
    // JS: for (const browser of nsZenMultiWindowFeature.browsers) {
    //     try { if (browser.closed) { continue; } callback(browser); }
    //     catch (e) { console.error(e); } }
    for browser in browsers {
        // JS: if (browser.closed) { continue; } — the closed skip.
        if browser.closed {
            continue;
        }
        // JS: callback(browser); — Ok = normal return, Err(e) = the
        //     throw riding the String seam.
        if let Err(e) = callback(browser) {
            // JS: catch (e) { console.error(e); } — the thrown value
            //     logs VERBATIM and the loop continues.
            console_error(&e);
        }
    }
}

/// Clean-room port: `get currentOperatingSystem()`
/// (`src/zen/common/modules/ZenCommonUtils.mjs:12-15`, Q0727 — size
/// 4; the object `window.gZenOperatingSystemCommonUtils` :5-16 — NOT
/// the nsZenMultiWindowFeature class; the FILE-level home mapping is
/// the B309 precedent — the ZenCommonUtils.mjs ports live in this
/// file, and the queue-head adjacency Q0727/Q0728 mirrors the source
/// order :12/:31). The `Services.appinfo.OS` read (:13) rides the
/// HOST seam — the port never touches Services, the OS id rides as a
/// parameter (the trigger_display/B360 precedent: the platform check
/// is host-conducted). The map `kZenOSToSmallName` (:6-10) is the
/// PORT-OWNED local constant (the B359 MAX_CACHE_ENTRIES / B360
/// kModifierNames precedent — a local const, not a Gecko value); the
/// three entries ride VERBATIM. The getter is a STATIC member — the
/// static convention is DROPPED (B171 — free fn). QUIRK (probe O7 —
/// the B360 trigger_display prototype class): the JS map is a PLAIN
/// object literal — the lookup reaches the Object.prototype chain:
/// "toString"/"constructor"/"__proto__" answer the prototype VALUES
/// (functions/constructors), NOT undefined; the port's guard is
/// OWN-KEYS membership → None for those; the divergence is RECORDED
/// not fixed (an unrealistic domain for an OS id). The lookup is
/// CASE-SENSITIVE (the exact object-key match — probe O5); the value
/// answers VERBATIM (identity — no transform).
#[must_use]
pub fn current_operating_system(os: &str) -> Option<&'static str> {
    // JS :6-10 — kZenOSToSmallName (the port-owned constant; the
    // entries VERBATIM).
    const K_ZEN_OS_TO_SMALL_NAME: [(&str, &str); 3] = [
        ("WINNT", "windows"),
        ("Darwin", "macos"),
        ("Linux", "linux"),
    ];
    // JS :14 — this.kZenOSToSmallName[os] — the exact-key lookup
    // (case-sensitive; the unknown key answers undefined — the Rust
    // None; the own-keys guard vs the prototype chain — the fn-doc
    // quirk).
    K_ZEN_OS_TO_SMALL_NAME
        .iter()
        .find(|(key, _)| *key == os)
        .map(|(_, value)| *value)
}
