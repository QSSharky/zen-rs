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

/// Clean-room `static get moveTabToButtonMarkup()` (Q2523): the
/// VERBATIM markup template for the move-tab-to-workspace button —
/// the port owns the template string BYTE-FOR-BYTE (leading
/// newline, 6/21/21-space indents, trailing newline + 4 spaces —
/// probe P1a-P1h, length 232). The static getter is a pure
/// constant; the toolbar insertion is host-side.
pub fn move_tab_to_button_markup() -> &'static str {
    // JS: return `<template literal>` (the VERBATIM template).
    r#"
      <toolbarbutton class="toolbarbutton-1 chromeclass-toolbar-additional zen-workspaces-actions"
                     tooltip="dynamic-shortcut-tooltip"
                     data-l10n-id="zen-move-tab-to-workspace-button" />
    "#
}

/// Clean-room `static get inheritedAttributes()` (Q2524): the
/// VERBATIM attribute-inheritance mapping — ONE entry
/// `{".zen-workspace-tabs-section": "zen-workspace-id=id"}` (probe
/// P2a-P2c: selector → "attr=id" mapping). The port returns the
/// (selector, mapping) pairs in the object's key order.
pub fn inherited_attributes() -> Vec<(&'static str, &'static str)> {
    // JS: return {
    //         ".zen-workspace-tabs-section": "zen-workspace-id=id",
    //       };
    vec![(".zen-workspace-tabs-section", "zen-workspace-id=id")]
}

/// Clean-room `get active()` (Q2531): the active-state attribute
/// probe — `this.hasAttribute("active")`. The attribute name is
/// VERBATIM and lives IN the port (the seam receives it —
/// B115/B118/B119/B120 literal precedent). The output is the guard
/// fact consumed by handle_event (P6a).
pub fn active(has_attribute: impl FnOnce(&str) -> bool) -> bool {
    // JS: return this.hasAttribute("active");
    // JS: the attribute name — VERBATIM.
    has_attribute("active")
}

/// Clean-room `get hasCollapsedPinnedTabs()` (Q2534): the
/// collapsed-pinned-tabs attribute probe —
/// `this.hasAttribute("collapsedpinnedtabs")`. The attribute name
/// is VERBATIM — NO hyphens (the hasPinnedTabs sibling's
/// "haspinnedtabs" spelling); the seam receives it.
pub fn has_collapsed_pinned_tabs(has_attribute: impl FnOnce(&str) -> bool) -> bool {
    // JS: return this.hasAttribute("collapsedpinnedtabs");
    // JS: the attribute name — VERBATIM (no hyphens).
    has_attribute("collapsedpinnedtabs")
}

/// Clean-room `handleEvent(event)` (Q2538): the tab-container
/// event delegation — `if (this.active) { gBrowser.tabContainer.
/// handleEvent(event); }`. The guard IS the Q2531 getter's fact
/// (the parameter); the delegation carries the event handle
/// UNTOUCHED (P5a/P5b: the inactive guard delegates NOTHING). The
/// element registers itself as the scrollbox listeners (:177-179 —
/// host setup).
pub fn handle_event(event: u64, is_active: bool, tab_container_handle_event: impl FnOnce(u64)) {
    // JS: if (this.active) {
    if is_active {
        // JS: gBrowser.tabContainer.handleEvent(event);
        tab_container_handle_event(event);
    }
}

/// Clean-room `#updateOverflow()` (`ZenSpace.mjs:357-366`, Q2535):
/// the overflow-state notifier — the MISSING-scrollbox guard
/// (EARLY return: silence, probe P1a); then the branch on the
/// Q2537 getter's fact: overflowing → dispatch "overflow",
/// otherwise "underflow" (BOTH literals VERBATIM and IN the port —
/// P1b/P1c/P1d). The dispatch effect is the Q2536 seam.
pub fn update_overflow(has_scrollbox: bool, overflows: bool, dispatch: impl FnOnce(&str)) {
    // JS: if (!this.scrollbox) {
    //       return;
    //     }
    if !has_scrollbox {
        return;
    }
    // JS: if (this.overflows) {
    //       this.#dispatchEventFromScrollbox("overflow");
    //     } else {
    //       this.#dispatchEventFromScrollbox("underflow");
    //     }
    if overflows {
        dispatch("overflow");
    } else {
        dispatch("underflow");
    }
}

