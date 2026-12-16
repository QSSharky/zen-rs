// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO spaces: per-branch tests for the clean-room `onWindowResize`
// port (queue Q2789, original `ZenSpaceManager.mjs:3694-3749`). The port
// replaced the println mock that previously backed this DONE row (user
// decision 2026-12-16).

use rewritten_rust::zen::spaces::{
    on_window_resize, ResizeEvent, ResizeIcon, ResizeIconWidth, ResizeInput, ResizeOverflow,
};

fn icon(tag: &str) -> ResizeIcon {
    ResizeIcon {
        tag_name: tag.into(),
    }
}

fn toolbarbuttons(count: usize) -> Vec<ResizeIcon> {
    (0..count).map(|_| icon("toolbarbutton")).collect()
}

fn base_input() -> ResizeInput {
    ResizeInput {
        event: None,
        in_dom_fullscreen: false,
        workspace_icons: Some(vec![icon("toolbarbutton"), icon("separator")]),
        processing_resize: false,
        expanded_sidebar_mode: true,
        platform_is_macosx: true,
        parent_width: 1000.0,
    }
}

#[test]
fn branch_event_with_other_target_early_return() {
    // `event.target !== window` → guard 1 returns before updateTabsToolbar.
    let mut input = base_input();
    input.event = Some(ResizeEvent {
        target_is_window: false,
    });
    let result = on_window_resize(&input);
    assert!(result.update_tabs_toolbar.is_none());
    assert!(!result.reached_icon_processing);
    assert_eq!(result.overflow, ResizeOverflow::Untouched);
    assert!(result.icon_widths.is_empty());
}

#[test]
fn branch_in_dom_fullscreen_early_return() {
    let mut input = base_input();
    input.in_dom_fullscreen = true;
    let result = on_window_resize(&input);
    assert!(result.update_tabs_toolbar.is_none());
    assert!(!result.reached_icon_processing);
}

#[test]
fn branch_no_event_updates_toolbar_with_false() {
    // `event = undefined` default: guard passes, `!!event` is false.
    let result = on_window_resize(&base_input());
    assert_eq!(result.update_tabs_toolbar, Some(false));
    assert!(result.reached_icon_processing);
}

#[test]
fn branch_window_target_event_updates_toolbar_with_true() {
    let mut input = base_input();
    input.event = Some(ResizeEvent {
        target_is_window: true,
    });
    let result = on_window_resize(&input);
    assert_eq!(result.update_tabs_toolbar, Some(true));
}

#[test]
fn branch_missing_parent_early_return() {
    // `!parent` guard: toolbar update still happened.
    let mut input = base_input();
    input.workspace_icons = None;
    let result = on_window_resize(&input);
    assert_eq!(result.update_tabs_toolbar, Some(false));
    assert!(!result.reached_icon_processing);
    assert_eq!(result.overflow, ResizeOverflow::Untouched);
    assert!(result.icon_widths.is_empty());
}

#[test]
fn branch_processing_resize_early_return() {
    let mut input = base_input();
    input.processing_resize = true;
    let result = on_window_resize(&input);
    assert_eq!(result.update_tabs_toolbar, Some(false));
    assert!(!result.reached_icon_processing);
    assert_eq!(result.overflow, ResizeOverflow::Untouched);
}

#[test]
fn branch_collapsed_resets_toolbarbutton_widths() {
    // `!expandedSidebarMode`: toolbarbutton widths reset, attribute
    // removed, early return (no px calculation).
    let mut input = base_input();
    input.expanded_sidebar_mode = false;
    let result = on_window_resize(&input);
    assert!(result.reached_icon_processing);
    assert_eq!(result.overflow, ResizeOverflow::Removed);
    assert_eq!(
        result.icon_widths,
        vec![ResizeIconWidth::Reset, ResizeIconWidth::Untouched]
    );
}

