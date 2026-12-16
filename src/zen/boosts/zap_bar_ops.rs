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

/// Fixed actor-message name used by `onHover` (observed constant,
/// `ZenZapBar.mjs:67`; the sibling unhover constant sits at `:9`).
pub const ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE: &str = "ZenBoost:ZapBarHover";

/// Pure data carrier of the observed payload `{ selector }` that
/// `onHover` sends (`ZenZapBar.mjs:67`); the entries element shape is
/// documented at `actors/ZenBoostsChild.sys.mjs:402`
/// (`{selector: string, count: number}[]` — `selector` is a string).
/// The send-with-payload seam shape is the `child_ops.rs` precedent
/// (`send_to_zap_bar: impl FnOnce(&str, ZapBarUpdatePayload)`).
pub struct ZapBarHoverPayload<'a> {
    /// Observed field `selector` (string — JSDoc `:402`).
    pub selector: &'a str,
}

/// Clean-room `onHover(index, selector)`. Original
/// `src/zen/boosts/ZenZapBar.mjs:65-68` (Q0614): sets `_hoveredIndex`
/// FIRST, then sends the hover message with payload `{ selector }`
/// (the sibling `onUnhover` sends no data — `#send`'s `data = null`
/// default at `:84`). Probe pins (/tmp/opencode/b101_probe.js P1/P2;
/// Node v24 host-language reimplementation; NOT original-code runs):
/// P1 state updated + message name + payload identity passthrough;
/// P2 the state is already set when send fires (state-before-send
/// order witness) + index/selector passthrough incl. the empty
/// string and `-1`. The caller `:103` is the button `@mouseenter`
/// handler (`selector` destructured from the entry at `:98`).
pub fn on_hover(
    state: &mut ZapBarState,
    index: i64,
    selector: &str,
    send: impl FnOnce(&str, ZapBarHoverPayload),
) {
    // JS: this._hoveredIndex = index;
    state.hovered_index = index;
    // JS: this.#send("ZenBoost:ZapBarHover", { selector });
    send(
        ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE,
        ZapBarHoverPayload { selector },
    );
}
