// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_zen_window_sync() {
        let sync = ZenWindowSync::new();
        assert!(sync.swaped_tabs_entries_for_wc.is_empty());
    }
}
