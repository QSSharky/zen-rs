// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;

#[test]
fn test_new_zen_media_card() {
    let _media_card = ZenMediaCard::new();
    assert!(true);
}

#[test]
fn test_format_seconds_to_time() {
    let media_card = ZenMediaCard::new();
    assert_eq!(media_card.format_seconds_to_time(100.0), "01:40");
}
