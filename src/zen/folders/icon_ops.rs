// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `updateFolderIcon(group, state = "auto")` (Q1158 —
/// `src/zen/folders/ZenFolders.mjs:1092`, size 18): the folder
/// icon state updater — `group.querySelector("svg")` guard (absent
/// svg → the DEAD `[]` return, P1); the `state === "auto"`
/// resolution (collapsed → "close" / else "open"; an EXPLICIT
/// state passes VERBATIM — P4); `svg.setAttribute("state", ...)`;
/// then the `hasAttribute("has-active")` read and the
/// `hasActive && isCollapsed ? "true" : "false"` active value —
/// BOTH conditions required (P5); `svg.setAttribute("active", ...)`.
/// The `[]` return is the JS contract on BOTH paths (a dead value
/// — the groupInit caller :1216 ignores it); the port models it
/// as an always-empty `Vec`. The JS default parameter
/// `state = "auto"` is the CALLER's concern (the port receives the
/// resolved value; the `== "auto"` check is faithful for both the
/// omitted and the explicit-auto cases). Probe b149_probe.js P1–P5.
pub fn update_folder_icon(
    group: u64,
    state: &str,
    query_selector_svg: impl FnOnce(u64) -> Option<u64>,
    get_collapsed: impl FnOnce(u64) -> bool,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    mut set_attribute: impl FnMut(u64, &str, &str),
) -> Vec<u64> {
    // JS: const svg = group.querySelector("svg");
    //       if (!svg) { return []; }
    let svg = match query_selector_svg(group) {
        Some(svg) => svg,
        None => return Vec::new(),
    };
    // JS: const isCollapsed = group.collapsed;
    let is_collapsed = get_collapsed(group);
    // JS: let stateValue = state;
    //       if (state === "auto") { stateValue = isCollapsed ? "close" : "open"; }
    let state_value = if state == "auto" {
        if is_collapsed {
            "close"
        } else {
            "open"
        }
    } else {
        state
    };
    // JS: svg.setAttribute("state", stateValue);
    set_attribute(svg, "state", state_value);
    // JS: const hasActive = group.hasAttribute("has-active");
    let has_active = has_attribute(group, "has-active");
    // JS: const activeValue = hasActive && isCollapsed ? "true" : "false";
    let active_value = if has_active && is_collapsed {
        "true"
    } else {
        "false"
    };
    // JS: svg.setAttribute("active", activeValue);
    set_attribute(svg, "active", active_value);
    // JS: return [];
    Vec::new()
}

/// Clean-room `setFolderUserIcon(group, icon)` (Q1161 —
/// `src/zen/folders/ZenFolders.mjs:1201`, size 12): the user-icon
/// setter — `group.icon.querySelector("svg .icon image")` guard
/// (absent → early return, P6); `svgIcon.setAttribute("href",
/// icon ?? "")` (the NULLISH coalescing: null/undefined → the
/// empty string); then the QUIRK (P8) — `svgIcon.getAttribute(
/// "href") !== icon` compares the GET-back string against the
/// ORIGINAL `icon` (NOT the coerced value): a null icon sets href
/// to "" but compares "" !== null → TRUE → opacity "0" (a defined
/// icon compares equal → opacity "1", P7). The opacity values are
/// the VERBATIM string literals "0"/"1". Probe b149_probe.js
/// P6–P8.
pub fn set_folder_user_icon(
    group: u64,
    icon: Option<&str>,
    get_icon_element: impl FnOnce(u64) -> u64,
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    set_attribute: impl FnOnce(u64, &str, &str),
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    set_style_opacity: impl FnOnce(u64, &str),
) {
    // JS: const svgIcon = group.icon.querySelector("svg .icon image");
    let svg_icon = query_selector(get_icon_element(group), "svg .icon image");
    // JS: if (!svgIcon) { return; }
    let svg_icon = match svg_icon {
        Some(svg_icon) => svg_icon,
        None => return,
    };
    // JS: svgIcon.setAttribute("href", icon ?? "");
    set_attribute(svg_icon, "href", icon.unwrap_or(""));
    // JS: if (svgIcon.getAttribute("href") !== icon) {
    //       svgIcon.style.opacity = "0";
    //     } else {
    //       svgIcon.style.opacity = "1";
    //     }
    // QUIRK: the comparison target is the ORIGINAL `icon` (Option),
    // not the coerced href — a null icon yields "" !== None → "0".
    let href = get_attribute(svg_icon, "href");
    let opacity = if href.as_deref() != icon { "0" } else { "1" };
    set_style_opacity(svg_icon, opacity);
}

