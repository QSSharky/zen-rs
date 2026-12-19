// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B359 (2026-12-19): backs queue Q2290 authHeaders — original
// src/zen/share/ZenShareClient.sys.mjs:71. Ground
// truth: probe b359_probe.js 22/22 (pins A1-A8). The prune
// sibling (Q2299) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::{auth_headers, AuthHeaders};

#[test]
fn unit_secret_leg() {
    // A1 — the secret leg: a truthy key answers x-secret-key ALONE.
    assert_eq!(
        auth_headers(Some("sk-1".to_string()), "api-1".to_string()),
        AuthHeaders {
            header: "x-secret-key",
            value: "sk-1".to_string()
        }
    );
}

#[test]
fn behavioral_empty_string_falsy() {
    // A2 — the JS truthiness: EMPTY string is falsy -> api leg
    // (the port's is_empty guard leg mirrors the JS if).
    assert_eq!(
        auth_headers(Some(String::new()), "api-1".to_string()),
        AuthHeaders {
            header: "x-api-key",
            value: "api-1".to_string()
        }
    );
}

#[test]
fn unit_null_api_leg() {
    // A3 — None -> api leg.
    assert_eq!(
        auth_headers(None, "api-1".to_string()),
        AuthHeaders {
            header: "x-api-key",
            value: "api-1".to_string()
        }
    );
}

#[test]
fn unit_api_passthrough() {
    // A4 — the api key value rides VERBATIM (host seam).
    assert_eq!(auth_headers(None, "api-XYZ".to_string()).value, "api-XYZ");
}

#[test]
fn unit_verbatim_names() {
    // A5 — the VERBATIM lowercase header names (case-sensitive).
    assert_eq!(
        auth_headers(Some("sk".to_string()), "api".to_string()).header,
        "x-secret-key"
    );
    assert_eq!(auth_headers(None, "api".to_string()).header, "x-api-key");
}

#[test]
fn purity_deterministic() {
    // A6 — purity: identical inputs, identical outputs (x2).
    let run = || auth_headers(Some("sk-1".to_string()), "api-1".to_string());
    let expected = AuthHeaders {
        header: "x-secret-key",
        value: "sk-1".to_string(),
    };
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}

#[test]
fn behavioral_never_both() {
    // A7 — NEVER BOTH: each leg carries EXACTLY one pair (the
    // secret leg's value is the secret — never the api key).
    let s = auth_headers(Some("sk".to_string()), "api".to_string());
    assert_eq!((s.header, s.value.as_str()), ("x-secret-key", "sk"));
    let a = auth_headers(None, "api".to_string());
    assert_eq!((a.header, a.value.as_str()), ("x-api-key", "api"));
}

#[test]
fn behavioral_zero_string_truthy() {
    // A8 — the truthiness edge: "0" is a TRUTHY string -> secret
    // leg (the JS if ("0") — the port's is_empty mirror keeps it).
    assert_eq!(
        auth_headers(Some("0".to_string()), "api-1".to_string()).header,
        "x-secret-key"
    );
}
