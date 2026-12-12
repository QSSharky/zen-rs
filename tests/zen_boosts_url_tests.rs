// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::url;

fn reference_url(domain: &str, parsed_url_host: Option<&str>) -> bool {
    // Independent test reference for
    // `new URL(`https://${domain}/`).host === domain.toLowerCase()` with the
    // `catch` path -> false (ZenBoostsManager.sys.mjs:821-824), re-derived
    // with an explicit boolean instead of match.
    match parsed_url_host {
        Some(host) => {
            let lowered = domain.to_lowercase();
            host == lowered
        }
        None => false,
    }
}

#[test]
fn unit_host_equality_and_lowercasing() {
    // Parsed host equals the lowercased domain.
    assert!(url("example.com", Some("example.com")));
    // URL hosts are lowercase; the original lowercases the domain too.
    assert!(url("EXAMPLE.COM", Some("example.com")));
    assert!(url("MixCase.DoMain", Some("mixcase.domain")));
    // Host mismatch -> false.
    assert!(!url("example.com", Some("other.com")));
    assert!(!url("a.com", Some("b.com")));
}

#[test]
fn edge_parse_failure_is_catch_path() {
    // `None` models the URL constructor throwing (the `catch` at :822-824).
    assert!(!url("example.com", None));
    assert!(!url("", None));
    // Empty domain with an (unrealistic) empty host: the pure comparison
    // contract still holds — the regex pre-check (:817, separate position)
    // would have rejected "" before the URL line in the real flow.
    assert!(url("", Some("")));
    // Trailing/leading dot shapes are the parser's business (injected), not
    // the comparison's.
    assert!(!url("a.", Some("a")));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: Vec<(&str, Option<&str>)> = vec![
        ("example.com", Some("example.com")),
        ("EXAMPLE.COM", Some("example.com")),
        ("example.com", Some("EXAMPLE.COM")),
        ("example.com", Some("")),
        ("", Some("")),
        ("x", None),
        ("", None),
        ("a-b.c-d.e", Some("a-b.c-d.e")),
    ];
    for (domain, host) in cases {
        assert_eq!(
            url(domain, host),
            reference_url(domain, host),
            "mismatch for ({domain:?}, {host:?})"
        );
    }
}

#[test]
fn security_payload_domains_are_plain_data() {
    // Inert payloads (labels, never executed): the unit only compares
    // strings — no URL construction inside, no fetch, no navigation, no DOM,
    // no FFI; a hostile "host" can never reach a sink. The WHATWG parsing
    // itself is injected (recorded: not reimplemented). No panic on any
    // input; `to_lowercase` on hostile data is pure.
    assert!(!url("<script>alert(1)</script>", None));
    let payload = "<script>alert(1)</script>";
    assert!(url(payload, Some(&payload.to_lowercase())));
    assert!(!url("javascript:alert(1)", Some("javascript:alert(2)")));
    assert!(!url("; rm -rf /", None));
    assert!(!url("; rm -rf /", Some("rm-rf")));
}
