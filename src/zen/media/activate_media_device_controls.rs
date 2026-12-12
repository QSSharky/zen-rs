// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure `browser` + `currentWindowGlobal.hasActivePeerConnections()` facts; no `BrowsingContext` DOM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaDeviceBrowser {
    pub browser_id: u64,
    pub has_active_peer_connections: bool,
}

impl MediaDeviceBrowser {
    #[must_use]
    pub const fn new(browser_id: u64, has_active_peer_connections: bool) -> Self {
        Self {
            browser_id,
            has_active_peer_connections,
        }
    }
}

/// Existing sharing-card entry relevant to `#sharingCardForBrowser`; no `ZenMediaCard` DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaDeviceCard {
    pub key: String,
    pub browser_id: u64,
    pub is_sharing: bool,
}

impl MediaDeviceCard {
    #[must_use]
    pub fn new(key: impl Into<String>, browser_id: u64, is_sharing: bool) -> Self {
        Self {
            key: key.into(),
            browser_id,
            is_sharing,
        }
    }
}

/// `#addCard("sharing-N", browser)` request after optional `destroy()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaDeviceActivation {
    pub key: String,
    pub browser_id: u64,
    pub destroy_sharing_key: Option<String>,
}

/// Clean-room `activateMediaDeviceControls(browser)`.
///
/// Original `ZenMediaController.sys.mjs` returns if no active peer connections;
/// `#sharingCardForBrowser(browser)?.destroy()`; `#addCard("sharing-${browserId}", browser)` `controller=null`.
/// `None` = no activation; `Some` = request, no DOM mutation.
#[must_use]
pub fn activate_media_device_controls(
    browser: Option<MediaDeviceBrowser>,
    cards: &[MediaDeviceCard],
) -> Option<MediaDeviceActivation> {
    let browser = browser?;
    if !browser.has_active_peer_connections {
        return None;
    }
    let sharing_key = sharing_card_key_for_browser(browser.browser_id, cards);
    Some(MediaDeviceActivation {
        key: format!("sharing-{}", browser.browser_id),
        browser_id: browser.browser_id,
        destroy_sharing_key: sharing_key,
    })
}

/// `#sharingCardForBrowser`: `card.isSharing && card.browser.browserId===browser.browserId`.
fn sharing_card_key_for_browser(browser_id: u64, cards: &[MediaDeviceCard]) -> Option<String> {
    cards
        .iter()
        .find(|card| card.is_sharing && card.browser_id == browser_id)
        .map(|card| card.key.clone())
}
