// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenSpacesSyncModel {
    projections: HashMap<String, Projection>,
    uploaded: HashMap<String, Projection>,
    pending_ids: Vec<String>,
    applied_stamps: HashMap<String, u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Projection {
    pub kind: String,
    pub data: String,
}

impl ZenSpacesSyncModel {
    pub fn new() -> Self {
        Self {
            projections: HashMap::new(),
            uploaded: HashMap::new(),
            pending_ids: Vec::new(),
            applied_stamps: HashMap::new(),
        }
    }

    pub fn add_projection(&mut self, id: String, data: String) {
        self.projections.insert(
            id,
            Projection {
                kind: "default".to_string(),
                data,
            },
        );
    }

    pub fn get_all_record_ids(&self) -> HashMap<String, bool> {
        let mut ids = HashMap::new();
        for id in self.projections.keys() {
            ids.insert(id.clone(), true);
        }
        ids
    }

    pub fn item_exists(&self, id: &str) -> bool {
        self.projections.contains_key(id)
    }

    pub fn project_record(&self, id: &str) -> Option<Projection> {
        self.projections.get(id).cloned()
    }

    fn digest_all(&self) -> HashMap<String, Projection> {
        self.projections.clone()
    }

    fn sidebar_ready(&self) -> bool {
        true
    }

    fn applied_stamp_now(&self) -> u64 {
        0
    }

    pub fn compute_changed_ids(&self) -> HashMap<String, u64> {
        if !self.sidebar_ready() {
            return HashMap::new();
        }
        let uploaded = &self.uploaded;
        let current = self.digest_all();
        let pending: Vec<&String> = self.pending_ids.iter().collect();
        let stamp = self.applied_stamp_now();
        let now = 0;
        let mut changes = HashMap::new();

        for (id, digest) in &current {
            if uploaded.get(id) != Some(digest) && self.applied_stamps.get(id) != Some(&stamp) {
                changes.insert(id.clone(), now);
            }
        }

        for id in uploaded.keys() {
            if !current.contains_key(id)
                && !pending.contains(&id)
                && self.applied_stamps.get(id) != Some(&stamp)
            {
                changes.insert(id.clone(), now);
            }
        }
        changes
    }

    pub fn has_pending_changes(&self) -> bool {
        if !self.sidebar_ready() {
            return false;
        }
        let uploaded = &self.uploaded;
        let current = self.digest_all();
        let pending: Vec<&String> = self.pending_ids.iter().collect();
        let stamp = self.applied_stamp_now();

        for (id, digest) in &current {
            if uploaded.get(id) != Some(digest) && self.applied_stamps.get(id) != Some(&stamp) {
                return true;
            }
        }

        for id in uploaded.keys() {
            if !current.contains_key(id)
                && !pending.contains(&id)
                && self.applied_stamps.get(id) != Some(&stamp)
            {
                return true;
            }
        }
        false
    }

    pub fn mark_uploaded(&mut self, ids: Vec<String>) {
        let current = self.digest_all();
        for id in &ids {
            if current.contains_key(id) {
                self.uploaded
                    .insert(id.clone(), current.get(id).unwrap().clone());
            } else {
                self.uploaded.remove(id);
            }
        }
        self.pending_ids.retain(|x| !ids.contains(x));
    }

    pub fn note_applied(&mut self, id: &str, cleartext: Option<Projection>) {
        if let Some(data) = cleartext {
            if let Some(entry) = self.projections.get_mut(id) {
                *entry = data;
            }
        } else {
            self.uploaded.remove(id);
        }
        self.applied_stamps
            .insert(id.to_string(), self.applied_stamp_now());
    }

    pub fn clear_all(&mut self) {
        self.projections.clear();
        self.uploaded.clear();
        self.pending_ids.clear();
        self.applied_stamps.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_note_applied() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("id1".to_string(), "data1".to_string());

        // Note applied with new data
        model.note_applied(
            "id1",
            Some(Projection {
                kind: "new".to_string(),
                data: "new_data".to_string(),
            }),
        );
        assert_eq!(model.project_record("id1").unwrap().data, "new_data");

        // Note applied as tombstone
        model.note_applied("id1", None);
        assert!(!model.uploaded.contains_key("id1"));
    }

    #[test]
    fn test_clear_all() {
        let mut model = ZenSpacesSyncModel::new();
        model.add_projection("id1".to_string(), "data1".to_string());
        model.clear_all();
        assert!(model.projections.is_empty());
        assert!(model.uploaded.is_empty());
        assert!(model.pending_ids.is_empty());
        assert!(model.applied_stamps.is_empty());
    }
}
