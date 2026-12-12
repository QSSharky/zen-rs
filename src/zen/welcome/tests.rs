// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
use crate::zen::welcome::lib::ZenWelcome;
#[cfg(test)]
use crate::zen::welcome::welcome_ops::{skip, AdBlockerState};

#[test]
fn test_new() {
    let welcome = ZenWelcome::new();
    assert_eq!(welcome.is_initialized, false);
}

#[test]
fn test_fetch_ad_blocker() {
    let mut welcome = ZenWelcome::new();
    welcome.fetch_ad_blocker();
    assert!(welcome.ad_blocker.is_some());
}

#[test]
fn test_clear_browser_elements() {
    let welcome = ZenWelcome::new();
    welcome.clear_browser_elements();
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_animate_initial_stage() {
    let welcome = ZenWelcome::new();
    welcome.animate_initial_stage();
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_center_window_on_screen() {
    let welcome = ZenWelcome::new();
    welcome.center_window_on_screen();
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_lock_window_size() {
    let welcome = ZenWelcome::new();
    welcome.lock_window_size(1200, 720);
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_unlock_window_size() {
    let welcome = ZenWelcome::new();
    welcome.unlock_window_size();
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_initialize_zen_welcome() {
    let welcome = ZenWelcome::new();
    welcome.initialize_zen_welcome();
    // This is a mock, so we just check it doesn't panic
}

#[test]
fn test_start_zen_welcome() {
    let mut welcome = ZenWelcome::new();
    welcome.start_zen_welcome();
    // This is a mock, so we just check it doesn't panic
}

// B027 (Q3046): skip (ZenWelcome.mjs:789-791) — strict `_adBlocker ===
// null`: true ONLY for the Null state; the other two observed states
// (Undefined at :41/:418, Addon at :52) are false.

#[test]
fn test_skip_null_state_is_true() {
    assert!(skip(AdBlockerState::Null));
}

#[test]
fn test_skip_undefined_state_is_false() {
    assert!(!skip(AdBlockerState::Undefined));
}

#[test]
fn test_skip_addon_state_is_false() {
    assert!(!skip(AdBlockerState::Addon));
}
