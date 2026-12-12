// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;
use crate::ZenSettings;
use crate::ZenSettingsWindow;

#[test]
fn test_new_settings() {
    let settings = ZenSettings::new();
    assert_eq!(settings.window_type, "Zen:Settings");
}

#[test]
fn test_new_settings_window() {
    let _window = ZenSettingsWindow::new();
    assert!(true);
}

// B027 (Q0007): _triggerBuildUpdateWithoutRebuild (zen-settings.js:162-165)
// — the two host dispatches fire in the observed order with the literal
// `true` flag; each dispatch happens exactly once.

#[test]
fn test_trigger_build_update_without_rebuild_order_and_literal() {
    // RefCell: both injected closures capture the SAME log — each takes an
    // immutable borrow of the cell; interior mutability keeps the two
    // borrows non-overlapping (no unsafe).
    let log = std::cell::RefCell::new(Vec::new());
    trigger_build_update_without_rebuild(
        |flag| {
            log.borrow_mut()
                .push(if flag { "flag_true" } else { "flag_false" })
        },
        || log.borrow_mut().push("trigger_mods_update"),
    );
    // Observed order: flag set BEFORE triggerModsUpdate (:163 then :164);
    // the flag literal is exactly true (:163).
    assert_eq!(*log.borrow(), vec!["flag_true", "trigger_mods_update"]);
}

#[test]
fn test_trigger_build_update_without_rebuild_each_dispatch_once() {
    let mut flag_calls = 0;
    let mut trigger_calls = 0;
    trigger_build_update_without_rebuild(|_| flag_calls += 1, || trigger_calls += 1);
    assert_eq!(flag_calls, 1);
    assert_eq!(trigger_calls, 1);
}
