// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #badgeDownload()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:468` (Q1485 — size 6):
// `return (this.#downloads.findLast(download =>
// this.#isPending(download)) ?? this.#downloads.at(-1));` — PURE
// array logic. Citation: ZenLibraryWidget.sys.mjs:468 — the queue
// row Q1485 (own line, exact, no range). Pins from probe b208_probe.
// js P2 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::badge_download;

/// The IN-TEST reference — an independent findLast ?? at(-1) model.
fn ref_badge(handles: &[u64], pending_at: Option<usize>) -> Option<u64> {
    // JS: findLast(isPending) ?? at(-1)
    if let Some(index) = pending_at {
        return handles.get(index).copied();
    }
    handles.last().copied()
}

#[test]
fn unit_last_pending_wins() {
    // P2: exactly ONE pending handle — it wins (findLast hit).
    assert_eq!(badge_download(&[10, 20, 30, 40], |h| h == 30), Some(30));
}

#[test]
fn unit_two_pending_takes_the_later() {
    // P2 findLast semantics: TWO pending handles — the LATER one
    // (array order) wins (the scan starts from the END).
    assert_eq!(
        badge_download(&[10, 20, 30, 40], |h| h == 20 || h == 40),
        Some(40)
    );
}

#[test]
fn unit_none_pending_falls_back_to_last() {
    // P2 ?? leg: NO pending handle — at(-1) (the LAST element).
    assert_eq!(badge_download(&[10, 20, 30, 40], |_| false), Some(40));
}

#[test]
fn unit_empty_list_null() {
    // P2: the EMPTY list — findLast finds nothing AND at(-1) is
    // undefined — the ?? chain ends at None.
    assert_eq!(badge_download(&[], |_| false), None);
}

#[test]
fn unit_first_pending_not_chosen() {
    // The witness that the port uses findLast (NOT find): the
    // FIRST pending handle is SKIPPED in favour of the later one.
    assert_eq!(badge_download(&[7, 8, 9], |h| h == 7 || h == 9), Some(9));
    assert_eq!(badge_download(&[7, 8, 9], |h| h == 7 || h == 8), Some(8));
}

#[test]
fn unit_single_element_both_legs_agree() {
    // The single-element list: pending OR fallback — the same
    // handle either way.
    assert_eq!(badge_download(&[5], |_| true), Some(5));
    assert_eq!(badge_download(&[5], |_| false), Some(5));
}

#[test]
fn unit_predicate_scan_order_from_end() {
    // The order witness: the predicate sees the handles from the
    // END (the findLast scan direction — the counter records the
    // FIRST hit, which must be the LAST pending in array order).
    let first_seen = std::cell::Cell::new(0u64);
    let out = badge_download(&[1, 2, 3], |h| {
        if first_seen.get() == 0 {
            first_seen.set(h);
        }
        h == 2
    });
    assert_eq!(out, Some(2));
    assert_eq!(first_seen.get(), 3); // the scan STARTED at the last
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme handle passes through both legs.
    assert_eq!(badge_download(&[u64::MAX], |_| true), Some(u64::MAX));
    assert_eq!(badge_download(&[1, u64::MAX], |_| false), Some(u64::MAX));
}

#[test]
fn family_pair_option_return_shape() {
    // Family pin: the Option<u64> return family — the B205
    // top_browsing_context port forwards the resolved Option (the
    // ?? null fallback); THIS port computes the Option PORT-side
    // (findLast ?? at(-1) — witness: both answer None on their
    // empty/absent cases and Some(handle) otherwise).
    assert_eq!(
        rewritten_rust::zen::common::top_browsing_context(|| None),
        None
    );
    assert_eq!(badge_download(&[], |_| false), None);
    assert_eq!(
        rewritten_rust::zen::common::top_browsing_context(|| Some(3)),
        Some(3)
    );
    assert_eq!(badge_download(&[3], |_| false), Some(3));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every list shape + pending position matches
    // the independent reference — stable answers, no drift.
    for i in 0..1000 {
        let len = i % 5;
        let handles: Vec<u64> = (0..len).map(|k| (k as u64) * 10).collect();
        let pending_at = if len > 1 { Some(i % len) } else { None };
        let expect = ref_badge(&handles, pending_at);
        let actual = match pending_at {
            Some(index) => badge_download(&handles, |h| h == handles[index]),
            None => badge_download(&handles, |_| false),
        };
        assert_eq!(actual, expect, "case {i}");
    }
}
