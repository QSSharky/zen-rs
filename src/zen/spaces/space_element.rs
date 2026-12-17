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

// ---- B126: new-tab paste-and-search family (Q2556 deferred) ----

/// The clipboard-preview cap, VERBATIM constant port
/// (`ZenSpace.mjs:8`: `const MAX_CLIPBOARD_PREVIEW = 200;`) — the
/// K_CUSTOM_GRADIENT_ANGLE const-port precedent. Consumer:
/// preview_clipboard (Q2560).
pub const MAX_CLIPBOARD_PREVIEW: usize = 200;

/// Which paste-and-search listener a registration installs
/// (Q2555): the B120 effect-enum precedent — the host performs the
/// DOM dispatch; the port pins the literals and the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteAndSearchListener {
    /// The "mouseenter" lambda: `event =>
    /// this.#watchNewTabPasteModifier(event)` (the Q2556 row,
    /// :636 — deferred; the event handle is host-supplied).
    EnterWatch,
    /// The "mouseleave" lambda:
    /// `() => this.#unwatchNewTabPasteModifier()` (the Q2558 port).
    LeaveUnwatch,
}

/// Clean-room `#setupNewTabPasteAndSearch()`
/// (`ZenSpace.mjs:626-634`, Q2555): the button-listener setup —
/// the button resolves via the Q2543 newTabButton getter (family
/// note; null → OUT OF SCOPE throw, the seam is total by
/// contract); then the two registrations in the pinned order
/// (P1a): "mouseenter" → the watch lambda, "mouseleave" → the
/// unwatch lambda. BOTH event-type literals are VERBATIM (P1b);
/// the lambda identities are pinned by the enum (P1c).
pub fn setup_new_tab_paste_and_search(
    resolve_button: impl FnOnce() -> u64,
    mut add_listener: impl FnMut(u64, &str, PasteAndSearchListener),
) {
    // JS: const button = this.newTabButton;
    let button = resolve_button();
    // JS: button.addEventListener("mouseenter", event => {
    //       this.#watchNewTabPasteModifier(event);
    //     });
    add_listener(button, "mouseenter", PasteAndSearchListener::EnterWatch);
    // JS: button.addEventListener("mouseleave", () => {
    //       this.#unwatchNewTabPasteModifier();
    //     });
    add_listener(button, "mouseleave", PasteAndSearchListener::LeaveUnwatch);
}

/// Clean-room `onKey` (the key handler lambda of
/// `#watchNewTabPasteModifier`, `ZenSpace.mjs:644-646`, Q2557):
/// `this.#offerNewTabPasteAndSearch(event.getModifierState("Accel"))`
/// — the "Accel" modifier literal is VERBATIM and IN the port
/// (P2a); the modifier state passes through to the offer seam
/// (P2b/P2c). The event handle is host-supplied (the lambda's
/// implicit parameter).
pub fn on_key(
    get_modifier_state: impl FnOnce(&str) -> bool,
    offer_new_tab_paste_and_search: impl FnOnce(bool),
) {
    // JS: this.#offerNewTabPasteAndSearch(event.getModifierState("Accel"));
    offer_new_tab_paste_and_search(get_modifier_state("Accel"));
}

/// Clean-room `#unwatchNewTabPasteModifier()`
/// (`ZenSpace.mjs:659-663`, Q2558): the watch teardown — the
/// OPTIONAL-CHAINING abort (`this.#newTabPasteAbort?.abort()`:
/// None skips the abort, P3b); the field reset to null is
/// host-side state (no observable effect inside the port); then
/// THE QUIRK: the offer(false) effect fires UNCONDITIONALLY — even
/// without an abort (P3a/P3b: the mouseleave after an already
/// aborted watch still re-offs the false state).
pub fn unwatch_new_tab_paste_modifier(
    abort: Option<impl FnOnce()>,
    offer_new_tab_paste_and_search: impl FnOnce(bool),
) {
    // JS: this.#newTabPasteAbort?.abort();
    if let Some(abort) = abort {
        abort();
    }
    // JS: this.#newTabPasteAbort = null; — the host-side field
    // reset (no in-port observable).
    // JS: this.#offerNewTabPasteAndSearch(false);
    offer_new_tab_paste_and_search(false);
}

/// Clean-room `#offerNewTabPasteAndSearch(shouldOffer)`
/// (`ZenSpace.mjs:665-688`, Q2559): the paste-and-search offer —
/// the button resolves via the Q2543 getter (P6b); the clipboard
/// loads ONLY under the ternary (`shouldOffer ?
/// gZenUIManager.clipboardForNewTab() : ""` — the ambient FFI is
/// the seam, called ONLY when should_offer, P4b); THEN THE
/// REASSIGNMENT QUIRK: `shouldOffer = !!clipboard` — an empty
/// clipboard flips the offer OFF (P4e: true + "" → false); the
/// early return is the STRICT bool equality against
/// `hasAttribute("zen-paste-and-search")` (P4e/P4f/P4g/P4i: no
/// change → silence; no double-set); the offer leg writes the
/// PREVIEWED clipboard into `.zen-tab-sublabel` (the Q2560 call,
/// P6c), sets the attribute to the STRING "true" (P4c) and l10n
/// "zen-tabs-newtab-paste-and-search" (P4d); the remove leg
/// drops the attribute and l10n "tabs-toolbar-new-tab". ALL
/// literals VERBATIM (P4h). The sublabel query null leg (`.value`
/// on null would throw) is OUT OF SCOPE — the seam is total by
/// contract.
// The argument count is the seam count (the original's five
// collaborators + the button resolve) — the update_ops.rs
// precedent for seam-heavy ports.
#[allow(clippy::too_many_arguments)]
pub fn offer_new_tab_paste_and_search(
    should_offer: bool,
    clipboard_for_new_tab: impl FnOnce() -> String,
    resolve_button: impl FnOnce() -> u64,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    query_selector: impl FnOnce(u64, &str) -> u64,
    set_sublabel_value: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, &str),
    remove_attribute: impl FnOnce(u64, &str),
    set_l10n_attributes: impl FnOnce(u64, &str),
) {
    // JS: const button = this.newTabButton;
    let button = resolve_button();
    // JS: const clipboard = shouldOffer ? gZenUIManager.clipboardForNewTab() : "";
    let clipboard = if should_offer {
        clipboard_for_new_tab()
    } else {
        String::new()
    };
    // JS: shouldOffer = !!clipboard; — THE QUIRK: the empty
    // clipboard flips the offer off (P4e).
    let should_offer = !clipboard.is_empty();
    // JS: if (shouldOffer === button.hasAttribute("zen-paste-and-search")) {
    //       return;
    //     }
    if should_offer == has_attribute(button, "zen-paste-and-search") {
        return;
    }
    // JS: if (shouldOffer) {
    if should_offer {
        // JS: button.querySelector(".zen-tab-sublabel").value =
        //       this.#previewClipboard(clipboard);
        let sublabel = query_selector(button, ".zen-tab-sublabel");
        set_sublabel_value(sublabel, &preview_clipboard(&clipboard));
        // JS: button.setAttribute("zen-paste-and-search", "true");
        set_attribute(button, "zen-paste-and-search", "true");
        // JS: document.l10n.setAttributes(button,
        //       "zen-tabs-newtab-paste-and-search");
        set_l10n_attributes(button, "zen-tabs-newtab-paste-and-search");
    } else {
        // JS: button.removeAttribute("zen-paste-and-search");
        remove_attribute(button, "zen-paste-and-search");
        // JS: document.l10n.setAttributes(button, "tabs-toolbar-new-tab");
        set_l10n_attributes(button, "tabs-toolbar-new-tab");
    }
}

/// Is `c` inside the ECMAScript `\s` set? The EXACT spec set:
/// WhiteSpace (TAB VT FF SP NBSP ZWNBSP + the Space_Separator
/// category) ∪ LineTerminator (LF CR LS PS). NOT the Unicode
/// White_Space property: U+0085 NEL is White_Space but NOT JS
/// `\s` (P5f — the Rust regex `\s` WOULD match it; the hand set
/// avoids the divergence); ZWSP U+200B is NOT `\s` (P5g). The
/// confirmed members: NBSP (P5h), ZWNBSP (P5i), LS U+2028 (P5j).
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        // WhiteSpace: TAB VT FF SP NBSP ZWNBSP + USP category.
        '\t' | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | '\n'
            | ' '
            | '\u{A0}'
            | '\u{FEFF}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}' | '\u{202F}'
            | '\u{205F}' | '\u{3000}'
        // LineTerminator: LF CR LS PS (LF/CR already above).
            | '\u{2028}' | '\u{2029}'
    )
}

