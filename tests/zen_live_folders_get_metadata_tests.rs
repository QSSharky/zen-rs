// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{get_metadata, LiveFolderProviderError};

#[test]
fn unit_always_errs_with_the_verbatim_message() {
    // The unit: the abstract base stub has no return path — every call
    // yields the Err side carrying the observed message verbatim.
    let result = get_metadata();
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
            assert!(get_metadata().is_err());
        }
    }
    // The Ok side is unreachable: a match over the result never yields it.
    match get_metadata() {
        Ok(()) => panic!("unreachable at the base stub position"),
        Err(_) => {}
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated calls agree exactly — the stub reads no state and keeps
    // no hidden state; the error is a zero-sized constant type.
    for _ in 0..5 {
        let first = get_metadata();
        let second = get_metadata();
        assert_eq!(first, second);
        assert_eq!(first.unwrap_err().message(), "Unimplemented");
        assert_eq!(second.unwrap_err().message(), "Unimplemented");
    }
}

#[test]
fn edge_message_constant_verbatim_and_error_is_bare() {
    // The boundary pins: the message constant is the verbatim JS string
    // (`:26`: "Unimplemented" — 13 bytes), and the error carries no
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
        if get_metadata().is_err() {
            err_count += 1;
        }
    }
    assert_eq!(err_count, 20);
}

#[test]
fn family_static_instance_split_pin() {
    // Family pin: the queue holds exactly three rows with the name
    // `getMetadata` — Q1795 (the canonical head, the base instance stub,
    // this position), Q1856 (the Rss static form,
    // `RssLiveFolder.sys.mjs:186`) and Q1858 (the Rss instance method,
    // `:268-272`, delegating to the static). Porting the canonical flips
    // all three by name (DONE = name, equivalence NOT checked — recorded
    // semantics). The static's `(url, window)` signature belongs to
    // Q1856 and is recorded, not ported; the manager consumes the static
    // shape (`ZenLiveFoldersManager.sys.mjs:267`, inside `case "rss"`).
    // The base position's contract is the unconditional Err.
    assert!(get_metadata().is_err());
    // The contract is singular: there is no input that turns it into Ok.
    for _ in 0..3 {
        assert!(get_metadata().is_err());
    }
}

#[test]
fn consumer_shape_no_direct_caller_and_verbatim_passthrough() {
    // Consumer observation: the scoped grep found no direct `src/` caller
    // of the base instance stub — the instance contract is exercised
    // through the subclasses (recorded). A caller that catches the throw
    // (the JS shape) receives the Err side; the message passes through
    // the caller boundary verbatim — the consumer-side mapping is
    // reproduced here as a probe, never fabricated inside the port.
    let message = match get_metadata() {
        Ok(()) => "unreachable at the base stub position",
        Err(error) => error.message(),
    };
    assert_eq!(message, "Unimplemented");
}
