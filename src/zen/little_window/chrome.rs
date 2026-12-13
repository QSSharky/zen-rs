// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room port of the URL-bar-only getter (`:331-333`, Q1762): the original is a property getter returning the private state
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn is_urlbar_only(urlbar_only: bool) -> bool {
    urlbar_only
}

/// Clean-room port of the view-close hook (`:427-429`, Q1769): the original is a single delegation — the hook calls the private
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_view_close(close_unless_navigating: impl Fn()) {
    close_unless_navigating();
}
