// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenSpace element event-guard family
//! (B120): the four indicator/tab event registrations (the boosts
//! `add_event_listener` enum-dispatch precedent — ONE port covers
//! the coherent multi-site block), the shared tab-pin callback and
//! the pinned-tabs attribute getter. Original:
//! `src/zen/spaces/ZenSpace.mjs` (:185-189, :206-211, :214-219,
//! :317-319, :329-333, :349-351). The registration targets
//! (indicatorName/indicator/this) and the DOM effects are host
//! seams; the guard logic is the port's substance.

/// The event-site discriminator of the four registration sites
/// (the boosts `DragPointerEvent` precedent): which addEventListener
/// call site the dispatch models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceEventSite {
    /// `indicatorName.addEventListener("dblclick", ...)` (:185,
    /// Q2526) — the rename guard.
    IndicatorNameDblclick,
    /// `.zen-current-workspace-indicator-icon` dblclick (:206,
    /// Q2527) — the icon-change guard.
    IndicatorIconDblclick,
    /// `this.indicator.addEventListener("click", ...)` (:214,
    /// Q2528) — the collapsible-pins guard (the MouseEvent button).
    IndicatorClick { button: u32 },
    /// `this.addEventListener("TabClose", ...)` (:329, Q2530) — the
    /// pinned-target guard (event.target.pinned).
    TabClose { target_pinned: bool },
}

/// The effect a guarded handler produces (the DOM actions the host
/// performs; the guards decide WHICH fires).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceEventEffect {
    /// The guard did not pass — NOTHING fires (the :186/:207/:215
    ////:330 negative paths; Q2527's EARLY return is also None).
    None,
    /// `event.stopPropagation()` (:188 — rename prevention).
    StopPropagation,
    /// `event.stopPropagation(); gZenWorkspaces.changeWorkspaceIcon()`
    /// (:209-210 — the icon-change path).
    StopPropagationAndChangeIcon,
    /// `event.stopPropagation(); this.collapsiblePins.toggle()`
    /// (:216-217 — the pins-toggle path).
    StopPropagationAndTogglePins,
    /// `tabPinCallback()` (:331 — the Q2529 callback).
    TabPinCallback,
}

/// Clean-room `addEventListener` registrations of the ZenSpace
/// indicator/tab guard block — FOUR sites in ONE dispatch (the
/// boosts share_dialog precedent): `"dblclick"` on indicatorName
/// (:185-189, Q2526: pinned tabs PREVENT RENAMING — stop
/// propagation), `"dblclick"` on the workspace icon (:206-211,
/// Q2527: pinned tabs → EARLY return; else stop + change icon),
/// `"click"` on the indicator (:214-219, Q2528: pinned tabs AND
/// `button === 0` STRICT — stop + toggle collapsible pins),
/// `"TabClose"` (:329-333, Q2530: a PINNED target fires the
/// tabPinCallback). The `has_pinned_tabs` fact is the Q2533
/// getter's output (the family parameter); the effects are return
/// values (the host performs the DOM actions). Probe b120_probe.js
/// P1-P3/P5.
pub fn add_event_listener(site: SpaceEventSite, has_pinned_tabs: bool) -> SpaceEventEffect {
    match site {
        // JS (:186-188): if (this.hasPinnedTabs) { event.stopPropagation(); }
        SpaceEventSite::IndicatorNameDblclick => {
            if has_pinned_tabs {
                SpaceEventEffect::StopPropagation
            } else {
                SpaceEventEffect::None
            }
        }
        // JS (:207-210): if (this.hasPinnedTabs) { return; }
        //               event.stopPropagation(); gZenWorkspaces.changeWorkspaceIcon();
        SpaceEventSite::IndicatorIconDblclick => {
            if has_pinned_tabs {
                SpaceEventEffect::None
            } else {
                SpaceEventEffect::StopPropagationAndChangeIcon
            }
        }
        // JS (:215-217): if (this.hasPinnedTabs && event.button === 0) {
        //                    event.stopPropagation(); this.collapsiblePins.toggle();
        //                }
        SpaceEventSite::IndicatorClick { button } => {
            if has_pinned_tabs && button == 0 {
                SpaceEventEffect::StopPropagationAndTogglePins
            } else {
                SpaceEventEffect::None
            }
        }
        // JS (:330-332): if (event.target.pinned) { tabPinCallback(); }
        SpaceEventSite::TabClose { target_pinned } => {
            if target_pinned {
                SpaceEventEffect::TabPinCallback
            } else {
                SpaceEventEffect::None
            }
        }
    }
}

/// Clean-room `tabPinCallback` (the inner arrow function,
/// `ZenSpace.mjs:317-319`, Q2529): the shared tab-pin check —
/// `this.checkPinsExistence()`. The SAME callback serves TabPinned
/// (:321), TabUnpinned (:322), TabGroupRemovedFromDOM (:323, via
/// setTimeout) and TabClose (:331, behind the pinned guard) — the
/// family pin; the existence check itself is the seam.
pub fn tab_pin_callback(check_pins_existence: impl FnOnce()) {
    // JS: const tabPinCallback = () => { this.checkPinsExistence(); };
    check_pins_existence();
}

/// Clean-room `get hasPinnedTabs()` (Q2533): the pinned-tabs
/// attribute probe — `this.hasAttribute("haspinnedtabs")`. The
/// attribute name is VERBATIM and lives IN the port — note the
/// NO-hyphen spelling ("haspinnedtabs", not "has-pinned-tabs");
/// the seam receives it (B115/B118/B119 literal precedent). The
/// output is the guard fact consumed by add_event_listener (P7a).
pub fn has_pinned_tabs(has_attribute: impl FnOnce(&str) -> bool) -> bool {
    // JS: return this.hasAttribute("haspinnedtabs");
    // JS: the attribute name — VERBATIM (no hyphens).
    has_attribute("haspinnedtabs")
}
