/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room Rust rewrite; no original code copied.

//! Regression pins for the `mod.rs` tool-foundations fixes (B249 script
//! re-check, user decision 2026-12-18):
//! - `print_out` must TOLERATE a closed pipe (EPIPE) instead of panicking with
//!   exit 101 the way `println!` does.
//! - `list_dir_level` must NEVER descend into symlink directories (Python
//!   `os.walk(followlinks=False)` lists them but does not walk them); a
//!   symlink cycle must not loop forever.
//!
//! Lives in a `_tests.rs` sibling (excluded from the audit self-scan, the
//! zen/sync convention). No `unwrap`/`expect`/`panic!`/`assert!` here by
//! project rule: failures are returned as `Err(String)`.

use super::{list_dir_level, write_line_tolerant};
use std::io::{Error, ErrorKind, Write};

/// A writer whose every `write` fails the way a closed pipe does.
struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
        Err(Error::new(ErrorKind::BrokenPipe, "pipe closed"))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// `write_line_tolerant` must swallow the broken-pipe error and return
/// normally. Before the fix `print_out` used `println!`, which panics on EPIPE
/// (exit 101); the tolerant helper is the regression guard for that contract.
#[test]
fn print_out_tolerates_closed_pipe() -> Result<(), String> {
    let mut writer = FailingWriter;
    // Sanity: the writer really does fail (so the tolerance is exercised).
    let direct = writeln!(writer, "probe");
    if direct.is_ok() {
        return Err("FailingWriter did not fail; test is not meaningful".to_string());
    }
    // The tolerant helper must NOT panic and must return normally.
    write_line_tolerant(&mut writer, "tolerated line");
    Ok(())
}

/// Symlink directories are dropped from BOTH lists (never descended); a
/// symlink-to-file and a broken symlink are yielded as files; a real subdirs
/// stays in `dirs`. Mirrors Python `os.walk(followlinks=False)`.
#[test]
fn list_dir_level_never_descends_symlink_dirs() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!(
        "tools-fixes-symlink-test-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    // Start clean (a stale tree from a previous failed run must not interfere).
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("real_sub")).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("real_file.txt"), b"x").map_err(|e| e.to_string())?;
    std::os::unix::fs::symlink(dir.join("real_sub"), dir.join("link_to_dir"))
        .map_err(|e| e.to_string())?;
    std::os::unix::fs::symlink(dir.join("real_file.txt"), dir.join("link_to_file"))
        .map_err(|e| e.to_string())?;
    std::os::unix::fs::symlink(dir.join("does_not_exist"), dir.join("link_broken"))
        .map_err(|e| e.to_string())?;

    let (files, dirs) = list_dir_level(&dir).map_err(|e| e.to_string())?;
    let dir_names: Vec<String> = dirs
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    let file_names: Vec<String> = files
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();

    let mut problems: Vec<String> = Vec::new();
    // symlink-to-dir must NOT be walked (would loop forever on a cycle).
    if dir_names.iter().any(|n| n == "link_to_dir") {
        problems.push("symlink-to-dir leaked into dirs (would be descended)".to_string());
    }
    // the real subdir IS walked.
    if !dir_names.iter().any(|n| n == "real_sub") {
        problems.push("real subdir missing from dirs".to_string());
    }
    // symlink-to-file and broken symlink are files (os.walk lists them there).
    if !file_names.iter().any(|n| n == "link_to_file") {
        problems.push("symlink-to-file missing from files".to_string());
    }
    if !file_names.iter().any(|n| n == "link_broken") {
        problems.push("broken symlink missing from files".to_string());
    }
    if !file_names.iter().any(|n| n == "real_file.txt") {
        problems.push("real file missing from files".to_string());
    }

    let _ = std::fs::remove_dir_all(&dir);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}
