// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod boosts;
pub use boosts::*;

pub mod downloads;
pub use downloads::*;
// (NOTE — B320/B321: the downloads_lifecycle module is NOT
// glob-re-exported here: its EIGHT ports (disconnected_callback /
// on_shown — Q1530/Q1544, colliding with the zen::spaces glob +
// the sections/spaces.rs names — the B317 lesson-79 mechanism;
// updated — Q1543, colliding with the sections/spaces.rs glob
// name; on_download_removed — Q1541, sharing its name with the
// widget.rs named re-export; icon_url — Q1554, colliding with the
// zen::folders glob zen_folder.rs:463) follow the
// B215/B167/B179/B317 own-module precedent — the full path is the
// reached one: zen::library::sections::downloads_lifecycle::*.)
pub mod downloads_lifecycle;

pub mod history;
pub use history::*;

pub mod media;
pub use media::*;

pub mod search;
pub use search::*;

pub mod search_lifecycle;
// (NOTE — B267: the search_lifecycle module is NOT
// glob-re-exported here: its FOUR ports (disconnected_callback — Q1666,
// colliding with the zen::spaces glob's flat re-export spaces/mod.rs:167
// → the zen-level ambiguity (the B317/B215 mechanism); on_search_input —
// Q1669, colliding with the zen::folders glob's flat re-export
// folders/mod.rs:68 — tabs_popup::on_search_input Q1152 → the zen-level
// ambiguity; on_escape — Q1677, colliding with the sections/
// space_routing.rs:216 glob name Q1700 → the sections-level ambiguity
// (the B266 mechanism); on_library_opened — Q1678, the same-name sibling
// of space_routing_lifecycle.rs:106 Q1687 — the lifecycle family kept
// together) follow the B215/B167/B179/B317/B320 own-module precedent —
// the full path is the reached one:
// zen::library::sections::search_lifecycle::*.)

pub mod space_routing;
pub use space_routing::*;
// (NOTE — B317: the space_routing_lifecycle module is NOT
// glob-re-exported here: its FOUR ports (connected_callback /
// disconnected_callback — Q1682/Q1683, colliding with the zen::spaces
// glob's space_element.rs names; on_shown — Q1686, colliding with
// the sections/spaces.rs ZenLibrarySpacesSection on_shown and
// breaking the EXISTING zen::library::on_shown consumers) follow the
// B215/B167/B179 own-module precedent — the full path is the reached
// one: zen::library::sections::space_routing_lifecycle::*.
pub mod space_routing_lifecycle;

pub mod spaces;
pub use spaces::*;
pub mod spaces_lifecycle;
// (NOTE — B215: the spaces_lifecycle module is NOT glob-re-exported
// here: its TWO ports (connected_callback / disconnected_callback —
// Q1717/Q1718) collide with the same-named functions the zen::spaces
// glob already exports (space_element.rs), and the ambiguous glob
// re-export warning would fire at the zen level (the B167 precedent
// — tabs/mod.rs withheld essentials_promo::connected_callback for
// exactly this reason; the B179 pattern — the parent level does NOT
// re-export; the full module path
// zen::library::sections::spaces_lifecycle::<name> is the reached
// one for the test binaries + the audit attribution). The B215
// siblings updated / update_drag keep unique names inside spaces.rs
// (the glob above carries them — the B211-B214 pattern).)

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
// (NOTE — B346: the history render_items override (Q1626 — the
// group-chain port of the render template trio) joins the base-stub
// name already in search (Q1660 — the base-class `renderItems`
// returning null). The SAME explicit-shadow convention as B174/
// B189/B190 — the binding stays search::render_items (the base stub
// — the PRE-EXISTING resolution the existing binary
// zen_library_render_items_tests.rs imports; the baseline export
// surface is UNCHANGED); the override is reached via its FULL
// module path (the test binary
// zen_library_sections_history_render_items_tests.rs and the
// audit attribution use exactly that path). The siblings render_
// group_header / render_empty (Q1624/Q1625) are UNIQUE names —
// they ride the history glob as usual. B347 ADDITION: the media
// render_items override (Q1652 — the four-branch items template:
// opt-in seam + loading/empty/grid divs) JOINS this collision set
// (the SAME convention — the binding stays the search base stub,
// the override is reached via its FULL module path; the test binary
// zen_library_sections_media_render_items_tests.rs and the audit
// attribution use exactly that path).)
pub use search::render_items;
// (NOTE — B347: the media filter_groups override (Q1632 — the
// folder-group builder with the enabled/scanned<2 guard, the
// FilterGroup/FilterOption carrier reuse) joins the base-stub name
// already in search (Q1659 — the base-class getter returning the
// empty Vec). The SAME explicit-shadow convention as B174/B189/
// B190/B346 — the binding stays search::filter_groups (the base
// stub — the PRE-EXISTING resolution the existing binary
// zen_library_filter_groups_tests.rs imports; the baseline export
// surface is UNCHANGED); the override is reached via its FULL
// module path (the test binary
// zen_library_sections_media_filter_groups_tests.rs and the audit
// attribution use exactly that path). The sibling filter_groups
// overrides (downloads Q1533, history Q1599) are NOT started yet —
// they will join this set when ported.)
pub use search::filter_groups;
