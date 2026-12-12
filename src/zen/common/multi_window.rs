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
