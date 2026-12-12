// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::migration::lib::MigrationItem;
use crate::ZenMigrationUtils;

#[test]
fn test_new_migration_utils() {
    let _utils = ZenMigrationUtils::new();
    assert!(true);
}

#[test]
fn test_flatten_tabs() {
    let utils = ZenMigrationUtils::new();
    let items = vec![MigrationItem {
        item_type: "folder".to_string(),
        title: Some("folder".to_string()),
        url: None,
        items: vec![MigrationItem {
            item_type: "tab".to_string(),
            title: Some("tab".to_string()),
            url: Some("url".to_string()),
            items: vec![],
        }],
    }];
    let result = utils.flatten_tabs(items);
    assert_eq!(result.len(), 1);
}
