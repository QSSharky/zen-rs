// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the progress bar component
//! (`src/zen/common/sys/ui/ZenProgressBar.sys.mjs`; queue Q0785 `onStateChange`,
//! Q0786 `onLocationChange`).
//!
//! Original observation: `ZenProgressBar extends ZenUIComponent` (the only
//! import line — `resource:///modules/zen/ui/ZenUIComponent.sys.mjs`). Both
//! units are one-line delegations to the private `#checkBrowserProgress`
//! method (`:64`, queue Q0789 — its own position, not yet implemented;
//! private-`#`-method free-function seam, B013 precedent). The original calls
//! are un-awaited fire-and-forget (the checker is async — it awaits
//! `#promise`); the units model the synchronous delegation seam, the
//! target's async completion is host-side (recorded). The progress objects
//! (`aWebProgress`/`webProgress`) are host state: injected as the carrier,
//! never fabricated. Observed consumers: the external progress-listener
//! registration (host side, via `listenBrowserTabsProgress` at `:16`) and
//! the sibling `on_TabSelect` (`:31` — calls `onLocationChange`).

/// Opaque handle for a web progress object (`aWebProgress`/`webProgress`).
///
/// The `identity` tag stands for JS reference identity of the progress
/// object; no member is read or modeled at these positions. Model-level
/// carrier: the tag is not an observed member — recorded (B013 `GlanceNode`
/// precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebProgress {
    /// Model-level identity tag for the progress object's reference identity
    /// (not an observed member; recorded).
    pub identity: u64,
}

/// Progress state-change entry point (`onStateChange`,
/// `ZenProgressBar.sys.mjs:20-22`, Q0785).
///
/// Original observation: `onStateChange(aWebProgress) { this.#checkBrowserProgress(aWebProgress); }`
/// — the sole argument is forwarded as-is to the private checker (Q0789);
/// the call is un-awaited (fire-and-forget). The checker is injected as the
/// `FnOnce` target over the forwarded carrier — the receiver selection pins
/// (the target sees exactly the injected progress object). No DOM read by
/// the unit.
pub fn on_state_change(progress: WebProgress, check_browser_progress: impl FnOnce(WebProgress)) {
    check_browser_progress(progress);
}

/// Location-change entry point (`onLocationChange`,
/// `ZenProgressBar.sys.mjs:24-26`, Q0786).
///
/// Original observation: `onLocationChange(webProgress) { this.#checkBrowserProgress(webProgress); }`
/// — the same delegation as Q0785; the parameter name differs (`webProgress`
/// vs `aWebProgress`) and both are forwarded as-is (recorded). Observed
/// consumer: `on_TabSelect` (`:31` — `this.onLocationChange(gBrowser.getBrowserForTab(selectedTab))`).
/// The call is un-awaited (fire-and-forget). The checker is injected as the
/// `FnOnce` target over the forwarded carrier. No DOM read by the unit.
pub fn on_location_change(progress: WebProgress, check_browser_progress: impl FnOnce(WebProgress)) {
    check_browser_progress(progress);
}
