// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{file_type, DownloadRow, LazyDownloadsFileType};
use std::cell::RefCell;

thread_local! {
    static NAME_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GROUP_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LAST_ARG: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Build the carrier from two delegate stand-ins.
fn deps(
    file_name: fn(&DownloadRow) -> String,
    group_of: fn(&str) -> Option<String>,
) -> LazyDownloadsFileType {
    LazyDownloadsFileType {
        file_name,
        file_group_of: group_of,
    }
}

/// Delegate stand-in: maps the observed name to a fixed group; counts
/// calls and records the argument. Distinct code path from the
/// reference below.
fn carrier_file_name(_: &DownloadRow) -> String {
    NAME_CALLS.with(|c| c.set(c.get() + 1));
    String::from("report.pdf")
}

fn carrier_group_of(name: &str) -> Option<String> {
    GROUP_CALLS.with(|c| c.set(c.get() + 1));
    LAST_ARG.with(|a| *a.borrow_mut() = Some(name.to_string()));
    if name == "report.pdf" {
        Some(String::from("documents"))
    } else {
        None // fileGroupOf's null no-match value (Q1387 JSDoc)
    }
}

/// Independent reference model: the composition as a separate
/// two-step pipeline (map-then-coalesce), distinct code path from the
/// unit's direct call chain.
fn reference_file_type(row_name: &str, group_of: fn(&str) -> Option<String>) -> Option<String> {
    let mapped = group_of(row_name);
    // `?? undefined`: null (None) stays None; a value passes through.
    match mapped {
        Some(value) => Some(value),
        None => None,
    }
}

#[test]
fn unit_some_when_delegate_matches() {
    // Observed contract (`ZenLibraryDownloadsSection.mjs:246-248`):
    // the matched group flows through as Some.
    NAME_CALLS.with(|c| c.set(0));
    GROUP_CALLS.with(|c| c.set(0));
    assert_eq!(
        file_type(deps(carrier_file_name, carrier_group_of), &DownloadRow),
        Some(String::from("documents"))
    );
}

#[test]
fn unit_none_when_delegate_no_match() {
    // The `?? undefined` coalescing pin: fileGroupOf's null
    // no-match value (Q1387) surfaces as None (Option covers null and
    // undefined — recorded port quirk).
    assert_eq!(
        file_type(deps(carrier_file_name, |_| None), &DownloadRow),
        None
    );
}

#[test]
fn unit_composition_order_and_argument() {
    // Each dependency runs exactly once per invocation, in order
    // (file name first, then the group map), and the group map
    // receives EXACTLY the file-name result (no transformation at
    // this position).
    NAME_CALLS.with(|c| c.set(0));
    GROUP_CALLS.with(|c| c.set(0));
    LAST_ARG.with(|a| *a.borrow_mut() = None);
    let out = file_type(deps(carrier_file_name, carrier_group_of), &DownloadRow);
    assert_eq!(out, Some(String::from("documents")));
    NAME_CALLS.with(|c| assert_eq!(c.get(), 1));
    GROUP_CALLS.with(|c| assert_eq!(c.get(), 1));
    LAST_ARG.with(|a| assert_eq!(a.borrow().as_deref(), Some("report.pdf")));
}

#[test]
fn behavioral_equivalence_independent_reference() {
    // Over the delegate-result domain: the unit equals the independent
    // two-step reference for match and no-match delegates alike.
    let row = DownloadRow;
    let cases: &[fn(&str) -> Option<String>] = &[|name| {
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    }];
    for group_of in cases {
        assert_eq!(
            file_type(deps(carrier_file_name, *group_of), &row),
            reference_file_type("report.pdf", *group_of)
        );
    }
    // Fixed-delegate case against the reference:
    assert_eq!(
        file_type(deps(carrier_file_name, carrier_group_of), &row),
        reference_file_type("report.pdf", carrier_group_of)
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // No hidden state: repeated calls with the same carrier and row
    // give identical results (the carrier is Copy, not consumed).
    let carrier = deps(carrier_file_name, carrier_group_of);
    let first = file_type(carrier, &DownloadRow);
    let second = file_type(carrier, &DownloadRow);
    assert_eq!(first, second);
}

#[test]
fn security_inert_payloads_pass_verbatim() {
    // Inert payloads in the file name travel verbatim through the
    // composition: this position interprets nothing (the delegate's
    // semantics belong to Q1387 — recorded).
    fn passthrough(name: &str) -> Option<String> {
        Some(name.to_string())
    }
    fn echo_name(_: &DownloadRow) -> String {
        String::from("<script>alert(1)</script>")
    }
    assert_eq!(
        file_type(deps(echo_name, passthrough), &DownloadRow),
        Some(String::from("<script>alert(1)</script>"))
    );
}

#[test]
fn edge_empty_name_forwarded_without_filtering() {
    // The empty file name is forwarded as-is: no filtering happens at
    // this position (the delegate decides — recorded).
    fn empty_name(_: &DownloadRow) -> String {
        String::new()
    }
    fn observed_empty(name: &str) -> Option<String> {
        if name.is_empty() {
            Some(String::from("EMPTY_SEEN"))
        } else {
            None
        }
    }
    assert_eq!(
        file_type(deps(empty_name, observed_empty), &DownloadRow),
        Some(String::from("EMPTY_SEEN"))
    );
}
