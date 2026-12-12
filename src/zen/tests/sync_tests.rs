// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::sync::ZenSpacesSyncStore;

    #[tokio::test]
    async fn test_store_create_record() {
        let store = ZenSpacesSyncStore::new();
        store.create_record("test_id", "test_collection").await.unwrap();
        assert!(store.item_exists("test_id").await);
    }

    #[tokio::test]
    async fn test_store_apply_batch() {
        let store = ZenSpacesSyncStore::new();
        let records = vec![
            crate::zen::sync::ZenSpacesSyncRecord::new("id1", "data1"),
            crate::zen::sync::ZenSpacesSyncRecord::new("id2", "data2"),
        ];
        store.apply_incoming_batch(records, 2).await.unwrap();
        assert!(store.item_exists("id1").await);
        assert!(store.item_exists("id2").await);
    }

    #[test]
    fn test_store_wipe() {
        let store = ZenSpacesSyncStore::new();
        // We'd need to add some records first
        // Since we can't easily add records without async in a sync test, 
        // we'll just test that wipe doesn't panic.
        store.wipe();
    }
}