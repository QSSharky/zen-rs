// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod client_ops;
pub mod lib;
pub mod serialize_ops;
pub mod share_ops;
pub mod style_ops;
pub mod tests;

pub use client_ops::{
    auth_headers, cache, get_validator, hash_document, prune_cache, validate_document, AuthHeaders,
    ShareEntry,
};
pub use lib::base_url;
pub use lib::enabled;
pub use lib::ZenShareManager;
pub use serialize_ops::{
    serialize_folder, serialize_gradient_color, serialize_icon, serialize_items,
    serialize_split_group, serialize_tab, serialize_theme, GradientColorC, GradientColorInput,
    GradientColorPosition, SerializeItemsInput, SerializedFolder, SerializedGradientColor,
    SerializedSplitGroup, SerializedTab, SerializedTheme, ShareItem, SplitGroupTab,
};
pub use share_ops::{import_gradient_color, share_folder, share_split_view, show_create_error};
pub use style_ops::{
    clear_host_tab_subtitle, ensure_styles, parse_css_color, set_host_tab_subtitle,
};
