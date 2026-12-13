// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! End-to-end tests for the `tools::audit_functions` queue-status collision
//! guard: a canonical name shared by several ORIGINAL occurrences cannot be
//! attributed to one specific rewrite port, so a name match only CONFIRMS a
//! row as DONE when the canonical name is unique on the original side
//! (post-B060 fix: a false DONE must stay 0).
//!
//! Each test builds a minimal `--root` fixture (original `src/` +
//! `rewritten-rust/src/` + an empty `agent-docs/FUNCTION_QUEUE.md`, which the
//! tool reads before regenerating), runs the real tool against it, and parses
//! the regenerated queue table. Fixtures live in temp dirs removed on drop;
//! the repo's own trees are never touched (the tool only walks `--root`).

use std::path::Path;
use std::path::PathBuf;

use rewritten_rust::tools::audit_functions::run_audit_functions;

/// Removes the fixture temp tree on every exit path (Drop cannot fail),
/// mirroring the `check_duplicates` self-test guard.
struct TempRoot(PathBuf);

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Minimal repo fixture: `<dir>/src/zen/demo`, `<dir>/rewritten-rust/src/zen/demo`,
/// `<dir>/rewritten-rust/agent-docs/FUNCTION_QUEUE.md`.
fn fixture(name: &str) -> (TempRoot, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "audit-collision-{}-{}-{}",
        name,
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    for sub in [
        "src/zen/demo",
        "rewritten-rust/src/zen/demo",
        "rewritten-rust/agent-docs",
    ] {
        std::fs::create_dir_all(dir.join(sub)).expect("create fixture dirs");
    }
    std::fs::write(
        dir.join("rewritten-rust/agent-docs/FUNCTION_QUEUE.md"),
        "# fixture queue\n\n",
    )
    .expect("write fixture queue");
    let root = dir.clone();
    (TempRoot(dir), root)
}

fn write_js(root: &Path, file: &str, fname: &str) {
    std::fs::write(
        root.join("src/zen/demo").join(file),
        format!("export function {fname}() {{\n  return 1;\n}}\n"),
    )
    .expect("write js fixture");
}

fn write_rs(root: &Path, file: &str, fname: &str) {
    std::fs::write(
        root.join("rewritten-rust/src/zen/demo").join(file),
        format!("pub fn {fname}() -> i32 {{\n    1\n}}\n"),
    )
    .expect("write rs fixture");
}

/// Runs the tool against the fixture and returns the regenerated queue text.
fn run_tool(root: &Path) -> String {
    let argv = vec!["--root".to_string(), root.to_str().unwrap().to_string()];
    let code = run_audit_functions(&argv).unwrap_or_else(|e| panic!("audit failed: {e}"));
    assert_eq!(code, 0, "audit exit code");
    std::fs::read_to_string(root.join("rewritten-rust/agent-docs/FUNCTION_QUEUE.md"))
        .expect("read regenerated queue")
}

/// Audited-inventory rows as (id, name, status, rewritten_path, inference),
/// by column index of the 27-column table (split yields 29 fields: two empty
/// edge cells + 27 columns; col 19 = rewritten_path, col 22 = inference).
fn rows(queue: &str) -> Vec<(String, String, String, String, String)> {
    queue
        .lines()
        .filter(|l| l.starts_with("| Q"))
        .map(|l| {
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            assert_eq!(c.len(), 29, "queue row column count");
            (
                c[1].to_string(),
                c[2].to_string(),
                c[3].to_string(),
                c[19].to_string(),
                c[22].to_string(),
            )
        })
        .collect()
}

#[test]
fn e2e_colliding_names_are_not_confirmed_done() {
    // The bug this guard fixes (observed post-B060, systemic): two original
    // files declare the SAME function name while the rewrite tree has exactly
    // one function with that canonical name. Name-matching alone cannot say
    // WHICH original (if any) was ported, so neither row may be DONE.
    // Pre-fix BOTH rows flipped to DONE (hundreds of real queue rows were
    // false DONEs); this test pins the guard.
    let (_fx, root) = fixture("collide");
    write_js(&root, "CollideA.mjs", "collideDemo");
    write_js(&root, "CollideB.mjs", "collideDemo");
    write_rs(&root, "lib.rs", "collide_demo");
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2, "both original occurrences must be queued");
    for (id, name, status, rewritten, reason) in &rows {
        assert_eq!(name, "collideDemo");
        assert_eq!(
            status, "NOT_STARTED",
            "{id}: a colliding name is not a confirmed port"
        );
        assert_eq!(
            rewritten, "-",
            "{id}: unconfirmed rows carry no rewritten path"
        );
        assert!(
            reason.contains("canonical-name-collision"),
            "{id}: reason must explain the collision, got: {reason}"
        );
    }
    // The status summary line must reflect the revoked counts.
    assert!(
        queue.contains("`DONE=0`"),
        "queue status line must report zero DONE"
    );
    assert!(
        queue.contains("`NOT_STARTED=2`"),
        "queue status line must report two NOT_STARTED"
    );
}

#[test]
fn e2e_unique_name_match_is_confirmed_done() {
    // Control: a canonical name UNIQUE on the original side and present in
    // the rewrite tree is confirmed DONE (the tool's name-level premise),
    // with the rewritten path attributed. The guard must not touch this path.
    let (_fx, root) = fixture("unique");
    write_js(&root, "Unique.mjs", "uniqueDemo");
    write_rs(&root, "lib.rs", "unique_demo");
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 1);
    let (id, _name, status, rewritten, reason) = &rows[0];
    assert_eq!(
        status, "DONE",
        "{id}: unique name + rewrite match = confirmed"
    );
    assert_eq!(
        rewritten, "rewritten-rust/src/zen/demo/lib.rs:1",
        "{id}: rewritten path attribution"
    );
    assert!(reason.contains("canonical-name-match"), "{id}: {reason}");
}

#[test]
fn e2e_collision_equal_counts_stays_unconfirmed() {
    // Two originals, two same-name rewrites: even matching counts cannot
    // attribute rewrite-to-original; the guard stays conservative.
    let (_fx, root) = fixture("equal-count");
    write_js(&root, "CollideA.mjs", "collideDemo");
    write_js(&root, "CollideB.mjs", "collideDemo");
    write_rs(&root, "lib.rs", "collide_demo");
    write_rs(&root, "extra.rs", "collide_demo");
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    for (id, _name, status, rewritten, _reason) in &rows {
        assert_eq!(
            status, "NOT_STARTED",
            "{id}: equal counts do not confirm attribution"
        );
        assert_eq!(rewritten, "-");
    }
}

#[test]
fn e2e_unique_name_miss_stays_not_started() {
    // Control: unique name, no rewrite occurrence -> NOT_STARTED with the
    // pre-existing miss reason (the guard must not alter the miss path).
    let (_fx, root) = fixture("miss");
    write_js(&root, "Miss.mjs", "missDemo");
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 1);
    let (_id, _name, status, rewritten, reason) = &rows[0];
    assert_eq!(status, "NOT_STARTED");
    assert_eq!(rewritten, "-");
    assert!(
        reason.contains("canonical-name-miss"),
        "miss reason must survive the guard: {reason}"
    );
}
