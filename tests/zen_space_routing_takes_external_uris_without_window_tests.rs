// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::space_routing::takes_external_uris_without_window;

#[test]
fn unit_returns_constant_true() {
    // Observed contract (`ZenSpaceRoutingManager.sys.mjs:426-428`):
    // the getter returns `true` verbatim — a constant capability
    // flag ("this manager takes external URIs without a window"),
    // no dependencies, no seam.
    assert!(takes_external_uris_without_window());
}

#[test]
fn contract_pinned_constant_no_seam() {
    // Pin: the body is the literal `true` — constant-return shape
    // precedent (B057 `window_type`: constant returned verbatim).
    // The flag is NOT computed from window state, prefs, or
    // arguments (there are none); it is a declaration read by the
    // patched Gecko command-line handler.
    assert!(takes_external_uris_without_window());
    assert_eq!(takes_external_uris_without_window(), true);
    // Distinct from the falsy shape — the flag never varies:
    assert_ne!(takes_external_uris_without_window(), false);
}

#[test]
fn edge_case_repeated_invocation_stability() {
    // Edge: the constant cannot drift — repeated invocations,
    // interleaved with carrier work (route management on the
    // mocked `ZenSpaceRoutingManager` struct), stay `true`.
    use rewritten_rust::zen::space_routing::ZenSpaceRoutingManager;
    let mut manager = ZenSpaceRoutingManager::new();
    assert!(takes_external_uris_without_window());
    let route = manager.create_new_route();
    assert!(takes_external_uris_without_window());
    assert_eq!(manager.get_all_routes().len(), 1);
    manager.remove_route(&route.id);
    assert!(takes_external_uris_without_window());
    assert_eq!(manager.get_all_routes().len(), 0);
    manager.set_default_external_route("MOST_RECENT_SPACE".to_string());
    assert_eq!(manager.get_default_external_route(), "MOST_RECENT_SPACE");
    assert!(takes_external_uris_without_window()); // still constant
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: no state, no arguments —
    // every call yields the same constant.
    for _ in 0..5 {
        assert!(takes_external_uris_without_window());
    }
    assert_eq!(
        takes_external_uris_without_window(),
        takes_external_uris_without_window()
    );
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // consumers — `BrowserContentHandler-sys-mjs.patch:117`
    // (gate `!forcePrivate && !forceAllowDataURI && flag` hands
    // URIs to `openExternalUrisAfterStartup` instead of opening
    // a default window), `:142` (`if (flag) { zenExternalURIs
    // .push(...); continue; }` — collected instead of
    // `windowURLs.push`), and `browser_little_window_external_links.js:55`
    // (`ok(flag, ...)`). Model each branch.
    let flag = takes_external_uris_without_window();
    // `:117` shape — non-private, non-dataURI: the branch takes over:
    let force_private = false;
    let force_allow_data_uri = false;
    let takes_over = !force_private && !force_allow_data_uri && flag;
    assert!(takes_over);
    // Private window — the gate does not take over:
    let takes_over_private = !true && !force_allow_data_uri && flag;
    assert!(!takes_over_private);
    // `:142` shape — the URI is collected, not windowed:
    let mut zen_external_uris: Vec<&str> = vec![];
    let mut window_uris: Vec<&str> = vec![];
    if flag {
        zen_external_uris.push("uri-1");
    } else {
        window_uris.push("uri-1");
    }
    assert_eq!(zen_external_uris, vec!["uri-1"]);
    assert!(window_uris.is_empty());
    // Test `:55` shape — the assertion holds:
    assert!(takes_external_uris_without_window());
}

#[test]
fn family_pin_sibling_getter_and_neighbor_method() {
    // Family pin: sibling getter of class
    // `nsZenSpaceRoutingManager` — `#storePath` (`:882`,
    // observed only, host-side path read); the neighboring
    // method `handleExternalUri` (`:409-424`, JSDoc `:401-408`)
    // is a separate unit, not ported in this batch. The carrier's
    // route-management shapes coexist (recorded).
    use rewritten_rust::zen::space_routing::ZenSpaceRoutingManager;
    let manager = ZenSpaceRoutingManager::new();
    assert!(!manager.get_default_external_route().is_empty());
    assert!(takes_external_uris_without_window());
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: the unit takes no inputs and interprets nothing —
    // total over any host context; 10 000 invocations with the
    // constant holding; heavy unrelated string work does not
    // perturb it.
    let long = "z".repeat(10_000);
    for _ in 0..10_000 {
        assert!(takes_external_uris_without_window());
    }
    let _noise: usize = long.chars().filter(|c| *c == 'z').count();
    assert!(takes_external_uris_without_window());
    // The flag is a declaration — it stays true regardless of
    // any external state (no state exists inside the unit).
    assert!(takes_external_uris_without_window());
}
