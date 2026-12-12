// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{navigator_toolbox, NavToolbox};
use rewritten_rust::zen::compact_mode::sidebar;

fn toolbox(identity: u64) -> NavToolbox {
    NavToolbox { identity }
}

fn reference_sidebar(gnav_toolbox: NavToolbox) -> NavToolbox {
    // Independent test reference for `return gNavToolbox;`
    // (ZenCompactMode.mjs:202-204): rebuilds the handle from the injected
    // global's identity tag — pinning that the forward preserves the
    // identity rather than substituting a value.
    NavToolbox {
        identity: gnav_toolbox.identity,
    }
}

#[test]
fn unit_forwards_the_injected_global_handle() {
    // Observed contract (`:202-204`): the identity forwarder of the global
    // `gNavToolbox` — the getter returns the injected value unchanged.
    let injected = toolbox(7);
    assert_eq!(sidebar(injected), injected);
}

#[test]
fn edge_extreme_identity_tags() {
    // The global's value domain is host state; the forward holds for every
    // tag, including the extremes.
    for identity in [0u64, 1, u64::MAX / 2, u64::MAX] {
        let injected = toolbox(identity);
        assert_eq!(sidebar(injected), injected, "identity={identity}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of handles through the rebuild-from-tag reference.
    for identity in [0u64, 11, 42, u64::MAX] {
        let injected = toolbox(identity);
        assert_eq!(
            sidebar(injected),
            reference_sidebar(injected),
            "identity={identity}"
        );
    }
}

#[test]
fn same_global_as_the_navigator_toolbox_forwarder() {
    // Both observed bodies (`ZenCompactMode.mjs:202-204` and
    // `ZenVerticalTabsManager.mjs:51-53`) forward the SAME global
    // `gNavToolbox` — two distinct queue positions over one injected
    // carrier; the same handle forwards identically through both units
    // (recorded; not an alias — distinct names, distinct positions).
    for identity in [1u64, 2, u64::MAX] {
        let injected = toolbox(identity);
        assert_eq!(
            sidebar(injected),
            navigator_toolbox(injected),
            "identity={identity}"
        );
    }
    // The sibling `get sidebarIsOnRight()` (`:192-200`, prefs-backed) is a
    // separate position — not modeled here (no confusion).
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated forwards of the same handle agree.
    let injected = toolbox(9);
    for _ in 0..3 {
        assert_eq!(sidebar(injected), injected);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque element handle (a u64
    // identity tag; inert strings are not representable, pinned by the
    // type). The `gNavToolbox` global is host state, injected as the
    // computed handle, never fabricated. No DOM, no FFI, no command
    // execution, no panic. Canonical-name note: the queue name `sidebar`
    // also covers `ZenSessionManager.sys.mjs:467` (`get #sidebar()`) and
    // `:475` (`set #sidebar(data)`) — different bodies, name-matched,
    // equivalence unverified (recorded in FINDINGS).
    let extreme = toolbox(u64::MAX);
    assert_eq!(sidebar(extreme), extreme);
}