/// The CustomEvent record of the scrollbox dispatch (Q2536): the
/// event type + the EMPTY options object pinned as data (the
/// `new CustomEvent(type, {})` quirk — probe P2b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceCustomEvent {
    pub event_type: String,
    pub options_empty: bool,
}

/// Clean-room `#dispatchEventFromScrollbox(type)`
/// (`ZenSpace.mjs:368-370`, Q2536): the scrollbox event dispatch —
/// `this.scrollbox.dispatchEvent(new CustomEvent(type, {}))`. The
/// type passes through UNTOUCHED (P2a); the options are the EMPTY
/// object — the `{}` quirk pinned as `options_empty: true` (P2b).
/// The DOM dispatch is the host seam.
pub fn dispatch_event_from_scrollbox(event_type: &str, dispatch: impl FnOnce(SpaceCustomEvent)) {
    // JS: this.scrollbox.dispatchEvent(new CustomEvent(type, {}));
    dispatch(SpaceCustomEvent {
        event_type: event_type.to_string(),
        // JS: the EMPTY options object — the {} quirk.
        options_empty: true,
    });
}

/// Clean-room `get overflows()` (`ZenSpace.mjs:372-374`, Q2537):
/// the overflowing read — `this.scrollbox.overflowing`. Raw bool
/// passthrough (P3a/P3b); the field read is the seam (named after
/// the field it reads — the B122 `read_in_changing_workspace`
/// convention). Consumer: update_overflow (Q2535) — P7a.
pub fn overflows(read_scrollbox_overflowing: impl FnOnce() -> bool) -> bool {
    // JS: return this.scrollbox.overflowing;
    read_scrollbox_overflowing()
}

/// Clean-room `get newTabButton()` (`ZenSpace.mjs:420-422`, Q2543):
/// the new-tab button query —
/// `this.querySelector("#tabs-newtab-button")`. The selector is
/// VERBATIM — an id-selector WITH the hash prefix (P4a/P4b); the
/// query is the seam (the element handle travels as u64, None =
/// no match).
pub fn new_tab_button(query_selector: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: return this.querySelector("#tabs-newtab-button");
    // JS: the selector — VERBATIM (id-selector with hash).
    query_selector("#tabs-newtab-button")
}

/// Clean-room `get #scrollToTabButton()` (`ZenSpace.mjs:424-429`,
/// Q2544): the memoized scroll-to-tab button query —
/// `this.#scrollToTabButtonElement ??= this.querySelector(
/// ".zen-workspace-scroll-to-tab")`. The `??=` SHORT-CIRCUITS on a
/// NON-NULLISH cache (P5a: the query never fires); a NULLISH cache
/// (undefined OR null) RE-QUERIES (P5c/P5d — the QUIRK: a null
/// query result is cached but stays nullish, so every subsequent
/// call re-queries until an element is found). The selector is
/// VERBATIM (class-selector with dot); the cache/query are the
/// seams (u64 handles; None = nullish/null).
pub fn scroll_to_tab_button(
    cached: Option<u64>,
    query_selector: impl FnOnce(&str) -> Option<u64>,
) -> Option<u64> {
    // JS: return (this.#scrollToTabButtonElement ??=
    //        this.querySelector(".zen-workspace-scroll-to-tab"));
    match cached {
        // JS: the non-nullish cached element — returned as-is.
        Some(element) => Some(element),
        // JS: nullish (undefined or null) — the ??= queries; the
        // host assigns the result back to the field.
        None => {
            // JS: the selector — VERBATIM (class-selector with dot).
            query_selector(".zen-workspace-scroll-to-tab")
        }
    }
}

/// Clean-room `followOwnOverflow` (the overflow listener closure,
/// `ZenSpace.mjs:451-455`, Q2547): the TARGET-IDENTITY guard —
/// `if (event.target === this.scrollbox) { follow(); }`. The `===`
/// STRICT equality on the element handles (P6a/P6b/P6c: a foreign
/// target is silent — the listener is registered on the scrollbox
/// but guards re-dispatched events). The follow effect is the
/// Q2546 seam (`follow = () => this.#watchSelectedTab()`, :450 —
/// the lambda-tail row).
pub fn follow_own_overflow(event_target: u64, scrollbox: u64, follow: impl FnOnce()) {
    // JS: if (event.target === this.scrollbox) {
    if event_target == scrollbox {
        // JS: follow();
        follow();
    }
}