/// The JS `replace(/\s+/g, " ")` collapse: EVERY maximal
/// whitespace run becomes exactly ONE space — leading (P5b),
/// trailing (P5c) and all-whitespace (P5d) included.
fn collapse_js_whitespace(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut prev_ws: Option<bool> = None;
    for c in text.chars() {
        let is_ws = is_js_whitespace(c);
        let prev = prev_ws;
        prev_ws = Some(is_ws);
        // A run boundary: the finished run was whitespace and this
        // char is not → the run's single space precedes the char.
        if prev == Some(true) && !is_ws {
            result.push(' ');
        }
        if !is_ws {
            result.push(c);
        }
    }
    // A trailing whitespace run still collapses to one space.
    if prev_ws == Some(true) {
        result.push(' ');
    }
    result
}

/// Clean-room `#previewClipboard(clipboard)`
/// (`ZenSpace.mjs:691-693`, Q2560): the single-line preview —
/// `clipboard.replace(/\s+/g, " ").substring(0,
/// MAX_CLIPBOARD_PREVIEW)`. The collapse is the hand JS-`\s` set
/// (NEL divergence avoided — P5f/P5g); the cap counts UTF-16 CODE
/// UNITS, not chars: an astral char is TWO units (P5k: 200 units
/// = 100 emoji) — the port slices via `encode_utf16().take()`;
/// a mid-pair cut yields a lone surrogate (JS keeps it; the port
/// maps it to U+FFFD via `from_utf16_lossy` — display-equivalent,
/// FINDINGS). MAX_CLIPBOARD_PREVIEW = 200 VERBATIM (P6e).
pub fn preview_clipboard(clipboard: &str) -> String {
    // JS: return clipboard.replace(/\s+/g, " ")
    let collapsed = collapse_js_whitespace(clipboard);
    // JS: .substring(0, MAX_CLIPBOARD_PREVIEW);
    let units: Vec<u16> = collapsed
        .encode_utf16()
        .take(MAX_CLIPBOARD_PREVIEW)
        .collect();
    String::from_utf16_lossy(&units)
}

// ---- B127: watch/gradient/theme-styles trio ----

use super::{manager_getters::get_workspace_from_id, Workspace};

/// Which listener lambda a registration installs for the
/// new-tab-paste watch (Q2556): the B126 PasteAndSearchListener
/// precedent. The JS `onKey` is ONE function object registered
/// for BOTH "keydown" and "keyup" (P1b — identity pinned by the
/// shared variant); the "blur" lambda is a DIFFERENT object
/// (P1c). The host wires the identities to the real handlers
/// (the keydown/keyup identity IS the Q2557 on_key port).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewTabWatchListener {
    /// The `onKey` lambda (`ZenSpace.mjs:644-646` — the Q2557
    /// port) — registered for "keydown" AND "keyup".
    OnKey,
    /// The blur lambda `() =>
    /// this.#offerNewTabPasteAndSearch(false)` (:652-656).
    BlurOfferFalse,
}

/// Clean-room `#watchNewTabPasteModifier(enterEvent)`
/// (`ZenSpace.mjs:636-657`, Q2556): the watch setup — THE QUIRK
/// (P1f/P1g): the enter-leg offer fires FIRST (before the abort
/// guard), so an existing watch still re-offs the modifier state
/// before the early return; then the guard (existing
/// `#newTabPasteAbort` → return, NO controller, NO listeners);
/// then the fresh-watch path: the controller creation (the field
/// assignment is host-side state), and the three window
/// registrations in the pinned order "keydown"/"keyup"/"blur"
/// (P1d — literals VERBATIM; P1e — the controller handle carries
/// `options.signal` to every registration). The "Accel" literal
/// of the enter leg is VERBATIM (P1a). size 22 > 20 — medium
/// pace; per-branch tests.
pub fn watch_new_tab_paste_modifier(
    get_modifier_state: impl FnOnce(&str) -> bool,
    offer_new_tab_paste_and_search: impl FnOnce(bool),
    existing_abort: Option<u64>,
    new_abort_controller: impl FnOnce() -> u64,
    mut add_window_listener: impl FnMut(u64, &str, NewTabWatchListener),
) {
    // JS: // The key may already be down by the time the pointer
    //       arrives.
    // JS: this.#offerNewTabPasteAndSearch(enterEvent.getModifierState("Accel"));
    offer_new_tab_paste_and_search(get_modifier_state("Accel"));
    // JS: if (this.#newTabPasteAbort) {
    //       return;
    //     }
    if existing_abort.is_some() {
        return;
    }
    // JS: this.#newTabPasteAbort = new AbortController();
    let controller = new_abort_controller();
    // JS: const options = { signal: this.#newTabPasteAbort.signal };
    // The controller handle carries the signal (host-side
    // derivation; P1e).
    // JS: const onKey = event => {
    //       this.#offerNewTabPasteAndSearch(event.getModifierState("Accel"));
    //     };
    // (the lambda identity IS the Q2557 on_key port — the host
    // wires NewTabWatchListener::OnKey to it)
    // JS: window.addEventListener("keydown", onKey, options);
    add_window_listener(controller, "keydown", NewTabWatchListener::OnKey);
    // JS: window.addEventListener("keyup", onKey, options);
    add_window_listener(controller, "keyup", NewTabWatchListener::OnKey);
    // JS: // No key release arrives when the window loses focus
    //       while still hovered.
    // JS: window.addEventListener(
    //       "blur",
    //       () => {
    //         this.#offerNewTabPasteAndSearch(false);
    //       },
    //       options
    //     );
    add_window_listener(controller, "blur", NewTabWatchListener::BlurOfferFalse);
}

/// The gradient triple the theme-picker seam returns (Q2561): the
/// destructured `{ isDarkMode, isExplicitMode, paletteStyles }`.
/// The `{ getGradient: false }` options object is a FIXED
/// call-site literal (:701 — P2h; the host constant, the seam
/// signature drops it). `palette_styles` is the ordered
/// `Object.entries` shape (P2g — insertion order); the values are
/// the CSS-domain strings the picker yields (numeric values are
/// outside the modeled domain — FINDINGS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeGradient {
    pub is_dark_mode: bool,
    pub is_explicit_mode: bool,
    pub palette_styles: Vec<(String, String)>,
}

/// The JSON.stringify string-escaping rule (P2z): `"` and `\`
/// backslash-escaped; the five shortcut control chars (\b \f \n
/// \r \t); every OTHER code point below 0x20 as `\u00XX`
/// (LOWERCASE hex — P2z2 \u0001, P2z3 \u0007); everything else
/// (including non-ASCII and astral chars) passes RAW. Rust
/// strings cannot hold lone surrogates, so the ES2019
/// well-formed.stringify `\udXXX` escape has no Rust-side
/// counterpart (out of domain — FINDINGS).
fn json_escape_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The `JSON.stringify([colorScheme, paletteStyles])` shape
/// (P2c/P2d): the array WITHOUT spaces, the object WITHOUT
/// spaces, the entries in insertion order, every string through
/// the escape rule above.
fn stringify_applied_palette(color_scheme: &str, palette_styles: &[(String, String)]) -> String {
    let mut out = String::from("[");
    out.push_str(&json_escape_string(color_scheme));
    out.push(',');
    out.push('{');
    for (i, (property, value)) in palette_styles.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape_string(property));
        out.push(':');
        out.push_str(&json_escape_string(value));
    }
    out.push('}');
    out.push(']');
    out
}

/// Clean-room `onGradientCacheChanged()`
/// (`ZenSpace.mjs:695-717`, Q2561): the gradient-cache apply —
/// the workspace resolves through the CHAINED B123 port
/// `get_workspace_from_id` (Q2679 — P4a; `this.workspaceUuid` is
/// the Q2539 :382 getter's value, host-resolved — the getter row
/// is NOT_STARTED); the falsy guard returns BEFORE the gradient
/// seam (P2a); the color-scheme ternary (implicit → the EMPTY
/// string, isDarkMode IGNORED — P2b; explicit → "dark"/"light"
/// VERBATIM — P2d/P2e); the applied-string cache comparison is
/// STRICT `===` against the host field (P2f — a hit returns with
/// NO writes; P2i — the null field NEVER matches, the first call
/// always applies); the miss path writes the field, the
/// color-scheme, then setProperty per entry in insertion order
/// (P2g). size 23 > 20 — medium pace; per-branch tests.
pub fn on_gradient_cache_changed(
    workspace_uuid: &str,
    load_workspaces: impl FnOnce() -> Result<Vec<Workspace>, ()>,
    get_gradient_for_workspace: impl FnOnce(&Workspace) -> ThemeGradient,
    applied_palette: Option<&str>,
    set_applied_palette: impl FnOnce(&str),
    set_color_scheme: impl FnOnce(&str),
    mut set_property: impl FnMut(&str, &str),
) {
    // JS: const workspace = gZenWorkspaces.getWorkspaceFromId(this.workspaceUuid);
    let workspace = get_workspace_from_id(workspace_uuid, load_workspaces);
    // JS: if (!workspace) {
    //       return;
    //     }
    let workspace = match workspace {
        Some(workspace) => workspace,
        None => return,
    };
    // JS: const { isDarkMode, isExplicitMode, paletteStyles } =
    //       gZenThemePicker.getGradientForWorkspace(workspace, {
    //         getGradient: false,
    //       });
    let gradient = get_gradient_for_workspace(&workspace);
    // JS: let colorScheme = "";
    // JS: if (isExplicitMode) {
    //       colorScheme = isDarkMode ? "dark" : "light";
    //     }
    let color_scheme = if gradient.is_explicit_mode {
        if gradient.is_dark_mode {
            "dark"
        } else {
            "light"
        }
    } else {
        ""
    };
    // JS: const applied = JSON.stringify([colorScheme, paletteStyles]);
    let applied = stringify_applied_palette(color_scheme, &gradient.palette_styles);
    // JS: if (this.#appliedPalette === applied) {
    //       return;
    //     }
    if applied_palette == Some(applied.as_str()) {
        return;
    }
    // JS: this.#appliedPalette = applied;
    set_applied_palette(&applied);
    // JS: this.style.colorScheme = colorScheme;
    set_color_scheme(color_scheme);
    // JS: for (const [property, value] of Object.entries(paletteStyles)) {
    //       this.style.setProperty(property, value);
    //     }
    for (property, value) in &gradient.palette_styles {
        set_property(property, value);
    }
}

