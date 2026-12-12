// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::{
    activate_media_controls, MediaBrowser, MediaCardEntry, MediaCardRequest, MediaController,
};

/// Independent test reference for original `activateMediaControls` guards + `#addCard`.
fn reference_activate_media_controls(
    media_controller: Option<&MediaController>,
    browser: MediaBrowser,
    cards: &[MediaCardEntry],
) -> Option<MediaCardRequest> {
    match media_controller {
        None => None,
        Some(controller) if !controller.is_active => None,
        Some(controller) if cards.iter().any(|card| card.key == controller.id) => None,
        Some(_)
            if cards
                .iter()
                .any(|card| card.browser_id == browser.browser_id) =>
        {
            None
        }
        Some(controller) => Some(MediaCardRequest {
            key: controller.id.clone(),
            browser_id: browser.browser_id,
            controller_id: controller.id.clone(),
        }),
    }
}

#[test]
fn unit_adds_card_when_active_and_not_duplicate() {
    let controller = MediaController::new("media-1", true, 7);
    let result = activate_media_controls(Some(&controller), MediaBrowser::new(7), &[]);
    assert_eq!(
        result,
        Some(MediaCardRequest {
            key: "media-1".into(),
            browser_id: 7,
            controller_id: "media-1".into()
        })
    );
}

#[test]
fn unit_none_when_no_controller_or_inactive() {
    let controller = MediaController::new("media-1", false, 7);
    assert_eq!(
        activate_media_controls(None, MediaBrowser::new(7), &[]),
        None
    );
    assert_eq!(
        activate_media_controls(Some(&controller), MediaBrowser::new(7), &[]),
        None
    );
}

#[test]
fn edge_duplicate_key_and_duplicate_browser_both_block() {
    let controller = MediaController::new("media-1", true, 7);
    assert_eq!(
        activate_media_controls(
            Some(&controller),
            MediaBrowser::new(99),
            &[MediaCardEntry::new("media-1", 1)]
        ),
        None
    );
    assert_eq!(
        activate_media_controls(
            Some(&controller),
            MediaBrowser::new(7),
            &[MediaCardEntry::new("other", 7)]
        ),
        None
    );
    // duplicate key OR duplicate browser blocks; no bounds access.
    assert_eq!(
        activate_media_controls(
            Some(&controller),
            MediaBrowser::new(7),
            &[
                MediaCardEntry::new("x", 1),
                MediaCardEntry::new("media-1", 7)
            ]
        ),
        None
    );
}

#[test]
fn edge_controller_browser_id_not_used_for_card_match_original_card_browser_id_is() {
    // Original duplicate-browser check uses `card.browser.browserId`, not `mediaController.browserId`.
    let controller = MediaController::new("media-1", true, 123);
    assert!(activate_media_controls(Some(&controller), MediaBrowser::new(7), &[]).is_some());
    assert!(activate_media_controls(
        Some(&controller),
        MediaBrowser::new(7),
        &[MediaCardEntry::new("other", 123)]
    )
    .is_some());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let controller = MediaController::new("media-1", true, 7);
    let inactive = MediaController::new("media-1", false, 7);
    let browsers = [
        MediaBrowser::new(0),
        MediaBrowser::new(7),
        MediaBrowser::new(u64::MAX),
    ];
    let card_sets: Vec<Vec<MediaCardEntry>> = vec![
        vec![],
        vec![MediaCardEntry::new("media-1", 1)],
        vec![MediaCardEntry::new("other", 7)],
        vec![
            MediaCardEntry::new("x", 1),
            MediaCardEntry::new("media-1", 7),
        ],
    ];
    for browser in browsers {
        for cards in &card_sets {
            assert_eq!(
                activate_media_controls(Some(&controller), browser, cards),
                reference_activate_media_controls(Some(&controller), browser, cards)
            );
            assert_eq!(
                activate_media_controls(Some(&inactive), browser, cards),
                reference_activate_media_controls(Some(&inactive), browser, cards)
            );
            assert_eq!(
                activate_media_controls(None, browser, cards),
                reference_activate_media_controls(None, browser, cards)
            );
        }
    }
}

#[test]
fn edge_u64_max_no_overflow_no_panic() {
    let controller = MediaController::new("m", true, u64::MAX);
    let result = activate_media_controls(Some(&controller), MediaBrowser::new(u64::MAX), &[]);
    assert_eq!(result.map(|result| result.browser_id), Some(u64::MAX));
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like strings are controller ids only; no DOM/FFI/command.
    let controller = MediaController::new("<script>alert(1)</script>; rm -rf /", true, 7);
    let result = activate_media_controls(Some(&controller), MediaBrowser::new(7), &[]);
    assert_eq!(
        result.map(|result| result.controller_id),
        Some("<script>alert(1)</script>; rm -rf /".into())
    );
    assert!(activate_media_controls(
        Some(&controller),
        MediaBrowser::new(7),
        &[MediaCardEntry::new(
            "<script>alert(1)</script>; rm -rf /",
            1
        )]
    )
    .is_none());
}
