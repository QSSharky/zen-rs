// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod tests;

pub use lib::ZenLittleWindow;

pub mod chrome;
pub use chrome::*;

// NOTE (B243 — the B178/B235-B242 scaffolding precedent): the
// ZenLittleWindow.sys.mjs service-side ports get their OWN home
// module (the chrome.rs precedent is the Chrome.mjs UI side); the
// lib.rs mock methods (is_little_window/get_spaces — R3 stub
// counterparts) are NOT the ports and stay untouched.
pub mod service;
pub use service::*;
