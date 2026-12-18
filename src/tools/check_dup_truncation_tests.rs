/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room Rust rewrite; no original code copied.

//! Regression pin for the `similar_functions` truncation fix (B249 script
//! re-check, user decision 2026-12-18). The old approved FIX partitioned every
//! hit with `other_can == can` to the FRONT regardless of tag, then truncated
//! to the 20-cap. When an input name had >= 20 exact occurrences, a DUP/NOOP
//! hit with a DIFFERENT canonical name (which Python keeps, because it sorts by
//! tag rank first) was displaced and dropped — so `--check-function` returned 0
//! where Python returns 1 (the gate silently missed a duplicate).
//!
//! The fix makes the exact-first refinement TAG-AWARE: DUP/NOOP (tag_rank 0/1)
//! always sort ahead of SIMILAR, so the gate's signal can never be truncated
//! away by exact SIMILAR hits. Exact-first still applies WITHIN a tag class.
//!
//! Lives in a `_tests.rs` sibling (excluded from the audit self-scan, the
//! zen/sync convention). No `unwrap`/`expect`/`panic!`/`assert!` by project
//! rule: failures are returned as `Err(String)`.

use super::{similar_functions, CheckIndex, Occurrence, LIMIT};

/// Build a synthetic index: `exact` occurrences sharing the input canonical
/// name plus `extra` occurrences with a distinct canonical name.
fn index_with(exact: usize, extra_can: &str) -> CheckIndex {
    let can = "apply_ordering";
    let mut occurrences: Vec<Occurrence> = Vec::new();
    for i in 0..exact {
        occurrences.push(Occurrence {
            can: can.to_string(),
            raw: "applyOrdering".to_string(),
            line: i + 1,
            kind: "rust-fn",
            rel: format!("src/mod{i}.rs"),
        });
    }
    occurrences.push(Occurrence {
        can: extra_can.to_string(),
        raw: extra_can.to_string(),
        line: 9999,
        kind: "rust-fn",
        rel: "src/extra.rs".to_string(),
    });
    CheckIndex {
        occurrences,
        dups: Vec::new(),
    }
}

/// 22 exact occurrences (> the 20-cap) fill the truncation budget; a NOOP hit
/// with a different canonical name MUST still survive so the gate verdict
/// (exit 1) matches Python.
#[test]
fn truncation_keeps_noop_when_exact_hits_exceed_cap() -> Result<(), String> {
    let index = index_with(22, "apply_ordering_noop");
    let hits = similar_functions("apply_ordering", &index, LIMIT).map_err(|e| e.to_string())?;
    if !hits.iter().any(|h| h.tag == "NOOP") {
        return Err("NOOP hit was truncated by exact SIMILAR hits (exit-code bug)".to_string());
    }
    // The exact-first refinement must still hold WITHIN the SIMILAR class:
    // every retained SIMILAR hit is an exact match (other_can == can).
    for h in hits.iter().filter(|h| h.tag == "SIMILAR") {
        if h.other_can != "apply_ordering" {
            return Err(format!(
                "non-exact SIMILAR hit sorted ahead of exact: {}",
                h.other_can
            ));
        }
    }
    Ok(())
}

/// A DUP-style signal with a different canonical name must also survive the
/// cap. Modelled with a NOOP alias (the gate treats DUP and NOOP alike for the
/// exit code); the exact occurrences again exceed the cap.
#[test]
fn truncation_keeps_gate_signal_under_exact_flood() -> Result<(), String> {
    let index = index_with(30, "apply_ordering_domless");
    let hits = similar_functions("apply_ordering", &index, LIMIT).map_err(|e| e.to_string())?;
    // "apply_ordering_domless" matches the domless no-op pattern -> NOOP tag,
    // and it is "similar" via the underscore-prefix rule.
    if !hits.iter().any(|h| h.tag == "NOOP") {
        return Err("gate signal (NOOP) truncated under an exact flood".to_string());
    }
    if hits.len() > LIMIT {
        return Err(format!("hits exceed the cap: {}", hits.len()));
    }
    Ok(())
}
