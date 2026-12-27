// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod about;
pub use about::*;

pub mod boosts;
pub use boosts::*;

pub mod common;
pub use common::*;

pub mod compact_mode;
pub use compact_mode::*;

pub mod downloads;
pub use downloads::*;

pub mod drag_and_drop;
pub use drag_and_drop::*;

pub mod folders;
pub use folders::*;

pub mod fonts;
pub use fonts::*;

pub mod glance;
pub use glance::*;

pub mod images;
pub use images::*;

pub mod kbs;
pub use kbs::*;

pub mod little_window;
pub use little_window::*;

pub mod live_folders;
pub use live_folders::*;

pub mod media;
pub use media::*;

pub mod migration;
pub use migration::*;

pub mod mods;
pub use mods::*;

pub mod sessionstore;
pub use sessionstore::*;

pub mod settings;
pub use settings::*;

pub mod share;
pub use share::*;

pub mod space_routing;
pub use space_routing::*;

pub mod spaces;
pub use spaces::*;

pub mod split_view;
pub use split_view::*;

pub mod sync;
pub use sync::*;

pub mod tabs;
pub use tabs::*;

pub mod tokens;
pub use tokens::*;

pub mod urlbar;
pub use urlbar::*;

pub mod welcome;
pub use welcome::*;

pub mod model;
pub use model::*;

pub mod window_drag;
pub use window_drag::*;

pub mod library;
pub use library::*;

// NOTE (B176 — the B174 glob-shadow precedent ONE LEVEL UP): the
// media-section port `enabled` (Q1635) reaches this level through
// the library→sections→media glob chain and COLLIDES with
// `share::enabled` (the pre-existing sole provider — Q2304/Q2994's
// home) — the explicit binding below SHADOWS both globs for this
// name: the baseline export surface is UNCHANGED (`zen::enabled`
// stays share::enabled) and the ambiguous-glob warning stays away.
// The media port is reached via its FULL module path (the test
// binary and the audit attribution use exactly that path — the
// B175 affinity plan).
pub use share::enabled;

// NOTE (B347 — the B176 glob-shadow precedent ONE LEVEL UP AGAIN):
// the media-section render-chain port `render` (Q1629 — the static
// section template) reaches this level through the
// library→sections→media glob chain and COLLIDES with
// `boosts::render` (zap_bar_ops.rs:290 — the pre-existing sole
// provider) — the explicit binding below SHADOWS both globs for this
// name: the baseline export surface is UNCHANGED (`zen::render`
// stays boosts::render) and the ambiguous-glob warning stays away.
// The media port is reached via its FULL module path (the test
// binary zen_library_sections_media_render_tests.rs and the audit
// attribution use exactly that path — the B175 affinity plan).
// NOTE: the sections-level globs do NOT collide for this name (the
// sections' `boosts` sibling carries no module-level `render` —
// verified at design time); the collision is CRATE-level only.
pub use boosts::render;

// NOTE (B401 — the B176/B347 glob-shadow precedent ONE LEVEL UP
// AGAIN): the live_folders manager-триаж module `manager_ops`
// (B401 — handle_event/on_command/delete_folder/save_state + the
// SaveStateRecord carrier) reaches this level through the
// live_folders glob and COLLIDES with `boosts::manager_ops` (the
// PRE-EXISTING module of the same NAME — the collision is the
// MODULE NAME in the type namespace, not a function name; the
// flat-name collision-check at design time did not cover it) —
// the explicit binding below SHADOWS both globs for this name:
// the baseline export surface is UNCHANGED (`zen::manager_ops`
// stays boosts::manager_ops) and the ambiguous-glob warning stays
// away (the warning count is pinned — the boosts store_path note).
// The live_folders manager_ops is reached via its FULL module path
// (`zen::live_folders::manager_ops::handle_event` — the test binary
// and the audit attribution use exactly that path).
pub use boosts::manager_ops;

// NOTE (B242 — the B176/B347/B401 glob-shadow precedent ONE LEVEL
// UP AGAIN): the little-window deactivation leg `on_deactivated`
// (Q1803 — the B242 port in chrome.rs) reaches this level through
// the little_window glob and COLLIDES with `media::on_deactivated`
// (the PRE-EXISTING Q1906 listener-adapter stub — R3: trivial
// counterpart, ZERO callers anywhere) — the explicit binding below
// SHADOWS both globs for this name: the baseline export surface is
// UNCHANGED (`zen::on_deactivated` stays media::on_deactivated) and
// the ambiguous-glob warning stays away (the warning count is
// pinned — the baseline). The little-window port is reached via
// its FULL module path (`zen::little_window::on_deactivated` — the
// B242 test binary zen_little_window_on_deactivated_tests.rs and
// the audit attribution use exactly that path).
pub use media::on_deactivated;

// NOTE (B254 — the B176/B347/B401/B242 glob-shadow precedent chain,
// FIFTH application): the delayed-startup observer entry `observe`
// (Q0769 — the B254 port in delayed_startup.rs) reaches this level
// through the common glob and COLLIDES with `mods::observe`
// (marketplace.rs:13 via mods/mod.rs:54 — the PRE-EXISTING sole
// flat provider; the sync/glance/boosts siblings deliberately
// EXCLUDE their own observe names — sync/mod.rs:22-25 +
// glance/mod.rs:49-51 + boosts' named list); the explicit binding
// below SHADOWS both globs for this name: the baseline export
// surface is UNCHANGED (`zen::observe` stays mods::observe) and
// the ambiguous-glob warning stays away (the warning count is
// pinned — the baseline 120). The common port is reached via its
// FULL module path (`zen::common::observe` — the B254 test binary
// zen_common_observe_tests.rs and the audit attribution use
// exactly that path).
pub use mods::observe;
