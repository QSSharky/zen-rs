// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod activate_media_controls;
pub mod activate_media_device_controls;
pub mod lib;
pub use activate_media_controls::*;
pub use activate_media_device_controls::*;
pub use lib::*;

#[cfg(test)]
mod tests;
