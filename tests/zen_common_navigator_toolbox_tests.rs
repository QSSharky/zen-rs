// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{navigator_toolbox, NavToolbox};

fn toolbox(identity: u64) -> NavToolbox {
    NavToolbox { identity }
}

fn reference_forward(gnav_toolbox: NavToolbox) -> NavToolbox {
    // Independent test reference for `return gNavToolbox;`
    // (ZenVerticalTabsManager.mjs:51-53): rebuilds the handle from the
    // injected global's identity tag — pinning that the forward preserves
    // the identity rather than substituting a value.
    NavToolbox {
        identity: gnav_toolbox.identity,
    }
}

#[test]
fn unit_forwards_the_injected_global_handle() {
    // Observed contract (`:51-53`): the identity forwarder of the global
    // `gNavToolbox` — the getter returns the injected value unchanged.
    let injected = toolbox(7);
    assert_eq!(navigator_toolbox(injected), injected);
}

#[test]
fn edge_extreme_identity_tags() {
    // The global's value domain is host state; the forward holds for every
    // tag, including the extremes.
    for identity in [0u64, 1, u64::MAX / 2, u64::MAX] {
        let injected = toolbox(identity);
        assert_eq!(navigator_toolbox(injected), injected, "identity={identity}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of handles through the rebuild-from-tag reference.
    for identity in [0u64, 11, 42, u64::MAX] {
        let injected = toolbox(identity);
        assert_eq!(
            navigator_toolbox(injected),
            reference_forward(injected),
            "identity={identity}"
        );
    }
}

#[test]
fn forward_is_not_a_constant() {
    // Two distinct injected handles: the result follows the input (the
    // unit forwards the injected global, not a fixed toolbox value).
    let a = toolbox(1);
    let b = toolbox(2);
    assert_eq!(navigator_toolbox(a), a);
    assert_eq!(navigator_toolbox(b), b);
    assert_ne!(navigator_toolbox(a), navigator_toolbox(b));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated forwards of the same handle agree.
    let injected = toolbox(9);
    for _ in 0..3 {
        assert_eq!(navigator_toolbox(injected), injected);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque element handle (a u64
    // identity tag; inert strings are not representable, pinned by the
    // type). The `gNavToolbox` global is host state, injected as the
    // computed handle, never fabricated; the `:682` consumer
    // (`const toolbox = gNavToolbox;` in `_updateMaxWidth`) is a separate
    // position. No DOM, no FFI, no command execution, no panic.
    let extreme = toolbox(u64::MAX);
    assert_eq!(navigator_toolbox(extreme), extreme);
}
