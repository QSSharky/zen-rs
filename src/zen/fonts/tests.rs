// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::ZenFonts;

#[test]
fn test_get_font_family() {
    let fonts = ZenFonts::new();
    assert_eq!(fonts.get_font_family("Arial"), "Sans-Serif");
}
