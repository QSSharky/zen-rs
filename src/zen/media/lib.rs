// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#[derive(Default)]
pub struct ZenMediaCard;

impl ZenMediaCard {
    pub fn new() -> Self {
        Self
    }

    pub fn format_seconds_to_time(&self, seconds: f64) -> String {
        let mins = (seconds / 60.0).floor() as i32;
        let secs = (seconds % 60.0).round() as i32;
        format!("{:02}:{:02}", mins, secs)
    }
}

/// Clean-room `isSharing` getter (`isSharing`, `ZenMediaController.sys.mjs:80-82`, Q1899)
/// details: archive/FUNCTIONS_modules_B045.md.
#[must_use]
pub fn is_sharing(controller: Option<u64>) -> bool {
    controller.is_none()
}

/// Clean-room port of the position-state listener adapter (`onPositionstateChange`, `ZenMediaController.sys.mjs:134-136` (Q1902,Q1915)
/// details: archive/FUNCTIONS_modules_B049.md.
pub fn on_positionstate_change(event: u64, update_position_state: impl FnOnce(u64)) {
    update_position_state(event);
}

/// Clean-room port of the supported-keys listener adapter (`onSupportedKeysChange`, `ZenMediaController.sys.mjs:143-145` (Q1769,Q1904,Q1914)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_supported_keys_change(update_supported_keys: impl FnOnce()) {
    update_supported_keys();
}

/// Clean-room port of the deactivated listener adapter (`onDeactivated`, `ZenMediaController.sys.mjs:152-154`, Q1906)
/// details: archive/FUNCTIONS_modules_B047.md.
pub fn on_deactivated(destroy: impl FnOnce()) {
    destroy();
}

/// Clean-room port of the visibility refresher (`refreshVisibility`, `ZenMediaController.sys.mjs:164-166` (Q1900,Q1908,Q1909)
/// details: archive/FUNCTIONS_modules_B050.md.
pub fn refresh_visibility(should_be_visible: bool, set_hidden: impl FnOnce(bool)) {
    set_hidden(!should_be_visible);
}

/// Clean-room port of the mute-state updater (`updateMuteState`, `ZenMediaController.sys.mjs:307-309`, Q1918)
/// details: archive/FUNCTIONS_modules_B050.md.
pub fn update_mute_state(
    element: u64,
    audio_muted: bool,
    toggle_attribute: impl FnOnce(u64, &str, bool),
) {
    toggle_attribute(element, "muted", audio_muted);
}

/// Clean-room port of the front-card getter (`frontCard`, `ZenMediaController.sys.mjs:548-550`, Q1936)
/// details: archive/FUNCTIONS_modules_B050.md.
#[must_use]
pub fn front_card(front_to_back: &[u64], is_hidden: impl Fn(u64) -> bool) -> Option<u64> {
    front_to_back
        .iter()
        .copied()
        .find(|&element| !is_hidden(element))
}

/// Clean-room port of the private has-visible-cards getter (`hasVisibleCards`, `ZenMediaController.sys.mjs:557-559`, Q1938)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn has_visible_cards(cards: &[u64], is_hidden: impl Fn(u64) -> bool) -> bool {
    cards.iter().any(|&element| !is_hidden(element))
}