/// Clean-room `clearThemeStyles()`
/// (`ZenSpace.mjs:731-736`, Q2563): the theme-style wipe — the
/// FIXED sequence (P3a): the shared `#appliedPalette` field reset
/// to null (P4b — the Q2561 write side), the color-scheme write
/// of the EMPTY string (P3c), then the TWO removeProperty calls
/// with VERBATIM literals in the pinned order (P3b). The
/// paletteStyles entries are DYNAMIC (Q2561 writes any number) —
/// the clear removes ONLY the two literals (P4f: the original's
/// own asymmetry, not a port choice).
pub fn clear_theme_styles(
    reset_applied_palette: impl FnOnce(),
    set_color_scheme: impl FnOnce(&str),
    mut remove_property: impl FnMut(&str),
) {
    // JS: this.#appliedPalette = null;
    reset_applied_palette();
    // JS: this.style.colorScheme = "";
    set_color_scheme("");
    // JS: this.style.removeProperty("--toolbox-textcolor");
    remove_property("--toolbox-textcolor");
    // JS: this.style.removeProperty("--zen-primary-color");
    remove_property("--zen-primary-color");
}

// ---- B128: attribute/actions/lifecycle family (Q2519/Q2520 DEFERRED — QUESTIONS B128) ----

/// Clean-room `set active(value)`
/// (`ZenSpace.mjs:340-348`, Q2532): the active-setter — the
/// truthy leg WRITES the attribute ("active" name + the STRING
/// "true" value, VERBATIM — P1a), the falsy leg REMOVES it
/// (P1b); then `this.#updateOverflow()` fires UNCONDITIONALLY on
/// BOTH legs (P1c — the Q2535 B124 port, host-chained) AFTER the
/// attribute effect (P1d order). NAMING (QUESTIONS B128): the
/// get/set pair SHARES the canonical name "active" — the getter
/// port (B121 Q2531) occupies the free `active` name, so the
/// setter takes the `set_` prefix; the test's family-pair import
/// (`{active, set_active}`) supplies the canonical segment the
/// R4 citation edge requires.
pub fn set_active(
    value: bool,
    set_attribute: impl FnOnce(&str, &str),
    remove_attribute: impl FnOnce(&str),
    update_overflow: impl FnOnce(),
) {
    // JS: if (value) {
    //       this.setAttribute("active", "true");
    //     } else {
    //       this.removeAttribute("active");
    //     }
    if value {
        set_attribute("active", "true");
    } else {
        remove_attribute("active");
    }
    // JS: this.#updateOverflow();
    update_overflow();
}

/// Clean-room `get workspaceUuid()`
/// (`ZenSpace.mjs:382-384`, Q2539): the uuid read — `return
/// this.id` as a RAW passthrough (the B124 `overflows`
/// field-read precedent; the seam is named after the field it
/// reads — the B122 convention). NO guard: the empty id passes
/// through (P2b). Consumer: the B127 on_gradient_cache_changed
/// uuid parameter (P6e).
pub fn workspace_uuid(read_element_id: impl FnOnce() -> String) -> String {
    // JS: return this.id;
    read_element_id()
}

/// Which popup-hidden listener a registration installs (Q2541):
/// the B126 listener-identity precedent. The ONE lambda
/// `handlePopupHidden` (:408-415 — the Q2542 port) is registered
/// for "popuphidden" AND removes ITSELF from the same event (P4d
/// — the host wires the identity both times).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupHiddenListener {
    /// The `handlePopupHidden` lambda (the Q2542 port).
    HandlePopupHidden,
}

/// Clean-room `onActionsCommand(event)`
/// (`ZenSpace.mjs:402-417`, Q2541): the more-actions popup
/// opener — the FIXED sequence (P3a): stopPropagation FIRST,
/// then the popup resolve (`getElementById` with the VERBATIM
/// "zenWorkspaceMoreActions" id — P3b), the "open"/"true"
/// attribute pair on BOTH the event target AND the indicator
/// (P3c — the same literals twice, two DIFFERENT targets), the
/// "popuphidden" registration (the Q2542 lambda identity — P3e),
/// and `openPopup` LAST with the SAME target reference (P3d) and
/// the VERBATIM "after_start" anchor (P3b). The event handle is
/// host-supplied; `event.target`/`this.indicator` are host
/// handles (inert data — P8b).
pub fn on_actions_command(
    stop_propagation: impl FnOnce(),
    get_element_by_id: impl FnOnce(&str) -> u64,
    event_target: u64,
    indicator: u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    add_listener: impl FnOnce(u64, &str, PopupHiddenListener),
    open_popup: impl FnOnce(u64, u64, &str),
) {
    // JS: event.stopPropagation();
    stop_propagation();
    // JS: const popup = document.getElementById("zenWorkspaceMoreActions");
    let popup = get_element_by_id("zenWorkspaceMoreActions");
    // JS: const target = event.target; — the host handle (P3d).
    // JS: target.setAttribute("open", "true");
    set_attribute(event_target, "open", "true");
    // JS: this.indicator.setAttribute("open", "true");
    set_attribute(indicator, "open", "true");
    // JS: const handlePopupHidden = event => { ... }; — the Q2542
    // port (the identity is pinned by the enum; the host wires
    // the real closure).
    // JS: popup.addEventListener("popuphidden", handlePopupHidden);
    add_listener(popup, "popuphidden", PopupHiddenListener::HandlePopupHidden);
    // JS: popup.openPopup(event.target, "after_start");
    open_popup(popup, event_target, "after_start");
}

/// Clean-room the `handlePopupHidden` lambda
/// (`ZenSpace.mjs:408-415`, Q2542): the popup-hidden handler —
/// the STRICT identity guard `event.target !== popup` (P4b: ANY
/// handle mismatch → silence; the B124 follow_own_overflow ===
/// precedent); the guard pass removes the "open" attribute from
/// BOTH the captured target AND the indicator (P4c — VERBATIM
/// "open" ×2) and then removes ITSELF from "popuphidden" (P4d —
/// the self-removal identity; the host passes the same listener
/// handle it registered). The order: guard → remove ×2 →
/// self-remove (P4e).
pub fn handle_popup_hidden(
    event_target: u64,
    popup: u64,
    target: u64,
    indicator: u64,
    mut remove_attribute: impl FnMut(u64, &str),
    remove_listener: impl FnOnce(u64, &str, PopupHiddenListener),
) {
    // JS: if (event.target !== popup) {
    //       return;
    //     }
    if event_target != popup {
        return;
    }
    // JS: target.removeAttribute("open");
    remove_attribute(target, "open");
    // JS: this.indicator.removeAttribute("open");
    remove_attribute(indicator, "open");
    // JS: popup.removeEventListener("popuphidden", handlePopupHidden);
    // (the SELF-removal — the same identity the parent
    // registration used)
    remove_listener(popup, "popuphidden", PopupHiddenListener::HandlePopupHidden);
}

/// Clean-room `disconnectedCallback()`
/// (`ZenSpace.mjs:465-472`, Q2548): the element teardown — the
/// TWO optional-chained effect seams in the pinned order (P5a:
/// abort → disconnect): `this.#scrollToTabListeners?.abort()`
/// and `this.#tabVisibilityObserver?.disconnect()`. The
/// INDEPENDENT optionality (P5c: each field may be null on its
/// own — no panic, the B126 unwatch ?.-precedent). The FOUR
/// field resets (scrollToTabListeners = null,
/// tabVisibilityObserver = null, watchedTab = null,
/// watchedTabWasVisible = false) are host-side state — no
/// in-port observable (P5d). The producers of both fields are
/// the NS rows Q2545/Q2549 (P6f).
pub fn disconnected_callback(
    scroll_to_tab_abort: Option<impl FnOnce()>,
    tab_visibility_disconnect: Option<impl FnOnce()>,
) {
    // JS: this.#scrollToTabListeners?.abort();
    if let Some(abort) = scroll_to_tab_abort {
        abort();
    }
    // JS: this.#scrollToTabListeners = null; — host-side reset.
    // JS: this.#tabVisibilityObserver?.disconnect();
    if let Some(disconnect) = tab_visibility_disconnect {
        disconnect();
    }
    // JS: this.#tabVisibilityObserver = null; — host-side.
    // JS: this.#watchedTab = null; — host-side.
    // JS: this.#watchedTabWasVisible = false; — host-side.
}

