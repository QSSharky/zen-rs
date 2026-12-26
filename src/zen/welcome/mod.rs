// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod startup;
pub mod tests;
pub mod welcome_ops;

pub use lib::ZenWelcome;
pub use startup::{
    center_window_on_paint, center_window_on_screen, initialize_zen_welcome, lock_window_size,
    CenterRegistration, CenterResult, InitializeInput, InitializeResult, ScreenMetrics,
    StyleProperty, FTL_PATHS, ZEN_WELCOME_XUL,
};
// B234: create_icon_wrapper (Q3142) + unpin_installed_addon (Q3144) —
// the «welcome-builders» slice (descriptor tree + regex widgetId); both
// unique repo-wide (0 pub fn verified pre-port).
pub use welcome_ops::{
    back, back_button, buttons_container, clear_browser_elements, clone_engine, content,
    content_container, create_icon_wrapper, create_option, current_page, get_default_engine,
    get_engine_by_name, get_engines, get_motion, init_specific_engine, next, parse_xul,
    set_default_engine, skip, text_container, unpin_installed_addon, AdBlockerState, ClonedEngine,
    EngineFields, OptionArgs, OptionNode, OptionRender,
};
