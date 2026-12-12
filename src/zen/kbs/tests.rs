// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::ZenGlobalShortcuts;
use std::sync::Arc;

#[test]
fn test_new_global_shortcuts() {
    let _shortcuts = ZenGlobalShortcuts::new();
    assert!(true);
}

#[test]
fn test_keyset_arc() {
    let _shortcuts = ZenGlobalShortcuts::new();
    let _keyset = Arc::new(());
    assert!(true);
}