// ---- B129: scroll-to-tab guards + pins-existence trio ----

use super::color_compositing::js_round;

/// Clean-room `#canOfferScrollToTab(tab)`
/// (`ZenSpace.mjs:497-509`, Q2550): the offer guard — a SIX-
/// condition conjunction (P1a). QUIRK (P1b): the owner
/// resolution `gZenGlanceManager.getTabOrGlanceParent(tab)`
/// fires FIRST and UNCONDITIONALLY — before any field check (the
/// seam is called even when the fields are false). The
/// conjunction short-circuits IN ORDER (P1c/P1d): the field
/// checks precede the `!!owner` leg, which precedes `.hidden`,
/// the workspace-id strict compare, and the scrollbox seam
/// (P1i: an id mismatch SKIPS the scrollbox seam). The
/// `this.active` leg chains the B121 `active` port DIRECTLY
/// (the B127 cross-port-chain precedent — P4a). The attribute
/// value is compared STRICTLY: `getAttribute` null (absent)
/// never equals the id (P1h — `null === id` is false).
#[allow(clippy::too_many_arguments)] // 8 seams — B125 precedent
pub fn can_offer_scroll_to_tab(
    tab: u64,
    show_scroll_to_selected_tab: bool,
    element_id: &str,
    has_attribute: impl FnOnce(&str) -> bool,
    get_tab_or_glance_parent: impl FnOnce(u64) -> Option<u64>,
    owner_hidden: impl FnOnce(u64) -> bool,
    owner_get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    can_scroll_to_element: impl FnOnce(u64) -> bool,
) -> bool {
    // JS: const owner = gZenGlanceManager.getTabOrGlanceParent(tab);
    // (the resolution fires FIRST, UNCONDITIONALLY — P1b)
    let owner = get_tab_or_glance_parent(tab);
    // JS: return this._showScrollToSelectedTab &&
    //          this.active && !!owner && !owner.hidden &&
    //          owner.getAttribute("zen-workspace-id") === this.id &&
    //          this.scrollbox._canScrollToElement(owner);
    show_scroll_to_selected_tab
        && active(has_attribute)
        && match owner {
            Some(owner) => {
                !owner_hidden(owner)
                    && owner_get_attribute(owner, "zen-workspace-id").as_deref() == Some(element_id)
                    && can_scroll_to_element(owner)
            }
            None => false,
        }
}

/// The `${Math.round(x)}px` template rendering of a rounded
/// pixel value (JS `String()` semantics): finite integer-valued
/// → plain digits; BOTH zeros → `0` (QUIRK P2e:
/// `String(-0)` = `"0"` — Rust `format!(-0.0)` would give `"-0"`
/// and DIVERGES); NaN → `NaN`; ±Infinity → `Infinity`/
/// `-Infinity`. Domain limit (the B086 `get_jsonpos` precedent):
/// at `1e21` JS switches to exponential form while Rust
/// `Display` stays decimal — the pixel domain never approaches
/// it.
fn js_px(x: f64) -> String {
    if x.is_nan() {
        return "NaNpx".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "Infinitypx".to_string()
        } else {
            "-Infinitypx".to_string()
        };
    }
    if x == 0.0 {
        return "0px".to_string();
    }
    format!("{x}px")
}

/// Clean-room `#anchorScrollToTab(button)`
/// (`ZenSpace.mjs:573-584`, Q2553): the pill anchoring — the
/// FIXED sequence (P2a): the element bounds FIRST
/// (`window.windowUtils.getBoundsWithoutFlushing(this)`), then
/// the scrollbox `scrollClientRect`, then the TWO CSS custom-
/// property writes with the VERBATIM names
/// `--zen-scroll-to-tab-top` / `--zen-scroll-to-tab-bottom`
/// (P2b). The arithmetic (P2c/P2g): top = `port.top -
/// space.top`, bottom = `space.bottom - port.bottom`. The
/// rounding is the B084 `js_round` (QUIRK P2d: ties toward
/// +∞ — `Math.round(-2.5)` = `-2`, NOT `-3`; Rust `f64::round`
/// diverges) and the template rendering is `js_px` (QUIRK P2e:
/// negative zero renders `0px`). Consumer: `#showScrollToTab`
/// (Q2552, NS row — P4b).
pub fn anchor_scroll_to_tab(
    button: u64,
    get_bounds_without_flushing: impl FnOnce() -> (f64, f64),
    scroll_client_rect: impl FnOnce() -> (f64, f64),
    mut set_property: impl FnMut(u64, &str, String),
) {
    // JS: const space = window.windowUtils.getBoundsWithoutFlushing(this);
    let space = get_bounds_without_flushing();
    // JS: const port = this.scrollbox.scrollClientRect;
    let port = scroll_client_rect();
    // JS: button.style.setProperty(
    //       "--zen-scroll-to-tab-top",
    //       `${Math.round(port.top - space.top)}px`);
    set_property(
        button,
        "--zen-scroll-to-tab-top",
        js_px(js_round(port.0 - space.0)),
    );
    // JS: button.style.setProperty(
    //       "--zen-scroll-to-tab-bottom",
    //       `${Math.round(space.bottom - port.bottom)}px`);
    set_property(
        button,
        "--zen-scroll-to-tab-bottom",
        js_px(js_round(space.1 - port.1)),
    );
}

/// Clean-room `checkPinsExistence()`
/// (`ZenSpace.mjs:719-729`, Q2562): the pins-existence watcher
/// — the STRICT `>` comparison (QUIRK P3b: EQUALITY lands in
/// the ELSE leg). The greater leg WRITES the attribute with the
/// VERBATIM `"haspinnedtabs"`/`"true"` pair (P3a/P3e — the
/// B121 `has_pinned_tabs` getter port READS this exact
/// spelling: the read-vs-write family pair). The else leg
/// REMOVES the attribute FIRST and then fires the
/// `collapsiblePins.collapsed = false` delegate SECOND (P3d) —
/// the delegate IS the Q2520 set-collapsed setter, DEFERRED
/// per QUESTIONS B128 (host seam until ported — P4d). The
/// children count and the initial count are host-side reads
/// (`pinnedTabsContainer.children.length` / the JS-private
/// initialPinnedElementChildrenCount field).
pub fn check_pins_existence(
    children_length: impl FnOnce() -> usize,
    initial_pinned_element_children_count: usize,
    set_attribute: impl FnOnce(&str, &str),
    remove_attribute: impl FnOnce(&str),
    collapsible_pins_collapse_reset: impl FnOnce(),
) {
    // JS: if (this.pinnedTabsContainer.children.length >
    //          this.#initialPinnedElementChildrenCount) {
    if children_length() > initial_pinned_element_children_count {
        // JS: this.setAttribute("haspinnedtabs", "true");
        set_attribute("haspinnedtabs", "true");
    } else {
        // JS: this.removeAttribute("haspinnedtabs");
        remove_attribute("haspinnedtabs");
        // JS: this.collapsiblePins.collapsed = false; — the
        // Q2520 setter (DEFERRED — QUESTIONS B128): host seam.
        collapsible_pins_collapse_reset();
    }
}

// ---- B130: scroll-to-tab show/hide animation pair ----

/// The `gZenUIManager.motion.animate()` keyframe payload for the
/// scroll-to-tab pill (Q2552/Q2554): the transform from/to pair
/// and the opacity from/to pair. The templates are pinned by the
/// probe (P1b/P2b): show — `translateY(±10px) scale(0.5)` →
/// `translateY(0px) scale(1)`, opacity (0, 1); hide — the REVERSE
/// direction with `scale(0.6)` (the VERBATIM asymmetry: 0.5 vs
/// 0.6 — P3d).
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollToTabKeyframes {
    /// `transform: [from, to]` — the rendered template strings.
    pub transform: (String, String),
    /// `opacity: [from, to]`.
    pub opacity: (f64, f64),
}

/// The `motion.animate()` options object (Q2552/Q2554): show —
/// `{ type: "spring", bounce: 0.42, visualDuration: 0.2 }`
/// (P1c); hide — `{ duration: 0.12, ease: "easeIn" }` (P2c). The
/// literals live in the port bodies; the tests pin them through
/// the seam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollToTabAnimOpts {
    /// The show spring: `bounce` 0.42, `visual_duration` 0.2.
    Spring { bounce: f64, visual_duration: f64 },
    /// The hide ease: `duration` 0.12, ease `easeIn`.
    EaseIn { duration: f64 },
}

