// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
//! The unified `verify-all` pipeline: one process, one root resolution,
//! running the three verification gates in gate order:
//!
//! 1. `compare-progress` — the read-only name-based progress report (Python
//!    exits 0 unconditionally on success; verified against the original);
//! 2. `audit-functions` — extraction + consistency assertions + queue
//!    regeneration (the only writing step);
//! 3. `check-duplicates` — the full read-only duplicate/no-op/similar gate,
//!    LAST: it runs after the queue was regenerated so it validates the
//!    final doc state (the `Total duplicates=0` gate rule).
//!
//! There is no Python equivalent of this command (the three Python gates were
//! separate script invocations); it is an additive convenience that reuses the
//! exact same entry points, so every output contract and exit code below is
//! the one the individual tools already guarantee. Per-tool scans remain
//! per-tool (the three tools' file filters differ and are not shareable);
//! this matches the Python gates' separate invocations, honestly recorded.
//!
//! CLI: `verify-all [--root PATH]`. `--root` overrides the repository root
//! for ALL THREE steps (additive extension; with no `--root` the root is
//! discovered by walk-up from the executable with a cwd fallback, identical
//! to the standalone tools).
//!
//! Root handling (documented): the compare step receives absolute
//! `<root>/src` and `<root>/rewritten-rust/src` (the Python tool's
//! cwd-relative defaults resolve to the same trees when run from the repo
//! root, and its report prints no paths, so the output is identical); the
//! audit step receives the repo root; the duplicate step receives
//! `<root>/rewritten-rust` so its `[DUP] name rel:line` lines carry exactly
//! the Python tool's root-relative paths.
//!
//! Failure semantics: fail-fast — the first step returning a non-zero exit
//! code ends the pipeline with that code (Usage errors exit 2 via the
//! dispatcher; assertion/duplicate failures exit 1). Step markers go to
//! stderr so each tool's stdout contract stays byte-clean.

use super::audit_functions::run_audit_functions;
use super::check_duplicates::{resolve_path_arg, run_check_duplicates};
use super::compare_progress::run_compare_progress;
use super::{print_err, resolve_repo_root, ToolError, ToolResult};

/// Parse `--root PATH` (the only option); anything else is a usage error.
fn parse_root(argv: &[String]) -> ToolResult<Option<String>> {
    let mut root: Option<String> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--root" => {
                let value = argv
                    .get(i + 1)
                    .cloned()
                    .ok_or_else(|| ToolError::Usage("--root requires a value".to_string()))?;
                root = Some(value);
                i += 2;
            }
            other => {
                return Err(ToolError::Usage(format!(
                    "verify-all takes no arguments (got `{other}`); options: --root PATH"
                )));
            }
        }
    }
    Ok(root)
}

/// Run the unified pipeline (dispatcher entry). Returns the pipeline exit
/// code: 0 when all three gates pass; the first non-zero code ends the
/// pipeline (1 on a duplicate/assertion failure); usage errors exit 2 via
/// the dispatcher.
pub fn run_pipeline(argv: &[String]) -> ToolResult<u8> {
    let root_override = parse_root(argv)?;
    let repo_root = match root_override.as_deref() {
        Some(r) => resolve_path_arg(r),
        None => resolve_repo_root()?,
    };
    let rewritten = repo_root.join("rewritten-rust");

    // Step 1: progress report (absolute paths; the report prints no paths).
    print_err("[verify-all] step 1/3: compare-progress");
    let code = run_compare_progress(&[
        "--original".to_string(),
        repo_root.join("src").to_string_lossy().into_owned(),
        "--rewritten".to_string(),
        rewritten.join("src").to_string_lossy().into_owned(),
    ])?;
    if code != 0 {
        return Ok(code);
    }

    // Step 2: audit (extract + assert + queue regeneration).
    print_err("[verify-all] step 2/3: audit-functions");
    let code = run_audit_functions(&[
        "--root".to_string(),
        repo_root.to_string_lossy().into_owned(),
    ])?;
    if code != 0 {
        return Ok(code);
    }

    // Step 3: duplicate gate LAST (root-relative paths match the Python tool).
    print_err("[verify-all] step 3/3: check-duplicates");
    run_check_duplicates(&[
        "--root".to_string(),
        rewritten.to_string_lossy().into_owned(),
    ])
}
