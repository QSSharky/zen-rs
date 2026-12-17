// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// B148: the collapsedMarginOffset constant (Q1184/Q0955 —
// zen_folder.rs) is composed DIRECTLY by the flush port (the
// B143 family-loop precedent); no cycle (zen_folder does not
// import folders_ops).
use super::zen_folder::collapsed_margin_offset;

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