/// Clean-room `#showScrollToTab(direction)`
/// (`ZenSpace.mjs:541-571`, Q2552): the pill spring-out — the
/// FIXED sequence (P1a/P1h): the Q2553 `#anchorScrollToTab`
/// DIRECT chain FIRST (the B127/B121 cross-port precedent — P3a),
/// then the seq POST-increment (`#scrollToTabSeq++` — the result
/// DISCARDED; it fires EVEN on the wasShown leg — P1f QUIRK),
/// `#scrollToTabShown = true`, `button.hidden = false`; then the
/// wasShown EARLY RETURN (P1e: no animate, NO removeProperty
/// either) or the gReduceMotion leg (P1g: the VERBATIM
/// "transform"/"opacity" removeProperty pair, then return). The
/// animation leg (P1b/P1c): from = ±10 by the STRICT `direction
/// === "up"` compare (P4), the VERBATIM to-keyframe
/// `translateY(0px) scale(1)`, opacity (0, 1), the spring
/// options. The host fields scrollToTabShown/scrollToTabSeq (the
/// JS-private fields) are host-side state (seams write them).
/// Consumer: the onSelectedTabVisibility method (Q2551, NS row —
/// P3e).
#[allow(clippy::too_many_arguments)] // 12 seams — B125 precedent
pub fn show_scroll_to_tab(
    direction: &str,
    was_shown: bool,
    button: u64,
    get_bounds_without_flushing: impl FnOnce() -> (f64, f64),
    scroll_client_rect: impl FnOnce() -> (f64, f64),
    set_property: impl FnMut(u64, &str, String),
    mark_shown: impl FnOnce(bool),
    bump_seq: impl FnOnce(),
    set_button_hidden: impl FnOnce(u64, bool),
    reduce_motion: bool,
    mut remove_property: impl FnMut(u64, &str),
    animate: impl FnOnce(u64, ScrollToTabKeyframes, ScrollToTabAnimOpts),
) {
    // JS: const button = this.#scrollToTabButton; — host handle.
    // JS: this.#anchorScrollToTab(button); — the Q2553 DIRECT chain.
    anchor_scroll_to_tab(
        button,
        get_bounds_without_flushing,
        scroll_client_rect,
        set_property,
    );
    // JS: const wasShown = this.#scrollToTabShown; — host field
    // read (the param; the field is untouched between the read
    // and the call — single-threaded).
    // JS: this.#scrollToTabSeq++; — POST-increment, DISCARDED.
    bump_seq();
    // JS: this.#scrollToTabShown = true;
    mark_shown(true);
    // JS: button.hidden = false;
    set_button_hidden(button, false);
    // JS: if (wasShown) { return; } — no animate, no removes.
    if was_shown {
        return;
    }
    // JS: if (gReduceMotion) {
    //       button.style.removeProperty("transform");
    //       button.style.removeProperty("opacity");
    //       return;
    //     }
    if reduce_motion {
        remove_property(button, "transform");
        remove_property(button, "opacity");
        return;
    }
    // JS: const from = direction === "up" ? -10 : 10;
    let from = if direction == "up" { -10 } else { 10 };
    // JS: gZenUIManager.motion.animate(
    //       button,
    //       { transform: [`translateY(${from}px) scale(0.5)`,
    //                      "translateY(0px) scale(1)"],
    //         opacity: [0, 1] },
    //       { type: "spring", bounce: 0.42, visualDuration: 0.2 });
    animate(
        button,
        ScrollToTabKeyframes {
            transform: (
                format!("translateY({from}px) scale(0.5)"),
                "translateY(0px) scale(1)".to_string(),
            ),
            opacity: (0.0, 1.0),
        },
        ScrollToTabAnimOpts::Spring {
            bounce: 0.42,
            visual_duration: 0.2,
        },
    );
}

/// Clean-room `#hideScrollToTab()`
/// (`ZenSpace.mjs:587-619`, Q2554): the pill spring-back — the
/// `!#scrollToTabShown` GUARD first (P3: ZERO effects when not
/// shown), then `#scrollToTabShown = false`, the seq PRE-
/// increment (`const seq = ++this.#scrollToTabSeq` — the value
/// CAPTURED; the show/hide asymmetry: post++ discarded vs pre++
/// captured), then the gReduceMotion leg (P2e: `button.hidden =
/// true`, return — NO animate). The animation leg (P2b/P2c): to
/// = ±10 by the STRICT `getAttribute("direction") === "up"`
/// compare — the attribute ABSENT (null) takes the +10 leg
/// (P2h); the REVERSED keyframes with `scale(0.6)` (P3d), opacity
/// (1, 0), the easeIn options; and the `.then()` STALE-SEQ guard
/// (P2f/P2g QUIRK): at resolution the CAPTURED seq is compared
/// against the CURRENT `#scrollToTabSeq` — a mismatch (a show()
/// bumped it meanwhile) SKIPS `button.hidden = true` (the
/// stale-animation guard — P3b: the pair's shared state). The
/// host runs the guard at promise resolution with the current
/// field value.
#[allow(clippy::too_many_arguments)] // 8 seams — B125 precedent
pub fn hide_scroll_to_tab(
    is_shown: bool,
    button: u64,
    mark_shown: impl FnOnce(bool),
    preincrement_seq: impl FnOnce() -> u64,
    set_button_hidden: impl FnOnce(u64, bool) + 'static,
    reduce_motion: bool,
    get_attribute_direction: impl FnOnce(u64) -> Option<String>,
    animate_then: impl FnOnce(
        u64,
        ScrollToTabKeyframes,
        ScrollToTabAnimOpts,
        Box<dyn FnOnce(u64) + 'static>,
    ),
) {
    // JS: if (!this.#scrollToTabShown) { return; }
    if !is_shown {
        return;
    }
    // JS: const button = this.#scrollToTabButton; — host handle.
    // JS: this.#scrollToTabShown = false;
    mark_shown(false);
    // JS: const seq = ++this.#scrollToTabSeq; — PRE-increment,
    // CAPTURED for the .then guard.
    let seq = preincrement_seq();
    // JS: if (gReduceMotion) { button.hidden = true; return; }
    if reduce_motion {
        set_button_hidden(button, true);
        return;
    }
    // JS: const to = button.getAttribute("direction") === "up" ? -10 : 10;
    // (the attribute ABSENT — null — takes the +10 leg, P2h)
    let to = if get_attribute_direction(button).as_deref() == Some("up") {
        -10
    } else {
        10
    };
    // JS: gZenUIManager.motion.animate(
    //       button,
    //       { transform: ["translateY(0px) scale(1)",
    //                      `translateY(${to}px) scale(0.6)`],
    //         opacity: [1, 0] },
    //       { duration: 0.12, ease: "easeIn" })
    //     .then(() => {
    //         if (seq === this.#scrollToTabSeq) { button.hidden = true; }
    //       });
    animate_then(
        button,
        ScrollToTabKeyframes {
            transform: (
                "translateY(0px) scale(1)".to_string(),
                format!("translateY({to}px) scale(0.6)"),
            ),
            opacity: (1.0, 0.0),
        },
        ScrollToTabAnimOpts::EaseIn { duration: 0.12 },
        Box::new(move |current_seq| {
            // JS: if (seq === this.#scrollToTabSeq) {
            //       button.hidden = true;
            //     } — the STALE-SEQ guard (P2f/P2g). The host runs
            // the boxed guard at promise resolution with the
            // CURRENT field value (the update_ops boxed-callback
            // precedent).
            if seq == current_seq {
                set_button_hidden(button, true);
            }
        }),
    );
}

// ---- B131: the scroll-to-tab observer cycle ----

