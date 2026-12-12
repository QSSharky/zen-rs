// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::spaces::ZenSpaceManager;

    #[test]
    fn test_space_manager_new() {
        let manager = ZenSpaceManager::new();
        assert!(manager.workspace_enabled);
    }

    #[test]
    fn test_space_manager_get_default_container() {
        let manager = ZenSpaceManager::new();
        assert_eq!(manager.get_default_container(), 0);
    }
}