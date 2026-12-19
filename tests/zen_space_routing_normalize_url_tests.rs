// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#normalizeURL(uriString)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:678`
// (Q2371 — size 17): the falsy guard + trim + two anchored
// case-insensitive replaces + the trailing-slash strip. Citation:
// ZenSpaceRoutingManager.sys.mjs:678 — the queue row Q2371 (own
// line, exact, no range). Pins from probe b342_probe.js NU1-NU12
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::routing_ops::normalize_url;

/// The IN-TEST reference — a CHAR-BASED case-insensitive prefix strip
/// (a different algorithm shape from the port's byte-slice guard;
/// the same JS semantics).
fn ref_normalize(uri: Option<&str>) -> String {
    let uri = match uri {
        Some(u) if !u.is_empty() => u,
        _ => return String::new(),
    };
    let mut chars: Vec<char> = uri.trim().chars().collect();
    // JS: clean.replace(/^https?:\/\//i, "") — the greedy `s?` order:
    // https:// first, then http://.
    let proto = if chars
        .iter()
        .take(8)
        .collect::<String>()
        .eq_ignore_ascii_case("https://")
    {
        Some(8)
    } else if chars
        .iter()
        .take(7)
        .collect::<String>()
        .eq_ignore_ascii_case("http://")
    {
        Some(7)
    } else {
        None
    };
    if let Some(n) = proto {
        chars = chars[n..].to_vec();
    }
    // JS: clean.replace(/^www\./i, "").
    if chars
        .iter()
        .take(4)
        .collect::<String>()
        .eq_ignore_ascii_case("www.")
    {
        chars = chars[4..].to_vec();
    }
    // JS: if (clean.endsWith("/")) { clean = clean.slice(0, -1); }.
    if chars.last() == Some(&'/') {
        chars.pop();
    }
    chars.into_iter().collect()
}

#[test]
fn unit_main_behavior() {
    // NU2: the protocol removal — http and https.
    assert_eq!(normalize_url(Some("https://x")), "x");
    assert_eq!(normalize_url(Some("http://x")), "x");
}

#[test]
fn unit_falsy_guard() {
    // NU1: null/undefined (None) AND the empty string answer "" —
    // the guard precedes the trim leg.
    assert_eq!(normalize_url(None), "");
    assert_eq!(normalize_url(Some("")), "");
}

#[test]
fn edge_case_insensitive_remainder_keeps_case() {
    // NU3/NU4: the /i flag folds the PREFIX case; the REMAINDER
    // keeps its case (the replace strips ONLY the matched prefix).
    assert_eq!(normalize_url(Some("HTTPS://X")), "X");
    assert_eq!(normalize_url(Some("Http://x")), "x");
    assert_eq!(normalize_url(Some("WWW.X")), "X");
    // NU5: both — protocol THEN www (the replace order).
    assert_eq!(normalize_url(Some("https://www.x")), "x");
}

#[test]
fn edge_trailing_slash() {
    // NU6: EXACTLY ONE trailing slash removed (slice(0,-1)).
    assert_eq!(normalize_url(Some("x/")), "x");
    assert_eq!(normalize_url(Some("x//")), "x/");
    assert_eq!(normalize_url(Some("/")), "");
    assert_eq!(normalize_url(Some("https://x/")), "x");
}

#[test]
fn edge_order_quirk() {
    // NU9: "www.https://x" — the protocol regex does NOT match (the
    // string starts with www); the www replace runs; the protocol is
    // NO LONGER anchored — it survives.
    assert_eq!(normalize_url(Some("www.https://x")), "https://x");
}

#[test]
fn edge_no_ops_and_unicode() {
    // NU8: nothing to strip.
    assert_eq!(normalize_url(Some("x")), "x");
    assert_eq!(normalize_url(Some("   ")), "");
    assert_eq!(normalize_url(Some("www.")), "");
    assert_eq!(normalize_url(Some("http://")), "");
    // NU11: the unicode remainder passes untouched (the ASCII-only patterns).
    assert_eq!(normalize_url(Some("https://x.рф")), "x.рф");
}

#[test]
fn edge_trim_divergence_quirk() {
    // The TRIM QUIRK (the port mirrors the JS via the Rust .trim() —
    // the kbs/shortcuts.rs precedent): the JS trim set trims ZWNBSP
    // (U+FEFF) but NOT NEL (U+0085); the Rust set diverges at exactly
    // these two. The port pins the RUST side (probe NU7c/NU7d pin the
    // JS reference sides).
    // FEFF: JS trims it (-> "x"); the Rust .trim() KEEPS it.
    assert_eq!(normalize_url(Some("\u{FEFF}x")), "\u{FEFF}x");
    // NEL: JS keeps it; the Rust .trim() REMOVES it (-> "x").
    assert_eq!(normalize_url(Some("\u{0085}x")), "x");
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases = [
        None,
        Some(""),
        Some("x"),
        Some("https://x"),
        Some("http://x"),
        Some("HTTPS://X"),
        Some("WWW.X"),
        Some("https://www.x"),
        Some("x/"),
        Some("x//"),
        Some("/"),
        Some("   "),
        Some("www."),
        Some("http://"),
        Some("www.https://x"),
        Some("https://x.рф"),
        Some("HTTP://WWW.X/"),
    ];
    for case in cases {
        assert_eq!(normalize_url(case), ref_normalize(case), "case {:?}", case);
    }
}

#[test]
fn purity_1000_calls() {
    // NU10/NU12: x1000 — the identical answer every call (pure).
    for _ in 0..1000 {
        assert_eq!(normalize_url(Some("HTTPS://WWW.X/")), "X");
    }
}
