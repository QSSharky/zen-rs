// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room port of the URL-bar-only getter (`:331-333`, Q1762):
/// the original is a property getter returning the private state
/// field (`return this.#urlbarOnly;`); JSDoc `:330`: "@returns
/// {boolean} Whether the window is still only its URL bar."
///
/// Carrier: the window's private boolean field `urlbarOnly`
/// (`:47`, initial `false`); the writers are `:77` (`= true`,
/// entering URL-bar-only mode) and `:582` (`= false`, leaving the
/// mode); the other internal readers `:103`/`:122`/`:277`/`:409`/
/// `:460`/`:555`/`:571`/`:579`/`:633` read the field directly, not
/// through the getter — recorded, not ported here. The external
/// consumers are the browser tests (`browser_little_window_urlbar_only.js:16`/`:64`,
/// `browser_little_window_external_links.js:37` —
/// `win.gZenLittleWindow.isUrlbarOnly`). The field value is passed
/// in as the projection of the getter's read; no window/manager type
/// fabricated. Family: the queue holds exactly one row (Q1762).
pub fn is_urlbar_only(urlbar_only: bool) -> bool {
    urlbar_only
}

/// Clean-room port of the view-close hook (`:427-429`, Q1769): the
/// original is a single delegation — the hook calls the private
/// guarded close (`this.#closeUnlessNavigating();`) and nothing
/// else. No JSDoc at the position; no super call: the base class
/// (`nsZenDOMOperatedFeature`, `ZenCommonUtils.mjs:81`) does not
/// define `onViewClose`, and no other `src/` site references the
/// name — the hook is an external view-lifecycle notification
/// (recorded as an observation, not fixed).
///
/// Seam: an opaque `impl Fn()` stand-in for the private guarded
/// close (Q1773 `closeUnlessNavigating`, `:459`, pending — the
/// `!urlbarOnly || isNavigating || isWaitingToShow` early-return
/// guard, `#returnToPreviousApp` (Q1771), the
/// `#baseWindow.visibility = false` write, the `setTimeout(0)` with
/// the `window.closed`/`#isNavigating` re-check, else `window.close()`);
/// no window/visibility type fabricated. The contract pins exactly
/// one seam call per invocation. Family: the queue holds exactly
/// one row (Q1769).
pub fn on_view_close(close_unless_navigating: impl Fn()) {
    close_unless_navigating();
}
