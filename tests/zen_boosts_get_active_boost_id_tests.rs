// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{get_active_boost_id, DomainEntry};

/// Independent reference for `getActiveBoostId(domain)`
/// (ZenBoostsManager.sys.mjs:156-163): iterator-find over the observed
/// registeredDomains shape (#getDomainEntry :132-138) — a different code
/// shape from the unit's injected lookup. Unregistered domain or null
/// activeBoostId (:109) → None (both null paths collapse).
fn reference_get_active_boost_id(
    domain: &str,
    registry: &[(String, Option<String>)],
) -> Option<String> {
    registry
        .iter()
        .find(|(registered, _)| registered.as_str() == domain)
        .and_then(|(_, active)| active.clone())
}

/// Builds the injected `#getDomainEntry` stand-in: an owned registry
/// consumed once (FnOnce), returning the observed DomainEntry carrier.
fn lookup_entry(
    registry: Vec<(String, Option<String>)>,
) -> impl FnOnce(&str) -> Option<DomainEntry> {
    move |domain| {
        registry
            .into_iter()
            .find(|(registered, _)| registered.as_str() == domain)
            .map(|(_, active)| DomainEntry {
                active_boost_id: active,
            })
    }
}

#[test]
fn unit_registered_domain_with_active_boost() {
    // Observed (:156-163): a registered domain yields its entry's
    // activeBoostId (a string id assigned at :406).
    let registry = vec![
        ("example.com".to_string(), Some("boost-7".to_string())),
        ("other.com".to_string(), None),
    ];
    let result = get_active_boost_id("example.com", lookup_entry(registry));
    assert_eq!(result, Some("boost-7".to_string()));
}

#[test]
fn unit_registered_domain_without_active_boost() {
    // Observed: the entry exists but activeBoostId is null (:109, no
    // active boost) → the original returns null; collapses to None.
    let registry = vec![("example.com".to_string(), None)];
    assert_eq!(
        get_active_boost_id("example.com", lookup_entry(registry)),
        None
    );
}

#[test]
fn edge_unregistered_domain_is_none() {
    // Observed: #getDomainEntry → null → return null (:161-162).
    let registry = vec![("example.com".to_string(), Some("boost-1".to_string()))];
    assert_eq!(
        get_active_boost_id("unknown.test", lookup_entry(registry)),
        None
    );
    // Empty registry.
    assert_eq!(
        get_active_boost_id("example.com", lookup_entry(Vec::new())),
        None
    );
}

#[test]
fn edge_empty_domain_key() {
    // Empty-string domain as a plain lookup key — data only, no
    // fabrication of validation.
    let registry = vec![("".to_string(), Some("boost-empty".to_string()))];
    assert_eq!(
        get_active_boost_id("", lookup_entry(registry)),
        Some("boost-empty".to_string())
    );
}

#[test]
fn behavioral_matches_independent_reference() {
    let registries: Vec<Vec<(String, Option<String>)>> = vec![
        vec![],
        vec![
            ("a.com".to_string(), Some("x".to_string())),
            ("b.com".to_string(), None),
        ],
        vec![("c.com".to_string(), Some("y".to_string()))],
    ];
    let domains = ["a.com", "b.com", "c.com", "d.com", ""];
    for registry in &registries {
        for domain in domains {
            let expected = reference_get_active_boost_id(domain, registry);
            let actual = get_active_boost_id(domain, lookup_entry(registry.clone()));
            assert_eq!(actual, expected, "domain={domain:?}");
        }
    }
}

#[test]
fn security_inert_payload_domains_and_ids_are_plain_data() {
    // Labeled inert payloads: domain keys and boost ids are inert data —
    // the unit performs no command execution, no DOM, no Map runtime
    // (the lookup is injected; nothing is fabricated).
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    for payload in payloads {
        // Unregistered payload key → None (no fabricated match).
        let registry = vec![("benign.test".to_string(), Some("b".to_string()))];
        assert_eq!(
            get_active_boost_id(payload, lookup_entry(registry)),
            None,
            "payload={payload:?}"
        );
    }
    // A registered payload id flows out as inert data only.
    let registry = vec![("; rm -rf /".to_string(), Some("; rm -rf /".to_string()))];
    assert_eq!(
        get_active_boost_id("; rm -rf /", lookup_entry(registry)),
        Some("; rm -rf /".to_string())
    );
}
