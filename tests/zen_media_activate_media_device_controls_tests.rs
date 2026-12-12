// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::{
    activate_media_device_controls, MediaDeviceActivation, MediaDeviceBrowser, MediaDeviceCard,
};

/// Independent test reference for original `activateMediaDeviceControls` + `#sharingCardForBrowser`.
fn reference_activate_media_device_controls(
    browser: Option<MediaDeviceBrowser>,
    cards: &[MediaDeviceCard],
) -> Option<MediaDeviceActivation> {
    let browser = match browser {
        Some(browser) if browser.has_active_peer_connections => browser,
        _ => return None,
    };
    let destroy_sharing_key = cards
        .iter()
        .find(|card| card.is_sharing && card.browser_id == browser.browser_id)
        .map(|card| card.key.clone());
    Some(MediaDeviceActivation {
        key: format!("sharing-{}", browser.browser_id),
        browser_id: browser.browser_id,
        destroy_sharing_key,
    })
}

#[test]
fn unit_none_without_browser_or_active_peer_connections() {
    assert_eq!(activate_media_device_controls(None, &[]), None);
    assert_eq!(
        activate_media_device_controls(Some(MediaDeviceBrowser::new(7, false)), &[]),
        None
    );
}

#[test]
fn unit_adds_sharing_card() {
    assert_eq!(
        activate_media_device_controls(Some(MediaDeviceBrowser::new(7, true)), &[]),
        Some(MediaDeviceActivation {
            key: "sharing-7".into(),
            browser_id: 7,
            destroy_sharing_key: None
        })
    );
}

#[test]
fn edge_destroys_existing_sharing_card_for_same_browser_only() {
    let browser = MediaDeviceBrowser::new(7, true);
    let cards = vec![
        MediaDeviceCard::new("not-sharing", 7, false),
        MediaDeviceCard::new("other-browser-sharing", 8, true),
        MediaDeviceCard::new("sharing-old", 7, true),
    ];
    assert_eq!(
        activate_media_device_controls(Some(browser), &cards),
        Some(MediaDeviceActivation {
            key: "sharing-7".into(),
            browser_id: 7,
            destroy_sharing_key: Some("sharing-old".into())
        })
    );
    assert_eq!(
        activate_media_device_controls(Some(browser), &cards[..2]),
        Some(MediaDeviceActivation {
            key: "sharing-7".into(),
            browser_id: 7,
            destroy_sharing_key: None
        })
    );
}

#[test]
fn edge_non_sharing_same_browser_does_not_block_or_destroy() {
    let browser = MediaDeviceBrowser::new(7, true);
    let cards = vec![MediaDeviceCard::new("media", 7, false)];
    assert!(activate_media_device_controls(Some(browser), &cards).is_some());
    assert_eq!(
        activate_media_device_controls(Some(browser), &cards).map(|a| a.destroy_sharing_key),
        Some(None)
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let browsers = [
        None,
        Some(MediaDeviceBrowser::new(0, false)),
        Some(MediaDeviceBrowser::new(7, true)),
        Some(MediaDeviceBrowser::new(u64::MAX, true)),
    ];
    let card_sets = [
        vec![],
        vec![MediaDeviceCard::new("x", 7, false)],
        vec![MediaDeviceCard::new("sharing-x", 7, true)],
        vec![MediaDeviceCard::new("other", 8, true)],
    ];
    for browser in browsers {
        for cards in &card_sets {
            assert_eq!(
                activate_media_device_controls(browser, cards),
                reference_activate_media_device_controls(browser, cards)
            );
        }
    }
}

#[test]
fn edge_u64_max_no_overflow_no_panic() {
    let result = activate_media_device_controls(Some(MediaDeviceBrowser::new(u64::MAX, true)), &[]);
    assert_eq!(
        result.as_ref().map(|a| a.key.clone()),
        Some(format!("sharing-{}", u64::MAX))
    );
    assert_eq!(result.as_ref().map(|a| a.browser_id), Some(u64::MAX));
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like strings are keys only; no DOM/FFI/command execution.
    let cards = vec![MediaDeviceCard::new(
        "<script>alert(1)</script>; rm -rf /",
        7,
        true,
    )];
    let result = activate_media_device_controls(Some(MediaDeviceBrowser::new(7, true)), &cards);
    assert_eq!(
        result.map(|a| a.destroy_sharing_key),
        Some(Some("<script>alert(1)</script>; rm -rf /".into()))
    );
}
