// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod essentials_promo;
pub mod pinned_tab_events;
pub mod pinned_tab_listener;
pub mod pinned_tab_manager;
pub mod tab_renamer;

pub use essentials_promo::{
    create_zen_essentials_promo, remove, update_pinned_height, PromoCreateOutcome,
};
// (NOTE: `connected_callback` is NOT re-exported at the tabs level —
// the `spaces::*` glob already exports a same-named function and the
// ambiguous glob re-export warning (B167) would fire; the port is
// reached via the full module path `tabs::essentials_promo::
// connected_callback`, which is exactly what the test binaries and
// the audit attribution use.)

pub use pinned_tab_events::{
    edit_pinned_url, on_pinned_tab_event, EditPinnedTab, EditPinnedUrlInput, EditPinnedUrlResult,
    PinnedTabEventInput, PinnedTabEventResult, SetPinnedUrlCall,
};
pub use pinned_tab_listener::*;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ZenPinnedInitialState {
    pub entry: ZenPinnedEntry,
    pub image: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ZenPinnedEntry {
    pub url: String,
    pub triggeringPrincipal_base64: String,
}

pub struct Tab {
    pub id: String,
    pub split_view: bool,
    pub linked_browser: Option<Box<dyn crate::toolkit::components::ui_component::ZenUIComponent>>,
    pub parent_id: Option<usize>,
    pub attributes: HashMap<String, String>,
    pub zen_pinned_initial_state: Option<ZenPinnedInitialState>,
}

impl Tab {
    pub fn has_attribute(&self, attr: &str) -> bool {
        self.attributes.contains_key(attr)
    }
}
