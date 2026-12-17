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
