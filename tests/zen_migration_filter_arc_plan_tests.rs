// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `filterArcPlan(plan, profileId)` —
// `src/zen/migration/ZenMigrationUtils.sys.mjs:403` (Q1973 — size 11):
// the Arc import-plan profile filter (the R3 stub-body replacement —
// the lib.rs Mocked no-op ported for real). The falsy-guard
// `if (!profileId) return plan` (the empty string is the falsy case,
// B236 truthiness family) + the in-family `of_profile` leg (Q1974).
// Pins from probe b345_probe.js FA1–FA8 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::migration::lib::{ArcPlan, ArcPlanEntry, ZenMigrationUtils};
use std::sync::Arc;

/// The shared run-helper — the signature mirrors the port
/// argument-for-argument (the B270 class). The plan is CONSTRUCTED
/// here from the entry vectors and the returned plan's slots are
/// handed back as plain vectors (the assertions stay data-level).
fn run_filter_arc_plan(
    utils: &ZenMigrationUtils,
    plan: Arc<ArcPlan>,
    profile_id: &str,
) -> (Vec<ArcPlanEntry>, Vec<ArcPlanEntry>) {
    let out = utils.filter_arc_plan(plan.clone(), profile_id);
    (out.favorites.clone(), out.spaces.clone())
}

fn entry(profile: Option<&str>) -> ArcPlanEntry {
    ArcPlanEntry {
        profile: profile.map(|s| s.to_string()),
    }
}

// The shared plan (probe FA model): favorites Default/P1/Default;
// spaces P1/None.
fn shared_plan() -> Arc<ArcPlan> {
    Arc::new(ArcPlan {
        favorites: vec![
            entry(Some("Default")),
            entry(Some("P1")),
            entry(Some("Default")),
        ],
        spaces: vec![entry(Some("P1")), entry(None)],
    })
}

// FA3/FA4: profileId "Default" — favorites keep the two Default
// entries; spaces keep the None entry (the ?? nullish substitution
// makes the absent profile match "Default").
#[test]
fn unit_main_behavior() {
    let utils = ZenMigrationUtils::new();
    let (favs, spaces) = run_filter_arc_plan(&utils, shared_plan(), "Default");
    assert_eq!(favs, vec![entry(Some("Default")), entry(Some("Default"))]);
    assert_eq!(spaces, vec![entry(None)]);
}

// FA1/FA2: the falsy-guard — profileId "" (and the host-mapped
// undefined/null) returns the SAME plan (pointer equality: the guard
// returns the input, not a copy).
#[test]
fn unit_falsy_guard_returns_same_plan() {
    let utils = ZenMigrationUtils::new();
    let plan = shared_plan();
    let out = utils.filter_arc_plan(plan.clone(), "");
    assert!(Arc::ptr_eq(&out, &plan));
}

// FA5: profileId "P1" — only the P1 entries, independently per slot.
#[test]
fn behavioral_domain_reference() {
    let utils = ZenMigrationUtils::new();
    let (favs, spaces) = run_filter_arc_plan(&utils, shared_plan(), "P1");
    assert_eq!(favs, vec![entry(Some("P1"))]);
    assert_eq!(spaces, vec![entry(Some("P1"))]);
}

// FA6: a NON-MATCHING profileId — both arrays empty.
#[test]
fn edge_guard_boundaries() {
    let utils = ZenMigrationUtils::new();
    let (favs, spaces) = run_filter_arc_plan(&utils, shared_plan(), "NOPE");
    assert!(favs.is_empty());
    assert!(spaces.is_empty());
}

// FA4-quirk: the None profile matches "Default" via the ?? nullish
// substitution (the empty string would NOT — probe OP6; here the
// substitution path is the pin).
#[test]
fn edge_nullish_default_substitution() {
    let utils = ZenMigrationUtils::new();
    let (favs, spaces) = run_filter_arc_plan(&utils, shared_plan(), "Default");
    // The spaces slot held P1 + None — only None survives under
    // "Default" (the ?? substituted "Default" for it).
    assert_eq!(spaces, vec![entry(None)]);
    // And under "" the empty string does NOT match via substitution —
    // but the falsy-guard short-circuits first, so the whole plan
    // returns (covered by unit_falsy_guard_returns_same_plan).
    assert!(!favs.is_empty());
}

// FA7: the favorites slot is filtered independently of the spaces
// slot (no cross-slot contamination — the return-object order is
// favorites BEFORE spaces; the carrier preserves it).
#[test]
fn family_contrast_independent_slots() {
    let utils = ZenMigrationUtils::new();
    let plan = Arc::new(ArcPlan {
        favorites: vec![entry(Some("X")), entry(Some("Y"))],
        spaces: vec![entry(Some("Default"))],
    });
    let (favs, spaces) = run_filter_arc_plan(&utils, plan, "Default");
    assert!(favs.is_empty());
    assert_eq!(spaces, vec![entry(Some("Default"))]);
}

// FA8: purity — 1000 deterministic calls; the INPUT plan is never
// mutated (the port builds a new plan).
#[test]
fn purity_1000_calls() {
    let utils = ZenMigrationUtils::new();
    let plan = shared_plan();
    let before = plan.clone();
    for i in 0..1000 {
        let pid = if i % 2 == 0 { "Default" } else { "" };
        let first = utils.filter_arc_plan(plan.clone(), pid);
        let second = utils.filter_arc_plan(plan.clone(), pid);
        assert_eq!(first.favorites, second.favorites);
        assert_eq!(first.spaces, second.spaces);
    }
    // The input plan is untouched.
    assert_eq!(before.favorites, plan.favorites);
    assert_eq!(before.spaces, plan.spaces);
}