/// Clean-room `#watchSelectedTab()`
/// (`ZenSpace.mjs:475-495`, Q2549): the observer re-target step —
/// the observer guard FIRST (P1a: ZERO effects when the observer
/// field is absent), then `tab = canOffer(selected) ? selected :
/// null` (the canOffer RESULT host-chained — P3a: the B129
/// Q2550 port has 8 seams of its own; threading deferred to the
/// host), then the watched-tab CHANGE compare (STRICT !==): on a
/// change the old watched tab is unobserved WHEN TRUTHY (P1d:
/// old=null skips the unobserve — P1b QUIRK) and the visibility
/// flag RESETS; the same-tab leg skips both (P1c/P1f). Then
/// `watchedTab = tab` (the JS-private field — the set_watched
/// seam), then observe(tab) OR the host-chained hide (P3b: the
/// B130 Q2554 port; 8 seams — threading deferred). The host
/// fields watchedTab/watchedTabWasVisible are host-side state
/// (seams read/write them); the Q2548 teardown (B128) resets
/// BOTH (P3d). Consumer: the setup listener (Q2545, NS row —
/// P3e).
#[allow(clippy::too_many_arguments)] // 9 seams — B125 precedent
pub fn watch_selected_tab(
    has_observer: bool,
    selected: u64,
    can_offer: bool,
    watched_tab: Option<u64>,
    unobserve: impl FnOnce(u64),
    mark_not_visible: impl FnOnce(),
    set_watched: impl FnOnce(Option<u64>),
    observe: impl FnOnce(u64),
    hide: impl FnOnce(),
) {
    // JS: if (!this.#tabVisibilityObserver) { return; }
    if !has_observer {
        return;
    }
    // JS: const selected = gBrowser.selectedTab; — host handle
    // (the param).
    // JS: const tab = this.#canOfferScrollToTab(selected) ?
    //       selected : null; — the RESULT host-chained (P3a).
    let tab = if can_offer { Some(selected) } else { None };
    // JS: if (this.#watchedTab !== tab) { — STRICT compare;
    // the same-tab leg (P1c) and the same-null leg (P1e:
    // null === null) skip the reset.
    if watched_tab != tab {
        // JS: if (this.#watchedTab) {
        //       this.#tabVisibilityObserver.unobserve(this.#watchedTab);
        //     } — the OLD tab unobserved WHEN TRUTHY (P1b QUIRK:
        // old=null skips the unobserve but the reset FIRES).
        if let Some(old) = watched_tab {
            unobserve(old);
        }
        // JS: this.#watchedTabWasVisible = false;
        mark_not_visible();
    }
    // JS: this.#watchedTab = tab; — the JS-private field write.
    set_watched(tab);
    // JS: if (tab) { this.#tabVisibilityObserver.observe(tab); }
    //     else { this.#hideScrollToTab(); } — the host-chained
    // B130 port (P3b).
    match tab {
        Some(t) => observe(t),
        None => hide(),
    }
}

/// The IntersectionObserver entry payload for
/// `#onSelectedTabVisibility` (Q2551): the host fills it from
/// the observer callback argument — `isIntersecting`, the
/// `boundingClientRect.bottom` and the `rootBounds.top` (the
/// direction compare inputs — P2h/P2i/P2j).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibilityEntry {
    /// `entry.isIntersecting`.
    pub is_intersecting: bool,
    /// `entry.boundingClientRect.bottom`.
    pub bounding_bottom: f64,
    /// `entry.rootBounds.top`.
    pub root_top: f64,
}

/// Clean-room `#onSelectedTabVisibility(entry)`
/// (`ZenSpace.mjs:511-534`, Q2551): the visibility callback —
/// the entry?.isIntersecting MARK first (P2b QUIRK: mark-then-
/// hide — the mark FIRES even though the guard's isIntersecting
/// leg hides right after; P2a: an ABSENT entry short-circuits
/// the mark), then the SIX-leg guard in SHORT-CIRCUIT order:
/// !entry || isIntersecting || glance-closing attribute ||
/// !overflows (P3c: the B124 Q2537 field read, host-chained) ||
/// !canOffer(watchedTab) (P3a: the B129 port, host-chained) ||
/// !watchedTabWasVisible (the field read AFTER the mark) — any
/// leg → the host-chained hide (P3b) + return (P2c–P2f pin each
/// leg). The show path (P2g/P2l/P2m): direction = bottom <= top
/// ? "up" : "down" — the <= is INCLUSIVE (P2i QUIRK: equality →
/// "up"); the VERBATIM ".zen-workspace-scroll-to-tab-icon"
/// selector; the icon src = getIcon(watchedTab) ?? "" (P2k
/// QUIRK: nullish → EMPTY string); the VERBATIM "direction"
/// attribute; then the host-chained show (P3b: the B130 Q2552
/// port — 12 seams, threading deferred). Hostile values travel
/// as DATA (P5b).
#[allow(clippy::too_many_arguments)] // 14 seams — B125 precedent
pub fn on_selected_tab_visibility(
    entry: Option<VisibilityEntry>,
    glance_closing: bool,
    overflows: bool,
    can_offer: bool,
    was_visible: bool,
    watched_tab: u64,
    button: u64,
    mark_visible: impl FnOnce(),
    hide: impl FnOnce(),
    query_icon: impl FnOnce(u64, &str) -> u64,
    get_icon: impl FnOnce(u64) -> Option<String>,
    set_icon_src: impl FnOnce(u64, String),
    set_attribute: impl FnOnce(u64, &str, String),
    show: impl FnOnce(String),
) {
    // JS guard leg 1: !entry — the mark NEVER fires (the JS
    // entry?. optional chaining short-circuits), then hide.
    let e = match entry {
        Some(e) => e,
        None => {
            hide();
            return;
        }
    };
    // JS: if (entry?.isIntersecting) { this.#watchedTabWasVisible = true; }
    // — the MARK fires FIRST (P2b mark-then-hide).
    if e.is_intersecting {
        mark_visible();
        // JS guard leg 2: entry.isIntersecting → hide + return.
        hide();
        return;
    }
    // JS guard legs 3-6 (the mark did NOT fire here, so the
    // field read is still was_visible): glance-closing ||
    // !overflows || !canOffer(watchedTab) || !watchedTabWasVisible.
    if glance_closing || !overflows || !can_offer || !was_visible {
        hide();
        return;
    }
    // JS: const button = this.#scrollToTabButton; — host handle
    // (the param).
    // JS: const direction = entry.boundingClientRect.bottom
    //       <= entry.rootBounds.top ? "up" : "down"; — the <=
    // INCLUSIVE (P2i QUIRK).
    let direction = if e.bounding_bottom <= e.root_top {
        "up"
    } else {
        "down"
    };
    // JS: button.querySelector(".zen-workspace-scroll-to-tab-icon").src =
    //       gBrowser.getIcon(this.#watchedTab) ?? "";
    let icon = query_icon(button, ".zen-workspace-scroll-to-tab-icon");
    let src = get_icon(watched_tab).unwrap_or_default();
    set_icon_src(icon, src);
    // JS: button.setAttribute("direction", direction);
    set_attribute(button, "direction", direction.to_string());
    // JS: this.#showScrollToTab(direction); — the host-chained
    // B130 port (P3b).
    show(direction.to_string());
}

// ---- B132: the scroll-to-tab setup wiring ----

/// Which listener identity a registration installs (Q2545): the
/// B126 effect-enum precedent (PasteAndSearchListener) — the
/// host performs the DOM dispatch at event time; the port pins
/// the literals, the order and the identities. The click handler
/// is NOT a token: its anonymous-lambda body (:436 — B082: NO
/// queue row) lives in the port itself as a constructed closure
/// (the covering side, B079).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollToTabListener {
    /// The "TabSelect" registration — the follow lambda
    /// (Q2546 :450 — the lambda-tail row; its body is the
    /// delegation to the watch_selected_tab port (Q2549, B131),
    /// host-wired; the setup port pins the FINAL follow() call
    /// through the watch seam).
    TabSelectFollow,
    /// The "overflow"/"underflow" registrations — the
    /// followOwnOverflow handler (the Q2547 port, space_element
    /// :302 — the target-identity guard wrapping follow). The
    /// SAME closure object for BOTH registrations (JS passes the
    /// same const-arrow to both addEventListener calls).
    FollowOwnOverflow,
}

