// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::teardown_for_each;

/// Independent test reference for the tearDown pool iteration
/// (ZenZapOverlayChild.sys.mjs:238-240): Array#forEach visits every index
/// of the dense push-built pool (`:83`) exactly once, in ascending order.
fn reference_teardown_for_each(pool_len: usize) -> Vec<usize> {
    (0..pool_len).collect()
}

#[test]
fn unit_teardowns_every_member_in_order() {
    // ZenZapOverlayChild.sys.mjs:238-240 (Q0660): the callback
    // `dissolve => { dissolve.tearDown(); }` runs for each pool member.
    let mut seen: Vec<usize> = Vec::new();
    teardown_for_each(3, |index| seen.push(index));
    assert_eq!(seen, vec![0, 1, 2]);
    assert_eq!(seen, reference_teardown_for_each(3));
}

#[test]
fn edge_empty_pool_zero_calls() {
    // ZenZapOverlayChild.sys.mjs:22 `#dissolveEffectPool = []`: the pool
    // starts empty and tearDown can run before any effect was pushed
    // (`:83`); zero members means zero callback invocations.
    let mut calls = 0usize;
    teardown_for_each(0, |_| calls += 1);
    assert_eq!(calls, 0);
    // Single member: exactly one invocation at index 0.
    let mut seen: Vec<usize> = Vec::new();
    teardown_for_each(1, |index| seen.push(index));
    assert_eq!(seen, vec![0]);
}

#[test]
fn unit_call_sequence_matches_foreach_visitation() {
    // ZenZapOverlayChild.sys.mjs:238-240: forEach visitation order is
    // ascending index; every index appears exactly once.
    for pool_len in [2usize, 5, 17] {
        let mut seen: Vec<usize> = Vec::new();
        teardown_for_each(pool_len, |index| seen.push(index));
        assert_eq!(seen, reference_teardown_for_each(pool_len));
        let mut sorted = seen.clone();
        sorted.sort_unstable();
        assert_eq!(seen, sorted);
        assert_eq!(seen.len(), pool_len);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // ZenZapOverlayChild.sys.mjs:238-240 length corpus 0..=64 parity.
    for pool_len in 0..=64usize {
        let mut seen: Vec<usize> = Vec::new();
        teardown_for_each(pool_len, |index| seen.push(index));
        assert_eq!(
            seen,
            reference_teardown_for_each(pool_len),
            "mismatch for pool_len {pool_len}"
        );
    }
}

#[test]
fn edge_large_pool_no_cap_no_counter() {
    // Contrast with the admission-rule sibling `for_each` (handleZap
    // `:125-133`: counter vs pool-size cap, early port): the tearDown
    // iteration has no cap — a large pool still visits every index.
    let pool_len = 100_000usize;
    let mut count = 0usize;
    let mut last = usize::MAX;
    teardown_for_each(pool_len, |index| {
        count += 1;
        last = index;
    });
    assert_eq!(count, pool_len);
    assert_eq!(last, pool_len - 1);
}

#[test]
fn security_pure_counting_domain_no_panic() {
    // ZenZapOverlayChild.sys.mjs:238-240: the port's domain is usize plus
    // a recording callback — no string, no DOM, no registry; the callback
    // observes indices only, so no injection surface exists and no panic
    // path is reachable inside the port itself.
    let mut total = 0usize;
    teardown_for_each(8, |index| total = total.wrapping_add(index));
    assert_eq!(total, (0..8).sum::<usize>());
    // Repetition stability: fresh collectors, identical sequences.
    for _ in 0..3 {
        let mut seen: Vec<usize> = Vec::new();
        teardown_for_each(4, |index| seen.push(index));
        assert_eq!(seen, vec![0, 1, 2, 3]);
    }
}

#[test]
fn family_sister_pin_dense_pool_assumption() {
    // ZenZapOverlayChild.sys.mjs:83: the pool is built exclusively by
    // `push`, hence dense — the JS forEach hole-skipping semantics are not
    // representable (recorded in FINDINGS, not modeled). The port pins the
    // dense-array contract: count == pool_len for every length.
    for pool_len in [0usize, 1, 3, 100] {
        let mut count = 0usize;
        teardown_for_each(pool_len, |_| count += 1);
        assert_eq!(count, pool_len, "dense contract broken at {pool_len}");
    }
}
