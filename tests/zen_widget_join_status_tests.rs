// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{join_status, LazyLibraryUtils};
use std::cell::Cell;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

/// Build the carrier with the delegate under test.
fn utils(f: fn(&[&str]) -> String) -> LazyLibraryUtils {
    LazyLibraryUtils {
        join_download_status: f,
    }
}

/// Delegate stand-in: observes the slice through its return value
/// (`[part|part|...]`) and counts calls. Distinct code path from the
/// reference below.
fn carrier_join(parts: &[&str]) -> String {
    CALLS.with(|c| c.set(c.get() + 1));
    format!("[{}]", parts.join("|"))
}

/// Independent reference model: the forwarder contract as an explicit
/// loop-built projection of the slice. Distinct code path from the
/// unit.
fn reference_join(parts: &[&str]) -> String {
    let mut out = String::from("[");
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push('|');
        }
        out.push_str(part);
    }
    out.push(']');
    out
}

#[test]
fn unit_forwarder_passes_slice_verbatim() {
    // Observed contract (`ZenLibraryWidget.sys.mjs:595-597`): the rest
    // parameter is forwarded verbatim — the delegate observes exactly
    // the caller's slice, in order.
    assert_eq!(
        join_status(utils(carrier_join), &["1 GB", "of", "2 GB"]),
        "[1 GB|of|2 GB]"
    );
}

#[test]
fn unit_return_value_passes_through() {
    // The forwarder adds no transformation: the delegate's return is
    // the unit's return.
    fn marker(_: &[&str]) -> String {
        String::from("MARKER")
    }
    assert_eq!(join_status(utils(marker), &["a"]), "MARKER");
}

#[test]
fn edge_empty_slice_forwarded_as_empty() {
    // The empty slice is a valid rest-parameter state: forwarded as
    // empty, not rejected (no input domain is filtered at this
    // position — the delegate's `filter(Boolean)` is Q1391's business).
    assert_eq!(join_status(utils(carrier_join), &[]), "[]");
}

#[test]
fn edge_single_and_repeated_parts_preserve_order() {
    // Single part and repeated parts: order preserved, duplicates not
    // collapsed (no dedup at this position).
    assert_eq!(join_status(utils(carrier_join), &["x"]), "[x]");
    assert_eq!(
        join_status(utils(carrier_join), &["a", "a", "a"]),
        "[a|a|a]"
    );
}

#[test]
fn behavioral_equivalence_independent_reference() {
    // Over the slice-shape domain: empty, single, multiple, repeated,
    // long, empty-string part, non-ASCII — the unit equals the
    // independent reference model on every shape.
    let domain: &[&[&str]] = &[
        &[],
        &["only"],
        &["a", "b"],
        &["dup", "dup"],
        &["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8"],
        &["", "x", ""],
        &["привет", "ünïcödé"],
    ];
    for parts in domain {
        assert_eq!(
            join_status(utils(reference_join), parts),
            reference_join(parts),
            "mismatch for slice {parts:?}"
        );
    }
}

#[test]
fn security_inert_payloads_forwarded_without_interpretation() {
    // Inert payloads travel verbatim: the forwarder interprets nothing
    // (the type domain pins the surface — `&str` parts only).
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    assert_eq!(
        join_status(utils(carrier_join), &payloads),
        "[<script>alert(1)</script>|javascript:alert(1)|; rm -rf /]"
    );
}

#[test]
fn purity_one_delegate_call_per_invocation_no_state() {
    // Exactly one delegate call per unit invocation; repeated calls
    // with the same carrier give identical results (no hidden state —
    // the carrier is Copy, not consumed).
    CALLS.with(|c| c.set(0));
    let carrier = utils(carrier_join);
    let first = join_status(carrier, &["a", "b"]);
    let second = join_status(carrier, &["a", "b"]);
    assert_eq!(first, second);
    CALLS.with(|c| assert_eq!(c.get(), 2));
}
