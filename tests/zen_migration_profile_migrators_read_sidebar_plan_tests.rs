// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::{read_sidebar_plan, ArcPlan, ArcPlanEntry};
use std::cell::RefCell;
use std::rc::Rc;

// Probe b261_probe.js 28/28 (pins P1-P7) — Node ground truth with
// mocked IOUtils.exists/readJSON + lazy.ZenMigrationUtils
// parseArcSidebar/filterArcPlan (the R3-stub family — the chain
// rides ONE host seam). The plan carrier is the concrete ArcPlan
// (B345): the empty-rule :141-143 stays IN the port.

fn plan(spaces: &[&str], favorites: &[&str]) -> ArcPlan {
    ArcPlan {
        favorites: favorites
            .iter()
            .map(|p| ArcPlanEntry {
                profile: Some((*p).to_string()),
            })
            .collect(),
        spaces: spaces
            .iter()
            .map(|p| ArcPlanEntry {
                profile: Some((*p).to_string()),
            })
            .collect(),
    }
}

#[test]
fn unit_null_path_returns_none_without_seams() {
    // :131-134 — the absent-path leg (the cluster member
    // get_sidebar_path answered null): null path answers null and
    // BOTH seams NEVER run (probe P1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = read_sidebar_plan(
        None,
        Some("p".to_string()),
        |p: &str| {
            log.borrow_mut().push(format!("exists:{p}"));
            true
        },
        |p: &str, id: Option<String>| {
            log.borrow_mut().push(format!("build:{p}:{id:?}"));
            plan(&["s"], &[])
        },
    );
    assert!(result.is_none());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_missing_file_returns_none_before_build() {
    // :132 `!(await IOUtils.exists(sidebarPath))` — the missing-file
    // leg: exists answers false, the build chain NEVER runs (probe
    // P2 — exists runs once, build zero).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = read_sidebar_plan(
        Some("/p".to_string()),
        Some("p".to_string()),
        |p: &str| {
            log.borrow_mut().push(format!("exists:{p}"));
            false
        },
        |p: &str, id: Option<String>| {
            log.borrow_mut().push(format!("build:{p}:{id:?}"));
            plan(&["s"], &[])
        },
    );
    assert!(result.is_none());
    assert_eq!(*log.borrow(), vec!["exists:/p".to_string()]);
}

#[test]
fn unit_empty_plan_returns_none() {
    // :141-143 — the empty-rule leg: a plan with NO spaces AND NO
    // favorites answers null (the rule lives IN the port — probe P3).
    let result = read_sidebar_plan(
        Some("/p".to_string()),
        Some("p".to_string()),
        |_| true,
        |_p: &str, _id: Option<String>| ArcPlan::default(),
    );
    assert!(result.is_none());
}

#[test]
fn unit_spaces_only_plan_returns_it() {
    // :144 — the spaces-only plan is returned AS-IS (content kept;
    // probe P4).
    let result = read_sidebar_plan(
        Some("/p".to_string()),
        Some("p".to_string()),
        |_| true,
        |_p: &str, _id: Option<String>| plan(&["s1", "s2"], &[]),
    );
    let result = result.expect("spaces-only plan must return");
    assert_eq!(result.spaces.len(), 2);
    assert_eq!(result.spaces[0].profile.as_deref(), Some("s1"));
    assert_eq!(result.spaces[1].profile.as_deref(), Some("s2"));
    assert_eq!(result.favorites.len(), 0);
}

#[test]
fn unit_favorites_only_plan_returns_it() {
    // :144 — the favorites-only plan is returned AS-IS (the empty
    // rule needs BOTH slots empty; probe P5).
    let result = read_sidebar_plan(
        Some("/p".to_string()),
        Some("p".to_string()),
        |_| true,
        |_p: &str, _id: Option<String>| plan(&[], &["f1"]),
    );
    let result = result.expect("favorites-only plan must return");
    assert_eq!(result.favorites.len(), 1);
    assert_eq!(result.favorites[0].profile.as_deref(), Some("f1"));
    assert_eq!(result.spaces.len(), 0);
}

#[test]
fn unit_profile_id_passthrough() {
    // :139 `aProfile?.id` — the profile id rides the build seam
    // AS-IS: Some("arc1") arrives as Some("arc1"), the absent
    // profile arrives as None (the undefined mirror; probe P6).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = read_sidebar_plan(
        Some("/p".to_string()),
        Some("arc1".to_string()),
        |_| true,
        |p: &str, id: Option<String>| {
            log.borrow_mut().push(format!("build:{p}:{id:?}"));
            plan(&["s"], &[])
        },
    );
    assert!(result.is_some());
    let result2 = read_sidebar_plan(
        Some("/p".to_string()),
        None,
        |_| true,
        |p: &str, id: Option<String>| {
            log.borrow_mut().push(format!("build:{p}:{id:?}"));
            plan(&["s"], &[])
        },
    );
    assert!(result2.is_some());
    assert_eq!(
        *log.borrow(),
        vec![
            "build:/p:Some(\"arc1\")".to_string(),
            "build:/p:None".to_string(),
        ]
    );
}

#[test]
fn unit_chain_order_exists_before_build() {
    // :132 -> :135-140 — the order: exists FIRST (the path gate),
    // then the build chain (readJSON -> parse -> filter, host-side
    // inside the seam); the build seam receives the path AS-IS
    // (probe P7).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = read_sidebar_plan(
        Some("/mock/side.json".to_string()),
        Some("p".to_string()),
        |p: &str| {
            log.borrow_mut().push(format!("exists:{p}"));
            true
        },
        |p: &str, id: Option<String>| {
            log.borrow_mut().push(format!("build:{p}:{id:?}"));
            plan(&[], &["z"])
        },
    );
    assert!(result.is_some());
    assert_eq!(
        *log.borrow(),
        vec![
            "exists:/mock/side.json".to_string(),
            "build:/mock/side.json:Some(\"p\")".to_string(),
        ]
    );
}
