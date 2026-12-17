// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `finishedAnimating(group)` (Q1138 —
/// `src/zen/folders/ZenFolders.mjs:583`): the animation-complete
/// announcer — the TWO-step sequence (P1a): the CustomEvent
/// CONSTRUCTION (the VERBATIM event name "TabGroupAnimationComplete"
/// — P1b; the options literal `bubbles: true` — P1c) and then
/// the DISPATCH on the group handle. The construction is a
/// seam (the host builds the event object — the port owns the
/// literals); the dispatch is the second seam (the handles
/// travel verbatim — P6b). FAMILY: this is the seam the B140
/// tab-event handlers (Q1132/Q1137) call — the port CLOSES the
/// family loop (P7a). The stub METHOD in the folders manager
/// is NOT touched (the B128 default).
pub fn finished_animating(
    group: u64,
    new_custom_event: impl FnOnce(String, bool) -> u64,
    dispatch_event: impl FnOnce(u64, u64),
) {
    // JS: new CustomEvent("TabGroupAnimationComplete", { bubbles: true })
    let event = new_custom_event("TabGroupAnimationComplete".to_string(), true);
    // JS: group.dispatchEvent(event);
    dispatch_event(group, event);
}

/// Clean-room `cancelPopupTimer()` (Q1131 —
/// `src/zen/folders/ZenFolders.mjs:488`): the popup/timer
/// cancel — TWO INDEPENDENT guards (P2: NO short-circuit —
/// BOTH may fire): (1) the mouse-timer guard — clearTimeout on
/// the handle + the field reset to null (the set-mouse-timer
/// seam with None); (2) the popup guard — hidePopup with the
/// VERBATIM argument literal true (P2e). Edges: timer-only
/// (P2c), popup-only (P2b), neither → ZERO effects (P2d). The
/// fields are host state (Option-modelled — the DOM handles are
/// never 0, so the Option covers null/undefined; the JS falsy-0
/// edge is out of scope — the B126 TOTAL-by-contract style,
/// P7d).
pub fn cancel_popup_timer(
    mouse_timer: Option<u64>,
    popup: Option<u64>,
    clear_timeout: impl FnOnce(u64),
    set_mouse_timer: impl FnOnce(Option<u64>),
    hide_popup: impl FnOnce(u64, bool),
) {
    // JS: if (this.mouseTimer) { clearTimeout(this.mouseTimer); ... }
    if let Some(timer) = mouse_timer {
        // JS: clearTimeout(this.mouseTimer);
        clear_timeout(timer);
        // JS: this.mouseTimer = null;
        set_mouse_timer(None);
    }
    // JS: if (this.popup) { this.popup.hidePopup(true); }
    if let Some(popup) = popup {
        hide_popup(popup, true);
    }
}

/// Clean-room `queueCollapsedRelayout(group)` (Q1133 —
/// `src/zen/folders/ZenFolders.mjs:508`): the collapsed
/// relayout queue-adder — the FIRST-ADD rAF pattern (P3c: the
/// size === 0 STRICT compare): the animation-frame is
/// scheduled ONLY when the queue is EMPTY (the host pre-resolves
/// the emptiness — the field-as-data pattern); otherwise the
/// add happens ALONE (P3b — the flush is already scheduled).
/// The rAF callback is the BOXED flush closure (the Q1136
/// flushCollapsedRelayout seam — queued, B100 precedent: queued
/// methods are seams; the Box<dyn FnOnce> modelling — the B134
/// Arc / B132 Box precedents). The add ALWAYS happens (after
/// the conditional schedule).
pub fn queue_collapsed_relayout(
    group: u64,
    queue_is_empty: bool,
    flush_collapsed_relayout: impl FnOnce() + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    queue_add: impl FnOnce(u64),
) {
    // JS: if (this.collapsedRelayoutQueue.size === 0) {
    if queue_is_empty {
        // JS: requestAnimationFrame(() => this.flushCollapsedRelayout());
        request_animation_frame(Box::new(flush_collapsed_relayout));
    }
    // JS: this.collapsedRelayoutQueue.add(group);
    queue_add(group);
}

/// Clean-room `canDropElement(element, targetElement)` (Q1144 —
/// `src/zen/folders/ZenFolders.mjs:737`): the drop guard —
/// `!(isZenFolder && level >= max)`. The optional chains model
/// as Options (the B138 pattern): the element's isZenFolder
/// (None = absent element → falsy); the target's group level
/// via ONE seam returning Option (None covers BOTH the absent
/// group AND the absent level); the `+ 1` arithmetic maps over
/// the Option — the ABSENT level is the JS NaN (undefined + 1)
/// and NaN compares FALSE against everything: the QUIRK (P4e)
/// — an absent target makes the guard return TRUE REGARDLESS
/// of the element. The boundary is INCLUSIVE (P4f: level+1 ==
/// max blocks). The max is the PARAM (the host pref read —
/// the zen.folders.max-subfolders pref with default 5, the
/// field initializer at the class head — host-side, P6c). The
/// level domain is bounded (folder nesting — the i32 overflow
/// is unreachable, the B138 index-model precedent).
pub fn can_drop_element(
    element: Option<u64>,
    target_element: Option<u64>,
    get_is_zen_folder: impl FnOnce(u64) -> Option<bool>,
    get_group_level: impl FnOnce(u64) -> Option<i32>,
    max_subfolders: i32,
) -> bool {
    // JS: const isZenFolder = element?.isZenFolder;
    let is_zen_folder = element.and_then(get_is_zen_folder);
    // JS: const level = targetElement?.group?.level + 1;
    // (the absent level = NaN — None models it; NaN >= x is FALSE.)
    let level = target_element.and_then(get_group_level).map(|l| l + 1);
    // JS: return !(isZenFolder && level >= this.ZEN_MAX_SUBFOLDERS);
    let blocked = is_zen_folder == Some(true) && level.is_some_and(|l| l >= max_subfolders);
    !blocked
}

/// Clean-room `groupIsCollapsiblePins(group)` (Q1111 —
/// `src/zen/folders/ZenFolders.mjs:34`): the collapsible-pins
/// predicate — `group?.tagName.toLowerCase() ===
/// "zen-workspace-collapsible-pins"` (the VERBATIM literal).
/// The optional chain models as Option (the B138 pattern): an
/// absent group → the expression is undefined → the compare
/// FALSE (no crash). The lowercase is the PORT's (the seam
/// reads the raw tagName; the ASCII-domain caveat — the B139
/// UNICODE note: JS toLowerCase vs Rust to_lowercase differ
/// outside ASCII; tag names are ASCII). NAME NOTE: the folders
/// manager keeps an unrelated MOCKED stub METHOD with the same
/// name (the B128 default: stubs are NOT touched); this free
/// function is the real port.
pub fn group_is_collapsible_pins(
    group: Option<u64>,
    get_tag_name: impl FnOnce(u64) -> String,
) -> bool {
    // JS: return group?.tagName.toLowerCase() === "zen-workspace-collapsible-pins";
    match group {
        Some(group) => get_tag_name(group).to_lowercase() == "zen-workspace-collapsible-pins",
        None => false,
    }
}
