// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// B148: the collapsedMarginOffset constant (Q1184/Q0955 —
// zen_folder.rs) is composed DIRECTLY by the flush port (the
// B143 family-loop precedent); no cycle (zen_folder does not
// import folders_ops). B153 adds the folderAnimationDuration
// sibling (Q1180 — the SAME direction, the SAME no-cycle note).
use super::zen_folder::{
    collapsed_margin_offset, folder_animation_duration, folder_reveal_duration,
};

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

/// Clean-room `depth` (Q1135 — `src/zen/folders/ZenFolders.mjs:516`,
/// size 7): the INNER closure of `relayoutCollapsedFolders` — the
/// ancestor-chain counter: `let level = 0; for (let owner =
/// group.group; owner?.isZenFolder; owner = owner.group) { level++; }
/// return level;`. The loop CONDITION reads isZenFolder per DEFINED
/// owner (null/undefined → falsy → NO read — the optional chain,
/// the B138 Option pattern); undefined ≡ false (the B145
/// convention). CYCLE-FREEDOM is the host contract (folder nesting
/// is finite — the DOM tree; a cyclic `.group` chain would loop
/// forever in BOTH hosts — latent, documented). Probe b147_probe.js
/// P1/P2.
pub fn depth(
    group: u64,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut get_is_zen_folder: impl FnMut(u64) -> bool,
) -> u32 {
    let mut level = 0;
    // JS: let owner = group.group;
    let mut owner = get_group(group);
    // JS: owner?.isZenFolder — the condition; the undefined owner
    // is falsy WITHOUT the read.
    while let Some(o) = owner {
        if !get_is_zen_folder(o) {
            break;
        }
        level += 1;
        // JS: owner = owner.group;
        owner = get_group(o);
    }
    level
}

/// Clean-room `relayoutCollapsedFolders()` (Q1134 —
/// `src/zen/folders/ZenFolders.mjs:515`, size 16): the collapsed
/// relayout SWEEPER — filter `group.isZenFolder && group.collapsed`
/// (the && SHORT-CIRCUITS: the collapsed read fires ONLY for zen
/// groups — probe P3b), then `.sort((a, b) => depth(b) - depth(a))`
/// — «Deepest first, so a parent measures its children already
/// collapsed» (the :523 comment) — then `#queueCollapsedRelayout(group)`
/// per folder IN SORTED ORDER (Q1133 — ported separately as
/// queue_collapsed_relayout; the method call is the seam). The sort
/// is STABLE (the V8 contract — ties keep the input order; probe
/// P4). The comparator RECOMPUTES depth per call (the JS closure
/// does — NO memoization); Rust's sort_by may call it in ITS order
/// (the B145 sort lesson) — the FINAL order is the pin, NOT the
/// call order. The depth closure COMPOSES (the family — Q1135 is
/// this very closure). Probe P3–P5.
pub fn relayout_collapsed_folders(
    all_tab_groups: &[u64],
    mut get_is_zen_folder: impl FnMut(u64) -> bool,
    mut get_collapsed: impl FnMut(u64) -> bool,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut enqueue_group: impl FnMut(u64),
) {
    // JS: const folders = gZenWorkspaces.allTabGroups
    //       .filter(group => group.isZenFolder && group.collapsed)
    let mut folders: Vec<u64> = all_tab_groups
        .iter()
        .copied()
        .filter(|&group| get_is_zen_folder(group) && get_collapsed(group))
        .collect();
    // JS: .sort((a, b) => depth(b) - depth(a));
    folders.sort_by(|a, b| {
        let da = depth(*a, &mut get_group, &mut get_is_zen_folder);
        let db = depth(*b, &mut get_group, &mut get_is_zen_folder);
        // JS: depth(b) - depth(a) — NEGATIVE (a first) ⟺ a DEEPER.
        db.cmp(&da)
    });
    // JS: for (const group of folders) {
    //       this.#queueCollapsedRelayout(group); }
    for &group in &folders {
        enqueue_group(group);
    }
}

/// Clean-room `#normalizeGroupItems(items)` (Q1169 —
/// `src/zen/folders/ZenFolders.mjs:1489`, size 16): the item
/// normalizer — TWO PASSES (the JS array-method order: the filter
/// COMPLETES before ANY map read — probe P8): (1) filter
/// `!item.hasAttribute("zen-empty-tab")` (the VERBATIM literal —
/// the B145/B146 family); (2) map — the THREE arms: isTabGroup →
/// `item.firstChild` (LATENT: unguarded in the JS — a group
/// without a firstChild would yield null; the host contract: the
/// label element always exists); else isTabGroupLabel → the
/// `item?.group?.hasAttribute("split-view-group")` probe (the
/// VERBATIM literal — the B145 map family pin): attribute → the
/// GROUP, else/no-group → `item.parentElement`; else → the
/// identity. The optional chain: an absent group (None) skips the
/// attribute probe → the parentElement arm (probe P7). Probe P6–P8.
pub fn normalize_group_items(
    items: &[u64],
    mut has_attr: impl FnMut(u64, &str) -> bool,
    mut is_tab_group: impl FnMut(u64) -> bool,
    mut get_first_child: impl FnMut(u64) -> u64,
    mut is_tab_group_label: impl FnMut(u64) -> bool,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut get_parent_element: impl FnMut(u64) -> u64,
) -> Vec<u64> {
    // JS pass 1: .filter(item => !item.hasAttribute("zen-empty-tab"))
    let kept: Vec<u64> = items
        .iter()
        .copied()
        .filter(|&item| !has_attr(item, "zen-empty-tab"))
        .collect();
    // JS pass 2: .map(item => { ... })
    kept.iter()
        .map(|&item| {
            // JS: if (gBrowser.isTabGroup(item)) { item = item.firstChild; }
            if is_tab_group(item) {
                return get_first_child(item);
            }
            // JS: else if (gBrowser.isTabGroupLabel(item)) {
            //       if (item?.group?.hasAttribute("split-view-group")) {
            //         item = item.group;
            //       } else {
            //         item = item.parentElement;
            //       }
            //     }
            if is_tab_group_label(item) {
                if let Some(group) = get_group(item) {
                    if has_attr(group, "split-view-group") {
                        return group;
                    }
                }
                return get_parent_element(item);
            }
            // JS: return item; — the identity arm.
            item
        })
        .collect()
}

/// Clean-room `#shouldTabBeActive(tab, contextGroup)` (Q1171 —
/// `src/zen/folders/ZenFolders.mjs:1506`, size 11): the activity
/// predicate — `if (tab.multiselected || tab.selected) return
/// true;` (the || SHORT-CIRCUITS: selected NOT read when
/// multiselected is true — probe P9a); else the issue-12509 guard
/// (the :1510-1514 comment: a collapsed-group member active via
/// ANOTHER group must NOT leak): `return tab.hasAttribute(
/// "folder-active") && contextGroup === tab.group;` — the VERBATIM
/// literal; the && SHORT-CIRCUITS (tab.group NOT read when the
/// attribute is absent — probe P9c). The identity: context_group
/// is a DEFINED handle (the call site :1537 passes the folder
/// group — host contract); an absent tab.group (None) NEVER equals
/// it (probe P9e — null === 100 is false). Probe P9.
pub fn should_tab_be_active(
    tab: u64,
    context_group: u64,
    get_multiselected: impl FnOnce(u64) -> bool,
    get_selected: impl FnOnce(u64) -> bool,
    has_attr: impl FnOnce(u64, &str) -> bool,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
) -> bool {
    // JS: if (tab.multiselected || tab.selected) { return true; }
    if get_multiselected(tab) || get_selected(tab) {
        return true;
    }
    // JS: return tab.hasAttribute("folder-active") &&
    //        contextGroup === tab.group;
    has_attr(tab, "folder-active") && get_tab_group(tab) == Some(context_group)
}

