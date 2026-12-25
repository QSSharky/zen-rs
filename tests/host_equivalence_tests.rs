// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 4 tests — the equivalence engine
// (src/host/equivalence/ — the INTEGRATION-29 subtree): the
// trace-driven port comparison. The engine witnesses live in
// the subtree modules (the dispatch + report-shape tests in
// mod.rs, the wiring witnesses ride the wirings modules);
// THIS bin witnesses the RECORDED slice END-TO-END: the traces
// load -> the wiring registry runs the recorded ports -> every
// scenario MATCHES -> the report table covers every row. The
// slice mixes BOTH sources: the hand-fixture witnesses and the
// ORACLE recordings (the headless-Firefox recording,
// harness/record/).

use std::path::PathBuf;

use rewritten_rust::host::equivalence::{format_report, load_traces, run_all, Verdict};

/// The trace directory (the repo-relative harness location).
fn traces_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("harness")
        .join("traces")
}

#[test]
fn recorded_traces_all_match() {
    // The recorded slice covers EVERY scenario under
    // harness/traces/ (the hand-fixture witnesses AND the oracle
    // recordings — the slice-growth chronicle rides agent-docs/
    // INTEGRATION.md, the canonical record). This bin pins the
    // END-TO-END shape: the traces load -> the registry runs ->
    // every scenario MATCHES.
    let specs = load_traces(&traces_dir());
    assert_eq!(
        specs.len(),
        4744,
        "the recorded slice covers four thousand seven hundred forty-four scenarios"
    );
    let rows = run_all(&specs);
    let diverged: Vec<String> = rows
        .iter()
        .filter(|row| !matches!(row.verdict, Verdict::Match))
        .map(|row| format!("{}: {:?}", row.scenario, row.verdict))
        .collect();
    assert!(
        diverged.is_empty(),
        "every recorded scenario matches (drifted: {diverged:?})"
    );
}

#[test]
fn report_covers_every_scenario() {
    // The report table: one row per scenario + the summary
    // counts (the equivalence-report artifact shape —
    // agent-docs/EQUIVALENCE.md rides the same table).
    let specs = load_traces(&traces_dir());
    let rows = run_all(&specs);
    let report = format_report(&rows);
    assert!(
        report.contains("summary: match 4744; divergence 0; unsupported 0; total 4744"),
        "the summary counts: {report}"
    );
    for spec in &specs {
        assert!(
            report.contains(&format!("| {} |", spec.scenario)),
            "the row for the scenario {}",
            spec.scenario
        );
    }
}