/// Clean-room `#setupScrollToSelectedTab()`
/// (`ZenSpace.mjs:430-463`, Q2545): the listener setup — the
/// FIXED sequence (P1a/P1b, 10 effects): the AbortController
/// creation + the scrollToTabListeners field write (the JS-
/// private field — the set_listeners seam); the signal destructure
/// (the host maps the controller handle to its signal — the SAME
/// handle, P4c); the button resolve via the Q2544 scroll_to_tab_button
/// getter (the host-chained resolve — the getter FIRES at argument
/// evaluation); the click registration with the CONSTRUCTED
/// handler (the anonymous lambda :436 — the port-owned body: the
/// canOffer guard reads gBrowser.selectedTab AT CLICK TIME (P2c —
/// event-time reads; the Q2550 result host-chained per the B131
/// convention) then gBrowser.tabContainer._handleTabSelect(); P2a/
/// P2b pin the guard legs); the IntersectionObserver creation
/// (the constructed callback: entries.at(-1) — the LAST entry,
/// EMPTY → None → the Q2551 leg-1 hide (P3b QUIRK); the options
/// { root: scrollbox, threshold: 0 } — the VERBATIM 0.0; P4a) +
/// the tabVisibilityObserver field write; the follow/followOwnOverflow
/// closure constructions (NO in-port effects — the Q2546
/// lambda-tail body and the Q2547 port own them); the three token
/// registrations (TabSelect → TabSelectFollow; overflow/underflow
/// → FollowOwnOverflow — the event literals VERBATIM, case
/// matters: TabSelect capital, P4d); and the FINAL follow() call
/// (:462 — the watch seam fires, the Q2549 delegation target).
/// Teardown: the Q2548 disconnectedCallback (B128) aborts the
/// controller this setup created (P7e).
#[allow(clippy::too_many_arguments)] // 14 seams — B125 precedent
pub fn setup_scroll_to_selected_tab(
    resolve_button: impl FnOnce() -> u64,
    tab_container: u64,
    scrollbox: u64,
    new_abort_controller: impl FnOnce() -> u64,
    set_listeners: impl FnOnce(u64),
    add_click_listener: impl FnOnce(u64, &str, Box<dyn Fn() + 'static>, u64),
    get_selected_tab: impl Fn() -> u64 + 'static,
    can_offer: impl Fn(u64) -> bool + 'static,
    handle_tab_select: impl Fn() + 'static,
    new_observer: impl FnOnce(Box<dyn Fn(&[u64]) + 'static>, u64, f64) -> u64,
    set_observer: impl FnOnce(u64),
    on_visibility: impl Fn(Option<u64>) + 'static,
    watch: impl Fn() + 'static,
    mut add_listener: impl FnMut(u64, &str, ScrollToTabListener, u64),
) {
    // JS: this.#scrollToTabListeners = new AbortController();
    let listeners = new_abort_controller();
    // JS: (the field write — the same statement).
    set_listeners(listeners);
    // JS: const { signal } = this.#scrollToTabListeners; — the
    // host maps the controller handle to its signal (the SAME
    // handle, P4c).
    let signal = listeners;
    // JS: this.#scrollToTabButton.addEventListener(...) — the
    // getter FIRES at argument evaluation (the Q2544 resolve,
    // host-chained).
    let button = resolve_button();
    // JS: the click handler — the anonymous lambda (:436 — B082:
    // NO queue row; the body lives HERE, the covering side,
    // B079). The seams are read AT CLICK TIME (P2c event-time
    // reads):
    //   if (!this.#canOfferScrollToTab(gBrowser.selectedTab)) {
    //     return;
    //   }
    //   gBrowser.tabContainer._handleTabSelect();
    let click_handler = Box::new(move || {
        if !can_offer(get_selected_tab()) {
            return;
        }
        handle_tab_select();
    });
    // JS: ..., { signal });
    add_click_listener(button, "click", click_handler, signal);
    // JS: this.#tabVisibilityObserver = new IntersectionObserver(
    //       entries => this.#onSelectedTabVisibility(entries.at(-1)),
    //       { root: this.scrollbox, threshold: 0 });
    let observer_callback = Box::new(move |entries: &[u64]| {
        // JS: entries.at(-1) — the LAST entry; EMPTY → undefined
        // → the Q2551 leg-1 hide (P3b — the seam receives the
        // Option). The host-chained Q2551 call (14 seams —
        // threading deferred, the B131 convention).
        on_visibility(entries.last().copied());
    });
    let observer = new_observer(observer_callback, scrollbox, 0.0);
    // JS: (the field write — the same statement).
    set_observer(observer);
    // JS: const follow = () => this.#watchSelectedTab(); — the
    // Q2546 lambda-tail row (the body = the delegation; the host
    // wires the watch seam). const followOwnOverflow — the Q2547
    // port owns the body. Closure constructions: NO in-port
    // effects.
    // JS: gBrowser.tabContainer.addEventListener("TabSelect",
    //       follow, { signal });
    add_listener(
        tab_container,
        "TabSelect",
        ScrollToTabListener::TabSelectFollow,
        signal,
    );
    // JS: this.scrollbox.addEventListener("overflow",
    //       followOwnOverflow, { signal });
    add_listener(
        scrollbox,
        "overflow",
        ScrollToTabListener::FollowOwnOverflow,
        signal,
    );
    // JS: this.scrollbox.addEventListener("underflow",
    //       followOwnOverflow, { signal });
    add_listener(
        scrollbox,
        "underflow",
        ScrollToTabListener::FollowOwnOverflow,
        signal,
    );
    // JS: follow(); — the FINAL call (:462) — the Q2546
    // delegation target fires (the host-chained Q2549 watch).
    watch();
}

// ---- B133: the two small NS heads (Q2516 + Q2540) ----

/// Clean-room `connectedCallback()` of the nsZenCollapsiblePins
/// helper class (`ZenSpace.mjs:15-19`, Q2516): the FIXED 3-effect
/// sequence (P1a — NO guard, NO branches): `this.setAttribute
/// ("hidden", "true")` — the VERBATIM attribute name and the
/// STRING "true" (P1b — NOT a bool); the JS-private spaceElement
/// field write (`this.parentElement` — the host handle, the
/// set_space_element seam); then `super.connectedCallback()` —
/// the nsZenFolder BASE class (external — the host-chained seam,
/// P6a). The stub METHOD in collapsible_pins.rs (:17 — the
/// initial-import placeholder, body-sim 0.50) is NOT touched
/// (the B128 default: stubs untouched; the port is a free fn —
/// the test-citation R4 path; QUESTIONS open #27). The nsZen-
/// Workspace connectedCallback (:144, Q2525, size 191) is the
/// SAME canonical name — a separate future complex attempt (the
/// pair problem mirrors QUESTIONS open question 25, P6e).
pub fn connected_callback(
    element: u64,
    parent_element: u64,
    set_attribute: impl FnOnce(u64, &str, String),
    set_space_element: impl FnOnce(u64),
    super_connected: impl FnOnce(),
) {
    // JS: this.setAttribute("hidden", "true"); — the VERBATIM
    // literals; the value is the STRING "true".
    set_attribute(element, "hidden", "true".to_string());
    // JS: this.#spaceElement = this.parentElement; — the JS-private
    // field write (host-side state; the seam writes it).
    set_space_element(parent_element);
    // JS: super.connectedCallback(); — the nsZenFolder base
    // (the external class — host-chained).
    super_connected();
}

/// Clean-room `async onIndicatorRenameFinished(newName)`
/// (`ZenSpace.mjs:386-400`, Q2540): the rename finisher — THE
/// FIRST async port of the mission (the await linearization: the
/// host chains the Promise; the port linearizes at the save
/// seam call — the continuation below runs after resolution,
/// P2e; QUESTIONS open #28). The guard: the STRICT `newName ===
/// ""` compare — ZERO effects (P2a); NO trim — the whitespace
/// " " takes the FULL path (P2b QUIRK). The main path (P2c/P2d
/// — the fixed order): the ambient workspace lookup HOST-CHAINED
/// (getWorkspaces().find(uuid === this.workspaceUuid) — the uuid
/// value from the B128 Q2539 getter (RAW passthrough this.id —
/// host-chained param); the seam is TOTAL by contract: the JS
/// undefined case would throw on the mutation — OUT OF SCOPE,
/// the B126 precedent); the name MUTATION seam; the AWAIT save
/// seam; the indicator name-element query — the VERBATIM
/// ".zen-current-workspace-indicator-name" selector — then
/// textContent = newName (the indicator handle: the field
/// assigned at :161 by the nsZenWorkspace connectedCallback —
/// host param, P6c); and the FIXED toast l10n id
/// "zen-workspace-renamed-toast" (VERBATIM — NOT newName, P3b).
/// The hostile newName travels as DATA (P5a).
#[allow(clippy::too_many_arguments)] // 9 args — B125 precedent
pub fn on_indicator_rename_finished(
    new_name: String,
    workspace_uuid: &str,
    indicator: u64,
    find_workspace: impl FnOnce(&str) -> u64,
    set_workspace_name: impl FnOnce(u64, String),
    save_workspace: impl FnOnce(u64),
    query_indicator_name: impl FnOnce(u64, &str) -> u64,
    set_text_content: impl FnOnce(u64, String),
    show_toast: impl FnOnce(String),
) {
    // JS: if (newName === "") { return; } — the STRICT empty-string
    // compare (NO trim: " " takes the FULL path — P2b QUIRK);
    // is_empty() IS the strict-empty compare for a String.
    if new_name.is_empty() {
        return;
    }
    // JS: let workspaces = gZenWorkspaces.getWorkspaces();
    //     let workspaceData = workspaces.find(
    //       workspace => workspace.uuid === this.workspaceUuid);
    // — the ambient FFI lookup HOST-CHAINED (the uuid compare is
    // data-side; the seam TOTAL by contract — the B126 precedent).
    let workspace = find_workspace(workspace_uuid);
    // JS: workspaceData.name = newName; — the MUTATION seam.
    set_workspace_name(workspace, new_name.clone());
    // JS: await gZenWorkspaces.saveWorkspace(workspaceData); — the
    // AWAIT point (the host chains the Promise; the port
    // linearizes at the call — P2e).
    save_workspace(workspace);
    // JS: this.indicator.querySelector(
    //       ".zen-current-workspace-indicator-name").textContent = newName;
    let name_element = query_indicator_name(indicator, ".zen-current-workspace-indicator-name");
    set_text_content(name_element, new_name.clone());
    // JS: gZenUIManager.showToast("zen-workspace-renamed-toast"); —
    // the FIXED l10n id (NOT newName — P3b).
    show_toast("zen-workspace-renamed-toast".to_string());
}

/// Clean-room `static get markup()` (Q2522 — `ZenSpace.mjs:65`):
/// the VERBATIM workspace markup template — the port owns the
/// template string BYTE-FOR-BYTE (probe P1a-P1j: length 2584,
/// leading newline, base 8-space indent with 10/12/14/16/18/29
/// nesting, the inner HTML comment with the "mantain" TYPO kept
/// VERBATIM — P1f, trailing newline + 6 spaces). The static
/// getter is a pure constant; the XUL insertion is host-side.
/// Precedent Q2523 move_tab_to_button_markup. Forward note:
/// three more "markup" queue rows exist (Q0579/Q0642/Q2594 —
/// other classes); this port takes the bare canonical name
/// first (the glob re-export collision is a later question).
pub fn markup() -> &'static str {
    // JS: return `<template literal>` (the VERBATIM template —
    // raw-string safe: no hash, no quote-hash, no backtick).
    r#"
        <vbox class="zen-workspace-tabs-section zen-current-workspace-indicator zen-squircle-before zen-drop-target" flex="1" context="zenWorkspaceMoreActions">
          <stack class="zen-current-workspace-indicator-stack">
            <image class="zen-current-workspace-indicator-chevron" />
            <hbox class="zen-current-workspace-indicator-icon" />
          </stack>
          <label class="zen-current-workspace-indicator-name no-squircles" />
          <toolbarbutton class="toolbarbutton-1 chromeclass-toolbar-additional zen-workspaces-actions" context="zenWorkspaceMoreActions" />
        </vbox>
        <arrowscrollbox orient="vertical" class="workspace-arrowscrollbox">
          <vbox class="zen-workspace-tabs-section zen-workspace-pinned-tabs-section" hide-separator="true">
            <html:div class="zen-tab-group-start space-fake-collapsible-start" style="order: -9999;" />
            <hbox class="pinned-tabs-container-separator">
              <toolbarseparator flex="1" />
              <toolbarbutton command="cmd_zenCloseUnpinnedTabs"
                             tooltip="dynamic-shortcut-tooltip"
                             data-l10n-id="zen-workspaces-close-all-unpinned-tabs-title"
                             class="zen-workspace-close-unpinned-tabs-button" />
            </hbox>
          </vbox>
          <vbox class="zen-workspace-tabs-section zen-workspace-normal-tabs-section">
            <!-- Let it as an ID to mantain compatibility with firefox's tabbrowser -->
            <hbox id="tabbrowser-arrowscrollbox-periphery">
              <toolbartabstop/>
              <toolbarbutton id="tabs-newtab-button"
                             class="toolbarbutton-1"
                             command="cmd_newNavigatorTab"
                             tooltip="dynamic-shortcut-tooltip"
                             data-l10n-id="tabs-toolbar-new-tab">
                <box class="zen-newtab-sublabel-anchor">
                  <label class="zen-tab-sublabel" crop="end" role="presentation"/>
                </box>
              </toolbarbutton>
              <spacer class="closing-tabs-spacer" style="width: 0;"/>
            </hbox>
          </vbox>
        </arrowscrollbox>
        <vbox class="zen-workspace-empty-space" flex="1" />
        <hbox class="zen-workspace-scroll-to-tab no-squircles" hidden="true" role="button"
              data-l10n-id="zen-scroll-to-selected-tab">
          <image class="zen-workspace-scroll-to-tab-icon" />
          <image class="zen-workspace-scroll-to-tab-arrow" />
        </hbox>
      "#
}

/// Clean-room `#openMoveTabsToWorkspacePanel(button)` (Q2564 —
/// `ZenSpace.mjs:738`): the move-tabs popup opener. The REBINDING
/// first: `button = button.closest("toolbarbutton")` — every
/// LATER effect uses the closest'ed toolbarbutton (P6d), and the
/// guard `if (!button) { return; }` — closest null → ZERO effects
/// after the closest call (P2a; the call itself FIRES before the
/// guard — P2b). Then the FIXED sequence (P2c): getElementById
/// with the VERBATIM "zenMoveTabsToSyncedWorkspacePopup" id →
/// innerHTML = "" (the EMPTY string, P3b) → getWorkspaces(true)
/// (the ambient FFI, host-chained; the true arg VERBATIM, P3c) →
/// per workspace: generateMenuItem + the CONSTRUCTED "command"
/// listener (the async lambda :750 — B079 covering side: the FFI
/// importESModule + ZenWindowSync.moveTabsToSyncedWorkspace(
/// window, workspace.uuid) are HOST-CHAINED; the handler captures
/// the workspace handle and runs at EVENT time, P2e — async
/// linearization is the host domain, open question 28 pattern) +
/// appendChild → setAttribute "open"/"true" (the STRING, P3d) →
/// the CONSTRUCTED "popuphidden" listener (the portable body:
/// removeAttribute "open" on the closest'ed button) with the
/// VERBATIM { once: true } option (P2h) → openPopup with the
/// VERBATIM "after_start"/0/0/true args (P3e).
#[allow(clippy::too_many_arguments)] // 13 args — B125 precedent
pub fn open_move_tabs_to_workspace_panel(
    button: u64,
    closest_toolbarbutton: impl FnOnce(u64, &str) -> Option<u64>,
    get_element_by_id: impl FnOnce(&str) -> u64,
    set_inner_html: impl FnOnce(u64, String),
    get_workspaces: impl FnOnce(bool) -> Vec<u64>,
    mut generate_menu_item: impl FnMut(u64) -> u64,
    mut add_item_command_listener: impl FnMut(u64, &str, Box<dyn Fn() + 'static>),
    mut append_child: impl FnMut(u64, u64),
    set_attribute: impl FnOnce(u64, &str, String),
    add_popup_listener: impl FnOnce(u64, &str, Box<dyn Fn() + 'static>, bool),
    remove_attribute: impl Fn(u64, &str) + 'static,
    open_popup: impl FnOnce(u64, u64, &str, i32, i32, bool),
    run_move_command: std::sync::Arc<dyn Fn(u64) + 'static>,
) {
    // JS: button = button.closest("toolbarbutton"); — the REBINDING
    // (the later effects use the closest'ed toolbarbutton — P6d);
    // the event-name literal is VERBATIM and lives IN the port
    // (B115/B118/B119 precedent). JS: if (!button) { return; } —
    // the guard: null → ZERO effects after (P2a).
    let button = match closest_toolbarbutton(button, "toolbarbutton") {
        Some(found) => found,
        None => return,
    };
    // JS: const popup = document.getElementById(
    //       "zenMoveTabsToSyncedWorkspacePopup"); — the ambient
    // FFI, host-chained; the id VERBATIM (P3a).
    let popup = get_element_by_id("zenMoveTabsToSyncedWorkspacePopup");
    // JS: popup.innerHTML = ""; — the EMPTY string (VERBATIM, P3b).
    set_inner_html(popup, String::new());
    // JS: const workspaces = gZenWorkspaces.getWorkspaces(true);
    // — the ambient FFI, host-chained; the true arg VERBATIM (P3c).
    let workspaces = get_workspaces(true);
    // JS: for (const workspace of workspaces) { ... }
    for workspace in workspaces {
        // JS: const item =
        //       gZenWorkspaces.generateMenuItemForWorkspace(workspace);
        let item = generate_menu_item(workspace);
        // JS: item.addEventListener("command", async () => { ... });
        // — the CONSTRUCTED command handler: the async body
        // (importESModule + moveTabsToSyncedWorkspace) is
        // HOST-CHAINED; the handler captures the workspace handle
        // and runs at EVENT time (P2e). The seam is SHARED across
        // iterations (the per-iteration Arc clone — the kbs/lib.rs
        // Arc precedent).
        let run = std::sync::Arc::clone(&run_move_command);
        let command_handler = Box::new(move || run(workspace));
        add_item_command_listener(item, "command", command_handler);
        // JS: popup.appendChild(item);
        append_child(popup, item);
    }
    // JS: button.setAttribute("open", "true"); — the CLOSEST'ed
    // button (the rebinding — P6d); "true" is the STRING (P3d).
    set_attribute(button, "open", "true".to_string());
    // JS: popup.addEventListener("popuphidden", () => {
    //       button.removeAttribute("open"); }, { once: true });
    // — the CONSTRUCTED popuphidden handler (the portable body:
    // removeAttribute "open"); the { once: true } option —
    // VERBATIM true (P2h/P3e).
    let popuphidden_handler = Box::new(move || remove_attribute(button, "open"));
    add_popup_listener(popup, "popuphidden", popuphidden_handler, true);
    // JS: popup.openPopup(button, "after_start", 0, 0, true /* isContextMenu */);
    // — the VERBATIM anchor/offsets/isContextMenu (P3e).
    open_popup(popup, button, "after_start", 0, 0, true);
}
