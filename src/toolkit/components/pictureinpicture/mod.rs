// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::any::Any;

pub struct PictureInPicture;

impl PictureInPicture {
    pub fn getEligiblePipVideoCount(_browser: &dyn Any) -> usize {
        1
    }
}
