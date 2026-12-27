// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod arc_readers;
pub mod lib;
pub mod profile_migrators;
pub mod tests;
pub mod utils;
// B395 ZenMigrationUtils utils family: `normalize_url` (Q1959) is
// NOT flat — it collides at the zen::migration glob level with the
// DONE space_routing `normalize_url` (Q2369 — NAME-ONLY collision);
// the B355 non-flat precedent (rss_provider `options`): access via
// `zen::migration::utils::normalize_url`.
// B397: the SAME family continues — `convert` (Q1972) +
// `bookmark_children_to_items` (Q1979 — decision B6, morning review
// 2026-12-20): the TWO normalize_url CONSUMERS — collision-FREE
// names, but the family stays ONE access route:
// `zen::migration::utils::<fn>` (no flat re-export — the migration
// family is module-path across the board: arc_readers/lib/
// profile_migrators/utils all plain `pub mod`).

pub use arc_readers::{
    arc_color, arc_profile_id, arc_space_icon, arc_space_theme, arc_space_title, color_brightness,
    space_theme_from_arc, ArcColor, ArcCustomInfo, ArcCustomProfile, ArcIconType, ArcProfileMarker,
    ArcSpace, ArcSpaceIconSource, ArcSpaceTheme, ArcSpaceThemeEntry, ArcThemeResult,
};
pub use lib::{of_profile, pairs, ArcPlan, ArcPlanEntry, ZenMigrationUtils};
pub use profile_migrators::{
    brand_image, display_name_l10n_id, get_last_used_date, get_sidebar_path, get_source_profiles,
    key, read_sidebar_plan,
};
