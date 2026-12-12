// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::model::ZenSpacesSyncModel;

    #[test]
    fn test_model_new() {
        let model = ZenSpacesSyncModel::new();
        assert!(model.get_all_record_ids().is_empty());
    }

    #[test]
    fn test_item_exists() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("test_id".to_string(), "test_data".to_string());
        assert!(model.item_exists("test_id"));
        assert!(!model.item_exists("non_existent"));
    }

    #[test]
    fn test_project_record() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("test_id".to_string(), "test_data".to_string());
        assert_eq!(model.project_record("test_id").unwrap().data, "test_data");
        assert!(model.project_record("non_existent").is_none());
    }

    #[test]
    fn test_compute_changed_ids() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("id1".to_string(), "data1".to_string());
        
        // Initial state: id1 is in projections but not in uploaded.
        assert!(model.compute_changed_ids().contains_key("id1"));

        // Mark id1 as uploaded.
        model.mark_uploaded(vec!["id1".to_string()]);
        assert!(!model.compute_changed_ids().contains_key("id1"));
    }

    #[test]
    fn test_has_pending_changes() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("id1".to_string(), "data1".to_string());
        assert!(model.has_pending_changes());

        model.mark_uploaded(vec!["id1".to_string()]);
        assert!(!model.has_pending_changes());
    }
}
