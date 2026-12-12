// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::downloads::ZenDownloadAnimation;

    #[test]
    fn test_download_animation_new() {
        let anim = ZenDownloadAnimation::new();
        assert_eq!(anim.arc_steps, 60);
        assert_eq!(anim.max_arc_height, 1200);
    }
}