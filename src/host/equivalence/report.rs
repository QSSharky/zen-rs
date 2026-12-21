// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The report TABLE formatter — the «scenario | port | source |
//! verdict» rows + the summary counts (the equivalence-report
//! artifact — `agent-docs/EQUIVALENCE.md`). Divergence rows ride
//! their detail (RECORDED, NOT fixed); unsupported rows name the
//! unwired port.

use super::{Row, Verdict};

/// Format the report table (the equivalence-report artifact —
/// the «scenario | port | source | verdict» rows + the summary
/// counts). The Divergence rows ride their detail (RECORDED, NOT
/// fixed).
#[must_use]
pub fn format_report(rows: &[Row]) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("| scenario | port | source | verdict |".to_string());
    lines.push("|---|---|---|---|".to_string());
    let mut matched = 0usize;
    let mut diverged = 0usize;
    let mut unsupported = 0usize;
    for row in rows {
        let verdict = match &row.verdict {
            Verdict::Match => {
                matched += 1;
                "match".to_string()
            }
            Verdict::Divergence { detail } => {
                diverged += 1;
                format!("divergence: {detail}")
            }
            Verdict::Unsupported { port } => {
                unsupported += 1;
                format!("unsupported wiring: {port}")
            }
        };
        lines.push(format!(
            "| {} | {} | {} | {} |",
            row.scenario, row.port, row.source, verdict
        ));
    }
    let summary = format!(
        "summary: match {matched}; divergence {diverged}; unsupported {unsupported}; total {}",
        rows.len()
    );
    let mut out = lines.join("\n");
    out.push('\n');
    out.push_str(&summary);
    out.push('\n');
    out
}
