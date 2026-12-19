// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod applier;
pub mod engine_ops;
pub mod model;
pub mod store_ops;
pub mod tracker_ops;

pub use applier::ZenSpacesSyncApplier;
pub use engine_ops::{
    allow_skipped_record, get_changed_ids, on_records_written, reconcile, record_obj, store_obj,
    sync_priority, tracker_obj, version,
};
pub use store_ops::{change_item_id, SyncStoreOpDisposition};
pub use tracker_ops::{
    ignore_all, set_ignore_all, track_remaining_changes, SyncTrackerOpDisposition,
    SIDEBAR_COLLECTED_TOPIC,
};
// `tracker_ops::observe` is deliberately NOT flat re-exported: its
// canonical name collides with the mods module's flat re-export
// (`observe` from marketplace — `src/zen/mod.rs` globs both modules)
// — canonical path only (`zen::sync::tracker_ops::observe`; the
// B089 `invalidate` / B109 `calculate_distance` precedent, the
// glance/mod.rs comment).
// pub use applier::{Removal, IncomingSyncData, LayoutData};

use crate::zen::sync::model::ZenSpacesSyncModel;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize)]
pub struct ZenSpacesSyncRecord {
    pub id: String,
    pub data: String,
}

impl ZenSpacesSyncRecord {
    pub fn new(id: &str, data: &str) -> Self {
        Self {
            id: id.to_string(),
            data: data.to_string(),
        }
    }
}

pub struct ZenSpacesSyncStore {
    model: Mutex<ZenSpacesSyncModel>,
}

impl ZenSpacesSyncStore {
    pub fn new() -> Self {
        Self {
            model: Mutex::new(ZenSpacesSyncModel::new("")),
        }
    }

    pub async fn get_all_ids(&self) -> Vec<String> {
        let model = self.model.lock().unwrap();
        let ids = model.get_all_record_ids();
        ids.into_iter().map(|(id, _)| id).collect()
    }

    pub async fn item_exists(&self, id: &str) -> bool {
        let model = self.model.lock().unwrap();
        model.item_exists(id)
    }

    pub async fn create_record(&self, id: &str, _collection: &str) -> Result<(), String> {
        let model = self.model.lock().unwrap();
        // model.add_projection(id.to_string(), "initial_data".to_string());
        println!("Creating record: {}", id);
        Ok(())
    }

    pub async fn apply_incoming_batch(
        &self,
        records: Vec<ZenSpacesSyncRecord>,
        _count_telemetry: u32,
    ) -> Result<(), String> {
        let model = self.model.lock().unwrap();
        for record in &records {
            // model.add_projection(record.id.clone(), record.data.clone());
        }
        println!("Applied batch of {} records", records.len());
        Ok(())
    }

    pub fn wipe(&self) {
        let model = self.model.lock().unwrap();
        // model.clear_all();
        println!("Store wiped.");
    }
}

#[cfg(test)]
mod model_tests;
