// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub trait ZenUIComponent {
    fn get_markup(&self) -> String;
}

pub struct DefaultUIComponent;

impl ZenUIComponent for DefaultUIComponent {
    fn get_markup(&self) -> String {
        String::new()
    }
}