/// Clean-room `measure` (Q1176 — `src/zen/folders/ZenFolders.mjs:1591`,
/// size 7): the INNER closure of `#animateItem` — the computed-style
/// resolver: `const value = computed[prop]; if (value === "auto") {
/// return `${item.getBoundingClientRect()[prop] ?? 0}px`; } return
/// value;`. The "auto" literal is the port's (probe P10); the
/// `?? 0`: an absent rect value (undefined) → 0 → "0px" (probe
/// P10b); the non-auto value returns VERBATIM (probe P10c).
/// NUMBER-FORMAT QUIRK (the B139 domain caveat): JS String() vs
/// Rust Display for f64 differ outside the pragmatic pixel domain
/// (JS 1e21 → "1e+21", Rust → "1000000000000000000000"; JS -0 →
/// "0", Rust → "-0") — rect pixel values are pragmatic;
/// documented, NOT fixed. Probe P10.
pub fn measure(
    prop: &str,
    get_computed: impl FnOnce(&str) -> String,
    get_rect_value: impl FnOnce(&str) -> Option<f64>,
) -> String {
    // JS: const value = computed[prop];
    let value = get_computed(prop);
    // JS: if (value === "auto") {
    //        return `${item.getBoundingClientRect()[prop] ?? 0}px`; }
    if value == "auto" {
        return format!("{}px", get_rect_value(prop).unwrap_or(0.0));
    }
    // JS: return value;
    value
}

/// Clean-room `#flushCollapsedRelayout()` (Q1136 —
/// `src/zen/folders/ZenFolders.mjs:532`, size 40): the collapsed
/// relayout FLUSHER — it CLOSES the family loop opened by Q1133
/// (queue_collapsed_relayout, B141 — whose flush seam was
/// «queued»). THREE phases: (1) the `#animationCount` guard — a
/// mid-flight collapse/expand animation writes margins when it
/// settles, so the flush RESCHEDULES itself via rAF and returns
/// (the retry body is host-wired; a permanently-truthy count
/// would retry every frame FOREVER in BOTH hosts — latent,
/// documented); (2) the DRAIN — the spread copy `[...queue]`
/// happens BEFORE `.clear()` (the ORDER is the pin — a clear
/// first would drain nothing); (3) per group: the FOUR-clause
/// `||` guard (its reads SHORT-CIRCUIT in order), the
/// hidden-container unhide chain (the SAME optional-chain
/// `.group` walk as the Q1135 depth — the group's OWN zen status
/// is RE-READ by the chain condition), the margin sequence
/// («0px» reset → measure → separator subtraction → final
/// `-(height + collapsedMarginOffset)px`), and the re-hide
/// (AFTER the margin write). The `setAttribute("hidden", true)`
/// QUIRK: JS stringifies the boolean `true` → the attribute
/// value is the literal "true" (NOT the empty string an HTML
/// boolean attribute normally uses) — the port owns the
/// stringification. `groupContainer` is read ONCE per chain
/// iteration (the JS re-reads the property 3× per hidden folder
/// — element references are stable, the port models one read).
/// The collapsedMarginOffset is the PORTED constant (zen_folder
/// Q1184/Q0955 = 4) composed DIRECTLY (the B143 family-loop
/// precedent). NUMBER-FORMAT caveat (the B139/measure domain
/// note): JS String() vs Rust Display differ outside the
/// pragmatic pixel domain — documented, NOT fixed. Probe
/// b148_probe.js P4–P9.
#[allow(clippy::too_many_arguments)]
pub fn flush_collapsed_relayout(
    animation_count: bool,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    retry_body: impl FnOnce() + 'static,
    queue_snapshot: impl FnOnce() -> Vec<u64>,
    queue_clear: impl FnOnce(),
    mut get_is_connected: impl FnMut(u64) -> bool,
    mut get_is_zen_folder: impl FnMut(u64) -> bool,
    mut get_collapsed: impl FnMut(u64) -> bool,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut get_group_container: impl FnMut(u64) -> u64,
    mut get_group_start_element: impl FnMut(u64) -> u64,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut remove_attribute: impl FnMut(u64, &str),
    mut set_margin_top: impl FnMut(u64, &str),
    mut get_rect_height: impl FnMut(u64) -> f64,
    mut get_separator_element: impl FnMut(u64) -> Option<u64>,
    mut set_attribute: impl FnMut(u64, &str, &str),
) {
    // JS: if (this.#animationCount) {
    //       // A collapse/expand animation is mid-flight ... retry.
    //       requestAnimationFrame(() => this.#flushCollapsedRelayout());
    //       return; }
    if animation_count {
        request_animation_frame(Box::new(retry_body));
        return;
    }
    // JS: const groups = [...this.#collapsedRelayoutQueue];
    let groups = queue_snapshot();
    // JS: this.#collapsedRelayoutQueue.clear();
    queue_clear();
    // JS: for (const group of groups) { ... }
    for group in groups {
        // JS: if (!group.isConnected || !group.isZenFolder ||
        //       !group.collapsed || group.hasAttribute("has-active")) {
        //       continue; }
        if !get_is_connected(group)
            || !get_is_zen_folder(group)
            || !get_collapsed(group)
            || has_attribute(group, "has-active")
        {
            continue;
        }
        // JS: const container = group.groupContainer;
        let container = get_group_container(group);
        // JS: const groupStart = group.groupStartElement;
        let group_start = get_group_start_element(group);
        // JS: // A folder inside a collapsed one measures nothing while
        //       // any container up the chain is hidden.
        //       const hiddenContainers = [];
        let mut hidden_containers: Vec<u64> = Vec::new();
        // JS: for (let folder = group; folder?.isZenFolder;
        //       folder = folder.group) { ... }
        // (the SAME optional-chain walk as Q1135 depth: an
        // undefined owner is falsy WITHOUT the zen read; the
        // group's OWN zen status is RE-READ here.)
        let mut folder = Some(group);
        while let Some(f) = folder {
            if !get_is_zen_folder(f) {
                break;
            }
            // JS: if (folder.groupContainer.hasAttribute("hidden")) {
            //       hiddenContainers.push(folder.groupContainer);
            //       folder.groupContainer.removeAttribute("hidden");
            //     }
            let folder_container = get_group_container(f);
            if has_attribute(folder_container, "hidden") {
                hidden_containers.push(folder_container);
                remove_attribute(folder_container, "hidden");
            }
            // JS: folder = folder.group;
            folder = get_group(f);
        }
        // JS: groupStart.style.marginTop = "0px";
        set_margin_top(group_start, "0px");
        // JS: let height = container.getBoundingClientRect().height;
        let mut height = get_rect_height(container);
        // JS: if (container.separatorElement) {
        //       height -= container.separatorElement.getBoundingClientRect().height; }
        if let Some(separator) = get_separator_element(container) {
            height -= get_rect_height(separator);
        }
        // JS: groupStart.style.marginTop =
        //       `${-(height + this.collapsedMarginOffset)}px`;
        let collapsed_margin = f64::from(collapsed_margin_offset());
        set_margin_top(group_start, &format!("{}px", -(height + collapsed_margin)));
        // JS: for (const hidden of hiddenContainers) {
        //       hidden.setAttribute("hidden", true); }
        // (the QUIRK: JS stringifies `true` → the value "true".)
        for hidden in hidden_containers {
            set_attribute(hidden, "hidden", "true");
        }
    }
}

