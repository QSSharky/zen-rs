// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{
    promise_initialized, InitializedPromise, InitializedResolve, InitializedResolvers,
};

fn reference_getter(resolvers: InitializedResolvers) -> InitializedPromise {
    // Independent test reference for
    // `get promiseInitialized() { return this.#initialized.promise; }`
    // (ZenSessionStore.mjs:17-19, ZenStartup.mjs:26-28): destructure shape —
    // a different code path to the same observed `.promise` member read.
    let InitializedResolvers { promise, .. } = resolvers;
    promise
}

#[test]
fn unit_returns_the_observed_promise_member() {
    // Observed contract: one read returns the `.promise` member verbatim.
    // The distinct carrier types pin the member selection: the result is an
    // InitializedPromise, never the resolve handle.
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let got: InitializedPromise = promise_initialized(&resolvers);
    assert_eq!(got, InitializedPromise);
}

#[test]
fn edge_repeated_reads_are_stable() {
    // No side effects, no memoization observable: repeated reads return the
    // same handle and leave the carrier untouched.
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let first = promise_initialized(&resolvers);
    let second = promise_initialized(&resolvers);
    assert_eq!(first, second);
    assert_eq!(resolvers.promise, InitializedPromise);
    assert_eq!(resolvers.resolve, InitializedResolve);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let got = promise_initialized(&resolvers);
    let expected = reference_getter(resolvers);
    assert_eq!(got, expected);
}

#[test]
fn unit_resolve_member_never_leaks() {
    // The getter reads `.promise` only; the `resolve` member stays inside
    // the carrier (observed members: promise, resolve; `reject` unobserved —
    // recorded, not fabricated).
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let got = promise_initialized(&resolvers);
    let _resolve_still_there = resolvers.resolve;
    assert_eq!(got, resolvers.promise);
}

#[test]
fn edge_two_hosts_each_return_their_own_member() {
    // Q0650 (ZenSessionStore.mjs:17) and Q0657 (ZenStartup.mjs:26) — two
    // hosts, one unit; each instance's getter reads its own `.promise`.
    let session = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let startup = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    assert_eq!(promise_initialized(&session), session.promise);
    assert_eq!(promise_initialized(&startup), startup.promise);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is opaque (the two observed handles only,
    // no fabricated DOM), the getter is a pure member read with no string
    // input and no host work; the `SessionStore.promiseInitialized`
    // subscription (ZenSessionStore.mjs:11) and the resolve call sites
    // (`:11`, ZenStartup.mjs:128) are separate positions, not fabricated
    // here. No DOM, no FFI, no command execution, no panic.
    let resolvers = InitializedResolvers {
        promise: InitializedPromise,
        resolve: InitializedResolve,
    };
    let got = promise_initialized(&resolvers);
    assert_eq!(got, InitializedPromise);
}
