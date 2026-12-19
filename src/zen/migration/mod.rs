// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod arc_readers;
pub mod lib;
pub mod profile_migrators;
pub mod tests;

pub use arc_readers::{
    arc_color, arc_profile_id, arc_space_icon, arc_space_theme, arc_space_title, color_brightness,
    space_theme_from_arc, ArcColor, ArcCustomInfo, ArcCustomProfile, ArcIconType, ArcProfileMarker,
    ArcSpace, ArcSpaceIconSource, ArcSpaceTheme, ArcSpaceThemeEntry, ArcThemeResult,
};
pub use lib::{of_profile, pairs, ArcPlan, ArcPlanEntry, ZenMigrationUtils};
pub use profile_migrators::{brand_image, display_name_l10n_id, key};