/// Clean-room `Promise` executor of `#animationFinished` (Q1140 —
/// `src/zen/folders/ZenFolders.mjs:590`, size 7): the executor
/// arrow `resolve => { folder.addEventListener(...) }` — the
/// REGISTRATION plus the port-owned LISTENER BODY. The
/// `new Promise` machinery itself is HOST-SIDE (the `resolve`
/// arrives as a seam — the host's Promise supplies it); the port
/// owns: the VERBATIM type literal «TabGroupAnimationComplete»
/// (BOTH the add and the remove — the SAME string, P4) and the
/// listener logic: `event.target !== folder` → IGNORE (the
/// listener STAYS registered — no `{once: true}` in the JS);
/// else removeEventListener THEN resolve() (the ORDER is the
/// pin, P2). The listener travels to the host as a boxed
/// FnOnce — the host fires it per event (the captured seams
/// need 'static bounds — the B149/B148 boxed-closure lesson).
/// Probe b150_probe.js P1–P5.
pub fn promise(
    folder: u64,
    add_event_listener: impl FnOnce(u64, &str, Box<dyn FnOnce(u64) + 'static>),
    get_event_target: impl FnOnce(u64) -> u64 + 'static,
    remove_event_listener: impl FnOnce(u64, &str) + 'static,
    resolve: impl FnOnce() + 'static,
) {
    // JS: folder.addEventListener(
    //       "TabGroupAnimationComplete",
    //       function listener(event) { ... },
    //     );
    add_event_listener(
        folder,
        "TabGroupAnimationComplete",
        Box::new(move |event| {
            // JS: if (event.target !== folder) { return; }
            if get_event_target(event) != folder {
                return;
            }
            // JS: folder.removeEventListener("TabGroupAnimationComplete", listener);
            remove_event_listener(folder, "TabGroupAnimationComplete");
            // JS: resolve();
            resolve();
        }),
    );
}

/// Clean-room `#animationFinished(folder)` (Q1139 —
/// `src/zen/folders/ZenFolders.mjs:589`, size 14): the method —
/// `return new Promise(resolve => { ...executor body... })`.
/// The JS method body is LITERALLY the Promise wrapper around
/// the executor — the port DELEGATES to the sibling executor
/// port (the B149 family-composition precedent): the Promise
/// machinery is host-side, the executor body (registration +
/// listener logic) is the sibling's. The seam shapes MATCH the
/// sibling (the 'static bounds pass through). Probe b150_probe
/// .js P6 (the method and the executor produce the IDENTICAL
/// record — the family-composition pin).
pub fn animation_finished(
    folder: u64,
    add_event_listener: impl FnOnce(u64, &str, Box<dyn FnOnce(u64) + 'static>),
    get_event_target: impl FnOnce(u64) -> u64 + 'static,
    remove_event_listener: impl FnOnce(u64, &str) + 'static,
    resolve: impl FnOnce() + 'static,
) {
    // JS: return new Promise(resolve => { ...the executor body... });
    // (the wrapper contributes NOTHING beyond the host-side
    // Promise — the executor body is the sibling port.)
    promise(
        folder,
        add_event_listener,
        get_event_target,
        remove_event_listener,
        resolve,
    );
}

/// Clean-room `#settleAnimation(item, prop)` (Q1177 —
/// `src/zen/folders/ZenFolders.mjs:1655`, size 13): the
/// animation-settling helper — the `#itemAnimations` map lookup
/// (seam); the guard `animation?.playState !== "running" &&
/// !== "paused"` — the OPTIONAL-CHAINED state read: a MISSING
/// animation → the playState is NEVER read → `return undefined`
/// with ZERO further effects; only the TWO VERBATIM states
/// pass; then the ORDER: the computed-style read
/// (`getComputedStyle(item)[prop]`) → `cancel()` → the inline
/// style write (`item.style[prop] = value`) → the value
/// returns. Probe b153_probe.js P1–P5.
pub fn settle_animation(
    item: u64,
    prop: &str,
    get_animation: impl FnOnce(u64) -> Option<u64>,
    get_play_state: impl FnOnce(u64) -> String,
    get_computed_style: impl FnOnce(u64, &str) -> String,
    cancel_animation: impl FnOnce(u64),
    set_style_prop: impl FnOnce(u64, &str, &str),
) -> Option<String> {
    // JS: const animation = this.#itemAnimations.get(item);
    //     (missing → animation?.playState → undefined → both
    //     comparisons hold → return undefined, ZERO effects.)
    let animation = get_animation(item)?;
    // JS: if (animation?.playState !== "running" && animation?.playState !== "paused") {
    //       return undefined;
    //     }
    let state = get_play_state(animation);
    if state != "running" && state != "paused" {
        return None;
    }
    // JS: const value = window.getComputedStyle(item)[prop];
    let value = get_computed_style(item, prop);
    // JS: animation.cancel();
    cancel_animation(animation);
    // JS: item.style[prop] = value;
    set_style_prop(item, prop, &value);
    // JS: return value;
    Some(value)
}

/// Clean-room `#measureCollapsedShift(tabsContainer, groupStart)` (Q1178 —
/// `src/zen/folders/ZenFolders.mjs:1677`, size 16): the
/// collapsed-shift measurement — the parseFloat TRUTHINESS
/// branch: a FALSY margin ("" → NaN, "0px" → 0, "abc" → NaN;
/// −0 inclusive — the JS truthiness on the parsed number)
/// DELEGATES to the sibling `calculate_height_shift` with the
/// EMPTY selection (the B149/B150 family-composition precedent
/// — the sibling's own seams pass through); a TRUTHY margin
/// ("10px", "-5px") takes the flush path: write "0px"
/// (VERBATIM) → measure `getBoundingClientRect().height` (the
/// flush note :1684 — the rect API HERE, distinct from the
/// sibling's boundsWithoutFlushing) → subtract the
/// separatorElement's rect height when present → RESTORE the
/// original margin string (VERBATIM) → the shift. 8 args —
/// the too-many-arguments precedent. Probe b153_probe.js
/// P6–P10.
#[allow(clippy::too_many_arguments)]
pub fn measure_collapsed_shift(
    tabs_container: u64,
    group_start: u64,
    get_margin_top: impl FnOnce(u64) -> String,
    parse_margin: impl FnOnce(&str) -> f64,
    // (the twice-called seams — the "0px" write + the restore,
    // the container rect + the separator rect — are Fn, not
    // FnOnce: the E0382 loop-reuse lesson.)
    set_margin_top: impl Fn(u64, &str),
    get_rect_height: impl Fn(u64) -> f64,
    get_bounds_without_flushing: impl Fn(u64) -> f64,
    get_separator: impl FnOnce(u64) -> Option<u64>,
) -> f64 {
    // JS: const currentMargin = groupStart.style.marginTop;
    let current_margin = get_margin_top(group_start);
    // JS: if (!parseFloat(currentMargin)) {
    //       return this.#calculateHeightShift(tabsContainer, []);
    //     }
    let parsed = parse_margin(&current_margin);
    // (the JS truthiness: 0, -0 and NaN are the falsy numbers.)
    #[allow(clippy::float_cmp)]
    let falsy_margin = parsed == 0.0 || parsed.is_nan();
    if falsy_margin {
        return calculate_height_shift(
            tabs_container,
            &[],
            get_bounds_without_flushing,
            get_separator,
        );
    }
    // JS: groupStart.style.marginTop = "0px";
    set_margin_top(group_start, "0px");
    // JS: let heightShift = tabsContainer.getBoundingClientRect().height;
    let mut height_shift = get_rect_height(tabs_container);
    // JS: if (tabsContainer.separatorElement) {
    //       heightShift -= tabsContainer.separatorElement.getBoundingClientRect().height;
    //     }
    if let Some(separator) = get_separator(tabs_container) {
        height_shift -= get_rect_height(separator);
    }
    // JS: groupStart.style.marginTop = currentMargin;
    set_margin_top(group_start, &current_margin);
    height_shift
}

/// Clean-room `#calculateHeightShift(tabsContainer, selectedTabs)` (Q1179 —
/// `src/zen/folders/ZenFolders.mjs:1694`, size 15): the
/// height-shift measurement — the INVERTED early-return quirk:
/// a NON-EMPTY `selectedTabs` → `return 0` BEFORE any bounds
/// read (the opposite of the intuitive reading; P12 pins it);
/// the EMPTY list MEASURES:
/// `window.windowUtils.getBoundsWithoutFlushing(tabsContainer).height`
/// (the Firefox-specific windowUtils API — ONE opaque seam,
/// called TWICE at most: container + separator), minus the
/// separatorElement's bounds height when present. The f64
/// domain mirrors the JS number heights. Probe b153_probe.js
/// P11–P13.
pub fn calculate_height_shift(
    tabs_container: u64,
    selected_tabs: &[u64],
    get_bounds_without_flushing: impl Fn(u64) -> f64,
    get_separator: impl FnOnce(u64) -> Option<u64>,
) -> f64 {
    // JS: let heightShift = 0;
    let mut height_shift = 0.0;
    // JS: if (selectedTabs.length) { return heightShift; }
    // (THE inverted quirk: non-empty selection → 0, no reads.)
    if !selected_tabs.is_empty() {
        return height_shift;
    }
    // JS: heightShift += window.windowUtils.getBoundsWithoutFlushing(tabsContainer).height;
    height_shift += get_bounds_without_flushing(tabs_container);
    // JS: if (tabsContainer.separatorElement) {
    //       heightShift -= window.windowUtils.getBoundsWithoutFlushing(
    //         tabsContainer.separatorElement
    //       ).height;
    //     }
    if let Some(separator) = get_separator(tabs_container) {
        height_shift -= get_bounds_without_flushing(separator);
    }
    height_shift
}

/// Clean-room `animateGroupMove(group, expand = false)` (Q1196 —
/// `src/zen/folders/ZenFolders.mjs:2333`, size 19): the
/// group-move animation — the guard `!group?.isZenFolder` (the
/// Option-ness PLUS the isZenFolder read: a MISSING group or a
/// non-zen-folder group → return, ZERO effects; the sibling
/// `is_zen_folder` is the CONSTANT true for a ZenFolderHandle —
/// the seam carries the non-folder distinction); then the
/// element reads (groupStartElement, groupContainer); the
/// heightContainer = `expand ? 0 : this.#calculateHeightShift
/// (tabsContainer, [])` — the FAMILY-COMPOSITION sibling call
/// (expand=TRUE SKIPS the sibling entirely: no bounds reads);
/// `overflowY = "clip"` (VERBATIM) BEFORE the animation; the
/// marginTop expression `expand ? 0 : -(heightContainer +
/// this.collapsedMarginOffset)` — the offset COMPOSES the
/// sibling `collapsed_margin_offset()` (i32 4 → f64); the
/// duration COMPOSES the sibling `folder_animation_duration
/// (dont_animate_folder)` (the 0 / 0.18 pair); the ease
/// «easeInOut» VERBATIM. 10 args — the too-many-arguments
/// precedent. Probe b153_probe.js P14–P19.
#[allow(clippy::too_many_arguments)]
pub fn animate_group_move(
    group: Option<u64>,
    expand: bool,
    get_is_zen_folder: impl FnOnce(u64) -> bool,
    get_group_start_element: impl FnOnce(u64) -> u64,
    get_group_container: impl FnOnce(u64) -> u64,
    get_bounds_without_flushing: impl Fn(u64) -> f64,
    get_separator: impl FnOnce(u64) -> Option<u64>,
    set_overflow_y: impl FnOnce(u64, &str),
    dont_animate_folder: bool,
    create_animation: impl FnOnce(u64, f64, f64, &str),
) {
    // JS: if (!group?.isZenFolder) { return; }
    // (the optional chaining: undefined group → undefined
    // playState-style falsy read → return.)
    let group = match group {
        Some(group) => group,
        None => return,
    };
    if !get_is_zen_folder(group) {
        return;
    }
    // JS: const groupStart = group.groupStartElement;
    //       const tabsContainer = group.groupContainer;
    let group_start = get_group_start_element(group);
    let tabs_container = get_group_container(group);
    // JS: const heightContainer = expand ? 0 : this.#calculateHeightShift(tabsContainer, []);
    let height_container = if expand {
        0.0
    } else {
        calculate_height_shift(
            tabs_container,
            &[],
            get_bounds_without_flushing,
            get_separator,
        )
    };
    // JS: tabsContainer.style.overflowY = "clip";
    set_overflow_y(tabs_container, "clip");
    // JS: { marginTop: expand ? 0 : -(heightContainer + this.collapsedMarginOffset) }
    // (the offset SIBLING: collapsed_margin_offset() — the
    // i32 4 → f64 for the JS number arithmetic.)
    let margin_top = if expand {
        0.0
    } else {
        -(height_container + f64::from(collapsed_margin_offset()))
    };
    // JS: { duration: this.#folderAnimationDuration, ease: "easeInOut" }
    // (the duration SIBLING: folder_animation_duration.)
    create_animation(
        group_start,
        margin_top,
        folder_animation_duration(dont_animate_folder),
        "easeInOut",
    );
}

/// Clean-room `#setAllFoldersCollapsed(collapsed)` (Q1201 —
/// `src/zen/folders/ZenFolders.mjs:2407`, size 17): the
/// collapse/expand-everything worker — the `activeSpaceFolders`
/// read is HOST-SIDE (the sibling getter port Q1198 covers the
/// enabled-guard logic; the host supplies the queried list);
/// the IN-PLACE `reverse()` when collapsing (the comment
/// rationale :2410-2412: innermost first when collapsing, the
/// other way around when expanding — the mutation is VISIBLE
/// to the caller: the &mut Vec); the per-folder guard
/// `!folder.isConnected || folder.collapsed === collapsed` →
/// continue (the STRICT === on the booleans); then the ORDER
/// per folder: `#animationFinished(folder)` (the seam — the
/// host COMPOSES the B150 sibling `animation_finished`: the
/// loop reuse of the FnOnce seams is incompatible — E0382 —
/// and the sibling signature is fixed), `folder.collapsed =
/// collapsed`, `await finished` (the await seam — the host
/// waits the promise the sibling registered). Probe
/// b153_probe.js P20–P24.
// The `&mut Vec` shape is REQUIRED: the IN-PLACE `reverse()` is
// a Vec-only method (a slice cannot reverse — the mutation pin
// P20/P24 lives on the caller's list); the ptr_arg suggestion
// does not apply.
#[allow(clippy::ptr_arg)]
pub fn set_all_folders_collapsed(
    collapsed: bool,
    folders: &mut Vec<u64>,
    is_connected: impl Fn(u64) -> bool,
    get_collapsed: impl Fn(u64) -> bool,
    set_collapsed: impl Fn(u64, bool),
    mut animation_finished: impl FnMut(u64) -> u64,
    mut await_finished: impl FnMut(u64),
) {
    // JS: if (collapsed) { folders.reverse(); }
    if collapsed {
        folders.reverse();
    }
    // JS: for (const folder of folders) { ... }
    for &folder in folders.iter() {
        // JS: if (!folder.isConnected || folder.collapsed === collapsed) {
        //       continue;
        //     }
        if !is_connected(folder) || get_collapsed(folder) == collapsed {
            continue;
        }
        // JS: const finished = this.#animationFinished(folder);
        let finished = animation_finished(folder);
        // JS: folder.collapsed = collapsed;
        set_collapsed(folder, collapsed);
        // JS: await finished;
        await_finished(finished);
    }
}

/// Clean-room `styleCleanup(items)` (Q1202 —
/// `src/zen/folders/ZenFolders.mjs:2425`, size 7): the style
/// cleanup — per item the THREE `removeProperty` calls in the
/// VERBATIM order: «opacity», «height», «min-height» (the
/// hyphenated CSS property names travel through the seam
/// arguments). Probe b153_probe.js P25–P26.
pub fn style_cleanup(items: &[u64], mut remove_property: impl FnMut(u64, &str)) {
    // JS: items.forEach(item => {
    //       item.style.removeProperty("opacity");
    //       item.style.removeProperty("height");
    //       item.style.removeProperty("min-height");
    //     });
    for &item in items {
        remove_property(item, "opacity");
        remove_property(item, "height");
        remove_property(item, "min-height");
    }
}

/// Clean-room `async revealFolder(folder)` (Q1197 —
/// `src/zen/folders/ZenFolders.mjs:2359`, size 18): the
/// folder reveal — the workspace guard FIRST (`getAttribute
/// ("zen-workspace-id")` → the `&&` SHORT-CIRCUIT: a falsy id
/// (null OR the empty string) skips the block ENTIRELY — the
/// activeWorkspace read NEVER happens); the loose `!=` compare
/// (a string is never loosely equal to null/undefined → the
/// None active always differs); the WHILE-LOOP RE-READ QUIRK —
/// the loop body writes `collapsedRoot.collapsed = false` then
/// RE-READS `folder.rootMostCollapsedFolder` FROM THE FOLDER
/// (not from the just-written root — termination is the host
/// model's responsibility: the real DOM converges because the
/// write changes the root-most-collapsed ancestor; a constant
/// Some would loop forever, exactly as in the JS original);
/// then `folder.labelElement.parentElement` — TWO reads; the
/// scrollIntoView literals «nearest»/«smooth» VERBATIM (block
/// first); the shake await with the duration SIBLING
/// `folder_reveal_duration` — read ONLY on the wasCollapsed
/// TRUE branch (the ternary short-circuit), ×1000; the FALSE
/// branch → 0. 11 args — the too-many-arguments precedent.
/// Probe b155_probe.js P1–P11, P23–P24.
#[allow(clippy::too_many_arguments)]
pub fn reveal_folder(
    folder: u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    get_active_workspace: impl FnOnce() -> Option<String>,
    change_workspace: impl FnOnce(String),
    get_root_most_collapsed: impl Fn(u64) -> Option<u64>,
    set_collapsed: impl Fn(u64, bool),
    get_label_element: impl FnOnce(u64) -> u64,
    get_parent_element: impl FnOnce(u64) -> u64,
    scroll_into_view: impl FnOnce(u64, &str, &str),
    mut shake_element: impl FnMut(u64, f64),
    dont_animate_folder: bool,
) {
    // JS: const workspaceId = folder.getAttribute("zen-workspace-id");
    //     if (workspaceId && workspaceId != gZenWorkspaces.activeWorkspace) {
    //       await gZenWorkspaces.changeWorkspaceWithID(workspaceId);
    //     }
    if let Some(workspace_id) = get_attribute(folder, "zen-workspace-id") {
        // (the JS truthiness on the string: null AND "" are
        // falsy — only a NON-empty id reaches the compare.)
        if !workspace_id.is_empty() {
            // (the && SHORT-CIRCUIT: the activeWorkspace read
            // happens ONLY for a truthy id.)
            let active = get_active_workspace();
            // (the JS loose !=: a string is never loosely equal
            // to null/undefined → the None active always
            // differs; Some(a) → the string inequality.)
            let differs = match active {
                None => true,
                Some(active_id) => active_id != workspace_id,
            };
            if differs {
                change_workspace(workspace_id);
            }
        }
    }
    // JS: let collapsedRoot = folder.rootMostCollapsedFolder;
    //     const wasCollapsed = !!collapsedRoot;
    let mut collapsed_root = get_root_most_collapsed(folder);
    let was_collapsed = collapsed_root.is_some();
    //     while (collapsedRoot) {
    //       collapsedRoot.collapsed = false;
    //       collapsedRoot = folder.rootMostCollapsedFolder;
    //     }
    while let Some(root) = collapsed_root {
        set_collapsed(root, false);
        // (THE QUIRK: the re-read is from FOLDER —
        // folder.rootMostCollapsedFolder — NOT from the
        // collapsedRoot just written.)
        collapsed_root = get_root_most_collapsed(folder);
    }
    // JS: const label = folder.labelElement.parentElement;
    let label_element = get_label_element(folder);
    let label = get_parent_element(label_element);
    // JS: label.scrollIntoView({ block: "nearest", behavior: "smooth" });
    scroll_into_view(label, "nearest", "smooth");
    // JS: await gZenUIManager.shakeElement(
    //       label, wasCollapsed ? this.#folderRevealDuration * 1000 : 0);
    // (the duration SIBLING: folder_reveal_duration — read ONLY
    // on the TRUE branch (the ternary short-circuit); ×1000.)
    let duration = if was_collapsed {
        folder_reveal_duration(dont_animate_folder) * 1000.0
    } else {
        0.0
    };
    shake_element(label, duration);
}

/// Clean-room `isInsideCollapsedSubfolder(tab)` (Q1192 —
/// `src/zen/folders/ZenFolders.mjs:2139`, size 12): the INNER
/// closure of `animateSelect` (the inner-closure port — B147
/// `#animateItem` precedent): the split-view MAPPING
/// (`tab.group?.hasAttribute("split-view-group") ? tab.group.group
/// : tab.group` — the optional chaining: an ABSENT group lands
/// on the else branch = null); then the ANCESTOR WALK
/// `while (folder && folder !== group)` — the guard EXCLUDES the
/// target group itself (its OWN collapsed is NEVER read — P14);
/// a collapsed ancestor → true EARLY (the walk stops); the walk
/// ends at the top (null) → false. Probe b155_probe.js
/// P12–P17, P23–P24.
pub fn is_inside_collapsed_subfolder(
    tab: u64,
    group: u64,
    get_tab_group: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    get_group: impl Fn(u64) -> Option<u64>,
    get_collapsed: impl Fn(u64) -> bool,
) -> bool {
    // JS: let folder = tab.group?.hasAttribute("split-view-group")
    //       ? tab.group.group
    //       : tab.group;
    let mut folder = match get_tab_group(tab) {
        Some(tab_group) if has_attribute(tab_group, "split-view-group") => get_group(tab_group),
        Some(tab_group) => Some(tab_group),
        // (the optional chaining: the absent group → the else
        // branch reads tab.group = null.)
        None => None,
    };
    // JS: while (folder && folder !== group) {
    //       if (folder.collapsed) {
    //         return true;
    //       }
    //       folder = folder.group;
    //     }
    //     return false;
    while let Some(current) = folder {
        // (the guard `folder !== group`: the target group
        // itself EXITS the loop — its collapsed is NOT read.)
        if current == group {
            break;
        }
        if get_collapsed(current) {
            return true;
        }
        folder = get_group(current);
    }
    false
}

/// Clean-room `map` (Q1173 — `src/zen/folders/ZenFolders.mjs:1527`,
/// size 30): the collectGroupItems map CALLBACK — the per-item
/// normalizer. The `folders` map is PORT-OWNED by the OUTER
/// function and passed by `&mut` (the JS closure CAPTURE — the
/// first-seen key wins, the undefined key LEGAL — the JS Map).
/// The Q1171 sibling `should_tab_be_active` is FAMILY-COMPOSED
/// (the B159/B150 precedent — the four seams forwarded with
/// `&mut` reborrows). The `item.group` reads: ONE read in the
/// map body (the host contract — the property is stable within
/// the synchronous callback — the B160 precedent; the family's
/// `tab.group` read is a SEPARATE seam call — the JS reads it
/// there too). The falsy-collapse: an absent group/id arrives as
/// None (the host contract — non-zero handles; a JS-zero id
/// would be falsy — documented, FINDINGS). Probe b161_probe.js
/// C3–C9.
#[allow(clippy::too_many_arguments)] // 14 args — the flat-seams convention.
pub fn map(
    item: u64,
    group: u64,
    folders: &mut std::collections::HashMap<Option<u64>, Option<u64>>,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut get_multiselected: impl FnMut(u64) -> bool,
    mut get_selected: impl FnMut(u64) -> bool,
    mut get_id: impl FnMut(u64) -> Option<u64>,
    mut get_first_active_group: impl FnMut(u64) -> Option<u64>,
    mut is_tab_group_label: impl FnMut(u64) -> bool,
    mut get_parent_element: impl FnMut(u64) -> u64,
    mut push_selected_tab: impl FnMut(u64),
    mut add_split_view_id: impl FnMut(u64),
    mut add_active_folder_id: impl FnMut(u64),
) -> (u64, Option<u64>, Option<u64>) {
    // JS: const isSplitView = item.group?.hasAttribute?.("split-view-group");
    // (the ?. short-circuit: an absent group → NO attribute probe
    // → FALSE; the VERBATIM literal — the B143/B145 convention.)
    let item_group_opt = get_group(item);
    let is_split_view = match item_group_opt {
        Some(g) => has_attribute(g, "split-view-group"),
        None => false,
    };
    // JS: const itemGroup = isSplitView ? item.group.group : item.group;
    let item_group = if is_split_view {
        item_group_opt.and_then(&mut get_group)
    } else {
        item_group_opt
    };
    // JS: if (!folders.has(itemGroup?.id)) {
    //       folders.set(itemGroup?.id, itemGroup?.activeGroups[0]);
    //     }
    // (the undefined key LEGAL — the JS Map; the FIRST-seen key
    // wins; the value read ONLY at set-time — or_insert_with is
    // LAZY (the JS set-time semantics).)
    let key = item_group.and_then(&mut get_id);
    folders.entry(key).or_insert_with(|| match item_group {
        Some(g) => get_first_active_group(g),
        None => None,
    });
    // JS: const lastActiveFolder = folders.get(itemGroup?.id);
    //     const activeFolderId = lastActiveFolder?.id;
    // (the flatten: the absent key AND the stored undefined
    // BOTH collapse to None — the JS optional chain.)
    let last_active_folder = folders.get(&key).copied().flatten();
    let active_folder_id = last_active_folder.and_then(&mut get_id);
    // JS: const splitViewId = isSplitView ? item?.group?.id : null;
    // (the item.group id — NOT itemGroup's!)
    let split_view_id = if is_split_view {
        item_group_opt.and_then(&mut get_id)
    } else {
        None
    };
    // JS: if (this.#shouldTabBeActive(item, group)) {
    //       selectedTabs.push(item);
    //       if (splitViewId) { splitViewIds.add(splitViewId); }
    //       if (activeFolderId) { activeFoldersIds.add(activeFolderId); }
    //     }
    // (the Q1171 sibling FAMILY-COMPOSED — the four seams
    // forwarded with &mut reborrows, the B159 filter precedent.)
    let active = should_tab_be_active(
        item,
        group,
        &mut get_multiselected,
        &mut get_selected,
        &mut has_attribute,
        &mut get_group,
    );
    if active {
        push_selected_tab(item);
        // (the JS truthiness: the falsy ids arrive as None —
        // the host contract above.)
        if let Some(id) = split_view_id {
            add_split_view_id(id);
        }
        if let Some(id) = active_folder_id {
            add_active_folder_id(id);
        }
    }
    // JS: if (gBrowser.isTabGroupLabel(item)) {
    //       if (isSplitView) { item = item.group; }
    //       else { item = item.parentElement; }
    //     }
    // (the host contract: the label's group/parent always
    // exists.)
    let mut result_item = item;
    if is_tab_group_label(item) {
        result_item = if is_split_view {
            item_group_opt.unwrap_or(item)
        } else {
            get_parent_element(item)
        };
    }
    // JS: return { item, splitViewId, activeFolderId };
    (result_item, split_view_id, active_folder_id)
}

/// Clean-room `#collectGroupItems(group, opts = {})` (Q1172 —
/// `src/zen/folders/ZenFolders.mjs:1518`, size 40): the child
/// item collector — the opts destructure (the THREE accumulators
/// — the host-provided arrays/sets; the JS defaults (empty) are
/// the host's concern), the PORT-OWNED `folders` map, the
/// filter (the VERBATIM «zen-empty-tab» literal) COMPLETING
/// before ANY map read (the Q1169 P8 precedent), then the Q1173
/// map callback per item (the same module). The returned
/// triples: (item, splitViewId, activeFolderId) in item order.
/// Probe b161_probe.js C1–C2, C10.
#[allow(clippy::too_many_arguments)] // 13 args — the flat-seams convention.
pub fn collect_group_items(
    group: u64,
    get_child_groups_and_tabs: impl Fn(u64) -> Vec<u64>,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut get_group: impl FnMut(u64) -> Option<u64>,
    mut get_multiselected: impl FnMut(u64) -> bool,
    mut get_selected: impl FnMut(u64) -> bool,
    mut get_id: impl FnMut(u64) -> Option<u64>,
    mut get_first_active_group: impl FnMut(u64) -> Option<u64>,
    mut is_tab_group_label: impl FnMut(u64) -> bool,
    mut get_parent_element: impl FnMut(u64) -> u64,
    mut push_selected_tab: impl FnMut(u64),
    mut add_split_view_id: impl FnMut(u64),
    mut add_active_folder_id: impl FnMut(u64),
) -> Vec<(u64, Option<u64>, Option<u64>)> {
    // JS: const folders = new Map(); (PORT-OWNED.)
    let mut folders: std::collections::HashMap<Option<u64>, Option<u64>> =
        std::collections::HashMap::new();
    // JS: group.childGroupsAndTabs
    let child_items = get_child_groups_and_tabs(group);
    // JS: .filter(item => !item.hasAttribute("zen-empty-tab"))
    // (the filter COMPLETES before ANY map read — the Q1169 P8
    // precedent; the VERBATIM literal.)
    let mut items: Vec<u64> = Vec::new();
    for &item in &child_items {
        if !has_attribute(item, "zen-empty-tab") {
            items.push(item);
        }
    }
    // JS: .map(item => {...}) — the Q1173 callback per item.
    let mut result: Vec<(u64, Option<u64>, Option<u64>)> = Vec::new();
    for &item in &items {
        result.push(map(
            item,
            group,
            &mut folders,
            &mut has_attribute,
            &mut get_group,
            &mut get_multiselected,
            &mut get_selected,
            &mut get_id,
            &mut get_first_active_group,
            &mut is_tab_group_label,
            &mut get_parent_element,
            &mut push_selected_tab,
            &mut add_split_view_id,
            &mut add_active_folder_id,
        ));
    }
    result
}

/// Clean-room `afterAnimate` settle-callback — Q1188
/// (`src/zen/folders/ZenFolders.mjs:1975`, size 13) AND Q1190
/// (`src/zen/folders/ZenFolders.mjs:2035`, size 16): the TWO
/// SITES (the `animateUnloadAll` :1964 / `animateUnload` :2012
/// loops) carry the SEMANTICALLY IDENTICAL body — the ONLY
/// difference is the MULTI-LINE `#calculateHeightShift` call
/// FORMATTING in Q1190 (one port × two attribution rows, the
/// B120 single-port-multi-row precedent). The callback travels
/// to `#createAnimation` as the settle hook (:2001/:2064) and
/// runs AFTER the group animation. The `has-active` guard is
/// FIRST (a re-activated folder cancels the cleanup — early
/// return; the observable effect is the ABSENCE of every later
/// read/write). Then the margin-top removal, the `styleCleanup
/// (groupItems)` COMPOSITION (the Q1202 sibling called DIRECTLY
/// — the SAME removeProperty seam travels both calls: «margin-
/// top» first, then the THREE per-item properties), the BARE
/// `tabsContainer.offsetHeight` READ (the forced-reflow trigger
/// — the VALUE is DISCARDED; the read itself is the observable
/// effect), the `setAttribute("hidden", true)` (the DOM
/// STRINGIFIES `true` → «true» — the flush_collapsed_relayout
/// :466-468 QUIRK precedent), the FAMILY-COMPOSED
/// `calculate_height_shift(tabsContainer, [])` sibling call (the
/// EMPTY selection ALWAYS takes the full path — the sibling's
/// inverted `selectedTabs.length` quirk stays INERT here), and
/// the marginTop expression `-(collapsedHeight +
/// this.collapsedMarginOffset)` px-formatted (the offset
/// COMPOSES the sibling `collapsed_margin_offset()` — i32 4 →
/// f64; the format COMPOSES the flush_collapsed_relayout
/// :462-463 precedent). The four closure CAPTURES (folder,
/// groupStart, groupItems, tabsContainer — owner-side consts at
/// :1971-1972/:1989 etc.) ARRIVE as arguments. 11 args — the
/// too-many-arguments precedent. Probe b162_probe.js C1–C10,
/// P20–P22.
#[allow(clippy::too_many_arguments)]
pub fn after_animate(
    folder: u64,
    group_start: u64,
    tabs_container: u64,
    group_items: &[u64],
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut remove_property: impl FnMut(u64, &str),
    read_offset_height: impl FnOnce(u64),
    set_attribute: impl FnOnce(u64, &str, &str),
    get_bounds_without_flushing: impl Fn(u64) -> f64,
    get_separator: impl FnOnce(u64) -> Option<u64>,
    set_margin_top: impl FnOnce(u64, &str),
) {
    // JS: if (folder.hasAttribute("has-active")) { return; }
    // (the guard FIRST: a re-activated folder cancels the whole
    // cleanup — nothing after it reads or writes.)
    if has_attribute(folder, "has-active") {
        return;
    }
    // JS: groupStart.style.removeProperty("margin-top");
    remove_property(group_start, "margin-top");
    // JS: this.styleCleanup(groupItems);
    // (the Q1202 sibling COMPOSED directly — the SAME
    // removeProperty seam moves into it: «margin-top» already
    // removed, then the THREE per-item properties in the
    // VERBATIM order.)
    style_cleanup(group_items, remove_property);
    // JS: tabsContainer.offsetHeight;
    // (the BARE read — the forced-reflow trigger so that zen
    // returns the correct container size; the VALUE is
    // DISCARDED, the read is the observable effect.)
    read_offset_height(tabs_container);
    // JS: tabsContainer.setAttribute("hidden", true);
    // (the QUIRK: JS/DOM stringifies `true` → the value
    // «true» — the flush_collapsed_relayout precedent.)
    set_attribute(tabs_container, "hidden", "true");
    // JS: const collapsedHeight = this.#calculateHeightShift(tabsContainer, []);
    // (the FAMILY-COMPOSED sibling call — the EMPTY selection
    // ALWAYS takes the full path: the sibling's inverted quirk
    // stays INERT here.)
    let collapsed_height = calculate_height_shift(
        tabs_container,
        &[],
        get_bounds_without_flushing,
        get_separator,
    );
    // JS: groupStart.style.marginTop = `${-(collapsedHeight + this.collapsedMarginOffset)}px`;
    // (the offset SIBLING: collapsed_margin_offset() — the i32 4
    // → f64 for the JS number arithmetic; the px format
    // COMPOSES the flush_collapsed_relayout precedent.)
    let collapsed_margin = f64::from(collapsed_margin_offset());
    set_margin_top(
        group_start,
        &format!("{}px", -(collapsed_height + collapsed_margin)),
    );
}

/// Clean-room `afterMarginTop` settle-callback — Q1186
/// (`src/zen/folders/ZenFolders.mjs:1926`, size 3) AND Q1193
/// (`src/zen/folders/ZenFolders.mjs:2203`, size 3): the TWO
/// SITES (the `animateExpand` :1824 / `animateSelect` :2113
/// bodies) carry the IDENTICAL one-statement body (one port ×
/// two attribution rows, the B120 precedent). The callback
/// travels to `#createAnimation` as the settle hook (:1955 etc.)
/// and RESETS the `overflowY` to the EMPTY string (VERBATIM «»
/// — NOT «clip»: the animate_group_move contrast — the reset
/// RESTORES the author-time value). The container handle
/// ARRIVES as an argument (the JS closure captured the
/// owner-side `tabsContainer` const — the capture resolves on
/// the caller). Probe b162_probe.js C1, C9.
pub fn after_margin_top(tabs_container: u64, set_overflow_y: impl FnOnce(u64, &str)) {
    // JS: tabsContainer.style.overflowY = "";
    set_overflow_y(tabs_container, "");
}

/// Clean-room `changeFolderToSpace(folder, workspaceId,
/// { hasDndSwitch = false } = {})` (Q1143 —
/// `src/zen/folders/ZenFolders.mjs:699`, size 37): the
/// folder→workspace conversion — the LOOSE `==` GUARD first
/// (`folder.getAttribute("zen-workspace-id") == workspaceId` →
/// early return; the ABSENT attribute (null) vs a REAL string
/// id is FALSE — the processing CONTINUES; the null/undefined
/// loose pair is UNREACHABLE: the workspace id ARRIVES as &str,
/// the host contract — the caller passes a workspace uuid); then
/// the UNCONDITIONAL `workspaceElement(workspaceId)` read
/// (BEFORE the hasDndSwitch branch — P20); the DESTRUCTURING
/// DEFAULT `{ hasDndSwitch = false } = {}` (the Option<bool>
/// models the absent property — None → false); the !hasDndSwitch
/// DOM branch (pinnedTabsContainer → the lastChild READ at call
/// time → insertBefore(folder, lastChild) — P21); the per-tab
/// loop (the tab setAttribute + the GROUP setAttribute — the
/// tab.group read has NO optional chaining: the host contract —
/// a folder's tab always has a group; the TabStateFlusher.flush
/// of the linkedBrowser; the lastSelectedWorkspaceTabs `===`
/// compare + the delete INSIDE the loop — the LATER tabs see
/// the DELETED map: undefined === tab → false; P22 single pass);
/// the VERBATIM `CustomEvent("ZenFolderChangedWorkspace",
/// { bubbles: true })` dispatch (the Q1140 promise-literal
/// precedent); the !hasDndSwitch promise tail
/// (changeWorkspaceWithID(workspaceId) → the .then CALLBACK
/// travels BOXED — the captured move_tab_to seam needs 'static
/// (the B149/B148 boxed-closure lesson); the host FIRES the
/// promise; the body moveTabTo(folder, { elementIndex: 0,
/// forceUngrouped: true }) — the VERBATIM options literals).
/// 19 args — the too-many-arguments precedent (the B159
/// 29-arg ceiling). Probe b163_probe.js C1–C10, P20–P22.
#[allow(clippy::too_many_arguments)]
pub fn change_folder_to_space(
    folder: u64,
    workspace_id: &str,
    has_dnd_switch: Option<bool>,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    get_workspace_element: impl FnOnce(&str) -> u64,
    get_pinned_tabs_container: impl FnOnce(u64) -> u64,
    get_last_child: impl FnOnce(u64) -> u64,
    insert_before: impl FnOnce(u64, u64),
    get_folder_tabs: impl FnOnce(u64) -> Vec<u64>,
    mut set_attribute: impl FnMut(u64, &str, &str),
    get_group: impl Fn(u64) -> u64,
    get_linked_browser: impl Fn(u64) -> u64,
    mut flush_tab_state: impl FnMut(u64),
    mut get_last_selected_tab: impl FnMut(&str) -> Option<u64>,
    mut delete_last_selected_tab: impl FnMut(&str),
    dispatch_event: impl FnOnce(u64, &str, bool),
    change_workspace_with_id: impl FnOnce(&str) -> u64,
    then_callback: impl FnOnce(u64, Box<dyn FnOnce() + 'static>),
    move_tab_to: impl FnOnce(u64, i64, bool) + 'static,
) {
    // JS: if (folder.getAttribute("zen-workspace-id") == workspaceId) {
    //       return; }
    // (the LOOSE == on STRINGS collapses to the strict string
    // equality: the null/undefined loose pair is UNREACHABLE —
    // the workspace id ARRIVES as &str (host contract).)
    if let Some(attr) = get_attribute(folder, "zen-workspace-id") {
        if attr == workspace_id {
            return;
        }
    }
    // JS: const workspaceElement = gZenWorkspaces.workspaceElement(workspaceId);
    // (the read is UNCONDITIONAL — BEFORE the hasDndSwitch branch.)
    let workspace_element = get_workspace_element(workspace_id);
    // JS: if (!hasDndSwitch) {
    //       const pinnedTabsContainer = workspaceElement.pinnedTabsContainer;
    //       pinnedTabsContainer.insertBefore(folder, pinnedTabsContainer.lastChild);
    //     }
    // (the { hasDndSwitch = false } = {} DESTRUCTURING DEFAULT —
    // the Option models the absent property.)
    let has_dnd_switch = has_dnd_switch.unwrap_or(false);
    if !has_dnd_switch {
        let pinned_container = get_pinned_tabs_container(workspace_element);
        let last_child = get_last_child(pinned_container);
        insert_before(folder, last_child);
    }
    // JS: const { lastSelectedWorkspaceTabs } = gZenWorkspaces;
    //     for (const tab of folder.tabs) { ... }
    let tabs = get_folder_tabs(folder);
    for tab in tabs {
        // JS: tab.setAttribute("zen-workspace-id", workspaceId);
        set_attribute(tab, "zen-workspace-id", workspace_id);
        // JS: tab.group.setAttribute("zen-workspace-id", workspaceId);
        // (the tab.group read has NO optional chaining — the host
        // contract: a folder's tab always has a group.)
        let group = get_group(tab);
        set_attribute(group, "zen-workspace-id", workspace_id);
        // JS: gBrowser.TabStateFlusher.flush(tab.linkedBrowser);
        let linked_browser = get_linked_browser(tab);
        flush_tab_state(linked_browser);
        // JS: if (lastSelectedWorkspaceTabs[workspaceId] === tab) {
        //       delete lastSelectedWorkspaceTabs[workspaceId];
        //     }
        // (the === compare + the delete INSIDE the loop: the
        // LATER tabs see the DELETED map — undefined === tab is
        // false; the single-pass pin P22.)
        if get_last_selected_tab(workspace_id) == Some(tab) {
            delete_last_selected_tab(workspace_id);
        }
    }
    // JS: folder.dispatchEvent(
    //       new CustomEvent("ZenFolderChangedWorkspace", { bubbles: true }));
    // (the VERBATIM event-type literal + bubbles TRUE — port-owned,
    // the Q1140 promise-literal precedent.)
    dispatch_event(folder, "ZenFolderChangedWorkspace", true);
    // JS: if (!hasDndSwitch) {
    //       gZenWorkspaces.changeWorkspaceWithID(workspaceId).then(() => {
    //         gBrowser.moveTabTo(folder, { elementIndex: 0, forceUngrouped: true });
    //       });
    //     }
    if !has_dnd_switch {
        let promise = change_workspace_with_id(workspace_id);
        // (the .then CALLBACK travels BOXED — the captured
        // move_tab_to seam needs 'static (the B149/B148
        // boxed-closure lesson); the host FIRES the promise.)
        then_callback(
            promise,
            Box::new(move || {
                move_tab_to(folder, 0, true);
            }),
        );
    }
}
