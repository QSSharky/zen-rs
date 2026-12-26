// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod actors;
pub mod lib;
pub mod window_drag_tests;

pub use crate::zen::window_drag::actors::child::{
    add_gesture_listeners, is_interactive_element, is_selectable_text, remove_gesture_listeners,
    screen_point, ElementView, ScreenPoint,
};
pub use crate::zen::window_drag::lib::{ZenWindowDrag, ZenWindowDragUtils};
