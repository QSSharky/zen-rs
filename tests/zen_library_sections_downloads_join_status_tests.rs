// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#joinStatus()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:316`
// (Q1558 — size 3): the download-list-section status joiner —
// `return lazy.joinDownloadStatus(...parts);` — the variadic parts
// pass to the injected delegate VERBATIM (the delegate is its own
// queue unit Q1391). Citation: ZenLibraryDownloadsSection.mjs:316 —
// the queue row Q1558 (own line, exact, no range). Sibling
// (name-only — the B169 audit lesson): the widget-side
// byte-identical twin (Q1437 — twin-contrast pin below). Pins from
// probe b191_probe.js P1/AS/Purity (Node v24 host-language
// reimplementation; NOT original-code runs).
//
// NOTE: the carrier field is a plain `fn` pointer — the test
// closures are NON-CAPTURING (the fn-pointer coercion is the pin);
// call counting goes through a thread_local (each test runs in its
// own thread — fresh counter per test).
use rewritten_rust::zen::library::sections::downloads::{join_status, LazyDownloadsJoinStatus};
use std::cell::Cell;

thread_local! {
    static PORT_CALLS: Cell<usize> = Cell::new(0);
}

/// The IN-TEST reference — an independent passthrough model (the
/// answer is built HERE from the parts — the seam shape is the pin).
fn ref_join(parts: &[&str]) -> String {
    format!("J:{}", parts.join("|"))
}

fn counting_deps() -> LazyDownloadsJoinStatus {
    LazyDownloadsJoinStatus {
        join_download_status: |parts| {
            PORT_CALLS.with(|c| c.set(c.get() + 1));
            ref_join(parts)
        },
    }
}

#[test]
fn unit_parts_passthrough_verbatim() {
    // P1: the delegate receives the parts EXACTLY — no
    // transformation, no reordering, no filtering at this position
    // (the filter(Boolean) semantics belong to the DELEGATE,
    // Q1391). The answer ENCODES count + order + content — a
    // mangling at this position would change it (empty part, odd
    // characters and space included).
    let join = LazyDownloadsJoinStatus {
        join_download_status: |p| format!("N:{}|{}", p.len(), p.join("|")),
    };
    assert_eq!(join_status(join, &["s1", "s2"]), "N:2|s1|s2");
    assert_eq!(
        join_status(join, &["", "odd?\u{4e2d}", " "]),
        "N:3||odd?\u{4e2d}| "
    );
    assert_eq!(join_status(join, &[]), "N:0|");
}

#[test]
fn unit_empty_parts() {
    // P1: the EMPTY array passes through too (the delegate is still
    // called EXACTLY ONCE — no short-circuit at this position).
    PORT_CALLS.with(|c| c.set(0));
    let out = join_status(counting_deps(), &[]);
    assert_eq!(out, ref_join(&[]));
    assert_eq!(PORT_CALLS.with(|c| c.get()), 1);
}

#[test]
fn unit_single_part() {
    // P1: a single part passes through.
    let out = join_status(counting_deps(), &["only"]);
    assert_eq!(out, "J:only");
    assert_eq!(PORT_CALLS.with(|c| c.get()), 1);
}

#[test]
fn unit_seam_called_exactly_once() {
    // P1: EXACTLY ONE delegate call per invocation — regardless of
    // the parts count (the variadic shape collapses to ONE slice
    // hand-off).
    PORT_CALLS.with(|c| c.set(0));
    let _ = join_status(counting_deps(), &["a", "b", "c", "d", "e"]);
    assert_eq!(PORT_CALLS.with(|c| c.get()), 1);
}

#[test]
fn unit_answer_passthrough() {
    // The delegate's answer passes back VERBATIM (the port adds no
    // wrapping, no separator, no formatting).
    let join = LazyDownloadsJoinStatus {
        join_download_status: |_| "RAW-42".to_string(),
    };
    assert_eq!(join_status(join, &["x"]), "RAW-42");
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer + call count equal the IN-TEST reference's.
    PORT_CALLS.with(|c| c.set(0));
    let cases: Vec<Vec<&str>> = vec![vec!["a"], vec![], vec!["a", "b"], vec!["long-part-name"]];
    for parts in &cases {
        let port_out = join_status(counting_deps(), parts);
        assert_eq!(port_out, ref_join(parts));
    }
    assert_eq!(PORT_CALLS.with(|c| c.get()), cases.len());
}

#[test]
fn unit_family_twin_widget_identical() {
    // AS twin (probe): the widget-side byte-identical twin (Q1437 —
    // full-path sibling, the B174/B175 precedent) behaves
    // IDENTICALLY on the same parts (the twin distinctness is in
    // the POSITION, not the body).
    let widget = rewritten_rust::zen::library::widget::join_status(
        rewritten_rust::zen::library::widget::LazyLibraryUtils {
            join_download_status: |parts| format!("J:{}", parts.join("|")),
        },
        &["p1", "p2"],
    );
    let downloads = join_status(
        LazyDownloadsJoinStatus {
            join_download_status: |parts| format!("J:{}", parts.join("|")),
        },
        &["p1", "p2"],
    );
    assert_eq!(downloads, widget);
    assert_eq!(downloads, "J:p1|p2");
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer and the call count are exact
    // every round (the port holds no state).
    PORT_CALLS.with(|c| c.set(0));
    for i in 0..1000 {
        assert_eq!(join_status(counting_deps(), &["p"]), "J:p");
        assert_eq!(PORT_CALLS.with(|c| c.get()), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the parts slice to the
    // injected delegate — no other data path exists (the carrier
    // holds the delegate fn-pointer only). No DOM, no ambient FFI
    // beyond the injected seam, no panic.
    let out = join_status(counting_deps(), &["safe"]);
    assert_eq!(out, "J:safe");
}
