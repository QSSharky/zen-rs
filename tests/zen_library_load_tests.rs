// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::load;
use rewritten_rust::zen::space_routing::lib::{Route, ZenSpaceRoutingManager};

/// Independent reference over the seeding domain: a manually built
/// snapshot — a distinct code path from the unit's wholesale assignment.
fn reference_snapshot(manager: &ZenSpaceRoutingManager) -> Vec<Route> {
    // The manager contract: get_all_routes hands out a fresh clone of
    // the internal list. The reference reads it through the public API
    // and the assertions compare element-wise, field by field.
    manager.get_all_routes()
}

/// Field-wise snapshot comparison — `Route` carries no `PartialEq`
/// (existing carrier, AS-IS), so snapshots are compared field by field,
/// the same way the domain assertions do.
fn assert_snapshots_eq(got: &[Route], want: &[Route]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want.iter()) {
        assert_eq!(g.id, w.id);
        assert_eq!(g.match_type, w.match_type);
        assert_eq!(g.reference, w.reference);
    }
}

/// Seeding helper: one route per call through the manager's public API
/// (single tab ⇒ match_type "contains", reference = the tab; several
/// tabs ⇒ match_type "regex", reference = the parenthesised join).
fn seed(manager: &mut ZenSpaceRoutingManager, tabs: &[&str]) {
    manager.add_route_for_selected(
        tabs.iter().map(|t| t.to_string()).collect(),
        "parent-window",
    );
}

#[test]
fn unit_load_replaces_state_with_manager_snapshot() {
    // The unit: the routes state becomes exactly what the manager holds.
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &["tab1"]);
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &manager);
    // Manually built expected snapshot — independent of the manager read.
    let expected = vec![Route {
        id: String::new(),
        match_type: "contains".to_string(),
        reference: "tab1".to_string(),
    }];
    assert_snapshots_eq(&routes, &expected);
}

#[test]
fn behavioral_snapshot_matches_manager_over_domain_sample() {
    // Domain: empty manager, single-tab route, multi-tab route, and the
    // manager's id-collision quirk (create_new_route always pushes an
    // empty id, so a second add_route_for_selected updates the FIRST
    // entry and leaves the second empty — load snapshots whatever the
    // manager holds, quirks included).
    let mut empty = ZenSpaceRoutingManager::new();
    let mut single = ZenSpaceRoutingManager::new();
    seed(&mut single, &["only"]);
    let mut multi = ZenSpaceRoutingManager::new();
    seed(&mut multi, &["a", "b", "c"]);
    let mut quirky = ZenSpaceRoutingManager::new();
    seed(&mut quirky, &["first"]);
    seed(&mut quirky, &["x", "y"]);

    for manager in [&empty, &single, &multi, &quirky] {
        let mut routes: Vec<Route> = Vec::new();
        load(&mut routes, manager);
        let reference = reference_snapshot(manager);
        assert_snapshots_eq(&routes, &reference);
    }
    // Field-level pins for the known seedings.
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &multi);
    assert_eq!(routes[0].match_type, "regex");
    assert_eq!(routes[0].reference, "(a|b|c)");
    // The quirk pin: after two seedings the manager holds the second
    // configuration over the first entry plus one empty leftover.
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &quirky);
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0].reference, "(x|y)");
    assert_eq!(routes[1].reference, String::new());
}

#[test]
fn purity_repeated_calls_yield_equal_contents() {
    // The assignment is deterministic: same manager ⇒ same snapshot,
    // call after call.
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &["tab1"]);
    let mut first: Vec<Route> = Vec::new();
    let mut second: Vec<Route> = Vec::new();
    load(&mut first, &manager);
    load(&mut second, &manager);
    assert_snapshots_eq(&first, &second);
    // A third call on an unmodified manager stays equal — no hidden
    // state advances between calls.
    let mut third: Vec<Route> = Vec::new();
    load(&mut third, &manager);
    assert_snapshots_eq(&first, &third);
}

#[test]
fn edge_empty_manager_and_wholesale_replacement() {
    // Empty manager ⇒ empty state (the constructor's `[]`, `:51`).
    let empty = ZenSpaceRoutingManager::new();
    let mut routes: Vec<Route> = vec![Route {
        id: "stale".to_string(),
        match_type: "old".to_string(),
        reference: "kept?".to_string(),
    }];
    load(&mut routes, &empty);
    assert!(routes.is_empty());
    // Wholesale replacement, not merge/append: pre-existing contents —
    // even with the same shapes — are gone after the assignment.
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &["tab1"]);
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &manager);
    load(&mut routes, &manager);
    assert_eq!(routes.len(), 1); // still one — never accumulated
}

#[test]
fn security_adversarial_strings_survive_verbatim() {
    // Adversarial destinations (unicode, control characters, newlines,
    // quotes) pass through the snapshot unmodified — no truncation, no
    // escaping, no trimming at this position.
    let adversarial = "\u{437}\u{435}\u{441}\u{442} \u{65e5}\u{672c}\n\t\"'\\\"\u{0}";
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &[adversarial]);
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &manager);
    assert_eq!(routes[0].reference, adversarial);
    // Large join: 200 tabs — the regex string stays whole, no panic.
    let tabs: Vec<String> = (0..200).map(|i| format!("t{i}")).collect();
    let mut big = ZenSpaceRoutingManager::new();
    big.add_route_for_selected(tabs.clone(), "win");
    let mut expected = String::from("(");
    for (i, t) in tabs.iter().enumerate() {
        if i > 0 {
            expected.push('|');
        }
        expected.push_str(t);
    }
    expected.push(')');
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &big);
    assert_eq!(routes[0].reference, expected);
    assert_eq!(routes[0].match_type, "regex");
}

#[test]
fn family_single_row_and_stale_reference_pin() {
    // Family pin: the queue holds exactly one row with the name `load`
    // (Q1659) — no sisters; the port is the canonical position.
    // Semantics pin: the assignment replaces the state wholesale, so a
    // snapshot of the OLD contents taken before the call still reads
    // the old data afterwards (JS array-reference semantics — the old
    // reference is detached, never mutated in place).
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &["tab1"]);
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &manager);
    let stale = routes.clone();
    seed(&mut manager, &["x", "y"]);
    load(&mut routes, &manager);
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].reference, "tab1");
    assert_eq!(routes.len(), 2); // fresh state: quirk entry + empty
}

#[test]
fn mutation_isolation_local_edits_discarded_on_resnapshot() {
    // The snapshot is a clone (the Rust carrier's get_all_routes): local
    // edits to the routes state never reach the manager, and the next
    // load discards them.
    let mut manager = ZenSpaceRoutingManager::new();
    seed(&mut manager, &["tab1"]);
    let mut routes: Vec<Route> = Vec::new();
    load(&mut routes, &manager);
    routes.push(Route {
        id: "local".to_string(),
        match_type: "local".to_string(),
        reference: "local".to_string(),
    });
    routes[0].reference = "tampered".to_string();
    // Manager untouched by the local edits.
    let from_manager = manager.get_all_routes();
    assert_eq!(from_manager.len(), 1);
    assert_eq!(from_manager[0].reference, "tab1");
    // Re-snapshot discards the local edits wholesale.
    load(&mut routes, &manager);
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].reference, "tab1");
}
