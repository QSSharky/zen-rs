// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::base_url;
use std::cell::Cell;

#[test]
fn unit_delegates_to_injected_pref_read() {
    // Observed contract (`ZenShareClient.sys.mjs:67-69`): the
    // getter returns `lazy.gBaseUrl` verbatim — the ported unit
    // delegates to the injected lazy-preference read and returns
    // its result unchanged (the pref machinery is host-side).
    assert_eq!(
        base_url(|| String::from("https://share.example")),
        "https://share.example"
    );
    // The observed default is the empty string (`:17-23`:
    // defineLazyPreferenceGetter default "").
    assert_eq!(base_url(String::new), String::new());
}

#[test]
fn contract_pinned_verbatim_no_normalization() {
    // Pin: the unit performs NO trim and NO trailing-slash strip —
    // that normalization lives in the pref getter DEFINITION
    // (`XPCOMUtils.defineLazyPreferenceGetter`, `:17-23`,
    // host-side: `value.trim().replace(/\/+$/, "")`). The getter
    // body is a pure delegation: the handle's value passes
    // through untouched.
    assert_eq!(base_url(|| String::from("  padded  ")), "  padded  ");
    assert_eq!(base_url(|| String::from("https://x///")), "https://x///");
    assert_eq!(base_url(|| String::from("/")), "/");
    assert_eq!(base_url(|| String::from("")), "");
}

#[test]
fn edge_case_value_domain_and_handle_shapes() {
    // Edge: String domain — empty (the observed default),
    // unicode, astral, NUL byte; the handle is invoked exactly
    // once per getter call and its value is returned verbatim.
    let calls = Cell::new(0u32);
    let payload = "https://zen.share/";
    let got = base_url(|| {
        calls.set(calls.get() + 1);
        payload.to_string()
    });
    assert_eq!(got, payload);
    assert_eq!(calls.get(), 1); // exactly one pref read per getter
    assert_eq!(base_url(|| "тоггл".to_string()), "тоггл");
    assert_eq!(base_url(|| "🦀".to_string()), "🦀");
    assert_eq!(base_url(|| "a\0b".to_string()), "a\0b");
    assert_eq!(base_url(|| "a\u{200B}b".to_string()), "a\u{200B}b");
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: pure delegation — the
    // same handle result yields the same value every time, with
    // no caching inside the unit (the cache lives in the host
    // lazy-preference machinery).
    for _ in 0..5 {
        assert_eq!(base_url(|| String::from("https://x")), "https://x");
        assert_eq!(base_url(String::new), String::new());
    }
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // consumers — `:164` (`createShare`: `const base =
    // this.#baseUrl` — creation endpoint build), `:289`
    // (`parseShareUrl`: `Services.io.newURI(this.#baseUrl)` —
    // prePath same-origin comparison), `:325` (`getShare`:
    // template `${this.#baseUrl}/api/shares/${id}`). Model the
    // three shapes over the ported value.
    let base = base_url(|| String::from("https://share.example.com"));
    // `:325` shape — share fetch URL build:
    let id = "abcd-efgh-ijkl-mnop";
    let url = format!("{base}/api/shares/{id}");
    assert_eq!(
        url,
        "https://share.example.com/api/shares/abcd-efgh-ijkl-mnop"
    );
    // `:164` shape — the creation endpoint is built from the base:
    let create_endpoint = format!("{base}/api/shares");
    assert!(create_endpoint.starts_with(&base));
    // `:289` shape — same-origin check: equal bases compare equal:
    let other_read = base_url(|| String::from("https://share.example.com"));
    assert_eq!(base, other_read);
    // A different base does not match (the prePath guard):
    let other = base_url(|| String::from("https://else.example"));
    assert_ne!(base, other);
}

#[test]
fn family_pin_sibling_members_and_carrier_coexistence() {
    // Family pin: sibling members of class `nsZenShareClient`
    // (observed only, not ported): `#authHeaders` (`:71-79`,
    // secret-key vs api-key header choice), `#getValidator`
    // (`:80-89`, lazy JSON-schema validator promise). The
    // carrier's initial-import mocked `ZenShareManager` struct
    // coexists with this port — recorded, not unified
    // (precedent: B057 `window_type` initial-import field).
    use rewritten_rust::zen::share::ZenShareManager;
    let _manager = ZenShareManager::new();
    assert_eq!(base_url(|| String::from("x")), "x");
    // Distinctness from the other settings-carrier shapes is
    // trivial here (different module); pin the carrier identity:
    assert!(ZenShareManager::new().import_tab("t", "w").is_some());
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: adversarial string payloads — regex
    // metacharacters, traversal segments, 10 000 chars, NUL,
    // ZWSP — pass through verbatim; the unit never interprets
    // the value (no URL parsing inside), so it is total and
    // panic-free over the String domain.
    let long = "z".repeat(10_000);
    assert_eq!(base_url(|| long.clone()), long);
    let cases: [&str; 7] = [
        ".*",
        "(?i)",
        "../..",
        "https://x/../../etc",
        "a\\b",
        "тоггл\u{200B}",
        "🦀",
    ];
    for case in cases {
        assert_eq!(base_url(move || case.to_string()), case);
    }
    assert!(base_url(String::new).is_empty());
}
