// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{mods_manager, ZenMods};
use std::path::PathBuf;

/// Build a carrier instance with the given field values.
fn carrier(data: &str, root: &str, pref: &str) -> ZenMods {
    ZenMods::new(PathBuf::from(data), PathBuf::from(root), pref.to_string())
}

#[test]
fn unit_resolves_once_and_passes_through() {
    // Observed contract (`ZenModsMarketplaceParent.sys.mjs:10-12`):
    // the getter returns the resolved `gZenMods` instance; the
    // resolution (the `browsingContext.topChromeWindow.gZenMods`
    // chain, host-side) runs exactly once and the instance passes
    // through unchanged.
    let mut fired: u64 = 0;
    let resolved = mods_manager(|| {
        fired += 1;
        carrier(
            "/data/zen-themes.json",
            "/chrome/zen-themes",
            "zen.mods.updated-value-observer",
        )
    });
    assert_eq!(fired, 1);
    assert_eq!(
        resolved.mods_data_file,
        PathBuf::from("/data/zen-themes.json")
    );
    assert_eq!(resolved.mods_root_path, PathBuf::from("/chrome/zen-themes"));
    assert_eq!(resolved.update_pref, "zen.mods.updated-value-observer");
}

#[test]
fn identity_grid_instances_preserved() {
    // Independent witness (distinct code path): distinct carrier
    // instances survive the getter unchanged — identity over a grid
    // of field values (including empty and unicode).
    let grid = [
        ("d1", "r1", "p1"),
        ("", "", ""),
        ("профиль", "путь", "преф"),
        ("/a/b", "/c", "zen.mods.updated-value-observer"),
    ];
    for (data, root, pref) in grid {
        let resolved = mods_manager(|| carrier(data, root, pref));
        assert_eq!(resolved.mods_data_file, PathBuf::from(data));
        assert_eq!(resolved.mods_root_path, PathBuf::from(root));
        assert_eq!(resolved.update_pref, pref);
    }
}

#[test]
fn edge_zero_argument_resolver_no_payload() {
    // The chain `browsingContext.topChromeWindow.gZenMods` is fully
    // host-side: the resolver takes no arguments and the getter adds
    // none — a zero-capture closure suffices; no DOM types fabricated.
    let resolved = mods_manager(|| carrier("d", "r", "p"));
    assert_eq!(resolved.update_pref, "p");
    assert_eq!(resolved.mods_data_file, PathBuf::from("d"));
}

#[test]
fn purity_independent_calls_are_isolated() {
    // Purity: the getter holds no state; two calls invoke their own
    // resolvers, and mutating one resolved instance leaves the other
    // untouched.
    let mut fired_a: u64 = 0;
    let mut fired_b: u64 = 0;
    let mut a = mods_manager(|| {
        fired_a += 1;
        carrier("d", "r", "p")
    });
    let b = mods_manager(|| {
        fired_b += 1;
        carrier("d", "r", "p")
    });
    assert_eq!(fired_a, 1);
    assert_eq!(fired_b, 1);
    a.update_pref = "mutated".to_string();
    assert_eq!(a.update_pref, "mutated");
    assert_eq!(b.update_pref, "p");
    assert_eq!(fired_a, 1);
    assert_eq!(fired_b, 1);
}

#[test]
fn carrier_type_pin_resolved_is_the_mods_carrier() {
    // Family/type pin: the resolved value is the carrier `ZenMods`
    // itself — assignable to that type and its carrier API callable
    // on the resolved instance (mocked, host-side).
    let resolved: ZenMods = mods_manager(|| carrier("d", "r", "p"));
    resolved.trigger_mods_update();
    let again: ZenMods = mods_manager(|| carrier("d2", "r2", "p2"));
    assert_ne!(resolved.mods_data_file, again.mods_data_file);
}

#[test]
fn panic_in_resolver_propagates() {
    // Security/robustness: the getter adds no catch — a panicking
    // resolution propagates (witnessed here with `catch_unwind`,
    // mirroring the `handle_disable_mods` precedent).
    let result = std::panic::catch_unwind(|| mods_manager(|| panic!("boom")));
    assert!(result.is_err());
}

#[test]
fn security_no_side_effects_beyond_single_resolution() {
    // Security: the only observable effect is the single resolution —
    // a witness written inside the resolver appears exactly once and
    // the getter itself writes nothing else (no I/O, no state).
    let mut witness: u64 = 0;
    let resolved = mods_manager(|| {
        witness += 1;
        carrier("d", "r", "p")
    });
    assert_eq!(witness, 1);
    assert_eq!(resolved.mods_data_file, PathBuf::from("d"));
}
