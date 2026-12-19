// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod actors;
pub mod lib;
pub mod window_drag_tests;

pub use crate::zen::window_drag::actors::child::{is_selectable_text, screen_point, ScreenPoint};
pub use crate::zen::window_drag::lib::{ZenWindowDrag, ZenWindowDragUtils};
