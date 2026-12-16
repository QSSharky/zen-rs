// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO space-routing: per-branch tests for the clean-room
// `addRouteForSelected` port (queue Q2381, original
// `ZenSpaceRoutingManager.sys.mjs:801-825`, size 25). The port
// replaced the partial mock at `src/zen/space_routing/lib.rs:62`
// (underscore parameters; skipped saveRoutes/openSpaceRoutingSettings
// — the mock is intentionally untouched; drag-and-drop/Q1086
// precedent). The PINNED QUIRK (byte-verified): the JS
// `replaceAll(".", "\.")` is a NO-OP — the `"\."` literal evaluates
// to `"."` (the backslash drops) — so dots (and any regex
// metacharacters) pass through UNESCAPED. Tests below pin the
// single-vs-regex arms, the separator loop, the empty-selection
// `"()"` convergence, the no-op escaping, the call records and the
// parent-window passthrough.
#![forbid(unsafe_code)]

use rewritten_rust::zen::space_routing::{
    add_route_for_selected, AddRouteForSelectedInput, AddRouteForSelectedUpdate,
};

fn inp(hosts: &[&str]) -> AddRouteForSelectedInput {
    AddRouteForSelectedInput {
        selected_hosts: hosts.iter().map(|h| h.to_string()).collect(),
        parent_window: "win-1".to_string(),
    }
}

fn at(hosts: &[&str]) -> AddRouteForSelectedUpdate {
    add_route_for_selected(&inp(hosts))
}

#[test]
fn unit_single_tab_contains() {
    // Exactly one host: the "contains" arm — the host VERBATIM
    // (the single arm never escapes, quirk or not).
    let result = at(&["example.com"]);
    assert_eq!(result.match_type, "contains");
    assert_eq!(result.reference, "example.com");
    assert!(result.update_route_called);
    assert!(result.save_routes_called);
    assert!(result.open_settings_called);
    assert_eq!(result.open_settings_parent_window, "win-1");
}

#[test]
fn unit_multi_tab_regex_joined() {
    // Two hosts: the "regex" arm — "(" + join("|") + ")".
    let result = at(&["alpha.org", "beta.org"]);
    assert_eq!(result.match_type, "regex");
    assert_eq!(result.reference, "(alpha.org|beta.org)");
}

// Branch: the `length == 1` arm versus its complement — one host
// takes "contains", two take "regex" (the boundary).
#[test]
fn branch_single_vs_multi_arm() {
    assert_eq!(at(&["solo.host"]).match_type, "contains");
    assert_eq!(at(&["pair.host", "second.host"]).match_type, "regex");
    assert_eq!(at(&[]).match_type, "regex"); // zero also lands in else
}

// Branch: the separator `if (i != length - 1)` — internal pipes
// present, the LAST element never gets a trailing pipe.
#[test]
fn branch_separator_internal_not_trailing() {
    let three = at(&["a", "b", "c"]);
    assert_eq!(three.reference, "(a|b|c)");
    assert!(!three.reference.ends_with('|'));
    // Two elements: exactly one internal separator.
    let two = at(&["x", "y"]);
    assert_eq!(two.reference, "(x|y)");
    assert_eq!(two.reference.matches('|').count(), 1);
}

// Edge: the EMPTY selection — `length == 1` is false → the regex
// arm with zero loop iterations → the reference is exactly "()"
// (converges with the old mock's format!("({})", join)).
#[test]
fn edge_empty_selection_parens() {
    let result = at(&[]);
    assert_eq!(result.match_type, "regex");
    assert_eq!(result.reference, "()");
    // The calls still ran (no guard in the function).
    assert!(result.update_route_called);
    assert!(result.save_routes_called);
    assert!(result.open_settings_called);
}

// Edge (PINNED QUIRK): dots pass through UNESCAPED — the JS
// `replaceAll(".", "\.")` replacement literal evaluates to "." (the
// backslash drops), making the escaping a NO-OP. A multi-tab
// reference keeps the raw dots.
#[test]
fn edge_dots_pass_through_noop_quirk() {
    let result = at(&["ex.example.com", "deep.sub.domain.org"]);
    assert_eq!(result.reference, "(ex.example.com|deep.sub.domain.org)");
    // No backslashes anywhere — the escaping never lands.
    assert!(!result.reference.contains('\\'));
    // The single arm is verbatim too (it never escaped anyway).
    assert_eq!(at(&["ex.example.com"]).reference, "ex.example.com");
}

