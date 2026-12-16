// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `onWindowResize(event)` (queue Q2789, original
//! `src/zen/spaces/ZenSpaceManager.mjs:3694-3749`). P4 spaces decision
//! 2026-12-16: the DONE row was backed by a `println!` mock in `mod.rs`
//! (hardcoded `expanded_sidebar_mode = false`, making the whole overflow
//! calculation dead code); the mock is replaced by this pure data port.
//! Pure data in/out: no DOM, no `gZenUIManager`/`gZenPinnedTabManager`
//! calls, no style mutation — outcomes are recorded as data.
//!
//! Numeric fidelity notes: `maxButtonSize` is the original ternary
//! (`AppConstants.platform == "macosx" ? 34 : 32`), the width arithmetic is
//! f64 throughout so JS semantics hold natively — division by zero children
//! yields `Infinity` (the empty-icon case), and `Px` carries the JS number
//! (the original stringifies it into a `` `${...}px` `` style value).

/// Modeled resize event: the `event.target === window` identity check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizeEvent {
    /// `event.target === window`
    pub target_is_window: bool,
}

/// Modeled child of `this.workspaceIcons`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizeIcon {
    /// `icon.tagName` compared against `"toolbarbutton"`
    pub tag_name: String,
}

/// Modeled inputs of one `onWindowResize` call.
#[derive(Clone, Debug, PartialEq)]
pub struct ResizeInput {
    /// `event = undefined` default; None = no event (the guard passes and
    /// `!!event` is false)
    pub event: Option<ResizeEvent>,
    /// `document.documentElement.hasAttribute("inDOMFullscreen")`
    pub in_dom_fullscreen: bool,
    /// `this.workspaceIcons` parent element (None = falsy → second guard)
    pub workspace_icons: Option<Vec<ResizeIcon>>,
    /// `this._processingResize`
    pub processing_resize: bool,
    /// `gZenPinnedTabManager.expandedSidebarMode`
    pub expanded_sidebar_mode: bool,
    /// `AppConstants.platform == "macosx"` (34 vs 32 max button size)
    pub platform_is_macosx: bool,
    /// `window.windowUtils.getBoundsWithoutFlushing(parent).width`
    pub parent_width: f64,
}

/// Per-icon `style.width` outcome.
#[derive(Clone, Debug, PartialEq)]
pub enum ResizeIconWidth {
    /// Not a toolbarbutton: `style.width` untouched in every branch
    Untouched,
    /// Collapsed-sidebar branch: `icon.style.width = ""` (reset to default)
    Reset,
    /// Expanded-sidebar branch: `Math.min(widthPerButton, maxButtonSize)` as
    /// the JS number behind the `` `${...}px` `` style value
    Px(f64),
}

/// `icons-overflow` attribute outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResizeOverflow {
    /// Untouched (early return before icon processing)
    Untouched,
    /// `parent.removeAttribute("icons-overflow")`
    Removed,
    /// `parent.setAttribute("icons-overflow", "true")`
    SetTrue,
}

/// Modeled outcome of one `onWindowResize` call.
#[derive(Clone, Debug, PartialEq)]
pub struct ResizeResult {
    /// `gZenUIManager.updateTabsToolbar(!!event)`; None = first guard
    /// early-returned before the call
    pub update_tabs_toolbar: Option<bool>,
    /// Icon processing reached (false = `!parent || _processingResize`
    /// early return)
    pub reached_icon_processing: bool,
    /// Which sidebar branch ran (informational)
    pub expanded_sidebar_mode: bool,
    /// `icons-overflow` attribute outcome
    pub overflow: ResizeOverflow,
    /// Per-icon width outcomes (empty when icon processing was not reached)
    pub icon_widths: Vec<ResizeIconWidth>,
}

/// Clean-room `onWindowResize(event)`. Original `ZenSpaceManager.mjs:3694-3749`:
/// event/`inDOMFullscreen` guard, `updateTabsToolbar(!!event)`, `!parent ||
/// _processingResize` guard, collapsed-sidebar reset-and-return branch,
/// expanded-sidebar overflow calculation (`totalWidth` vs `parentWidth`,
/// `widthPerButton` floor/cap). details: FUNCTIONS.md (on_window_resize).
#[must_use]
pub fn on_window_resize(input: &ResizeInput) -> ResizeResult {
    let mut result = ResizeResult {
        update_tabs_toolbar: None,
        reached_icon_processing: false,
        expanded_sidebar_mode: input.expanded_sidebar_mode,
        overflow: ResizeOverflow::Untouched,
        icon_widths: Vec::new(),
    };

    // `if (!(!event || event.target === window) || documentElement.hasAttribute("inDOMFullscreen")) return;`
    let event_passes = input
        .event
        .as_ref()
        .is_none_or(|event| event.target_is_window);
    if !event_passes || input.in_dom_fullscreen {
        return result;
    }
    result.update_tabs_toolbar = Some(input.event.is_some());

    // `let parent = this.workspaceIcons; if (!parent || this._processingResize) return;`
    let Some(icons) = input.workspace_icons.as_ref() else {
        return result;
    };
    if input.processing_resize {
        return result;
    }
    result.reached_icon_processing = true;

    let is_toolbarbutton = |icon: &ResizeIcon| icon.tag_name == "toolbarbutton";

    // `if (!gZenPinnedTabManager.expandedSidebarMode)` — reset toolbarbutton
    // widths, remove the attribute, return.
    if !input.expanded_sidebar_mode {
        result.overflow = ResizeOverflow::Removed;
        result.icon_widths = icons
            .iter()
            .map(|icon| {
                if is_toolbarbutton(icon) {
                    ResizeIconWidth::Reset
                } else {
                    ResizeIconWidth::Untouched
                }
            })
            .collect();
        return result;
    }

    let max_button_size = if input.platform_is_macosx { 34.0 } else { 32.0 };
    let min_button_size = max_button_size / 2.0;
    let separation = 3.0;

    // `totalWidth` reduce: only toolbarbutton children add `min + separation`.
    let total_width: f64 = icons
        .iter()
        .filter(|icon| is_toolbarbutton(icon))
        .map(|_| min_button_size + separation)
        .sum();

    // f64 division by zero yields Infinity exactly like JS when the parent
    // has no children (the width loop then touches nothing).
    let children = icons.len() as f64;
    let width_per_button =
        ((input.parent_width - separation * (children - 1.0)) / children).max(min_button_size);

    result.overflow = if total_width > input.parent_width {
        ResizeOverflow::SetTrue
    } else {
        ResizeOverflow::Removed
    };
    result.icon_widths = icons
        .iter()
        .map(|icon| {
            if is_toolbarbutton(icon) {
                ResizeIconWidth::Px(width_per_button.min(max_button_size))
            } else {
                ResizeIconWidth::Untouched
            }
        })
        .collect();
    result
}
