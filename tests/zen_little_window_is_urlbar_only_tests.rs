// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::little_window::is_urlbar_only;

/// Independent reference model: the getter is a pure read of the
/// field, so the reference is the input passed through a distinct
/// code path (a match, not identity-return).
fn reference_read(urlbar_only: bool) -> bool {
    match urlbar_only {
        true => true,
        false => false,
    }
}

#[test]
fn unit_both_field_values() {
    // The unit: the getter returns the field as-is, both values.
    assert!(is_urlbar_only(true));
    assert!(!is_urlbar_only(false));
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // The domain is the full boolean state space; the unit and the
    // match-based reference must agree on every value (the domain is
    // exhaustive here — two points, both checked).
    for state in [false, true] {
        assert_eq!(
            is_urlbar_only(state),
            reference_read(state),
            "state={state}"
        );
    }
}

#[test]
fn purity_repeatability_and_no_side_channel() {
    // Repeated reads agree — the getter has no hidden state, no
    // memoization, no write-through (the writers `:77`/`:582` are
    // elsewhere; reading never changes the field).
    for _ in 0..5 {
        assert!(is_urlbar_only(true));
        assert!(!is_urlbar_only(false));
    }
}

#[test]
fn edge_no_coercion_and_no_intermediate_state() {
    // The field is a boolean from birth (`#urlbarOnly = false`,
    // `:47`) — the port takes `bool`, so there is no falsy/truthy
    // coercion layer to test; the two boundary values are the whole
    // domain and both pass through unchanged.
    let initial: bool = false; // `:47`
    assert!(!is_urlbar_only(initial));
    let entered: bool = true; // `:77`
    assert!(is_urlbar_only(entered));
    let left: bool = false; // `:582`
    assert!(!is_urlbar_only(left));
}

#[test]
fn security_read_only_no_write_through() {
    // The getter is a read: the value is passed in, so the unit
    // cannot alias or mutate window state (compile-time pin: the
    // parameter is `bool` by value, no reference escapes). A probe
    // over many sequential reads shows no state accumulation.
    let mut observed_true = 0u32;
    let mut observed_false = 0u32;
    for i in 0..100u32 {
        if is_urlbar_only(i % 2 == 0) {
            observed_true += 1;
        } else {
            observed_false += 1;
        }
    }
    assert_eq!(observed_true, 50);
    assert_eq!(observed_false, 50);
}

#[test]
fn family_single_row_and_getter_shape_pin() {
    // Family pin: the queue holds exactly one row with the name
    // `isUrlbarOnly` (Q1762) — no sisters; the port is the canonical
    // position.
    // Shape pin: a property getter — no arguments beyond the state
    // read, no side effects, deterministic. Pinned by the call
    // signature itself (one `bool` in, one `bool` out) plus the
    // repeat-stability check.
    let state = true;
    let first = is_urlbar_only(state);
    let second = is_urlbar_only(state);
    assert_eq!(first, second);
    assert!(first);
}

#[test]
fn consumer_shape_external_readers() {
    // External consumers are the browser tests reading
    // `win.gZenLittleWindow.isUrlbarOnly`
    // (`browser_little_window_urlbar_only.js:16`/`:64`,
    // `browser_little_window_external_links.js:37`). Reproducing the
    // consumer's assertion shapes: the positive read, the negated
    // read, and the transition pair (true after `:77`, false after
    // `:582`).
    assert!(is_urlbar_only(true)); // "An empty window is only a URL bar"
    assert!(!is_urlbar_only(false)); // "Showing the page" / "ends its being only a URL bar"
}
