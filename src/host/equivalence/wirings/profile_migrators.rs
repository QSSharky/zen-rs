// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The PROFILE-MIGRATORS family wirings — INTEGRATION-185 (the
//! DiaProfileMigrator static identity-getter cluster — the THREE
//! DONE ports: key Q1998 + displayNameL10nID Q1999 + brandImage
//! Q2000 — the pure identity constants of the Dia profile
//! migrator; the JS original :195-197 / :199-201 / :203-205). The
//! prefix «profile_migrators» rides the Zen-STIPPED snake (the
//! migration_utils / pinned_tab_manager precedent — NO collision:
//! the ports live in src/zen/migration/profile_migrators.rs, the
//! cells here in the equivalence registry).
//!
//! The SINGLE-POINT / ZERO-LEG convention: every getter is
//! STATIC — NO receiver state, NO arguments — the domain is one
//! point; the result is the VERBATIM literal string (the
//! registry key / the wizard l10n id / the chrome:// brand
//! image); the traces ride «call»: {} and «legs»: [] everywhere.
//! The witness bins (zen_migration_profile_migrators_*_tests) ARE
//! the contract table (21 tests: unit + domain + edge + purity +
//! family-oracle + security per port).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::migration::{brand_image, display_name_l10n_id, key};
use serde_json::Value;

// ================================================================
// The identity-constant cells (Q1998 / Q1999 / Q2000)
// ================================================================

/// The Q1998 key wiring — the static getter (:195-197) returns
/// the VERBATIM registry key; the domain is a single point.
pub(in crate::host::equivalence) fn wire_profile_migrators_key(spec: &TraceSpec) -> Verdict {
    let answer = key();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1999 displayNameL10nID wiring — the static getter
/// (:199-201) returns the VERBATIM wizard l10n id; the domain is
/// a single point.
pub(in crate::host::equivalence) fn wire_profile_migrators_display_name_l10n_id(
    spec: &TraceSpec,
) -> Verdict {
    let answer = display_name_l10n_id();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2000 brandImage wiring — the static getter (:203-205)
/// returns the VERBATIM chrome:// brand-image URI; the domain is
/// a single point.
pub(in crate::host::equivalence) fn wire_profile_migrators_brand_image(
    spec: &TraceSpec,
) -> Verdict {
    let answer = brand_image();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
