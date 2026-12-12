// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use std::path::PathBuf;

#[test]
fn test_new_mods() {
    let mods = ZenMods::new(
        PathBuf::from("data.json"),
        PathBuf::from("/tmp"),
        "pref".to_string(),
    );
    assert_eq!(mods.mods_root_path, PathBuf::from("/tmp"));
}