// Edge (QUIRK CONSEQUENCE, pinned): regex metacharacters in hosts
// also pass through raw — they stay LIVE in the reference regex.
#[test]
fn edge_regex_metachars_pass_through() {
    let result = at(&["star*", "plus+", "quest?"]);
    assert_eq!(result.reference, "(star*|plus+|quest?)");
    // A pipe inside a host: the single host stays verbatim (the
    // contains arm never wraps in parens); with two hosts the host
    // pipe joins the alternation structure — recorded, the function
    // does not guard against it.
    let verbatim = at(&["a|b"]);
    assert_eq!(verbatim.reference, "a|b");
    let broken = at(&["a|b", "c"]);
    assert_eq!(broken.reference, "(a|b|c)");
    assert_eq!(broken.reference.matches('|').count(), 2);
}

// Contract: the three recorded calls + the parent-window
// passthrough (the mock host SKIPPED saveRoutes/openSettings).
#[test]
fn contract_calls_and_passthrough() {
    let input = AddRouteForSelectedInput {
        selected_hosts: vec!["h.example".to_string()],
        parent_window: "parent-win-42".to_string(),
    };
    let result = add_route_for_selected(&input);
    assert!(result.update_route_called);
    assert!(result.save_routes_called);
    assert!(result.open_settings_called);
    assert_eq!(result.open_settings_parent_window, "parent-win-42");
}

// Behavioral: an independent reference in explicit-branch style
// over a domain of host shapes.
#[test]
fn behavioral_reference_over_domain() {
    fn reference(hosts: &[String], parent: &str) -> AddRouteForSelectedUpdate {
        let mut m_type;
        let mut m_ref = String::new();
        if hosts.len() == 1 {
            m_type = "contains";
            m_ref = hosts[0].clone();
        } else {
            m_type = "regex";
            m_ref.push('(');
            let last = hosts.len().saturating_sub(1);
            for (i, d) in hosts.iter().enumerate() {
                m_ref.push_str(d);
                if i != last {
                    m_ref.push('|');
                }
            }
            m_ref.push(')');
        }
        AddRouteForSelectedUpdate {
            match_type: m_type.to_string(),
            reference: m_ref,
            update_route_called: true,
            save_routes_called: true,
            open_settings_called: true,
            open_settings_parent_window: parent.to_string(),
        }
    }
    let cases: Vec<(Vec<String>, &str)> = vec![
        (vec![], "empty"),
        (vec!["one.host".into()], "single"),
        (vec!["a".into(), "b".into()], "pair"),
        (vec!["a".into(), "b".into(), "c".into(), "d".into()], "quad"),
        (
            vec!["ex.example.com".into(), "deep.sub.x.org".into()],
            "dots-noop",
        ),
        (vec!["star*".into(), "plus+".into()], "metachars"),
        (vec!["".into()], "empty-host-single"),
        (vec!["".into(), "".into()], "empty-hosts-pair"),
        (
            (0..100).map(|i| format!("h{i}.example")).collect(),
            "hundred-hosts",
        ),
    ];
    for (hosts, name) in cases {
        let input = AddRouteForSelectedInput {
            selected_hosts: hosts.clone(),
            parent_window: "w".to_string(),
        };
        assert_eq!(
            add_route_for_selected(&input),
            reference(&hosts, "w"),
            "case: {name}"
        );
    }
}

// Security: exotic inputs never panic; the passthrough stays exact.
#[test]
fn security_inert_inputs_no_panic() {
    // Injection-flavored hosts are inert data (the reference is a
    // string field — no interpretation happens here).
    let result = at(&["<script>alert(1)</script>", "; rm -rf /"]);
    assert!(result.reference.contains("<script>alert(1)</script>"));
    // A huge host list: 100k entries, no panic, structure intact.
    let huge: Vec<String> = (0..100_000).map(|i| format!("host{i}.com")).collect();
    let big = add_route_for_selected(&AddRouteForSelectedInput {
        selected_hosts: huge,
        parent_window: String::new(),
    });
    assert!(big.reference.starts_with("(host0.com|"));
    assert!(big.reference.ends_with("|host99999.com)"));
    assert_eq!(big.open_settings_parent_window, "");
}
