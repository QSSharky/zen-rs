// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for the two DISTINCT name normalizers in `tools`:
//!   - `canonical_name` (compare_progress / audit): camelCase `_` insertion,
//!     every non-alphanumeric `_`, lowercase, trim `_`.
//!   - `canonical` (check_duplicates): same, plus backtick/whitespace stripping,
//!     truncation at `(`, and a consecutive-capitals rule.
//!
//! Merging them would change behavior, so both are preserved. These tests check
//! independent behavioral equivalence with the Python sources, the
//! `${1}_${2}` replacement-template regression, edge cases, and inert
//! security payloads.

use rewritten_rust::tools::{canonical, canonical_name, ToolResult};

#[test]
fn unit_canonical_name_matches_compare_progress() -> ToolResult<()> {
    // `compare_progress.canonical_name`: camelCase -> snake, lower, trim _.
    assert_eq!(canonical_name("applyOrdering")?, "apply_ordering");
    assert_eq!(
        canonical_name("applyRelativeOrder")?,
        "apply_relative_order"
    );
    assert_eq!(canonical_name("applyFolders")?, "apply_folders");
    assert_eq!(canonical_name("HTTPServer")?, "httpserver");
    assert_eq!(canonical_name("already_snake")?, "already_snake");
    assert_eq!(canonical_name("kebab-case-name")?, "kebab_case_name");
    Ok(())
}

#[test]
fn regression_canonical_name_template_fix() -> ToolResult<()> {
    // Regression (B026-T): the replacement template `"$1_$2"` was parsed by the
    // regex crate as group name `1_` (nonexistent -> empty) followed by `$2`, so
    // the camelCase `_` was never inserted ("applyOrdering" -> "applordering").
    // The fix uses `"${1}_${2}"`. Before the fix these produced wrong canonicals
    // and corrupted the compare-progress canon counts.
    assert_eq!(canonical_name("applyOrdering")?, "apply_ordering");
    assert_ne!(canonical_name("applyOrdering")?, "applordering");
    // canonical_name has NO consecutive-capitals rule (unlike `canonical`):
    assert_eq!(canonical_name("HTTPServer")?, "httpserver");
    Ok(())
}

#[test]
fn unit_canonical_matches_check_duplicates() -> ToolResult<()> {
    // `check_duplicates.canonical`: strip/backtick, truncate at `(`, capitals
    // rule, non-alnum RUN -> single `_`, lower, trim _.
    assert_eq!(canonical("applyOrdering")?, "apply_ordering");
    assert_eq!(canonical("apply-ordering")?, "apply_ordering");
    assert_eq!(canonical("apply_ordering")?, "apply_ordering");
    // Truncation at `(` — signature bullets normalize to the bare name.
    assert_eq!(canonical("log(message, dump)")?, "log");
    assert_eq!(canonical("accent(r, g, b, contrast)")?, "accent");
    // Consecutive-capitals rule DIFFERS from canonical_name:
    assert_eq!(canonical("HTTPServer")?, "http_server");
    Ok(())
}

#[test]
fn edge_the_two_normalizers_differ_on_capitals() -> ToolResult<()> {
    // Documented divergence (preserved, not a bug): canonical_name keeps
    // `httpserver`, canonical splits consecutive capitals to `http_server`.
    assert_eq!(canonical_name("HTTPServer")?, "httpserver");
    assert_eq!(canonical("HTTPServer")?, "http_server");
    assert_ne!(canonical_name("HTTPServer")?, canonical("HTTPServer")?);
    Ok(())
}

#[test]
fn edge_empty_and_trims() -> ToolResult<()> {
    assert_eq!(canonical_name("")?, "");
    assert_eq!(canonical("")?, "");
    assert_eq!(canonical_name("__x__")?, "x");
    assert_eq!(canonical_name("  spaced  ")?, "spaced");
    // canonical strips surrounding backticks and whitespace first.
    assert_eq!(canonical("`log`")?, "log");
    assert_eq!(canonical("  log  ")?, "log");
    Ok(())
}

#[test]
fn security_inert_payloads_do_not_panic() -> ToolResult<()> {
    // Inert labelled payloads; the normalizers only read characters. No panic,
    // no unsafe, no command execution.
    let payloads = [
        "; rm -rf /",
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "`$(whoami)`",
        "| cat /etc/passwd |",
    ];
    for p in payloads {
        let _ = canonical_name(p)?;
        let _ = canonical(p)?;
    }
    Ok(())
}
