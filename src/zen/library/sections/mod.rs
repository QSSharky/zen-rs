// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod boosts;
pub use boosts::*;

pub mod downloads;
pub use downloads::*;

pub mod history;
pub use history::*;

pub mod media;
pub use media::*;

pub mod search;
pub use search::*;

pub mod space_routing;
pub use space_routing::*;

pub mod spaces;
pub use spaces::*;

// (NOTE — B174: the TWO colliding canonical names get an EXPLICIT
// shadow re-export here — the explicit binding shadows the globs
// (the Rust name-resolution rule), so the ambiguous glob warnings
// stay away and the baseline export surface is UNCHANGED (the same
// sources as before: boosts for the placeholder, downloads for the
// filter title). The B173/B169 colliding-name ports — downloads/
// media/search `search_placeholder_l10n_id` (Q1531/Q1630/Q1657)
// and history `filter_title_l10n_id` (Q1598) — are reached via
// their FULL module paths (the test binaries and the audit
// attribution use exactly those paths).
pub use boosts::search_placeholder_l10n_id;
pub use downloads::filter_title_l10n_id;
// (NOTE — B189: the FOUR override ports on_search_changed
// (boosts/downloads/history/space_routing — Q1513/Q1534/Q1602/
// Q1685) join the base-hook name already in search (Q1661). The
// SAME explicit-shadow convention as B174 — the binding stays
// search::on_search_changed (the base hook — the PRE-EXISTING
// resolution the existing binaries import; the baseline export
// surface is UNCHANGED); the overrides are reached via their FULL
// module paths (the test binaries and the audit attribution use
// exactly those paths).)
pub use search::on_search_changed;
// (NOTE — B190: the downloads override on_filters_changed (Q1535 —
// the limit-reset body-twin of Q1534) joins the base-hook name
// already in search (Q1662). The SAME explicit-shadow convention
// as B189/B174 — the binding stays search::on_filters_changed (the
// base hook — the PRE-EXISTING resolution the existing binary
// zen_library_on_filters_changed_tests.rs imports; the baseline
// export surface is UNCHANGED); the override is reached via its
// FULL module path (the test binary and the audit attribution use
// exactly that path). LATER family (recorded): the media
// dispatch-only twin (Q1633) and the history complex override
// (Q1603) will join this collision set.)
pub use search::on_filters_changed;
