// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::sync::applier::ZenSpacesSyncApplier;
    use crate::zen::sync::applier::{Removal, IncomingSyncData, LayoutData};
    use std::collections::HashMap;

    #[test]
    fn test_applier_new() {
        let applier = ZenSpacesSyncApplier::new();
        // Just checking if it can be instantiated
    }

    #[test]
    fn test_remove_tab() {
        let applier = ZenSpacesSyncApplier::new();
        applier.remove_tab("win1", "tab1");
    }

    #[test]
    fn test_delete_tabs() {
        let applier = ZenSpacesSyncApplier::new();
        let removals = vec![
            Removal { key: "tab1".to_string(), record: "rec1".to_string() },
            Removal { key: "tab2".to_string(), record: "rec2".to_string() },
        ];
        applier.delete_tabs("win1", removals.clone(), |r, _e| {
            assert_eq!(r.key, "tab1");
        });
    }

    #[test]
    fn test_delete_splits() {
        let applier = ZenSpacesSyncApplier::new();
        let removals = vec![
            Removal { key: "split1".to_string(), record: "rec1".to_string() },
        ];
        applier.delete_splits("win1", removals.clone(), |r, _e| {
            assert_eq!(r.key, "split1");
        });
    }

    #[test]
    fn test_apply_relative_order() {
        let applier = ZenSpacesSyncApplier::new();
        applier.apply_relative_order("win1", vec![Some("tab1".to_string()), None]);
    }

    #[test]
    fn test_apply_ordering() {
        let applier = ZenSpacesSyncApplier::new();
        let mut essentials = HashMap::new();
        essentials.insert("tab1".to_string(), vec!["tab2".to_string()]);
        
        let incoming = IncomingSyncData {
            spaces: vec!["space1".to_string()],
            folders: vec!["folder1".to_string()],
            layout: Some(LayoutData {
                essentials,
                spaces: vec!["space1".to_string()],
            }),
        };
        applier.apply_ordering("win1", incoming, |r, _e| {
            assert_eq!(r.key, "tab1");
        });
    }
}
