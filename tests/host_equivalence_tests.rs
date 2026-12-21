// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 4 tests — the equivalence engine
// (src/host/equivalence.rs): the trace-driven port comparison.
// The engine witnesses live in the module itself (the inline
// match/divergence/read-delta/unsupported/report-shape tests);
// THIS bin witnesses the FIXTURE slice END-TO-END: the recorded
// traces load -> the wiring registry runs the folders ports ->
// every scenario MATCHES -> the report table covers every row.
// The oracle-source traces (the headless-Firefox recording — the
// decision-2 oracle role) join the same directory and the same
// registry in the later layer-4 batches.

use std::path::PathBuf;

use rewritten_rust::host::equivalence::{format_report, load_traces, run_all, Verdict};

/// The trace directory (the repo-relative harness location).
fn traces_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("harness")
        .join("traces")
}

#[test]
fn fixture_traces_all_match() {
    // The FIRST slice: ten scenarios (the folders family — depth
    // Q1135 x4 legs, normalize_group_items Q1169,
    // is_inside_collapsed_subfolder Q1192 x5 legs). Every fixture
    // MATCHES the pinned RUST observable (the INTEGRATION-23 e2e
    // witnesses are the fixture source — the divergence class
    // would mean the wiring drifted from the port semantics).
    let specs = load_traces(&traces_dir());
    assert_eq!(specs.len(), 10, "the first slice covers ten scenarios");
    let rows = run_all(&specs);
    let diverged: Vec<String> = rows
        .iter()
        .filter(|row| !matches!(row.verdict, Verdict::Match))
        .map(|row| format!("{}: {:?}", row.scenario, row.verdict))
        .collect();
    assert!(
        diverged.is_empty(),
        "every fixture scenario matches (drifted: {diverged:?})"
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
        report.contains("summary: match 10; divergence 0; unsupported 0; total 10"),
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
