// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

pub struct GlobalKey {
    pub key: Arc<dyn std::any::Any>,
    pub keyset: Arc<dyn std::any::Any>,
    pub key_code: u32,
    pub modifiers: Modifiers,
}

pub struct HotKey {
    pub id: u32,
    pub key_code: u32,
    pub modifiers: Modifiers,
    pub native_hot_key: *mut std::ffi::c_void,
}

bitflags::bitflags! {
    #[derive(PartialEq, Clone)]
    pub struct Modifiers: u32 {
        const NONE = 0;
        const CONTROL = 1 << 0;
        const ALT = 1 << 1;
        const SHIFT = 1 << 2;
        const META = 1 << 3;
    }
}

pub struct ZenGlobalShortcuts {
    keys: Mutex<Vec<GlobalKey>>,
    hot_keys: Mutex<Vec<HotKey>>,
    pending_keysets: Mutex<Vec<Arc<dyn std::any::Any>>>,
    next_hot_key_id: Mutex<u32>,
}

impl ZenGlobalShortcuts {
    pub fn new() -> Self {
        Self {
            keys: Mutex::new(Vec::new()),
            hot_keys: Mutex::new(Vec::new()),
            pending_keysets: Mutex::new(Vec::new()),
            next_hot_key_id: Mutex::new(1),
        }
    }

    pub fn attach_keyset(&self, keyset: Arc<dyn std::any::Any>) {
        let mut pending = self.pending_keysets.lock().unwrap();
        if pending.iter().any(|k| Arc::ptr_eq(k, &keyset)) {
            return;
        }
        pending.push(keyset);

        // In a real implementation, we would schedule the ReadPendingKeysets on the main thread.
        // For now, we'll just call it.
        self.read_pending_keysets();
    }

    pub fn detach_keyset(&self, keyset: Arc<dyn std::any::Any>) {
        let mut keys = self.keys.lock().unwrap();
        keys.retain(|k| !Arc::ptr_eq(&k.keyset, &keyset));
        self.sync();
    }

    pub fn read_pending_keysets(&self) {
        let mut pending = self.pending_keysets.lock().unwrap();
        let mut keys = self.keys.lock().unwrap();

        for keyset in pending.drain(..) {
            // Mock logic to populate keys
            keys.push(GlobalKey {
                key: Arc::new(()),
                keyset: keyset,
                key_code: 100,
                modifiers: Modifiers::CONTROL,
            });
        }
        self.sync();
    }

    pub fn sync(&self) {
        let mut keys = self.keys.lock().unwrap();
        let mut hot_keys = self.hot_keys.lock().unwrap();
        let enabled = true; // Mocked preference

        if !enabled {
            hot_keys.clear();
            return;
        }

        // Remove hot keys that are no longer in the keyset
        hot_keys.retain(|hk| {
            let is_wanted = keys
                .iter()
                .any(|k| k.key_code == hk.key_code && k.modifiers == hk.modifiers);
            if !is_wanted {
                // PlatformUnregister(hk.id, hk.native_hot_key);
                false
            } else {
                true
            }
        });

        // Add new hot keys from the keyset
        for key in keys.iter() {
            let is_registered = hot_keys
                .iter()
                .any(|hk| hk.key_code == key.key_code && hk.modifiers == key.modifiers);
            if !is_registered {
                let mut id_gen = self.next_hot_key_id.lock().unwrap();
                hot_keys.push(HotKey {
                    id: *id_gen,
                    key_code: key.key_code,
                    modifiers: key.modifiers.clone(),
                    native_hot_key: std::ptr::null_mut(),
                });
                *id_gen += 1;
            }
        }
    }
}
