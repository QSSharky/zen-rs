// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{fetch_items, LiveFolderProviderError};

#[test]
fn unit_always_errs_with_the_verbatim_message() {
    // The unit: the abstract base stub has no return path — every call
    // yields the Err side carrying the observed message verbatim.
    let result = fetch_items();
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert_eq!(error.message(), "Unimplemented");
    assert_eq!(error, LiveFolderProviderError);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the position has no input domain — every
    // call in every sequence yields Err. The reference is the expectation
    // itself (Err on every iteration — a plain predicate path distinct
    // from the unit's error construction); the domain sample is the
    // repetition count.
    for invocations in 0..8usize {
        for _ in 0..invocations {
            assert!(fetch_items().is_err());
        }
    }
    // The Ok side is unreachable: a match over the result never yields it.
    match fetch_items() {
        Ok(()) => panic!("unreachable at the base stub position"),
        Err(_) => {}
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated calls agree exactly — the stub reads no state and keeps
    // no hidden state; the error is a zero-sized constant type.
    for _ in 0..5 {
        let first = fetch_items();
        let second = fetch_items();
        assert_eq!(first, second);
        assert_eq!(first.unwrap_err().message(), "Unimplemented");
        assert_eq!(second.unwrap_err().message(), "Unimplemented");
    }
}

#[test]
fn edge_message_constant_verbatim_and_error_is_bare() {
    // The boundary pins: the message constant is the verbatim JS string
    // (`:22`: "Unimplemented" — 13 bytes), and the error carries no
    // payload beyond the message (the JS Error here has only the message).
    let error = LiveFolderProviderError;
    assert_eq!(error.message(), "Unimplemented");
    assert_eq!(error.message().len(), 13);
    // The error type is zero-sized — no hidden fields.
    assert_eq!(std::mem::size_of::<LiveFolderProviderError>(), 0);
}

#[test]
fn security_no_side_effects_before_the_throw() {
    // The original body is the throw and nothing else — no statement can
    // run before it, so no observable effect can precede the Err. The
    // port matches: no arguments in, no carrier to touch, a Copy error
    // out. Probe: 20 calls, every one Err, nothing else observable.
    let mut err_count = 0usize;
    for _ in 0..20 {
        if fetch_items().is_err() {
            err_count += 1;
        }
    }
    assert_eq!(err_count, 20);
}

#[test]
fn family_canonical_plus_two_sisters_pin() {
    // Family pin: the queue holds exactly three rows with the name
    // `fetchItems` — Q1794 (the canonical head, this position), Q1842
    // (GithubLiveFolder.sys.mjs:33) and Q1850 (RssLiveFolder.sys.mjs:29).
    // Porting the canonical flips all three by name (DONE = name,
    // equivalence NOT checked — recorded semantics); the sisters are the
    // concrete async fetchers, recorded in FINDINGS, not fabricated
    // here: the base position's contract is the unconditional Err.
    assert!(fetch_items().is_err());
    // The contract is singular: there is no input that turns it into Ok.
    for _ in 0..3 {
        assert!(fetch_items().is_err());
    }
}

#[test]
fn consumer_shape_the_empty_catch_swallows_the_err() {
    // Consumer pin: the sole in-file caller awaits inside try with an
    // empty catch (`:74-83`) and returns null (`:83`) when the call
    // throws. Reproducing the consumer's shape over the port: the Err
    // path is caught consumer-side and mapped to the null equivalent —
    // the fallback lives in the consumer, never inside the port
    // (not fabricated here).
    fn consumer_probe() -> Option<()> {
        match fetch_items() {
            Ok(items) => Some(items),
            Err(_) => None, // the `catch {}` equivalent
        }
    }
    assert!(consumer_probe().is_none());
}
