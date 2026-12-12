// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::folders::folders_manager::ZenFoldersManager;

    #[test]
    fn test_folders_manager_new() {
        let manager = ZenFoldersManager::new();
        assert_eq!(manager.max_subfolders, 5);
    }

    #[test]
    fn test_folders_manager_format_relative_time() {
        let manager = ZenFoldersManager::new();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let result = manager.format_relative_time(now - 120);
        assert!(result.contains("minutes ago"));
        
        let result_recent = manager.format_relative_time(now - 30);
        assert!(result_recent.contains("seconds ago"));
    }
}