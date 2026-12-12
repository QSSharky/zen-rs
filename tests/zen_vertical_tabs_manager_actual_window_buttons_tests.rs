// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{
    actual_window_buttons, WindowButtons, ACTUAL_WINDOW_BUTTONS_OVERFLOWS,
    NAV_BAR_TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR, TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR,
};

fn reference_actual_window_buttons<'a>(
    cached: Option<&'a WindowButtons>,
    is_windows_styled_buttons: bool,
    titlebar_buttonbox_container: Option<&'a WindowButtons>,
    nav_bar_titlebar_buttonbox_container: Option<&'a WindowButtons>,
) -> Option<&'a WindowButtons> {
    // Independent test reference for cached `__actualWindowButtons` + `isWindowsStyledButtons`, no DOM.
    if cached.is_some() {
        return cached;
    }
    if is_windows_styled_buttons {
        nav_bar_titlebar_buttonbox_container
    } else {
        titlebar_buttonbox_container
    }
}

#[test]
fn unit_selectors_and_overflows_false() {
    assert_eq!(
        TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR,
        ".titlebar-buttonbox-container"
    );
    assert_eq!(
        NAV_BAR_TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR,
        "#nav-bar .titlebar-buttonbox-container"
    );
    assert_eq!(ACTUAL_WINDOW_BUTTONS_OVERFLOWS, "false");
}

#[test]
fn unit_cached_returned_first() {
    let cached = WindowButtons::new("cached", true);
    let titlebar = WindowButtons::new("titlebar", true);
    let nav = WindowButtons::new("nav", true);
    assert_eq!(
        actual_window_buttons(Some(&cached), false, Some(&titlebar), Some(&nav))
            .map(|w| w.id.as_str()),
        Some("cached")
    );
    assert_eq!(
        actual_window_buttons(Some(&cached), true, Some(&titlebar), Some(&nav))
            .map(|w| w.id.as_str()),
        Some("cached")
    );
}

#[test]
fn unit_selects_titlebar_or_nav_bar() {
    let titlebar = WindowButtons::new("titlebar", true);
    let nav = WindowButtons::new("nav", true);
    assert_eq!(
        actual_window_buttons(None, false, Some(&titlebar), Some(&nav)).map(|w| w.id.as_str()),
        Some("titlebar")
    );
    assert_eq!(
        actual_window_buttons(None, true, Some(&titlebar), Some(&nav)).map(|w| w.id.as_str()),
        Some("nav")
    );
}

#[test]
fn edge_none_when_query_no_match() {
    let titlebar = WindowButtons::new("titlebar", true);
    assert_eq!(
        actual_window_buttons(None, false, None, Some(&titlebar)),
        None
    );
    assert_eq!(
        actual_window_buttons(None, true, Some(&titlebar), None),
        None
    );
    assert_eq!(actual_window_buttons(None, false, None, None), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cached = WindowButtons::new("cached", true);
    let titlebar = WindowButtons::new("titlebar", true);
    let nav = WindowButtons::new("nav", true);
    for cache in [None, Some(&cached)] {
        for windows in [false, true] {
            for title in [None, Some(&titlebar)] {
                for navbar in [None, Some(&nav)] {
                    assert_eq!(
                        actual_window_buttons(cache, windows, title, navbar),
                        reference_actual_window_buttons(cache, windows, title, navbar)
                    );
                }
            }
        }
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are data; no DOM/querySelector/attributes/FFI/command.
    let titlebar = WindowButtons::new("<script>alert(1)</script>", true);
    let nav = WindowButtons::new("; rm -rf /", true);
    assert_eq!(
        actual_window_buttons(None, false, Some(&titlebar), None).map(|w| w.id.as_str()),
        Some("<script>alert(1)</script>")
    );
    assert_eq!(
        actual_window_buttons(None, true, None, Some(&nav)).map(|w| w.id.as_str()),
        Some("; rm -rf /")
    );
}
