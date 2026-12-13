// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed actor-message name used by `onUnhover` (observed constant,
/// `ZenZapBar.mjs:72`).
pub const ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE: &str = "ZenBoost:ZapBarUnhover";

/// Clean-room port: Pure data carrier of the observed `_hoveredIndex` state field of the zap bar (`ZenZapBar.mjs`) (Q0604)
/// details: archive/FUNCTIONS_modules_B033.md.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarState {
    /// Observed field `_hoveredIndex` (`:12`, `:21`, `:40`, `:66`, `:71`,
    /// `:107`); `-1` = nothing hovered (observed sentinel).
    pub hovered_index: i64,
}

/// Clean-room `onUnhover()`. Original `src/zen/boosts/ZenZapBar.mjs:70-73` (Q0604,Q0605,Q0606)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn on_unhover(state: &mut ZapBarState, send: impl FnOnce(&str)) {
    state.hovered_index = -1;
    send(ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE);
}
