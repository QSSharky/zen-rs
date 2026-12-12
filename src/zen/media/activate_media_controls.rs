// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure `MediaController` facts used by `activateMediaControls`; no Firefox object is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaController {
    pub id: String,
    pub is_active: bool,
    pub browser_id: u64,
}

impl MediaController {
    #[must_use]
    pub fn new(id: impl Into<String>, is_active: bool, browser_id: u64) -> Self {
        Self {
            id: id.into(),
            is_active,
            browser_id,
        }
    }
}

/// Pure `browser` identity; no DOM `BrowsingContext`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaBrowser {
    pub browser_id: u64,
}

impl MediaBrowser {
    #[must_use]
    pub const fn new(browser_id: u64) -> Self {
        Self { browser_id }
    }
}

/// Existing `#cards` entry relevant to duplicate checks; no `ZenMediaCard` DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCardEntry {
    pub key: String,
    pub browser_id: u64,
}

impl MediaCardEntry {
    #[must_use]
    pub fn new(key: impl Into<String>, browser_id: u64) -> Self {
        Self {
            key: key.into(),
            browser_id,
        }
    }
}

/// Requested `#addCard(mediaController.id, browser, mediaController)`; no DOM card creation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCardRequest {
    pub key: String,
    pub browser_id: u64,
    pub controller_id: String,
}

/// Clean-room `activateMediaControls(mediaController, browser)`.
///
/// Original `ZenMediaController.sys.mjs` returns early if no active controller,
/// `#cards.has(mediaController.id)`, or `#cardForBrowser(browser)`;
/// otherwise `#addCard(mediaController.id, browser, mediaController)`.
/// Here returns `Some(MediaCardRequest)` instead of DOM `#addCard`; `None` = no card.
#[must_use]
pub fn activate_media_controls(
    media_controller: Option<&MediaController>,
    browser: MediaBrowser,
    cards: &[MediaCardEntry],
) -> Option<MediaCardRequest> {
    let controller = media_controller?;
    if !controller.is_active {
        return None;
    }
    // `#cards.has(mediaController.id)`
    if cards.iter().any(|card| card.key == controller.id) {
        return None;
    }
    // `#cardForBrowser(browser)`: `card.browser.browserId === browser.browserId`
    if cards
        .iter()
        .any(|card| card.browser_id == browser.browser_id)
    {
        return None;
    }
    Some(MediaCardRequest {
        key: controller.id.clone(),
        browser_id: browser.browser_id,
        controller_id: controller.id.clone(),
    })
}