/// The `gZenEmojiPicker.open` options literal (changeFolderUserIcon
/// :1188-1192) — the three BOOLEAN flags (the onSelect callback
/// is a separate seam, not a field).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderIconPickerOptions {
    pub only_svg_icons: bool,
    pub allow_none: bool,
    pub close_on_select: bool,
}

/// Clean-room `changeFolderUserIcon(group)` (Q1160 —
/// `src/zen/folders/ZenFolders.mjs:1183`, size 17): the emoji-
/// picker opener — the `!group` guard (absent → ZERO effects, P9);
/// `gZenEmojiPicker.open(group.icon, { onlySvgIcons: true,
/// allowNone: Boolean(group.iconURL), closeOnSelect: false,
/// onSelect: ... })`. The THREE option flags are the port's
/// VERBATIM literals (true/false/Boolean(iconURL) — P10); the
/// `onSelect` callback is modelled as the BODY the picker invokes:
/// it calls the SIBLING PORT `set_folder_user_icon(group, icon)`
/// (the FAMILY composition — the B143 direct-compose precedent)
/// and then dispatches `CustomEvent("TabGroupUpdate", { bubbles:
/// true })` (the TWO-step CustomEvent construction + dispatch —
/// the finishedAnimating Q1138 seam shape; P11). `group.icon` is
/// read ONCE (the picker target AND the callback's icon element —
/// the JS property is stable, the port resolves it a single time).
/// `Boolean(group.iconURL)` maps to the Option presence (a defined
/// URL handle → true; None → false — the falsy-domain note: an
/// empty-string URL would be falsy in JS but the host resolves
/// iconURL to a handle or absent). Probe b149_probe.js P9–P11.
#[allow(clippy::too_many_arguments)]
pub fn change_folder_user_icon(
    group: Option<u64>,
    get_icon: impl FnOnce(u64) -> u64,
    get_icon_url: impl FnOnce(u64) -> Option<u64>,
    // The seams below are MOVED into the boxed onSelect closure —
    // they need 'static bounds (the E0310 fix; the flush retry-body
    // precedent).
    query_selector: impl FnOnce(u64, &str) -> Option<u64> + 'static,
    set_attribute: impl FnOnce(u64, &str, &str) + 'static,
    get_attribute: impl FnOnce(u64, &str) -> Option<String> + 'static,
    set_style_opacity: impl FnOnce(u64, &str) + 'static,
    new_custom_event: impl FnOnce(String, bool) -> u64 + 'static,
    dispatch_event: impl FnOnce(u64, u64) + 'static,
    picker_open: impl FnOnce(u64, FolderIconPickerOptions, Box<dyn FnOnce(Option<&str>)>),
) {
    // JS: if (!group) { return; }
    let group = match group {
        Some(group) => group,
        None => return,
    };
    // JS: gZenEmojiPicker.open(group.icon, {...}) — group.icon read ONCE.
    let icon_element = get_icon(group);
    let options = FolderIconPickerOptions {
        // JS: onlySvgIcons: true,
        only_svg_icons: true,
        // JS: allowNone: Boolean(group.iconURL),
        allow_none: get_icon_url(group).is_some(),
        // JS: closeOnSelect: false,
        close_on_select: false,
    };
    // JS: onSelect: icon => {
    //       this.setFolderUserIcon(group, icon);
    //       group.dispatchEvent(new CustomEvent("TabGroupUpdate", { bubbles: true }));
    //     },
    let on_select = Box::new(move |icon: Option<&str>| {
        // The FAMILY composition: the sibling port, with the
        // captured group.icon as its get_icon_element.
        set_folder_user_icon(
            group,
            icon,
            move |_group| icon_element,
            query_selector,
            set_attribute,
            get_attribute,
            set_style_opacity,
        );
        // JS: group.dispatchEvent(new CustomEvent("TabGroupUpdate", { bubbles: true }));
        let event = new_custom_event("TabGroupUpdate".to_string(), true);
        dispatch_event(group, event);
    });
    picker_open(icon_element, options, on_select);
}
