// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed actor-message name used by `onUnhover` (observed constant,
/// `ZenZapBar.mjs:72`).
pub const ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE: &str = "ZenBoost:ZapBarUnhover";

/// Pure data carrier of the observed `_hoveredIndex` state field of the
/// zap bar (`ZenZapBar.mjs`).
///
/// Observed lifecycle (every site pinned by line number, nothing
/// fabricated): declared as lit-html reactive state `_hoveredIndex: { state:
/// true }` (`:12`); initialized to `-1` (`:21`); reset to `-1` on the
/// entries-changed path (`:40`); set to the hovered `index` by `#onHover`
/// (`:66`, Q0604 — a separate position); set to `-1` by `#onUnhover` (`:71`,
/// this file's unit); read in `render` (`:107`:
/// `this._hoveredIndex === index ? "×" : index + 1` — the hovered button
/// shows `×`, the others their 1-based index). `-1` is the observed
/// "nothing hovered" sentinel. Only this one field is carried; the other
/// observed class members (`entries`, `actor`, ...) are separate concerns,
/// not fabricated here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarState {
    /// Observed field `_hoveredIndex` (`:12`, `:21`, `:40`, `:66`, `:71`,
    /// `:107`); `-1` = nothing hovered (observed sentinel).
    pub hovered_index: i64,
}

/// Clean-room `#onUnhover()`.
///
/// Original `src/zen/boosts/ZenZapBar.mjs:70-73`:
/// `#onUnhover() { this._hoveredIndex = -1; this.#send("ZenBoost:ZapBarUnhover"); }`
/// — two observed operations in order: the hovered-index reset to the
/// literal `-1` (`:71`) and one message dispatch with the fixed name
/// `"ZenBoost:ZapBarUnhover"` (`:72`). No return value, no guard. Observed
/// call site `:104` (`@mouseleave=${() => this.#onUnhover()}` — lit-html
/// event binding, bound).
///
/// The private `#send(messageName, data = null)` helper (`:83-89`) IS a
/// queue position (Q0606 — separate future position) and its body is
/// recorded, not modeled: `try { this.actor?.sendAsyncMessage(messageName,
/// data); } catch { // The actor was destroyed; nothing to deliver to. }`
/// (doc `:76-82`: "Sends a message to the zapped document. The actor may
/// already be gone when the page navigated away, in which case the bar is
/// about to be removed anyway."). The observed call here passes ONE argument
/// (the `data = null` default applies — recorded; `send_notify`
/// default-parameter precedent, `child_ops.rs`); the dispatch is injected as
/// `impl FnOnce(&str)` representing the `#send(messageName)` call
/// (closure-injection precedent). The sibling `#onHover(index, selector)`
/// (`:65-68`, Q0604) sets the index to the argument and sends
/// `"ZenBoost:ZapBarHover"` WITH a `{ selector }` payload — a distinct
/// position, not modeled here. No DOM, no FFI, no command execution, no
/// panic. Queue note: canonical name `onUnhover` covers 1 original position
/// (Q0605).
pub fn on_unhover(state: &mut ZapBarState, send: impl FnOnce(&str)) {
    state.hovered_index = -1;
    send(ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE);
}
