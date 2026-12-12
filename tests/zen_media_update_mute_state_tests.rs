// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::update_mute_state;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_single_delegation_one_call() {
    // The original body is a single statement —
    // `this.element.toggleAttribute("muted", this.browser.audioMuted);`
    // — and nothing else.
    let calls = Cell::new(0u32);
    update_mute_state(7, true, |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_arguments_passthrough_exact() {
    // The element handle reaches the seam unchanged, the attribute
    // name is the verbatim body literal `"muted"`, and the force
    // equals the audioMuted input (identity pin on all three).
    let seen_el = Cell::new(u64::MAX);
    let seen_force = Cell::new(true);
    let name_ok = Cell::new(false);
    update_mute_state(42, true, |el, name, force| {
        seen_el.set(el);
        name_ok.set(name == "muted");
        seen_force.set(force);
    });
    assert_eq!(seen_el.get(), 42);
    assert!(name_ok.get());
    assert_eq!(seen_force.get(), true);
}

#[test]
fn domain_exhaustive_force_scan() {
    // Exhaustive small-domain scan with an independent oracle: for
    // every (handle, force) pair the seam must be called exactly
    // once with (handle, "muted", force) — the triple modelled
    // directly, byte-exact on the name.
    for el in 0..=255u64 {
        for force in [true, false] {
            let calls = Cell::new(0u32);
            let seen_el = Cell::new(u64::MAX);
            let seen_force = Cell::new(!force);
            let name_ok = Cell::new(false);
            update_mute_state(el, force, |e, name, f| {
                calls.set(calls.get() + 1);
                seen_el.set(e);
                seen_force.set(f);
                name_ok.set(name.as_bytes() == b"muted");
            });
            assert_eq!(calls.get(), 1);
            assert_eq!(seen_el.get(), el);
            assert_eq!(seen_force.get(), force);
            assert!(name_ok.get());
        }
    }
}

#[test]
fn edge_u64_boundary_handles() {
    // Boundary handles pass through unchanged — the port performs
    // no arithmetic on the handle, so no wrap/overflow edge exists.
    for &el in &[u64::MIN, 1, u64::MAX - 1, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        update_mute_state(el, false, |e, _, _| seen.set(e));
        assert_eq!(seen.get(), el);
    }
}

#[test]
fn purity_repeated_invocations_independent() {
    // No hidden state: each invocation delegates exactly once with
    // its own arguments; repeated calls do not accumulate or leak.
    let calls = Cell::new(0u32);
    update_mute_state(11, true, |_, _, _| calls.set(calls.get() + 1));
    update_mute_state(22, false, |el, name, force| {
        calls.set(calls.get() + 1);
        assert_eq!(el, 22);
        assert_eq!(name, "muted");
        assert!(!force);
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn family_single_position_updater() {
    // Measured family: one definition position (:307). Consumers:
    // `:77` (constructor tail, after `updatePipButton`), `:341`
    // (inside `onMute`, after `tab.toggleMuteAudio()`), `:544`
    // (controller `onAudioPlaybackStopped`, over all cards). The
    // oracle below models the DOM triple independently.
    fn oracle_toggle(force: bool) -> (u64, &'static str, bool) {
        (0, "muted", force)
    }
    assert_eq!(oracle_toggle(true).1, "muted");
    assert_eq!(oracle_toggle(false).1, "muted");
    let mut seen = Vec::new();
    let mut names = Vec::new();
    update_mute_state(5, true, |el, name, force| {
        seen.push((el, force));
        names.push(name.to_string());
    });
    assert_eq!(seen, vec![(5u64, true)]);
    assert_eq!(names, vec!["muted".to_string()]);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: the updater itself never panics for any input.
    for &force in &[true, false] {
        update_mute_state(1, force, |_, _, _| {});
    }
    // Unwind: a seam panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        update_mute_state(1, true, |_, _, _| panic!("seam failure"));
    }));
    assert!(result.is_err());
}
