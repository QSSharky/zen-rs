// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{is_zen_folder, ZenFolderHandle};

fn handle(identity: u64) -> ZenFolderHandle {
    ZenFolderHandle { identity }
}

fn reference_is_zen_folder(folder: &ZenFolderHandle) -> bool {
    // Independent test reference for `get isZenFolder() { return true; }`
    // (ZenFolder.mjs:110-112): the receiver domain is "any instance" —
    // destructure the injected handle and answer over its full identity
    // domain instead of the constant body.
    let ZenFolderHandle { identity } = *folder;
    matches!(identity, 0..=u64::MAX)
}

#[test]
fn unit_any_instance_answers_true() {
    // Observed contract (`:110-112`): the constant getter on `nsZenFolder`
    // answers `true` for the receiver; no member is read.
    assert!(is_zen_folder(&handle(1)));
}

#[test]
fn edge_extreme_identity_tags_still_true() {
    // The receiver's identity domain is unobserved at this position (the
    // body reads no member); the constant holds for every tag, including
    // the extremes.
    for identity in [0u64, 1, u64::MAX / 2, u64::MAX] {
        assert!(is_zen_folder(&handle(identity)), "identity={identity}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of instance handles through the pattern-match reference.
    for identity in [0u64, 7, 42, u64::MAX] {
        let folder = handle(identity);
        assert_eq!(
            is_zen_folder(&folder),
            reference_is_zen_folder(&folder),
            "identity={identity}"
        );
    }
}

#[test]
fn receiver_domain_uniform_across_instances() {
    // "Every instance answers true" — the result does not vary with the
    // receiver (the constant contract, pinned across the identity grid).
    let first = is_zen_folder(&handle(11));
    let second = is_zen_folder(&handle(22));
    let third = is_zen_folder(&handle(u64::MAX));
    assert!(first && second && third);
    assert_eq!(first, second);
    assert_eq!(second, third);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same and distinct receivers
    // agree.
    for _ in 0..3 {
        assert!(is_zen_folder(&handle(5)));
    }
    assert_eq!(is_zen_folder(&handle(0)), is_zen_folder(&handle(u64::MAX)));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque instance handle (a u64
    // identity tag; inert strings are not representable, pinned by the
    // type); no DOM, no FFI, no command execution, no panic. The value
    // domain pins to the strict boolean `true` — matching the observed
    // consumer comparisons (`=== true` at SessionStore-sys-mjs.patch:250;
    // truthiness reads at ZenSpacesSyncApplier.sys.mjs:228/:445).
    // Consumer comparisons see `true`: the strict-boolean pin — the typed
    // binding fixes the return type to `bool` and the assertion the value.
    let strict_true: bool = is_zen_folder(&handle(u64::MAX));
    assert!(strict_true);
    // Consumer-side truthiness reads (`el?.isZenFolder`,
    // `!folder?.isZenFolder`) see `true` on every instance — both operands
    // of such a read agree.
    assert_eq!(is_zen_folder(&handle(3)), is_zen_folder(&handle(4)));
}