#[test]
fn branch_expanded_overflow_set_true() {
    // 40 toolbarbuttons × 20 > parent width 10 → icons-overflow "true";
    // width floor 17 kicks in (negative per-button share).
    let mut input = base_input();
    input.workspace_icons = Some(toolbarbuttons(40));
    input.parent_width = 10.0;
    let result = on_window_resize(&input);
    assert_eq!(result.overflow, ResizeOverflow::SetTrue);
    assert_eq!(result.icon_widths.len(), 40);
    assert!(result
        .icon_widths
        .iter()
        .all(|width| *width == ResizeIconWidth::Px(17.0)));
}

#[test]
fn branch_expanded_no_overflow_removed() {
    // Default: one toolbarbutton (20) ≤ 1000 → attribute removed.
    let result = on_window_resize(&base_input());
    assert_eq!(result.overflow, ResizeOverflow::Removed);
}

#[test]
fn branch_expanded_width_per_button_exact() {
    // 4 buttons, width 100: (100 - 3*3)/4 = 22.75, floor 17, cap 34 → 22.75.
    let mut input = base_input();
    input.workspace_icons = Some(toolbarbuttons(4));
    input.parent_width = 100.0;
    let result = on_window_resize(&input);
    assert!(result
        .icon_widths
        .iter()
        .all(|width| *width == ResizeIconWidth::Px(22.75)));
}

#[test]
fn branch_expanded_min_size_floor() {
    // 100 buttons, width 100: (100 - 297)/100 = -1.97 → floor 17 (macOS).
    let mut input = base_input();
    input.workspace_icons = Some(toolbarbuttons(100));
    input.parent_width = 100.0;
    let result = on_window_resize(&input);
    assert!(result
        .icon_widths
        .iter()
        .all(|width| *width == ResizeIconWidth::Px(17.0)));
}

#[test]
fn branch_non_macosx_max_32_floor_16() {
    // Ternary: !macosx → max 32, min 16.
    let mut input = base_input();
    input.platform_is_macosx = false;
    input.workspace_icons = Some(toolbarbuttons(1));
    let result = on_window_resize(&input);
    assert_eq!(result.icon_widths, vec![ResizeIconWidth::Px(32.0)]);

    let mut non_macosx = base_input();
    non_macosx.platform_is_macosx = false;
    non_macosx.workspace_icons = Some(toolbarbuttons(100));
    non_macosx.parent_width = 100.0;
    let result = on_window_resize(&non_macosx);
    assert!(result
        .icon_widths
        .iter()
        .all(|width| *width == ResizeIconWidth::Px(16.0)));
}

#[test]
fn branch_non_toolbarbutton_untouched_in_expanded() {
    let mut input = base_input();
    input.workspace_icons = Some(vec![
        icon("separator"),
        icon("toolbarbutton"),
        icon("label"),
    ]);
    let result = on_window_resize(&input);
    // (1000 - 3*2)/3 = 331.33 → cap 34.
    assert_eq!(
        result.icon_widths,
        vec![
            ResizeIconWidth::Untouched,
            ResizeIconWidth::Px(34.0),
            ResizeIconWidth::Untouched,
        ]
    );
}

#[test]
fn branch_empty_icons_no_panic_on_division_by_zero() {
    // f64 division by zero children yields Infinity (JS semantics); no
    // toolbarbuttons → no widths; total 0 ≤ width → Removed.
    let mut input = base_input();
    input.workspace_icons = Some(Vec::new());
    let result = on_window_resize(&input);
    assert!(result.reached_icon_processing);
    assert_eq!(result.overflow, ResizeOverflow::Removed);
    assert!(result.icon_widths.is_empty());
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Command-like tag names are inert data: not toolbarbutton → untouched.
    let mut input = base_input();
    input.workspace_icons = Some(vec![
        icon("<script>alert(1)</script>"),
        icon("javascript:alert(1)"),
        icon("; rm -rf /"),
    ]);
    let result = on_window_resize(&input);
    assert_eq!(result.overflow, ResizeOverflow::Removed);
    assert!(result
        .icon_widths
        .iter()
        .all(|width| *width == ResizeIconWidth::Untouched));
}
